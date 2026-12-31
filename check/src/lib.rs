//! Runs the effect as OpenRecord does, without OpenRecord: its passes and
//! settings are read from `effect.json`, its shaders run on Direct3D 11
//! without a window.
#![cfg(windows)]

pub mod exact;

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use openrecord_gpu::d3d11::{
    compile_effect, filter_output_bind_flags, read_texture, upload_image, AdapterPreference,
    D3d11Device, Effect, EffectInputs, GpuTimer, PooledTexture, SourceFilterEngine, TexturePool,
    TexturePoolConfig,
};
use openrecord_gpu::effect::{EffectParams, EffectShader};
use openrecord_media_core::PixelFormat;
use serde_json::Value;

/// The folder of the plugin.
#[must_use]
pub fn plugin() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// A picture of straight alpha, blue first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Picture {
    pub width: u32,
    pub height: u32,
    pub bgra: Vec<u8>,
}

impl Picture {
    /// Made pixel by pixel.
    pub fn from_fn(width: u32, height: u32, mut color: impl FnMut(u32, u32) -> [u8; 4]) -> Self {
        let mut bgra = Vec::with_capacity((width * height * 4) as usize);
        for y in 0..height {
            for x in 0..width {
                bgra.extend(color(x, y));
            }
        }
        Self {
            width,
            height,
            bgra,
        }
    }

    #[must_use]
    pub fn at(&self, x: u32, y: u32) -> [u8; 4] {
        let at = ((y * self.width + x) * 4) as usize;
        [
            self.bgra[at],
            self.bgra[at + 1],
            self.bgra[at + 2],
            self.bgra[at + 3],
        ]
    }

    /// The largest difference of a part of a pixel with `other`, and the
    /// square root of the mean of their squares.
    #[must_use]
    pub fn difference(&self, other: &Self) -> (u8, f64) {
        assert_eq!((self.width, self.height), (other.width, other.height));
        let all = self.bgra.iter().zip(&other.bgra);
        let apart = all.map(|(a, b)| a.abs_diff(*b));
        let (most, sum) = apart.fold((0, 0.0), |(most, sum), d| {
            (d.max(most), sum + f64::from(d) * f64::from(d))
        });
        #[allow(clippy::cast_precision_loss)]
        (most, (sum / self.bgra.len() as f64).sqrt())
    }
}

/// What the user set, by key, as text.
pub type Values<'a> = &'a [(&'a str, &'a str)];

/// The software device, which every Windows has.
#[must_use]
pub fn software() -> Arc<D3d11Device> {
    D3d11Device::create(AdapterPreference::Warp).expect("WARP ships with Windows")
}

/// The graphics card, when there is one.
#[must_use]
pub fn card() -> Option<Arc<D3d11Device>> {
    D3d11Device::create(AdapterPreference::Default).ok()
}

struct Pass {
    shader: usize,
    shrink: u32,
    only_when: Option<(String, String)>,
}

/// The effect on one device.
pub struct Blur {
    pub device: Arc<D3d11Device>,
    engine: SourceFilterEngine,
    description: Value,
    passes: Vec<Pass>,
    shaders: Vec<Effect>,
    pools: RefCell<HashMap<(u32, u32), TexturePool>>,
    /// The user's mask, when there is one.
    pub mask: Option<PooledTexture>,
    /// Whether the passes the settings do not need run too, as they did
    /// before a pass had a condition.
    pub every_pass: bool,
}

impl Blur {
    #[must_use]
    pub fn new(device: Arc<D3d11Device>) -> Self {
        let read = |name: &str| std::fs::read_to_string(plugin().join(name)).unwrap();
        let description: Value = serde_json::from_str(&read("effect.json")).unwrap();
        let engine = SourceFilterEngine::new(device.clone()).unwrap();
        let mut names: Vec<String> = Vec::new();
        let mut shaders = Vec::new();
        let mut passes = Vec::new();
        for pass in description["passes"].as_array().unwrap() {
            let name = pass["shader"].as_str().unwrap();
            let shader = names.iter().position(|n| n == name).unwrap_or_else(|| {
                let checked =
                    EffectShader::new(&read(name)).unwrap_or_else(|e| panic!("{name}: {e}"));
                let started = std::time::Instant::now();
                let code = compile_effect(&checked).unwrap_or_else(|e| panic!("{name}: {e}"));
                if std::env::var_os("BLUR_TIMES").is_some() {
                    println!("{name} compiled in {:?}", started.elapsed());
                }
                shaders.push(engine.effect(&code).unwrap());
                names.push(name.to_owned());
                names.len() - 1
            });
            let text = |value: &Value| value.as_str().unwrap().to_owned();
            passes.push(Pass {
                shader,
                shrink: u32::try_from(pass["shrink"].as_u64().unwrap_or(1)).unwrap(),
                only_when: pass["only_when"]
                    .as_array()
                    .map(|when| (text(&when[0]), text(&when[1]))),
            });
        }
        Self {
            device,
            engine,
            description,
            passes,
            shaders,
            pools: RefCell::default(),
            mask: None,
            every_pass: false,
        }
    }

    /// The settings of the effect, in order.
    #[must_use]
    pub fn settings(&self) -> &[Value] {
        self.description["settings"].as_array().unwrap()
    }

    /// The presets, by their English name.
    #[must_use]
    pub fn presets(&self) -> Vec<(String, Vec<(String, String)>)> {
        let presets = self.description["presets"].as_array().unwrap().iter();
        let text = |value: &Value| value.as_str().unwrap().to_owned();
        presets
            .map(|preset| {
                let values = preset["values"].as_object().unwrap().iter();
                (
                    text(&preset["label"]["en"]),
                    values.map(|(key, v)| (key.clone(), text(v))).collect(),
                )
            })
            .collect()
    }

    fn value(&self, key: &str, values: Values) -> String {
        if let Some((_, value)) = values.iter().find(|(k, _)| *k == key) {
            return (*value).to_owned();
        }
        let setting = self.settings().iter().find(|s| s["key"] == key).unwrap();
        match &setting["control"]["default"] {
            Value::String(text) => text.clone(),
            other => other.to_string(),
        }
    }

    /// What the shaders are given for `values`.
    fn params(&self, values: Values) -> [[f32; 4]; 16] {
        let known = |key: &str| self.settings().iter().any(|s| s["key"] == key);
        assert!(values.iter().all(|(key, _)| known(key)), "{values:?}");
        let mut params = [[0.0; 4]; 16];
        for (slot, setting) in params.iter_mut().zip(self.settings()) {
            let text = self.value(setting["key"].as_str().unwrap(), values);
            let control = &setting["control"];
            match control["type"].as_str().unwrap() {
                "number" => slot[0] = text.parse().unwrap(),
                "toggle" => slot[0] = f32::from(u8::from(text == "true")),
                "choice" => {
                    let mut options = control["options"].as_array().unwrap().iter();
                    let place = options.position(|o| o["value"] == *text).unwrap();
                    slot[0] = f32::from(u8::try_from(place).unwrap());
                }
                "color" => {
                    for (part, digits) in slot.iter_mut().zip(text.as_bytes()[1..].chunks(2)) {
                        let digits = std::str::from_utf8(digits).unwrap();
                        *part = f32::from(u8::from_str_radix(digits, 16).unwrap()) / 255.0;
                    }
                }
                _ => {}
            }
        }
        params
    }

    fn texture(&self, size: (u32, u32)) -> PooledTexture {
        let mut pools = self.pools.borrow_mut();
        let pool = pools.entry(size).or_insert_with(|| {
            let config = TexturePoolConfig {
                bind_flags: filter_output_bind_flags(),
                ..TexturePoolConfig::bgra8(2)
            };
            TexturePool::new(self.device.clone(), config).unwrap()
        });
        pool.acquire(size.0, size.1).unwrap()
    }

    /// `picture` on the device.
    #[must_use]
    pub fn upload(&self, picture: &Picture) -> PooledTexture {
        upload_image(
            &self.device.lock_context(),
            picture.width,
            picture.height,
            PixelFormat::Bgra8,
            &picture.bgra,
            picture.width * 4,
        )
        .unwrap()
    }

    /// Every pass on `source`.
    #[must_use]
    pub fn draw(&self, source: &PooledTexture, values: Values) -> PooledTexture {
        self.draw_timed(source, values, None)
    }

    /// The same, with `timer` told of each pass.
    fn draw_timed(
        &self,
        source: &PooledTexture,
        values: Values,
        mut timer: Option<&mut GpuTimer>,
    ) -> PooledTexture {
        let params = self.params(values);
        let grow: u32 = self.value("margin", values).parse().unwrap();
        let (width, height) = source.size();
        let (width, height) = (width + 2 * grow, height + 2 * grow);
        #[allow(clippy::cast_precision_loss)]
        let part = |of: u32| grow as f32 / of as f32;
        #[allow(clippy::cast_possible_wrap)]
        let room = grow as i32;
        #[allow(clippy::cast_precision_loss)]
        let image_size = self.mask.as_ref().map_or([0.0; 2], |mask| {
            let (width, height) = mask.size();
            [width as f32, height as f32]
        });
        let mut last: Option<PooledTexture> = None;
        for (index, pass) in (0_u32..).zip(&self.passes) {
            let left_out = pass
                .only_when
                .as_ref()
                .is_some_and(|(key, wanted)| self.value(key, values) != *wanted);
            if left_out && !self.every_pass {
                continue;
            }
            let size = (width.div_ceil(pass.shrink), height.div_ceil(pass.shrink));
            let output = self.texture(size);
            #[allow(clippy::cast_precision_loss)]
            let constants = EffectParams {
                size: [size.0 as f32, size.1 as f32],
                pass_index: index,
                edge: [part(width), part(height)],
                image_size,
                margins: [if last.is_none() { room } else { 0 }, room],
                params,
                ..EffectParams::default()
            };
            let inputs = EffectInputs {
                picture: last.as_ref().unwrap_or(source),
                original: source,
                before: None,
                image: self.mask.as_ref(),
            };
            let shader = &self.shaders[pass.shader];
            let guard = self.device.lock_context();
            let span = timer.as_mut().map(|t| t.begin(&guard).unwrap().unwrap());
            self.engine
                .effect_pass(&guard, shader, &constants, inputs, &output)
                .unwrap();
            if let (Some(timer), Some(span)) = (timer.as_mut(), span) {
                timer.end(&guard, span).unwrap();
            }
            drop(guard);
            last = Some(output);
        }
        self.device.lock_context().flush();
        last.unwrap()
    }

    #[must_use]
    pub fn read(&self, texture: &PooledTexture) -> Picture {
        let image = read_texture(&self.device.lock_context(), texture.texture()).unwrap();
        Picture {
            width: image.width,
            height: image.height,
            bgra: (0..image.height)
                .flat_map(|y| image.row(y)[..image.width as usize * 4].to_vec())
                .collect(),
        }
    }

    /// `picture` through the effect.
    #[must_use]
    pub fn run(&self, picture: &Picture, values: Values) -> Picture {
        self.read(&self.draw(&self.upload(picture), values))
    }

    /// The middle of the times the card takes for the whole effect.
    #[must_use]
    pub fn time(&self, source: &PooledTexture, values: Values, turns: usize) -> Duration {
        let mut timer = GpuTimer::new(&self.device, 4).unwrap();
        let mut all = Vec::new();
        for _ in 0..turns {
            let span = timer.begin(&self.device.lock_context()).unwrap().unwrap();
            let _made = self.draw(source, values);
            let guard = self.device.lock_context();
            timer.end(&guard, span).unwrap();
            all.extend(timer.wait_all(&guard).unwrap().into_iter().flatten());
        }
        all.sort();
        all[all.len() / 2]
    }
    /// The middle of the times of each pass that runs, in order.
    #[must_use]
    pub fn time_passes(
        &self,
        source: &PooledTexture,
        values: Values,
        turns: usize,
    ) -> Vec<Duration> {
        let mut timer = GpuTimer::new(&self.device, 16).unwrap();
        let mut all: Vec<Vec<Duration>> = Vec::new();
        for _ in 0..turns {
            let _made = self.draw_timed(source, values, Some(&mut timer));
            let guard = self.device.lock_context();
            let times: Vec<_> = timer
                .wait_all(&guard)
                .unwrap()
                .into_iter()
                .flatten()
                .collect();
            all.resize(times.len(), Vec::new());
            all.iter_mut()
                .zip(times)
                .for_each(|(pass, time)| pass.push(time));
        }
        all.iter_mut().for_each(|pass| pass.sort());
        all.iter().map(|pass| pass[pass.len() / 2]).collect()
    }
}
