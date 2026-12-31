//! Draws the pictures of the listing: `cargo run --example pictures`. The
//! scenes are drawn for this plugin (`listing/art`), and every blur in them is
//! what the effect gives.

use std::fmt::Write as _;

use blur_check::{card, plugin, software, Blur, Picture, Values};
use resvg::tiny_skia::{Pixmap, Transform};
use resvg::usvg::{self, Options, Tree};

const TEXT: &str = "font-family=\"Segoe UI, Arial\" fill=\"#f5f3ff\"";

/// An SVG document, whose pictures are PNG files in `shots`.
fn draw(svg: &str, shots: &[(&str, Vec<u8>)]) -> Pixmap {
    let shots: Vec<_> = shots
        .iter()
        .map(|(name, png)| ((*name).to_owned(), std::sync::Arc::new(png.clone())))
        .collect();
    let mut options = Options::default();
    options.fontdb_mut().load_system_fonts();
    options.image_href_resolver.resolve_string = Box::new(move |href, _| {
        let found = shots.iter().find(|(name, _)| name == href)?;
        Some(usvg::ImageKind::PNG(found.1.clone()))
    });
    let tree = Tree::from_str(svg, &options).unwrap();
    let size = tree.size().to_int_size();
    let mut made = Pixmap::new(size.width(), size.height()).unwrap();
    resvg::render(&tree, Transform::identity(), &mut made.as_mut());
    made
}

fn scene(name: &str) -> Picture {
    let text = std::fs::read_to_string(plugin().join("listing/art").join(name)).unwrap();
    let made = draw(&text, &[]);
    let pixels = made.pixels().iter().map(|p| p.demultiply());
    Picture {
        width: made.width(),
        height: made.height(),
        bgra: pixels
            .flat_map(|p| [p.blue(), p.green(), p.red(), p.alpha()])
            .collect(),
    }
}

fn png(picture: &Picture) -> Vec<u8> {
    let mut made = Pixmap::new(picture.width, picture.height).unwrap();
    for (to, p) in made.pixels_mut().iter_mut().zip(picture.bgra.chunks(4)) {
        *to = resvg::tiny_skia::ColorU8::from_rgba(p[2], p[1], p[0], p[3]).premultiply();
    }
    made.encode_png().unwrap()
}

/// Pictures in a grid, each with its name under it.
fn grid(size: (u32, u32), columns: usize, cells: &[(&str, &Picture)]) -> Pixmap {
    let rows = cells.len().div_ceil(columns);
    let gap = 28.0;
    let words = 46.0;
    let wide = (f64::from(size.0) - gap * (columns as f64 + 1.0)) / columns as f64;
    let high = wide * 9.0 / 16.0;
    let top = (f64::from(size.1) - rows as f64 * (high + words) - (rows as f64 - 1.0) * 14.0) / 2.0;
    let mut svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{0}\" height=\"{1}\">\
         <rect width=\"{0}\" height=\"{1}\" fill=\"#0e0b18\"/>",
        size.0, size.1
    );
    let names: Vec<String> = (0..cells.len()).map(|n| format!("{n}.png")).collect();
    for (n, (label, _)) in cells.iter().enumerate() {
        let x = gap + (n % columns) as f64 * (wide + gap);
        let y = top + (n / columns) as f64 * (high + words + 14.0);
        write!(
            svg,
            "<image href=\"{}\" x=\"{x}\" y=\"{y}\" width=\"{wide}\" height=\"{high}\"/>\
             <text x=\"{}\" y=\"{}\" {TEXT} font-size=\"24\" text-anchor=\"middle\">{label}</text>",
            names[n],
            x + wide / 2.0,
            y + high + 33.0
        )
        .unwrap();
    }
    svg.push_str("</svg>");
    let shots: Vec<_> = names
        .iter()
        .zip(cells)
        .map(|(name, (_, picture))| (name.as_str(), png(picture)))
        .collect();
    draw(&svg, &shots)
}

/// The left of `a`, the right of `b`, on a slanted line.
fn split(a: &Picture, b: &Picture) -> Picture {
    Picture::from_fn(a.width, a.height, |x, y| {
        let line = a.width / 2 + a.height / 8 - y / 4;
        if x < line {
            a.at(x, y)
        } else {
            b.at(x, y)
        }
    })
}

fn main() {
    let blur = Blur::new(card().unwrap_or_else(software));
    let listing = plugin().join("listing");
    let save = |name: &str, made: &Pixmap| made.save_png(listing.join(name)).unwrap();
    let road = scene("road.svg");
    let account = scene("account.svg");
    let run = |picture: &Picture, values: Values| blur.run(picture, values);
    let preset = |picture: &Picture, name: &str| {
        let presets = blur.presets();
        let (_, values) = presets.iter().find(|(label, _)| label == name).unwrap();
        let values: Vec<_> = values
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect();
        blur.run(picture, &values)
    };

    let logo = std::fs::read_to_string(listing.join("logo.svg")).unwrap();
    save("logo.png", &draw(&logo, &[]));

    let soft = |kind, strength| [("soft", kind), ("strength", strength)];
    let motion = |kind, strength| {
        [
            ("type", "motion"),
            ("motion", kind),
            ("strength", strength),
            ("y", "62"),
        ]
    };
    let kinds = [
        ("The source", road.clone()),
        ("Gaussian", run(&road, &soft("gaussian", "16"))),
        ("Box", run(&road, &soft("box", "16"))),
        ("Dual Kawase", run(&road, &soft("kawase", "16"))),
        ("Pixelate", run(&road, &soft("pixelate", "12"))),
        ("In one direction", run(&road, &motion("directional", "18"))),
        ("Zoom", run(&road, &motion("zoom", "18"))),
        ("Radial (spin)", run(&road, &motion("spin", "18"))),
    ];
    let cells: Vec<_> = kinds.iter().map(|(name, made)| (*name, made)).collect();
    save("kinds.png", &grid((1600, 600), 4, &cells));

    let privacy = run(
        &account,
        &[
            ("strength", "100"),
            ("area", "true"),
            ("x", "46.35"),
            ("y", "53.9"),
            ("width", "47.5"),
            ("height", "68"),
            ("roundness", "4"),
        ],
    );
    save(
        "privacy.png",
        &grid(
            (1600, 520),
            2,
            &[("The source", &account), ("Privacy, on an area", &privacy)],
        ),
    );

    let glass = run(
        &road,
        &[
            ("strength", "14"),
            ("tint", "#ffffff33"),
            ("area", "true"),
            ("width", "46"),
            ("height", "50"),
            ("roundness", "18"),
        ],
    );
    let areas = [
        ("Focus on the middle", preset(&road, "Focus on the middle")),
        ("Speed", preset(&road, "Speed")),
        ("Frosted glass, on an area", glass),
        ("Retro pixels", preset(&road, "Retro pixels")),
    ];
    let cells: Vec<_> = areas.iter().map(|(name, made)| (*name, made)).collect();
    save("presets.png", &grid((1600, 1000), 2, &cells));

    let half = png(&split(&road, &run(&road, &soft("gaussian", "18"))));
    let banner = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"1600\" height=\"900\">\
         <image href=\"half.png\" width=\"1600\" height=\"900\"/>\
         <path d=\"M912.5 0L687.5 900\" stroke=\"#f5f3ff\" stroke-width=\"5\"/>\
         <text x=\"70\" y=\"150\" {TEXT} font-size=\"104\" font-weight=\"700\">OR Blur</text>\
         <text x=\"76\" y=\"206\" {TEXT} font-size=\"34\">for OpenRecord</text></svg>"
    );
    save("banner.png", &draw(&banner, &[("half.png", half)]));
}
