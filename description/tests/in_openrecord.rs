//! The effect run by the compositor of OpenRecord, from its own description:
//! its passes, its margin and its mask, on the software device of Windows.
#![cfg(windows)]

use std::path::Path;
use std::sync::Arc;

use openrecord_application::ports::compositor::{
    CanvasFormat, EffectCompiler, EffectProgram, EffectRun, LayerFilter,
};
use openrecord_compositor::{D3d11Compositor, D3d11EffectCompiler, Layer, Rect, Scene};
use openrecord_gpu::d3d11::{read_texture, AdapterPreference, D3d11Device, PooledTexture};
use openrecord_media_core::{ColorSpace, PixelFormat, Timestamp, VideoFrame};
use openrecord_plugins::card_effect::CardEffect;

const SIZE: (u32, u32) = (320, 180);

fn picture(color: impl Fn(u32, u32) -> [u8; 4]) -> VideoFrame {
    let (width, height) = SIZE;
    let pixels = (0..width * height).flat_map(|i| color(i % width, i / width));
    VideoFrame::Cpu {
        format: PixelFormat::Bgra8,
        width,
        height,
        stride: width * 4,
        data: pixels.collect::<Vec<u8>>().into(),
        color_space: ColorSpace::SRGB,
        pts: Timestamp::from_nanos(0),
    }
}

struct Rig {
    device: Arc<D3d11Device>,
    compositor: D3d11Compositor,
    effect: CardEffect,
    program: Arc<EffectProgram>,
}

impl Rig {
    fn new() -> Self {
        let plugin = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let file = |name: &str| std::fs::read(plugin.join(name)).ok();
        let effect = CardEffect::read(&file("effect.json").unwrap(), file).unwrap();
        let compile = |shader: &Arc<str>| D3d11EffectCompiler.compile(shader).unwrap();
        let program = Arc::new(EffectProgram {
            passes: effect.description.passes.clone(),
            remembers: effect.description.remembers,
            code: effect.shaders.iter().map(compile).collect(),
        });
        let device = D3d11Device::create(AdapterPreference::Warp).expect("WARP ships with Windows");
        let canvas = CanvasFormat {
            width: SIZE.0,
            height: SIZE.1,
            pixel_format: PixelFormat::Nv12,
            color_space: ColorSpace::BT709_SDR,
        };
        Self {
            compositor: D3d11Compositor::new(Arc::clone(&device), canvas).unwrap(),
            device,
            effect,
            program,
        }
    }

    /// The middle row of `source` with the effect, blue and alpha of each pixel.
    fn row(
        &mut self,
        source: VideoFrame,
        mask: Option<VideoFrame>,
        values: &[(&str, &str)],
    ) -> Vec<(u8, u8)> {
        let values = values.iter();
        let values = values.map(|(k, v)| ((*k).into(), (*v).into())).collect();
        let program = Arc::clone(&self.program);
        let mut run = EffectRun::of(program, &self.effect.description, &values);
        let mut sources = vec![source];
        if let Some(mask) = mask {
            sources.push(mask);
            run.picture = Some(1);
        }
        #[allow(clippy::cast_precision_loss)]
        let whole = Rect::new(0.0, 0.0, SIZE.0 as f32, SIZE.1 as f32);
        let scene = Scene {
            background: [0; 3],
            layers: vec![Layer::new(0, whole)],
        };
        let filters = [vec![LayerFilter::Effect(Box::new(run))]];
        let (scene, frames) = self
            .compositor
            .filter_scene(&scene, &filters, &sources)
            .unwrap();
        let VideoFrame::Gpu { handle, .. } = &frames[scene.layers[0].source] else {
            panic!("an effect gives a texture");
        };
        let texture = PooledTexture::from_handle(handle, &self.device).unwrap();
        let image = read_texture(&self.device.lock_context(), texture.texture()).unwrap();
        let row = image.row(image.height / 2)[..image.width as usize * 4].chunks(4);
        row.map(|p| (p[0], p[3])).collect()
    }
}

fn halves() -> VideoFrame {
    picture(|x, _| if x < 160 { [0, 0, 0, 255] } else { [255; 4] })
}

#[test]
fn every_kind_blurs_in_the_compositor() {
    let mut rig = Rig::new();
    for kind in [
        [("type", "soft"), ("soft", "gaussian")],
        [("type", "soft"), ("soft", "box")],
        [("type", "soft"), ("soft", "kawase")],
        [("type", "motion"), ("motion", "directional")],
    ] {
        let values = [kind[0], kind[1], ("strength", "10")];
        let row = rig.row(halves(), None, &values);
        assert_eq!(row.len(), 320, "{kind:?}");
        assert!(row[60].0 <= 1 && row[260].0 >= 254, "{kind:?}");
        let middle = u16::from(row[159].0) + u16::from(row[160].0);
        assert!((245..=265).contains(&middle), "{kind:?}: {middle}");
        assert!((20..=100).contains(&row[150].0), "{kind:?}: {}", row[150].0);
        assert!(row.iter().all(|p| p.1 == 255), "{kind:?}");
    }
}

#[test]
fn the_margin_and_the_mask_get_to_the_shaders() {
    let mut rig = Rig::new();
    let white = picture(|_, _| [255; 4]);
    let row = rig.row(white, None, &[("strength", "10"), ("margin", "40")]);
    assert_eq!(row.len(), 400, "40 pixels more on each side");
    assert_eq!((row[0].1, row[200].1), (0, 255));
    assert!((120..=136).contains(&row[40].1), "{}", row[40].1);

    // Blurred on the right half alone.
    let mask = halves();
    let stripes = picture(|x, _| if x % 8 < 4 { [0, 0, 0, 255] } else { [255; 4] });
    let row = rig.row(stripes, Some(mask), &[("strength", "10")]);
    assert_eq!((row[17].0, row[21].0), (0, 255));
    assert!((120..=136).contains(&row[241].0) && (120..=136).contains(&row[245].0));
}
