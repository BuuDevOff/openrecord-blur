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

You need a version of OpenRecord with host API 0.1.4. Add the plugin to the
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

@@QUALITY@@

A box leaves a part of fine stripes, by nature. Its largest errors are on them,
just above 9.5, where it starts to be made at a quarter of the size.

**Moved by a pixel**, the same test picture gives the same blur moved by a pixel,
within 2 of 255 for the Gaussian, 3 for the dual Kawase and 4 for the box.

**Privacy.** Two numbers one digit apart, in digits of 14, 21 and 35 pixels, differ by
1 of 255 at most after the privacy preset. In digits of 35 pixels they differ by 11
after a Gaussian of 18, and by 27 after blocks of 24 pixels.

**Time on the card**, RTX 3090 Ti, Windows 11, 2026-12-31, middle of 60 drawings of
the whole effect, in milliseconds. The computer was doing other work.

@@TIMES@@

The weak blurs can cost more than the strong ones: they are made at full size.


## Limits

- Windows only for now, as OpenRecord runs effects on Direct3D 11. Where an effect
  cannot run, the source is shown **without** it: do not count on it for a secret.
- The colors are blurred as they are stored, not in linear light.
- Past an edge without room around, a blur needs pixels that do not exist: the
  soft blurs take the outer 16 pixels again, the motion blurs a mirror.
- The offset of the area is in parts of the source: it does not follow what moves
  in it.
- The effect has not been used in a stream or a recording yet, nor on AMD and
  Intel cards.

## Build and try

```sh
cd check
cargo test                              # every kind, on the software device and the card
cargo test --test measure -- --ignored --nocapture
cargo run --example pictures            # draws the pictures of the listing
cd ../description
cargo test                              # effect.json, as OpenRecord reads it
cd ..
or plugin check .
or plugin pack . --key <seed file>      # signs and packs the plugin
```

The seed file is the one `or plugin key` makes. Keep it out of the repository.

## Licence

[MIT](LICENSE). The drawings of the listing were made for this plugin.
