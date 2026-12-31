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

// The picture made smaller. Each point is the mean of the pixels around: under a
// tent of two cells, so that nothing fine is left to shimmer, or of its cell
// alone. Past the edges the pixels are those before them, as in a mirror.
fn smaller(uv: vec2f, tent: bool) -> vec4f {
  let source = picture_size();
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
      sum += w * pixel(select(inside, 2 * most + 1 - inside, inside > most));
      all += w;
    }
  }
  return sum / all;
}

// Pass 2, 16 times smaller: the pass before, for the widest blurs.
fn effect(uv: vec2f) -> vec4f {
  if (level() != 16) { return vec4f(0.0); }
  return smaller(uv, true);
}
