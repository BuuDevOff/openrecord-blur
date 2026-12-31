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

// A larger picture from a smaller one, without corners: a cubic B-spline,
// whose variance is a third of a cell wherever the pixel falls.
fn spline(uv: vec2f) -> vec4f {
  let p = uv * picture_size() - 0.5;
  let i = vec2i(floor(p));
  let f = fract(p);
  let g = 1.0 - f;
  let w0 = g * g * g / 6.0;
  let w1 = (4.0 - 6.0 * f * f + 3.0 * f * f * f) / 6.0;
  let w2 = (4.0 - 6.0 * g * g + 3.0 * g * g * g) / 6.0;
  let w3 = f * f * f / 6.0;
  let wx = vec4f(w0.x, w1.x, w2.x, w3.x);
  let wy = vec4f(w0.y, w1.y, w2.y, w3.y);
  var sum = vec4f(0.0);
  for (var y = 0; y < 4; y++) {
    for (var x = 0; x < 4; x++) {
      sum += wx[x] * wy[y] * pixel(i + vec2i(x - 1, y - 1));
    }
  }
  return sum;
}

// The source made smaller. Each point is the mean of the pixels around: under a
// tent of two cells, so that nothing fine is left to shimmer, or of its cell
// alone. Past the edges the pixels are those before them, as in a mirror.
fn smaller(uv: vec2f, tent: bool) -> vec4f {
  let source = original_size();
  let most = vec2i(source) - 1;
  let cell = source / size();
  let c = uv * source - 0.5;
  let reach = select(cell * 0.5 + 0.5, cell, tent);
  let first = vec2i(ceil(c - reach));
  let last = vec2i(floor(c + reach));
  var sum = vec4f(0.0);
  var all = 0.0;
  for (var y = first.y; y <= last.y; y++) {
    for (var x = first.x; x <= last.x; x++) {
      let at = vec2i(x, y);
      let d = reach - abs(vec2f(at) - c);
      let w = select(min(d.x, 1.0) * min(d.y, 1.0), d.x * d.y, tent);
      let inside = select(at, -1 - at, at < vec2i(0));
      sum += w * original_pixel(select(inside, 2 * most + 1 - inside, inside > most));
      all += w;
    }
  }
  return sum / all;
}

// Pass 6, 4 times smaller: on the way up, or the source for the middle blurs
// and the large blocks.
fn effect(uv: vec2f) -> vec4f {
  let n = level();
  if (n < 4) { return vec4f(0.0); }
  if (soft() == KAWASE) {
    if (n < 16) { return smaller(uv, true); }
    return kawase_up(uv, picture_size());
  }
  if (n == 16) { return spline(uv); }
  return smaller(uv, soft() == GAUSSIAN);
}
