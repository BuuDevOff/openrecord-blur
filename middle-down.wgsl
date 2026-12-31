// Shared by every file of this effect: keep these lines the same in each.
const GAUSSIAN = 0; const BOX = 1; const KAWASE = 2; const PIXELS = 3;
// The dual Kawase blur has too few points for a small strength: it is a
// Gaussian there.
fn soft() -> i32 {
  let kind = i32(param(1u).x);
  return select(kind, GAUSSIAN, kind == KAWASE && sigma() < 5.0);
}
// The size of the source with its margin, in pixels.
fn whole() -> vec2f { return original_size(); }
fn margin() -> vec2f { return edge() * whole(); }
// Pixels for one unit of strength: 1 up to 1080 lines, more above.
fn unit() -> f32 {
  let source = whole() - 2.0 * margin();
  return max(1.0, min(source.x, source.y) / 1080.0);
}
// The strength as a standard deviation in pixels.
fn sigma() -> f32 { return param(3u).x * unit(); }
// How many times smaller than the source the picture blurred is.
fn level() -> i32 {
  let s = sigma();
  let kind = soft();
  if (kind == GAUSSIAN) { return select(select(16, 4, s < 32.0), 1, s < 5.0); }
  if (kind == BOX) { return select(4, 1, s < 9.5); }
  if (kind == PIXELS) { return select(select(4, 2, block() <= 11.0), 1, block() <= 2.5); }
  let v = s * s / KAWASE_MOST;
  return select(select(16, 8, v < 64.0), 4, v < 16.0);
}
// The dual Kawase blur of depth n serves the variances from n * n * 0.525,
// an offset of about a half, to n * n * 2.1, an offset of about 2.
const KAWASE_LEAST = 0.525; const KAWASE_MOST = 2.1;
// The side of a block, in pixels, and how many are left of the middle.
fn block() -> f32 { return max(1.0, 2.0 * sigma()); }
fn blocks_before() -> vec2f { return ceil(whole() * 0.5 / block()); }

// How many cells come again past an edge: those of the outer 16 pixels,
// whatever the size blurred, so that the edges are the same at each strength.
// With a margin the last alone does: it is transparent.
fn again() -> i32 { return select(max(16 / level(), 1), 1, margin().x > 0.0); }
// Where a cell of a line of n is read, once past an edge.
fn inside(i: i32, n: i32, band: i32) -> i32 {
  let out = max(-1 - i, i - n);
  // The rest of the division by the band, 16, 4 or 1.
  let back = out & (band - 1);
  return select(select(n - 1 - back, back, i < 0), i, out < 0);
}
// A Gaussian of standard deviation s, in cells, along one axis.
fn gauss(at: vec2i, axis: vec2i, s: f32) -> vec4f {
  let whole_line = vec2i(size()) * axis;
  let n = whole_line.x + whole_line.y;
  let band = again();
  let place = at.x * axis.x + at.y * axis.y;
  let reach = min(i32(ceil(s * 3.2)), 140);
  let k = -0.5 / max(s * s, 0.0001);
  var sum = pixel(at);
  var all = 1.0;
  for (var i = 1; i <= reach; i++) {
    let w = exp(k * f32(i * i));
    let after = inside(place + i, n, band) - place;
    let ahead = inside(place - i, n, band) - place;
    sum += w * (pixel(at + axis * after) + pixel(at + axis * ahead));
    all += 2.0 * w;
  }
  return sum / all;
}
// The mean of w cells along one axis, those at the ends counted in part.
fn mean(at: vec2i, axis: vec2i, w: f32) -> vec4f {
  let whole_line = vec2i(size()) * axis;
  let n = whole_line.x + whole_line.y;
  let band = again();
  let place = at.x * axis.x + at.y * axis.y;
  let half = min(w * 0.5, 140.0);
  let reach = i32(ceil(half - 0.5));
  var sum = pixel(at);
  for (var i = 1; i <= reach; i++) {
    let w = min(half + 0.5 - f32(i), 1.0);
    let after = inside(place + i, n, band) - place;
    let ahead = inside(place - i, n, band) - place;
    sum += w * (pixel(at + axis * after) + pixel(at + axis * ahead));
  }
  return sum / (2.0 * half);
}

// The offset of the dual Kawase blur, and what is left to its middle passes,
// as a variance in cells of the smallest picture.
fn kawase() -> vec2f {
  let n = f32(level());
  // Made smaller in two steps, the source is wider by 4 than in one.
  let steps = select(0.0, 4.0, n > 4.0);
  let all = max((sigma() * sigma() - steps) / (n * n), 0.45);
  let up = select(all, min(0.5 * (all + KAWASE_LEAST), 2.1), n > 8.0);
  return vec2f(sqrt(2.25 * up - 0.886), max(all - up, 0.0));
}
// The way up of the dual Kawase blur: eight points around.
// The picture read is the first cells of the texture, all of it but in one pass.
fn kawase_up(uv: vec2f, cells: vec2f) -> vec4f {
  let o = vec2f(kawase().x);
  let p = uv * cells;
  let all = picture_size();
  let h = o * 0.5;
  var sum = vec4f(0.0);
  for (var i = 0; i < 4; i++) {
    let side = f32(i & 1) * 2.0 - 1.0;
    let flat = i < 2;
    let one = p + side * select(vec2f(0.0, o.y), vec2f(o.x, 0.0), flat);
    let two = p + side * vec2f(h.x, select(-h.y, h.y, flat));
    sum += picture(clamp(one, vec2f(0.5), cells - 0.5) / all);
    sum += 2.0 * picture(clamp(two, vec2f(0.5), cells - 0.5) / all);
  }
  return sum / 12.0;
}
// The dual Kawase blur of depth 8 has its smallest picture here, half the size
// of the pass before, in its corner.
fn eighths() -> vec2f { return ceil(picture_size() * 0.5); }
// Pass 8, 4 times smaller: the middle blur, down. For large blocks, their
// means down: a point of the picture made stands for a whole block.
fn effect(uv: vec2f) -> vec4f {
  let n = level();
  if (n < 4) { return vec4f(0.0); }
  let at = vec2i(uv * size());
  if (n == 8) { return kawase_up(uv, eighths()); }
  if (n > 4 || soft() == KAWASE) { return pixel(at); }
  let cell = (whole() / size()).y;
  let s = sigma();
  // What the ways down and up add: for a Gaussian: a
  // tent, a spline and a line. A box keeps its width, so that its slopes are
  // the exact ones and only their ends are round.
  if (soft() == GAUSSIAN) { return gauss(at, vec2i(0, 1), sqrt(max(s * s - 8.8, 1.0)) / cell); }
  if (soft() == BOX) { return mean(at, vec2i(0, 1), sqrt(12.0 * s * s + 1.0) / cell); }
  return blocks(uv, at.y);
}
fn blocks(uv: vec2f, place: i32) -> vec4f {
  let side = block();
  let left = blocks_before().y;
  if (f32(place) >= 2.0 * left) { return vec4f(0.0); }
  let all = whole().y;
  let from_ = all * 0.5 + (f32(place) - left) * side;
  let first = max(from_, 0.0);
  let last = min(from_ + side, all);
  let taps = i32(clamp(ceil((last - first) / 4.0), 1.0, 130.0));
  let step_ = (last - first) / f32(taps);
  var sum = vec4f(0.0);
  for (var i = 0; i < taps; i++) {
    let p = (first + (f32(i) + 0.5) * step_) / all;
    sum += picture(vec2f(uv.x, p));
  }
  return sum / f32(taps);
}
