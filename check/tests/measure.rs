//! What the effect costs the graphics card:
//! `cargo test --test measure -- --ignored --nocapture`.
#![cfg(windows)]

use std::time::Duration;

use blur_check::{card, Blur, Picture};

#[test]
#[ignore = "a measurement, not a check"]
fn how_long_each_kind_takes() {
    let Some(card) = card() else { return };
    println!("{}", card.adapter().description);
    let mut blur = Blur::new(card);
    let kinds = [
        ("soft", "gaussian"),
        ("soft", "box"),
        ("soft", "kawase"),
        ("soft", "pixelate"),
        ("motion", "directional"),
        ("motion", "zoom"),
        ("motion", "spin"),
    ];
    let ms = |time: Duration| time.as_secs_f64() * 1000.0;
    for (width, height) in [(1920, 1080), (2560, 1440), (3840, 2160)] {
        let picture = Picture::from_fn(width, height, |x, y| {
            let [a, b, ..] = (x * 7 + y * 13).to_le_bytes();
            [a, b, 255 - a, 255]
        });
        let source = blur.upload(&picture);
        for (which, kind) in kinds {
            print!("{width} x {height} {kind}:");
            let unit = f64::from(height) / 1080.0;
            // 4.9 and 9.4 pixels are the widest blurs made at full size.
            let full = [4.9 / unit, 9.4 / unit].map(|s| format!("{s:.2}"));
            // BLUR_STRENGTHS="6 7" measures others.
            let asked = std::env::var("BLUR_STRENGTHS").unwrap_or_default();
            let usual = [full[0].as_str(), full[1].as_str(), "18", "60", "100"];
            let asked: Vec<&str> = asked.split_whitespace().collect();
            let strengths = if asked.is_empty() {
                usual.to_vec()
            } else {
                asked
            };
            for strength in strengths {
                let values = [("type", which), (which, kind), ("strength", strength)];
                blur.every_pass = false;
                let own = ms(blur.time(&source, &values, 60));
                blur.every_pass = true;
                let every = ms(blur.time(&source, &values, 60));
                print!(" {strength} {own:.2} ({every:.2})");
            }
            println!();
        }
    }
}

/// Where the time goes: each pass of the dual Kawase blur at 3840 x 2160.
#[test]
#[ignore = "a measurement, not a check"]
fn how_long_each_pass_takes() {
    let Some(card) = card() else { return };
    let blur = Blur::new(card);
    let picture = Picture::from_fn(3840, 2160, |x, y| {
        let [a, b, ..] = (x * 7 + y * 13).to_le_bytes();
        [a, b, 255 - a, 255]
    });
    let source = blur.upload(&picture);
    for strength in ["2.7", "3.5", "4.7", "5.7", "6", "18"] {
        let values = [("soft", "kawase"), ("strength", strength)];
        let passes = blur.time_passes(&source, &values, 60);
        let ms: Vec<String> = passes
            .iter()
            .map(|time| format!("{:.2}", time.as_secs_f64() * 1000.0))
            .collect();
        println!("dual Kawase {strength}: {}", ms.join(" "));
    }
}
