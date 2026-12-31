//! The effect on the software device of Windows and on the graphics card when
//! there is one: its pixels, compared with what they have to be.
#![cfg(windows)]

use blur_check::exact::{self, Line};
use blur_check::{card, plugin, software, Blur, Picture, Values};

const SOFT: [&str; 4] = ["gaussian", "box", "kawase", "pixelate"];
const MOTION: [&str; 3] = ["directional", "zoom", "spin"];

fn on_each_device(check: impl Fn(&Blur)) {
    check(&Blur::new(software()));
    if let Some(card) = card() {
        check(&Blur::new(card));
    }
}

/// Every kind, as settings.
fn kinds() -> impl Iterator<Item = [(&'static str, &'static str); 2]> {
    let soft = SOFT.map(|kind| [("type", "soft"), ("soft", kind)]);
    let motion = MOTION.map(|kind| [("type", "motion"), ("motion", kind)]);
    soft.into_iter().chain(motion)
}

fn with<'a>(kind: [(&'a str, &'a str); 2], more: &[(&'a str, &'a str)]) -> Vec<(&'a str, &'a str)> {
    kind.into_iter().chain(more.iter().copied()).collect()
}

/// Fine stripes, hard edges, a thin line and flat colors, moved by `shift`.
fn busy(width: u32, height: u32, shift: u32) -> Picture {
    Picture::from_fn(width, height, |x, y| {
        let x = x + 8 - shift;
        let of = |n: u32, d: u32| (width * n / d, height * n / d);
        if y < of(1, 4).1 {
            let light = if x % 6 < 3 { 255 } else { 0 };
            return [light, light, 255 - light, 255];
        }
        if x.abs_diff(of(1, 3).0) < 2 {
            return [255; 4];
        }
        if x > of(1, 2).0 && y > of(1, 2).1 {
            return [237, 58, 124, 255];
        }
        if (x / 40 + y / 40).is_multiple_of(2) {
            [30, 16, 18, 255]
        } else {
            [40, 200, 255, 255]
        }
    })
}

#[test]
fn a_flat_color_and_no_strength_change_nothing() {
    on_each_device(|blur| {
        let flat = Picture::from_fn(333, 187, |_, _| [40, 90, 200, 255]);
        let picture = busy(333, 187, 0);
        for kind in kinds() {
            for strength in ["0.5", "3", "9", "20", "50", "100"] {
                let made = blur.run(&flat, &with(kind, &[("strength", strength)]));
                assert!(made.difference(&flat).0 <= 2, "{kind:?} {strength}");
            }
            let made = blur.run(&picture, &with(kind, &[("strength", "0")]));
            assert!(made.difference(&picture).0 <= 1, "{kind:?} at 0");
        }
    });
}

/// Past 1,024 turns, OpenRecord gives zero: a flat picture at the largest
/// strength shows that no kind gets there, even at 3840 x 2160.
#[test]
fn the_widest_blur_of_a_large_picture_keeps_within_the_turns() {
    let Some(card) = card() else { return };
    let blur = Blur::new(card);
    let flat = Picture::from_fn(3840, 2160, |_, _| [40, 90, 200, 255]);
    for kind in kinds() {
        for strength in ["2.5", "5", "5.5", "15.5", "50", "100"] {
            // The middle in a corner: the longest rays and arcs.
            let values = with(kind, &[("strength", strength), ("x", "0"), ("y", "0")]);
            let made = blur.run(&flat, &values);
            assert!(made.difference(&flat).0 <= 2, "{kind:?} {strength}");
        }
    }
}

#[test]
fn the_gaussian_and_the_box_are_the_exact_ones() {
    on_each_device(|blur| {
        // Sizes that are no multiple of what the passes divide them by.
        let picture = busy(653, 371, 0);
        for strength in ["1", "4.5", "5", "9", "9.5", "18", "31.5", "32", "60", "100"] {
            let s: f64 = strength.parse().unwrap();
            // A box leaves some of the fine stripes, more or less as its width
            // falls on them: made at a quarter of the size, not the same part.
            for (kind, line, most, most_mean) in [
                ("gaussian", Line::Gaussian(s), 12, 1.0),
                ("box", Line::Box(s), 24, 4.0),
            ] {
                let made = blur.run(&picture, &[("soft", kind), ("strength", strength)]);
                let (largest, mean) = made.difference(&exact::blur(&picture, line));
                println!("{kind} {strength}: {largest} of 255 at most, {mean:.2} rms");
                assert!(largest <= most, "{kind} {strength}: {largest}");
                assert!(mean <= most_mean, "{kind} {strength}: {mean}");
            }
        }
    });
}

/// Where the passes change the size they work at, one step of the slider
/// changes the picture about as much as the steps around it.
#[test]
fn the_strength_has_no_visible_step() {
    let blur = Blur::new(card().unwrap_or_else(software));
    let picture = busy(640, 360, 0);
    for (kind, changes, most) in [
        ("gaussian", &[5.0, 32.0][..], 0.3),
        ("box", &[9.5], 1.5),
        ("kawase", &[5.0, 5.8, 11.6], 0.6),
    ] {
        for change in changes {
            let made: Vec<Picture> = (-3..3)
                .map(|step| {
                    let strength = (change + 0.25 + 0.5 * f64::from(step)).to_string();
                    blur.run(&picture, &[("soft", kind), ("strength", &strength)])
                })
                .collect();
            let apart: Vec<f64> = made.windows(2).map(|w| w[0].difference(&w[1]).1).collect();
            let usual = (apart[0] + apart[1] + apart[3] + apart[4]) / 4.0;
            println!("{kind} at {change}: {:.2} rms, {usual:.2} around", apart[2]);
            assert!(apart[2] - usual < most, "{kind} jumps at {change}");
        }
    }
}

/// A picture that moves by a pixel gives a blur that moves by a pixel.
#[test]
fn a_moving_picture_does_not_shimmer() {
    let blur = Blur::new(card().unwrap_or_else(software));
    for (kind, most) in [("gaussian", 3), ("box", 6), ("kawase", 12)] {
        for strength in ["3", "8", "15", "40", "80"] {
            let values = [("soft", kind), ("strength", strength)];
            let first = blur.run(&busy(640, 360, 0), &values);
            for shift in [1, 3, 5] {
                let moved = blur.run(&busy(640, 360, shift), &values);
                // Away from the edges, whose repeated pixels are not the same.
                let edge = 250;
                let mut worst = 0;
                for y in 0..360 {
                    for x in edge..640 - edge {
                        let (a, b) = (first.at(x, y), moved.at(x + shift, y));
                        worst = (0..4).fold(worst, |w, n| a[n].abs_diff(b[n]).max(w));
                    }
                }
                println!("{kind} {strength}, moved by {shift}: {worst}");
                assert!(worst <= most, "{kind} {strength} {shift}: {worst}");
            }
        }
    }
}

#[test]
fn transparent_pixels_give_no_color() {
    on_each_device(|blur| {
        // An orange disk, on transparent pixels that are green underneath.
        let picture = Picture::from_fn(320, 180, |x, y| {
            let far = x.abs_diff(160).pow(2) + y.abs_diff(90).pow(2);
            if far < 2500 {
                [20, 120, 250, 255]
            } else {
                [0, 255, 0, 0]
            }
        });
        for kind in kinds() {
            let made = blur.run(&picture, &with(kind, &[("strength", "8")]));
            for p in made.bgra.chunks(4).filter(|p| p[3] > 40) {
                let near = p[0].abs_diff(20) < 9 && p[1].abs_diff(120) < 9 && p[2] > 238;
                assert!(near, "{kind:?}: {p:?}");
            }
            assert_ne!(made.at(160, 90)[3], 0, "{kind:?}");
        }
    });
}

#[test]
fn the_blur_goes_past_the_edges_into_its_margin() {
    on_each_device(|blur| {
        let picture = Picture::from_fn(300, 200, |_, _| [50, 100, 150, 255]);
        let kept = blur.run(&picture, &[("strength", "12")]);
        assert!(kept.bgra.chunks(4).all(|p| p[3] == 255), "edges stay whole");
        let made = blur.run(&picture, &[("strength", "12"), ("margin", "40")]);
        assert_eq!((made.width, made.height), (380, 280));
        assert_eq!(made.at(0, 140)[3], 0);
        assert!(
            (120..=136).contains(&made.at(40, 140)[3]),
            "half at the edge"
        );
        assert_eq!(made.at(190, 140)[3], 255);
        let light: u64 = made.bgra.chunks(4).map(|p| u64::from(p[3])).sum();
        assert!(light.abs_diff(300 * 200 * 255) < 300 * 200 * 255 / 100);
    });
}

/// Digits of 5 x 7 cells, white on dark, `cell` pixels a cell.
fn number(digits: &[usize], cell: u32) -> Picture {
    const ROWS: [[u32; 7]; 10] = [
        [14, 17, 19, 21, 25, 17, 14],
        [4, 12, 4, 4, 4, 4, 14],
        [14, 17, 1, 2, 4, 8, 31],
        [31, 2, 4, 2, 1, 17, 14],
        [2, 6, 10, 18, 31, 2, 2],
        [31, 16, 30, 1, 1, 17, 14],
        [6, 8, 16, 30, 17, 17, 14],
        [31, 1, 2, 4, 8, 8, 8],
        [14, 17, 17, 14, 17, 17, 14],
        [14, 17, 17, 15, 1, 2, 12],
    ];
    Picture::from_fn(960, 540, |x, y| {
        let (column, row) = (x.wrapping_sub(200) / cell, y.wrapping_sub(240) / cell);
        let digit = digits.get((column / 6) as usize);
        let lit = row < 7
            && column % 6 < 5
            && digit.is_some_and(|d| ROWS[*d][row as usize] >> (4 - column % 6) & 1 == 1);
        if lit {
            [255; 4]
        } else {
            [30, 16, 18, 255]
        }
    })
}

/// Whoever knows the font can blur a guess and compare. After the privacy
/// preset, two numbers one digit apart are the same but for the rounding.
#[test]
fn the_privacy_preset_hides_a_digit_from_who_compares_guesses() {
    on_each_device(|blur| {
        let presets = blur.presets();
        let (_, privacy) = presets.iter().find(|(name, _)| name == "Privacy").unwrap();
        let privacy: Vec<_> = privacy
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect();
        let apart = |cell, values: Values| {
            let one = blur.run(&number(&[4, 9, 2, 1, 8], cell), values);
            one.difference(&blur.run(&number(&[4, 9, 7, 1, 8], cell), values))
                .0
        };
        for cell in [2, 3, 5] {
            let (high, left) = (cell * 7, apart(cell, &privacy));
            println!("digits of {high} pixels, privacy: {left} of 255");
            assert!(left <= 1, "{high}: {left}");
        }
        for (name, values) in [
            ("Gaussian of 18", &[("strength", "18")][..]),
            ("Gaussian of 35", &[("strength", "35")]),
            ("blocks of 24", &[("soft", "pixelate"), ("strength", "12")]),
        ] {
            println!("digits of 35 pixels, {name}: {} of 255", apart(5, values));
        }
        assert!(apart(5, &[("soft", "pixelate"), ("strength", "12")]) > 20);
    });
}

const AREA: Values = &[
    ("area", "true"),
    ("x", "50"),
    ("y", "50"),
    ("width", "50"),
    ("height", "50"),
];

#[test]
fn an_area_is_blurred_in_full_and_the_rest_is_the_source() {
    on_each_device(|blur| {
        let picture = busy(400, 240, 0);
        for kind in kinds() {
            let strong = with(kind, &[("strength", "15")]);
            let all = blur.run(&picture, &strong);
            let part = |more: Values| {
                let mut values = strong.clone();
                values.extend(AREA);
                values.extend(more);
                blur.run(&picture, &values)
            };
            let same = |made: &Picture, other: &Picture, x: u32, y: u32| {
                let (a, b) = (made.at(x, y), other.at(x, y));
                assert!((0..4).all(|n| a[n].abs_diff(b[n]) <= 1), "{kind:?} {x},{y}");
            };
            // The rectangle goes from 100, 60 to 300, 180.
            let soft_edge = part(&[("feather", "20")]);
            for made in [&part(&[]), &soft_edge] {
                for (x, y) in [(101, 61), (298, 178), (200, 120), (101, 120)] {
                    same(made, &all, x, y);
                }
                for (x, y) in [(20, 120), (200, 20), (390, 230), (340, 120)] {
                    same(made, &picture, x, y);
                }
            }
            let ellipse = part(&[("roundness", "100")]);
            same(&ellipse, &all, 200, 62);
            same(&ellipse, &all, 102, 120);
            same(&ellipse, &picture, 105, 65);
            let outside = part(&[("outside", "true"), ("feather", "20")]);
            same(&outside, &picture, 200, 120);
            for (x, y) in [(97, 120), (200, 57), (20, 20)] {
                same(&outside, &all, x, y);
            }
        }
    });
}

#[test]
fn a_mask_says_where_the_blur_is() {
    let check = |mut blur: Blur| {
        let half = |x, _| if x < 32 { [0, 0, 0, 255] } else { [255; 4] };
        blur.mask = Some(blur.upload(&Picture::from_fn(64, 64, half)));
        let picture = busy(400, 240, 0);
        let all = exact::blur(&picture, Line::Gaussian(6.0));
        for (outside, left, right) in [("false", &picture, &all), ("true", &all, &picture)] {
            let made = blur.run(&picture, &[("strength", "6"), ("outside", outside)]);
            for y in 0..240 {
                for (x, wanted) in [(10, left), (150, left), (250, right), (390, right)] {
                    let (a, b) = (made.at(x, y), wanted.at(x, y));
                    assert!(
                        (0..4).all(|n| a[n].abs_diff(b[n]) <= 4),
                        "{outside} {x},{y}"
                    );
                }
            }
        }
    };
    check(Blur::new(software()));
    card().map(Blur::new).map(check);
}

#[test]
fn a_block_is_the_mean_of_its_pixels() {
    on_each_device(|blur| {
        let picture = busy(480, 240, 0);
        // Blocks of 2, 8 and 24 pixels: one of each way to make them.
        for (strength, side, most) in [("1", 2, 1), ("4", 8, 1), ("12", 24, 2)] {
            let made = blur.run(&picture, &[("soft", "pixelate"), ("strength", strength)]);
            for block_y in 0..240 / side {
                for block_x in 0..480 / side {
                    let (x, y) = (block_x * side, block_y * side);
                    let mut sum = [0; 4];
                    for i in 0..side * side {
                        let p = picture.at(x + i % side, y + i / side);
                        (0..4).for_each(|n| sum[n] += u32::from(p[n]));
                    }
                    for (px, py) in [(x, y), (x + side - 1, y + side - 1)] {
                        let p = made.at(px, py);
                        let near =
                            |n: usize| u32::from(p[n]).abs_diff(sum[n] / (side * side)) <= most;
                        assert!((0..4).all(near), "{side} at {x},{y}: {p:?}");
                    }
                }
            }
        }
    });
}

#[test]
fn a_motion_blur_keeps_what_lies_along_it() {
    on_each_device(|blur| {
        let run_at = |picture: &Picture, motion, angle, strength| {
            let values = [
                ("type", "motion"),
                ("motion", motion),
                ("strength", strength),
                ("angle", angle),
            ];
            blur.run(picture, &values)
        };
        let run = |picture: &Picture, motion, angle| run_at(picture, motion, angle, "12");
        let light = |on: bool| if on { [255; 4] } else { [0, 0, 0, 255] };
        let rows = Picture::from_fn(320, 200, |_, y| light(y / 9 % 2 == 0));
        let columns = Picture::from_fn(320, 200, |x, _| light(x / 9 % 2 == 0));
        assert!(run(&rows, "directional", "0").difference(&rows).0 <= 1);
        assert!(run(&columns, "directional", "90").difference(&columns).0 <= 2);
        // Across, an edge becomes a slope as long as the blur.
        let edge = Picture::from_fn(320, 200, |x, _| light(x >= 160));
        let made = run(&edge, "directional", "0");
        let long = 12.0 * 12.0_f64.sqrt();
        for x in 100_u32..220 {
            let wanted = ((f64::from(x) - 159.5) / long + 0.5).clamp(0.0, 1.0) * 255.0;
            let got = f64::from(made.at(x, 100)[0]);
            assert!((got - wanted).abs() < 6.0, "{x}: {got} for {wanted}");
        }
        let from_middle = |x: u32, y: u32| (f64::from(x) - 159.5, f64::from(y) - 99.5);
        // Rays stay under a zoom, rings under a spin, away from the middle.
        let rays = Picture::from_fn(320, 200, |x, y| {
            let (x, y) = from_middle(x, y);
            let wave = (y.atan2(x) * 6.0).sin() * 100.0 + 128.0;
            [wave as u8, wave as u8, wave as u8, 255]
        });
        let rings = Picture::from_fn(320, 200, |x, y| {
            let (x, y) = from_middle(x, y);
            let wave = (x.hypot(y) / 9.0).sin() * 100.0 + 128.0;
            [wave as u8, wave as u8, wave as u8, 255]
        });
        for (motion, kept, lost) in [("zoom", &rays, &rings), ("spin", &rings, &rays)] {
            let mut most = 0;
            let (made, other) = (
                run_at(kept, motion, "0", "80"),
                run_at(lost, motion, "0", "80"),
            );
            let mut changed = 0;
            for y in 50..150 {
                for x in 100..220 {
                    let (dx, dy) = from_middle(x, y);
                    if dx.hypot(dy) > 25.0 {
                        most = most.max(made.at(x, y)[0].abs_diff(kept.at(x, y)[0]));
                        changed = changed.max(other.at(x, y)[0].abs_diff(lost.at(x, y)[0]));
                    }
                }
            }
            assert!(most <= 8, "{motion}: {most}");
            assert!(changed > 20, "{motion}: {changed}");
        }
    });
}

#[test]
fn a_tint_covers_the_blur_and_not_the_transparency() {
    on_each_device(|blur| {
        let picture = Picture::from_fn(64, 64, |_, _| [0, 0, 0, 128]);
        let made = blur.run(&picture, &[("strength", "4"), ("tint", "#ff800080")]);
        let p = made.at(32, 32);
        assert!(p[2].abs_diff(128) <= 2 && p[1].abs_diff(64) <= 2, "{p:?}");
        assert!(p[0] <= 1 && p[3].abs_diff(128) <= 1, "{p:?}");
    });
}

#[test]
fn every_file_starts_with_the_same_lines_and_names_nothing_of_the_engine() {
    let mut shared: Option<String> = None;
    for file in std::fs::read_dir(plugin()).unwrap() {
        let path = file.unwrap().path();
        if path.extension().is_none_or(|e| e != "wgsl") {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap().replace('\r', "");
        assert!(
            !text.contains("or_"),
            "{path:?} names what the engine keeps"
        );
        let end = text.find("fn blocks_before()").expect("the shared lines");
        let first = shared.get_or_insert_with(|| text[..end].to_owned());
        assert_eq!(*first, text[..end], "{path:?}");
    }
    assert!(shared.is_some());
}
