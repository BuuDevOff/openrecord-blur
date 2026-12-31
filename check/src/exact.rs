//! The blurs computed exactly on the processor, to compare with.

use crate::Picture;

/// How a line is weighed: the weight of a pixel `d` away.
#[derive(Debug, Clone, Copy)]
pub enum Line {
    /// A Gaussian of this standard deviation, in pixels.
    Gaussian(f64),
    /// The mean of as many pixels as give this standard deviation.
    Box(f64),
}

impl Line {
    fn weights(self) -> Vec<f64> {
        let (reach, weigh): (u32, Box<dyn Fn(f64) -> f64>) = match self {
            Self::Gaussian(s) => (
                (s * 6.0).ceil() as u32,
                Box::new(move |d| (-0.5 * d * d / (s * s).max(1e-9)).exp()),
            ),
            Self::Box(s) => {
                let half = (12.0 * s * s + 1.0).sqrt() / 2.0;
                (
                    half.ceil() as u32,
                    Box::new(move |d| (half + 0.5 - d).clamp(0.0, 1.0)),
                )
            }
        };
        let mut all: Vec<f64> = (0..=reach).map(|d| weigh(f64::from(d))).collect();
        let sum = all[0] + 2.0 * all[1..].iter().sum::<f64>();
        all.iter_mut().for_each(|w| *w /= sum);
        all
    }
}

/// `picture` blurred across then down, in 64 bits, colors multiplied by their
/// alpha. Past its edges, the outer 16 pixels come again. Rounded once, at the
/// end.
#[must_use]
pub fn blur(picture: &Picture, line: Line) -> Picture {
    let weights = line.weights();
    let (width, height) = (picture.width as usize, picture.height as usize);
    let mut now: Vec<[f64; 4]> = picture
        .bgra
        .chunks(4)
        .map(|p| {
            let a = f64::from(p[3]) / 255.0;
            [0, 1, 2, 3].map(|n| {
                if n == 3 {
                    a
                } else {
                    f64::from(p[n]) / 255.0 * a
                }
            })
        })
        .collect();
    for (stride, length, lines) in [(1, width, height), (width, height, width)] {
        let mut made = vec![[0.0; 4]; now.len()];
        for line in 0..lines {
            let start = if stride == 1 { line * width } else { line };
            for i in 0..length {
                let mut sum = [0.0; 4];
                for (d, w) in weights.iter().enumerate() {
                    let after = if i + d < length {
                        i + d
                    } else {
                        length - 1 - (i + d - length) % 16
                    };
                    let before = if d <= i { i - d } else { (d - i - 1) % 16 };
                    let (after, before) =
                        (now[start + after * stride], now[start + before * stride]);
                    for n in 0..4 {
                        sum[n] += w * if d == 0 {
                            after[n]
                        } else {
                            after[n] + before[n]
                        };
                    }
                }
                made[start + i * stride] = sum;
            }
        }
        now = made;
    }
    let byte = |v: f64| (v * 255.0).round().clamp(0.0, 255.0) as u8;
    Picture {
        width: picture.width,
        height: picture.height,
        bgra: now
            .iter()
            .flat_map(|p| {
                let a = p[3].max(1e-9);
                [byte(p[0] / a), byte(p[1] / a), byte(p[2] / a), byte(p[3])]
            })
            .collect(),
    }
}
