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

// The dual Kawase blur of depth 8 has its smallest picture here, half the size
// of the pass, in the corner: made from the source in one step, it takes six
// times longer at 3840 x 2160.
fn eighths() -> vec2f { return ceil(size() * 0.5); }
fn eighth(at: vec2i) -> vec4f {
  let cells = eighths();
  if (any(vec2f(at) >= cells)) { return vec4f(0.0); }
  let cell = size() / cells;
  let c = (vec2f(at) + 0.5) * cell - 0.5;
  let first = vec2i(ceil(c - cell));
  let last = vec2i(floor(c + cell));
  let most = vec2i(size()) - 1;
  var sum = vec4f(0.0);
  var all = 0.0;
  for (var y = first.y; y <= last.y; y++) {
    for (var x = first.x; x <= last.x; x++) {
      let d = cell - abs(vec2f(f32(x), f32(y)) - c);
      let from_ = vec2i(x, y);
      let inside = select(from_, -1 - from_, from_ < vec2i(0));
      sum += d.x * d.y * pixel(select(inside, 2 * most + 1 - inside, inside > most));
      all += d.x * d.y;
    }
  }
  return sum / all;
}
// Pass 7, 4 times smaller: the middle blur, across. For large blocks, their
// means across: a point of the picture made stands for a whole block.
fn effect(uv: vec2f) -> vec4f {
  let n = level();
  if (n < 4) { return vec4f(0.0); }
  let at = vec2i(uv * size());
  if (n == 8) { return eighth(at); }
  if (n > 4 || soft() == KAWASE) { return pixel(at); }
  let cell = (whole() / size()).x;
  let s = sigma();
  // What the ways down and up add: for a Gaussian: a
  // tent, a spline and a line. A box keeps its width, so that its slopes are
  // the exact ones and only their ends are round.
  if (soft() == GAUSSIAN) { return gauss(at, vec2i(1, 0), sqrt(max(s * s - 8.8, 1.0)) / cell); }
  if (soft() == BOX) { return mean(at, vec2i(1, 0), sqrt(12.0 * s * s + 1.0) / cell); }
  return blocks(uv, at.x);
}
fn blocks(uv: vec2f, place: i32) -> vec4f {
  let side = block();
  let left = blocks_before().x;
  if (f32(place) >= 2.0 * left) { return vec4f(0.0); }
  let all = whole().x;
  let from_ = all * 0.5 + (f32(place) - left) * side;
  let first = max(from_, 0.0);
  let last = min(from_ + side, all);
  let taps = i32(clamp(ceil((last - first) / 4.0), 1.0, 130.0));
  let step_ = (last - first) / f32(taps);
  var sum = vec4f(0.0);
  for (var i = 0; i < taps; i++) {
    let p = (first + (f32(i) + 0.5) * step_) / all;
    sum += picture(vec2f(p, uv.y));
  }
  return sum / f32(taps);
}
