//! Areas as the solvers know them: rectangles, and lines with round ends.
use gruenspan_board::shape::{Bounds, Point, Shape, dist};
use gruenspan_route::problem;
use std::f64::consts::PI;

/// mm by which the outline of a pour may be off for the router; it is filled again after it.
const COARSE: f64 = 0.01;

/// Rectangles that together cover a shape: itself if it is one, else bands of about that height.
pub fn cover(shape: &Shape, high: f64) -> Vec<Bounds> {
    let mut out = vec![];
    for p in shape.pieces() {
        let [x0, y0, x1, y1] = p.bounds();
        if p.area() <= 0.0 {
            continue;
        }
        if p.area() > 0.9999 * (x1 - x0) * (y1 - y0) {
            out.push([x0, y0, x1, y1]);
            continue;
        }
        let mut ys: Vec<f64> = p.rings().flatten().map(|q| q[1]).collect();
        ys.sort_by(f64::total_cmp);
        // bands end at corners where these are not too close together
        let (mut rows, mut last) = (vec![y0], y0);
        for y in ys {
            while y - last > high * 1.5 {
                last += high;
                rows.push(last);
            }
            if y - last > high / 2.0 || y == y1 && y > last {
                last = y;
                rows.push(last);
            }
        }
        for w in rows.windows(2) {
            let band = p.intersection(&Shape::rect(x0, w[0], x1, w[1]));
            out.extend(band.pieces().iter().map(|q| q.bounds()).map(|b| [b[0], w[0], b[2], w[1]]));
        }
    }
    out
}

/// The smallest rectangle round a shape and the angle it is turned by, along the board's axes where that is as small.
fn tight(shape: &Shape) -> (Bounds, f64) {
    let [x0, y0, x1, y1] = shape.bounds();
    let hull = shape.hull();
    let ring = &hull.parts()[0][0];
    let mut best = (f64::INFINITY, [0.0; 4], 0.0);
    for (i, &a) in ring.iter().enumerate() {
        let b = ring[(i + 1) % ring.len()];
        let d = dist(a, b);
        if d < 1e-9 {
            continue;
        }
        let (ux, uy) = ((b[0] - a[0]) / d, (b[1] - a[1]) / d);
        let mut r = [f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];
        for p in ring {
            let (s, t) = (p[0] * ux + p[1] * uy, p[1] * ux - p[0] * uy);
            r = [r[0].min(s), r[1].min(t), r[2].max(s), r[3].max(t)];
        }
        let (w, h) = (r[2] - r[0], r[3] - r[1]);
        if w * h < best.0 - 1e-12 {
            let (s, t) = ((r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0);
            let m = [s * ux - t * uy, s * uy + t * ux];
            let of = [m[0] - w / 2.0, m[1] - h / 2.0, m[0] + w / 2.0, m[1] + h / 2.0];
            best = (w * h, of, -uy.atan2(ux).to_degrees());
        }
    }
    if (x1 - x0) * (y1 - y0) < 1.002 * best.0 { ([x0, y0, x1, y1], 0.0) } else { (best.1, best.2) }
}

/// A piece of copper as the router knows it: boxes, turned or not, and lines with round ends, that cover it. They are on
/// no layer yet.
pub fn outlines(shape: &Shape) -> Vec<problem::Shape> {
    let of = |rect: Bounds, angle: f64| problem::Shape { rect: Some(rect), angle, ..Default::default() };
    let mut out = vec![];
    for p in shape.pieces().iter().filter(|p| p.area() > 0.0) {
        let (b, angle) = tight(p);
        let (w, h) = (b[2] - b[0], b[3] - b[1]);
        let r = w.min(h) / 2.0;
        if (p.area() - (w * h - (4.0 - PI) * r * r)).abs() < 0.004 * w * h {
            // a circle or an oval
            let (s, c) = (-angle).to_radians().sin_cos();
            let (x, y) =
                if w > h { ((w / 2.0 - r) * c, (w / 2.0 - r) * s) } else { (-(h / 2.0 - r) * s, (h / 2.0 - r) * c) };
            let m = [(b[0] + b[2]) / 2.0, (b[1] + b[3]) / 2.0];
            out.push(line([m[0] - x, m[1] - y], [m[0] + x, m[1] + y], r));
        } else if p.area() > 0.78 * w * h {
            out.push(of(b, angle));
        } else {
            out.extend(cover(p, 0.1).into_iter().map(|b| of(b, 0.0)));
        }
    }
    out
}

/// A line with round ends, on no layer yet.
pub fn line(a: Point, b: Point, r: f64) -> problem::Shape {
    problem::Shape { seg: Some([a[0], a[1], b[0], b[1]]), r, ..Default::default() }
}

/// Each polygon with its openings as one line round all: an opening is reached and left by the same way. True to
/// [`COARSE`] only: a pour has tens of thousands of corners, and the router looks through them again and again.
pub fn round_all(shape: &Shape) -> Vec<Vec<Point>> {
    let one = |rings: &Vec<Vec<Point>>| {
        let start = rings[0][0];
        let mut out = vec![];
        for ring in rings {
            out.extend(ring);
            out.push(ring[0]);
            if out[0] != ring[0] {
                out.push(start);
            }
        }
        out
    };
    shape.simpler(COARSE).parts().iter().map(one).collect()
}

/// Two boxes and more as one.
pub fn round_two(a: Bounds, b: Bounds) -> Bounds {
    [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]
}

pub fn moved(b: Bounds, by: Point) -> Bounds {
    [b[0] + by[0], b[1] + by[1], b[2] + by[0], b[3] + by[1]]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shape(o: &problem::Shape) -> Shape {
        if let Some([a, b, c, d]) = o.seg {
            return Shape::stroke(&[[a, b], [c, d]], 2.0 * o.r + 0.004);
        }
        let [x0, y0, x1, y1] = o.rect.unwrap();
        let m = [(x0 + x1) / 2.0, (y0 + y1) / 2.0];
        spun(&Shape::rect(x0 - m[0], y0 - m[1], x1 - m[0], y1 - m[1]), o.angle).moved(|p| [p[0] + m[0], p[1] + m[1]])
    }

    fn spun(s: &Shape, degrees: f64) -> Shape {
        s.moved(|p| gruenspan_board::shape::turned(p, degrees))
    }

    #[test]
    fn shapes_for_the_router_cover_the_copper() {
        let oval = Shape::stroke(&[[0.0, 0.0], [2.0, 0.0]], 1.0);
        let bar = Shape::rect(0.0, 0.0, 2.0, 1.0);
        let ell = [[0.0, 0.0], [3.0, 0.0], [3.0, 1.0], [1.0, 1.0], [1.0, 3.0], [0.0, 3.0]];
        let round = [Shape::disc([1.0, 2.0], 0.7), oval.clone()].into_iter();
        let round = round.chain([30.0, 60.0, 90.0, 120.0, 150.0].map(|a| spun(&oval, a)));
        let square = [bar.clone(), spun(&bar, 25.0), Shape::polygon(&ell)];
        for (s, line) in round.map(|s| (s, true)).chain(square.map(|s| (s, false))) {
            let out = outlines(&s);
            assert!(!out.is_empty() && out.iter().all(|o| o.seg.is_some() == line), "{out:?}");
            let whole = Shape::union(&out.iter().map(shape).collect::<Vec<_>>());
            assert!(s.difference(&whole.grown(0.001)).is_empty(), "{s:?}: {out:?}");
            assert!(whole.area() < 1.1 * s.area());
        }
    }

    #[test]
    fn bands_cover_a_frame_and_leave_its_middle() {
        let frame = Shape::rect(0.0, 0.0, 10.0, 10.0).difference(&Shape::rect(2.0, 2.0, 8.0, 8.0));
        let bands: Vec<Shape> = cover(&frame, 0.25).iter().map(|b| Shape::rect(b[0], b[1], b[2], b[3])).collect();
        let bands = Shape::union(&bands);
        assert!(bands.difference(&frame).area() + frame.difference(&bands).area() < 1e-6);
    }

    #[test]
    fn a_line_round_a_frame_goes_round_its_hole_too() {
        let frame = Shape::rect(0.0, 0.0, 10.0, 10.0).difference(&Shape::rect(2.0, 2.0, 8.0, 8.0));
        let [line] = &round_all(&frame)[..] else { panic!("one line") };
        let turns = |w: &[Point]| w[0][0] * w[1][1] - w[1][0] * w[0][1];
        assert!((line.windows(2).map(turns).sum::<f64>().abs() / 2.0 - 64.0).abs() < 1e-6, "{line:?}");
    }
}
