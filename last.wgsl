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

// The mean of a small block, from the source: one tap a pixel at least, which
// is exact, as a tap between two pixels is their mean by its place.
fn one_block(index: vec2f) -> vec4f {
  let all = whole();
  let corner = all * 0.5 + index * block();
  let first = max(corner, vec2f(0.0));
  let last = min(corner + block(), all);
  let taps = max(vec2i(ceil(last - first)), vec2i(1));
  let step_ = (last - first) / vec2f(taps);
  var sum = vec4f(0.0);
  for (var y = 0; y < taps.y; y++) {
    for (var x = 0; x < taps.x; x++) {
      sum += original((first + (vec2f(f32(x), f32(y)) + 0.5) * step_) / all);
    }
  }
  return sum / f32(taps.x * taps.y);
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

// Pass 12: the end of each blur, its tint, and where it shows.
fn effect(uv: vec2f) -> vec4f {
  let p = uv * whole();
  let shown = where_(p);
  let sharp = original(uv);
  if (shown <= 0.0) { return sharp; }
  var blurred = sharp;
  if (sigma() > 0.0) { blurred = blur(p); }
  let tint = param(15u);
  blurred = vec4f(mix(blurred.rgb, tint.rgb * blurred.a, tint.a), blurred.a);
  return mix(sharp, blurred, shown);
}
fn blur(p: vec2f) -> vec4f {
  let at = vec2i(p);
  if (param(0u).x > 0.5) {
    let way = way();
    let n = i32(taps(way));
    if (n == 1) { return pixel(at); }
    var sum = vec4f(0.0);
    for (var i = 0; i < n; i++) {
      sum += picture(along(way, p, (f32(i) + 0.5) / f32(n) - 0.5));
    }
    return sum / f32(n);
  }
  let n = level();
  let s = sigma();
  let kind = soft();
  if (kind == PIXELS) {
    let index = floor((p - whole() * 0.5) / block());
    if (n == 1) { return one_block(index); }
    return pixel(vec2i(index + blocks_before()));
  }
  if (n > 1) { return pixel(at); }
  if (kind == GAUSSIAN) { return gauss(at, vec2i(0, 1), s); }
  return mean(at, vec2i(0, 1), sqrt(12.0 * s * s + 1.0));
}
// 1 where the blur shows, 0 where the source does. The soft edge is on the
// side of the source: what the area holds is blurred in full.
fn where_(p: vec2f) -> f32 {
  let limited = param(5u).x > 0.5;
  let masked = image_size().x > 0.0;
  if (!limited && !masked) { return 1.0; }
  let other = param(13u).x > 0.5;
  let source = whole() - 2.0 * margin();
  var inside = 1.0;
  if (limited) {
    let d = distance_to_area(p, source);
    let soft_edge = max(param(11u).x * unit(), 1.0);
    inside = 1.0 - smoothstep(0.0, soft_edge, select(d, d + soft_edge, other));
  }
  if (masked) {
    let c = image(clamp((p - margin()) / source, vec2f(0.0), vec2f(1.0)));
    inside *= dot(c.rgb, vec3f(0.2126, 0.7152, 0.0722));
  }
  return select(inside, 1.0 - inside, other);
}
// Pixels to the edge of the area, less than 0 inside. The corners go from
// square to round, a pill at half, then to an ellipse.
fn distance_to_area(p: vec2f, source: vec2f) -> f32 {
  let half = max(vec2f(param(8u).x, param(9u).x) * 0.005 * source, vec2f(0.5));
  let round_ = param(10u).x * 0.02;
  let short = min(half.x, half.y);
  let corner = max(mix(vec2f(min(round_, 1.0) * short), half, max(round_ - 1.0, 0.0)), vec2f(0.01));
  let q = abs(p - middle()) - (half - corner);
  if (q.x <= 0.0 || q.y <= 0.0) { return max(q.x - corner.x, q.y - corner.y); }
  let n = q / corner;
  let f = length(n);
  return f * (f - 1.0) / max(length(n / corner), 0.00001);
}
