# OR Blur

An [OpenRecord](https://openrecord.studio) effect that blurs a source, whole or in
part.

![A drawn road at dusk, sharp on the left, blurred on the right](listing/banner.png)

- Gaussian, box, dual Kawase and pixelate; in one direction, zoom and radial.
- The whole source, or an area: a rectangle, a pill or an ellipse, with a soft
  edge, inside or outside. Or a mask, from a picture of yours.
- Room past the edges of the source, for a blur that fades out around it.
- A tint, for frosted glass. Nine presets.
- In English and in French.

![The seven kinds of blur on the same drawing](listing/kinds.png)

The guide: [English](docs/guide-en.md), [français](docs/guide-fr.md). Read
"Hide something for real" there before you blur a secret: pixelate and weak
blurs can be undone.

![A drawn account page with made-up details, then blurred by the privacy setting](listing/privacy.png)

## Install

Needs an OpenRecord version after 1.0.0-beta.1 (host API 0.1.4). Add the plugin to the
Marketplace, from its file or from its link:

```sh
or plugin add https://github.com/BuuDevOff/openrecord-blur
```

Install it, turn it on, then add it to the filters of a source.

## How it works

The plugin holds no program. It is [`effect.json`](effect.json), which says the
passes and the settings, and WGSL files that OpenRecord checks and runs on the
graphics card.

A pass has a fixed size, so the strength chooses where the work is done:

| Gaussian strength, at 1080p | Blurred at |
|---|---|
| under 5 | full size |
| 5 to 32 | a quarter of the size |
| above | a sixteenth |

The passes start from the source at the size chosen, blur there, and come back up
through splines. The blur made at the small size is narrower by what the way down
and the way up add, so the result is the same Gaussian whatever the size: dragging
the strength shows no step. The passes a strength does not need draw nothing, and
the motion blurs run two passes instead of the eleven of the others.

## Measured

**Against the exact blur.** The Gaussian and the box are compared with the same blur
computed on the processor in 64 bits, on a hard test picture of 653 x 371: black and
white stripes of 3 pixels, a thin line, squares.

| Strength | Gaussian: largest error, of 255 | mean (rms) | Box: largest | mean (rms) |
|---|---|---|---|---|
| 1 | 1 | 0.05 | 1 | 0.04 |
| 5 | 3 | 0.59 | 1 | 0.13 |
| 9.5 | 5 | 0.43 | 17 | 3.44 |
| 18 | 5 | 0.43 | 7 | 1.52 |
| 32 | 10 | 0.61 | 5 | 1.01 |
| 60 | 6 | 0.72 | 3 | 0.50 |
| 100 | 6 | 0.85 | 2 | 0.42 |

A box leaves a part of fine stripes, by nature. Its largest errors are on them,
just above 9.5, where it starts to be made at a quarter of the size.

**Moved by a pixel**, the same test picture gives the same blur moved by a pixel,
within 2 of 255 for the Gaussian, 3 for the dual Kawase and 5 for the box.

**Privacy.** Two numbers one digit apart, in digits of 14, 21 and 35 pixels, differ by
1 of 255 at most after the privacy preset. In digits of 35 pixels they differ by 11
after a Gaussian of 18, and by 27 after blocks of 24 pixels.

**Time on the card**, RTX 3090 Ti, Windows 11, 2026-12-31, middle of 60 drawings of
the whole effect, in milliseconds. The computer was doing other work.

| | 1920 x 1080 | 2560 x 1440 | 3840 x 2160 |
|---|---|---|---|
| Gaussian, 18 | 0.29 | 0.46 | 0.92 |
| Gaussian, 100 | 0.29 | 0.46 | 0.94 |
| Gaussian of 4.9 pixels, the slowest | 0.62 | 1.01 | 2.24 |
| Box, 18 | 0.19 | 0.32 | 0.68 |
| Box of 9.4 pixels, the slowest | 0.60 | 1.04 | 2.80 |
| Dual Kawase, 18 | 0.46 | 0.76 | 1.84 |
| Dual Kawase of 9.4 pixels | 0.46 | 0.67 | 1.68 |
| Dual Kawase of 4.9 pixels, the slowest | 0.73 | 1.05 | 2.69 |
| Pixelate, 18 | 0.22 | 0.35 | 0.71 |
| In one direction, 18 | 0.44 | 0.86 | 2.46 |
| In one direction, 100 | 0.67 | 1.18 | 2.87 |
| Zoom, 100 | 0.66 | 1.16 | 2.87 |
| Radial, 100 | 0.66 | 1.17 | 3.10 |

The weak blurs can cost more than the strong ones: they are made at full size.


## Limits

- Tried on Windows, with Direct3D 11, only: not on Linux or macOS.
- Where the blur cannot run, is not ready, is too slow or is stopped, the source is
  **not shown at all**, so that it never appears sharp by accident. There is no switch
  for it: the effect uses its 16 settings. This also holds for a blur that hides nothing.
- The colors are blurred as they are stored, not in linear light.
- Past an edge without room around, a blur needs pixels that do not exist: the
  soft blurs take the outer 16 pixels again, the motion blurs a mirror.
- The area stays where it is on the source: it does not follow what moves
  in it.
- OpenRecord turns an effect off when it takes more than a quarter of a frame, 4.2 ms at
  60 frames a second. The card above stays under it with every kind at 3840 x 2160, by
  about a millisecond for the largest motion blurs. Slower cards may go past it.
- A box and the dual Kawase leave more of a text than the Gaussian: see the guide.
- The effect has not been used in a stream or a recording yet, nor on AMD and
  Intel cards.

## Build and try

```sh
cd check
cargo test                              # every kind, on the software device and the card
cargo test --test measure -- --ignored --nocapture
cargo run --example pictures            # draws the pictures of the listing
cd ../description
cargo test                              # in the code of OpenRecord that reads and runs it
cd ..
or plugin check .
or plugin pack . --key <seed file>      # signs and packs the plugin
```

The seed file is the one `or plugin key` makes. Keep it out of the repository.

## Licence

[MIT](LICENSE). The drawings of the listing were made for this plugin.
