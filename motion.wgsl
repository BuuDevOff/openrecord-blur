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

// The motion blurs: a point is the mean of the source along a line, a ray or
// an arc. Two passes of n taps do the work of n * n.
const LINE = 0; const ZOOM = 1;
fn motion() -> i32 { return i32(param(2u).x); }
fn middle() -> vec2f {
  return margin() + vec2f(param(6u).x, param(7u).x) * 0.01 * (whole() - 2.0 * margin());
}
// How far the mean goes: pixels for a line, whose mean has the standard
// deviation of the strength; for the two others the part of the distance to
// the middle, the same as the line at 540 pixels of a picture of 1080 lines.
fn span() -> f32 {
  let line = sigma() * sqrt(12.0);
  return select(line / (540.0 * unit()), line, motion() == LINE);
}
// What the way of a point needs, read once: the engine counts every call.
struct Way { kind: i32, size: vec2f, middle: vec2f, span: f32, line: vec2f, mirror: bool }
fn way() -> Way {
  let a = radians(param(4u).x);
  return Way(motion(), whole(), middle(), span(), vec2f(cos(a), -sin(a)), margin().x == 0.0);
}
// Taps of the last pass, the same for every pixel: the first pass covers what
// is between two of them. 12 at most in each, 144 together: a white line a
// pixel wide leaves less than 2 of 255 in each of so many.
const MOST_TAPS = 12.0;
fn taps(way: Way) -> f32 {
  let far = max(way.middle, way.size - way.middle);
  let longest = way.span * select(length(far), 1.0, way.kind == LINE);
  return clamp(ceil(sqrt(longest / 1.25)), 1.0, MOST_TAPS);
}
// Where the source is read for the point t further along, from -0.5 to 0.5 of
// the span. Past an edge without margin it comes again as in a mirror, or the
// pixels of the edge would make bands.
fn along(way: Way, p: vec2f, t: f32) -> vec2f {
  let d = t * way.span;
  let q = p - way.middle;
  var to = p + d * way.line;
  if (way.kind == ZOOM) { to = way.middle + q * exp(d); }
  if (way.kind > ZOOM) {
    to = way.middle + vec2f(q.x * cos(d) - q.y * sin(d), q.x * sin(d) + q.y * cos(d));
  }
  let uv = to / way.size;
  return select(uv, 1.0 - abs(1.0 - abs(uv)), way.mirror);
}

// Pass 11, for the motion blurs alone: the taps close to one another.
fn effect(uv: vec2f) -> vec4f {
  let p = uv * whole();
  let way = way();
  let wide = 1.0 / taps(way);
  let far = select(length(p - way.middle), 1.0, way.kind == LINE);
  let n = i32(clamp(ceil(way.span * far * wide / 1.25), 1.0, MOST_TAPS));
  if (n == 1) { return pixel(vec2i(p)); }
  var sum = vec4f(0.0);
  for (var i = 0; i < n; i++) {
    let t = ((f32(i) + 0.5) / f32(n) - 0.5) * wide;
    sum += picture(along(way, p, t));
  }
  return sum / f32(n);
}
