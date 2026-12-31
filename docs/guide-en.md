# OR Blur: user guide

Add the effect to any source: a screen, a window, a game, a camera, a picture.
Pick a preset, or choose the settings yourself.

## The kinds of blur

| Type | Kind | What it does |
|---|---|---|
| Blur or pixels | Gaussian | The usual smooth blur. |
| | Box | Each point is the mean of a square. Harder than the Gaussian. |
| | Dual Kawase | A smooth blur made of a few points at several sizes. Close to the Gaussian, and the same as it under 5 pixels. It is not faster here. |
| | Pixelate | Blocks of one color. A block is twice as wide as the strength. |
| Motion | In one direction | As if the picture went by. The angle turns the direction: 0 is across, 90 is up and down. |
| | Zoom | As if the picture came towards you, around the center. |
| | Radial (spin) | As if the picture turned around the center. |

**Strength** goes from 0 to 100. It is the width of the blur in pixels, for a
picture of up to 1080 lines. A larger picture gets more, in proportion: 60 looks
the same at 1080p and at 4K. The same strength gives about the same softness with
each kind.

**Center** is the middle of the zoom and of the spin, and the middle of the area.

## Blur a part only

Turn on **Only an area**, then set its center, its width and its height, in parts
of the source.

- **Shape** goes from a rectangle (0) to a pill (50), then to an ellipse (100).
- **Soft edge** fades the blur out *around* the area. What is in the area stays
  blurred in full.
- **Blur outside the area or mask** keeps the area sharp and blurs the rest.

**Mask** takes a picture of yours, stretched over the source: white is blurred,
black is not, gray is in between. With an area too, only what is in both is blurred.

## Past the edges

The edges of the source stay straight by default. **Past the edges** adds
transparent room around the source, where the blur can go. About two and a half
times the strength is enough for a Gaussian blur at 1080p.

## Tint

A color laid over the blur. Its transparency says how much. White at 20% over a
blur gives frosted glass.

## Hide something for real

A blur is not a lock. Some blurs can be undone, by eye or by a program:

| Kind | To hide text |
|---|---|
| Gaussian, with a strength of at least two and a half times the height of the letters | Yes. The **Privacy** preset is a Gaussian blur of 100: use it for letters up to 40 pixels high at 1080p. |
| Gaussian, weaker | Not against a program. Near the height of the letters nobody can read them, but a program that knows the font can still compare its guesses. Much weaker, the letters themselves can be brought back. |
| Box or dual Kawase | Not for a secret. They hide a text from the eye, but leave more of it than the Gaussian does. |
| Pixelate | No. A program can try every text until the blocks are the same, and a picture that moves gives more away. |
| In one direction, zoom, spin | No. Each keeps what lies along its movement. |

And keep in mind:

- Leave **Tint** as you like, but keep the area larger than what you hide. The
  length of a text and its colors can still be guessed.
- Do not hide with a mask that has gray in it: gray lets a part of the source
  through.
- If the blur cannot run, OpenRecord does not show the source at all, rather than
  show it sharp. That is the case where OpenRecord does not run effects, as on
  Linux and macOS for now, while the effect gets ready, when it is too slow for the
  graphics card, and when the plugin is stopped. This is so for every blur, also one
  that hides nothing. A source with the filter removed or switched off by you is
  shown sharp. Look at your picture before you go live.
- For a password, a card number or a key, do not blur: cover it with an opaque
  image or color, or do not show the window at all.
