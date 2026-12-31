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

// The offset of the dual Kawase blur, and what is left to its middle passes,
// as a variance in cells of the smallest picture.
fn kawase() -> vec2f {
  let n = f32(level());
  let all = max(sigma() * sigma() / (n * n), KAWASE_LEAST);
  let up = select(all, min(0.5 * (all + KAWASE_LEAST), 2.1), n > 8.0);
  return vec2f(sqrt(2.25 * up - 0.886), all - up);
}
// The way up of the dual Kawase blur: eight points around.
fn kawase_up(uv: vec2f) -> vec4f {
  let o = kawase().x / picture_size();
  let h = o * 0.5;
  var sum = vec4f(0.0);
  for (var i = 0; i < 4; i++) {
    let side = f32(i & 1) * 2.0 - 1.0;
    let flat = i < 2;
    sum += picture(uv + side * select(vec2f(0.0, o.y), vec2f(o.x, 0.0), flat));
    sum += 2.0 * picture(uv + side * vec2f(h.x, select(-h.y, h.y, flat)));
  }
  return sum / 12.0;
}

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

// Pass 3, 16 times smaller: the wide blur, across.
fn effect(uv: vec2f) -> vec4f {
  if (level() != 16) { return vec4f(0.0); }
  if (soft() == KAWASE) { return kawase_middle(uv, vec3f(1.0, 1.9, 2.9)); }
  // What the ways down and up add: a tent of 4 pixels, one of 4 cells of 4,
  // then splines of 16, 8 and 4 pixels and a line of 2.
  let s = sqrt(max(sigma() * sigma() - 159.5, 1.0));
  return gauss(vec2i(uv * size()), vec2i(1, 0), s / (whole() / size()).x);
}
// Three turns of the Kawase blur at once: each a mean of four points on the
// diagonals.
fn kawase_middle(uv: vec2f, offsets: vec3f) -> vec4f {
  // The square of the offsets and what a tap between cells adds, together.
  let v = kawase().y;
  let k = v / sqrt(32.3 * (v + 0.33 + 0.97 / (1.0 + 4.0 * v))) / size();
  var sum = vec4f(0.0);
  for (var i = 0; i < 64; i++) {
    let one = vec2f(vec2i(i & 1, (i >> 1u) & 1) * 2 - 1) * offsets.x;
    let two = vec2f(vec2i((i >> 2u) & 1, (i >> 3u) & 1) * 2 - 1) * offsets.y;
    let three = vec2f(vec2i((i >> 4u) & 1, (i >> 5u) & 1) * 2 - 1) * offsets.z;
    sum += picture(uv + (one + two + three) * k);
  }
  return sum / 64.0;
}
