//! The shortest way through copper from one pad to another, as a current could take it: along tracks, across pads and
//! pours, down vias. That two pads are joined does not say that the way is ten times as long as it has to be.
//!
//! Found on a grid and then pulled tight, so it is a real way through the copper. It starts and ends up to half a step
//! beside the middles of the pads. Of two ways equally long on the grid either may be found, so the length can be some
//! tenths of a millimetre above the shortest: a limit it fails by that much deserves a look. It says nothing of how
//! wide the copper is.
use crate::shape::{Bounds, Point, Shape, dist, joined};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet};

/// The grid in mm; the coarse one where ways are longer than `LONG`.
const NARROW: f64 = 0.05;
const COARSE: f64 = 0.1;
const LONG: f64 = 15.0;

/// A plated hole: its middle, its layers, and whether it is a via.
pub struct Barrel {
    pub at: Point,
    pub layers: Vec<usize>,
    pub via: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Way {
    pub mm: f64,
    pub vias: u32,
    /// The points on each layer it goes over, in turn.
    pub runs: Vec<(usize, Vec<Point>)>,
}

/// A length to be sorted by.
#[derive(Clone, Copy, PartialEq, PartialOrd)]
struct Length(f64);
impl Eq for Length {}
#[allow(clippy::derive_ord_xor_partial_ord)]
impl Ord for Length {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.0.total_cmp(&other.0)
    }
}

struct Grid {
    x0: f64,
    y0: f64,
    step: f64,
    nx: usize,
    ny: usize,
    /// By layer: the copper, a hair larger, and which cells are in it.
    layers: HashMap<usize, (Shape, Vec<bool>)>,
}

impl Grid {
    fn point(&self, c: usize) -> Point {
        [self.x0 + (c % self.nx) as f64 * self.step, self.y0 + (c / self.nx) as f64 * self.step]
    }

    fn is_copper(&self, layer: usize, c: usize) -> bool {
        self.layers[&layer].1[c]
    }

    /// The cell in the copper nearest to a point, if there is one right there.
    fn cell(&self, layer: usize, p: Point) -> Option<usize> {
        let inside = &self.layers.get(&layer)?.1;
        let (i, j) = (((p[0] - self.x0) / self.step).round() as i64, ((p[1] - self.y0) / self.step).round() as i64);
        let near = (j - 1..=j + 1).flat_map(|b| (i - 1..=i + 1).map(move |a| (a, b)));
        near.filter(|&(a, b)| a >= 0 && b >= 0 && a < self.nx as i64 && b < self.ny as i64)
            .map(|(a, b)| b as usize * self.nx + a as usize)
            .filter(|&c| inside[c])
            .min_by(|&c, &d| dist(self.point(c), p).total_cmp(&dist(self.point(d), p)))
    }

    /// The points of a way without those it does not need, pulled from both ends: the shorter of the two.
    fn tight(&self, layer: usize, points: &[Point]) -> Vec<Point> {
        let back: Vec<Point> = points.iter().rev().copied().collect();
        let (one, mut other) = (self.pulled(layer, points), self.pulled(layer, &back));
        other.reverse();
        if long(&one) <= long(&other) { one } else { other }
    }

    fn pulled(&self, layer: usize, points: &[Point]) -> Vec<Point> {
        let (copper, mut out, mut i) = (&self.layers[&layer].0, vec![points[0]], 0);
        while i + 1 < points.len() {
            // the farthest one in sight, by halves: near enough
            let (mut low, mut high) = (i + 1, points.len() - 1);
            while low < high {
                let mid = (low + high).div_ceil(2);
                if copper.covers_line(points[i], points[mid]) { low = mid } else { high = mid - 1 }
            }
            out.push(points[low]);
            i = low;
        }
        out
    }
}

fn long(path: &[Point]) -> f64 {
    path.windows(2).map(|w| dist(w[0], w[1])).sum()
}

/// The shortest way with at most so many vias, or nothing if there is none within a box `most` round the start.
/// `copper` is that of one net by layer; `starts` and `ends` are layers and points.
pub fn way(
    copper: &HashMap<usize, Shape>,
    barrels: &[Barrel],
    starts: &[(usize, Point)],
    ends: &[(usize, Point)],
    most: f64,
    vias: u32,
) -> Option<Way> {
    let step = if most <= LONG { NARROW } else { COARSE };
    let round = |all: &[(usize, Point)]| all.iter().map(|(_, p)| [p[0], p[1], p[0], p[1]]).reduce(joined);
    let (from, all): (Bounds, Bounds) =
        (round(starts)?, copper.values().filter(|s| !s.is_empty()).map(Shape::bounds).reduce(joined)?);
    let (x0, y0) = ((from[0] - most).max(all[0]), (from[1] - most).max(all[1]));
    let (x1, y1) = ((from[2] + most).min(all[2]), (from[3] + most).min(all[3]));
    if x1 - x0 < step || y1 - y0 < step {
        return None;
    }
    let (nx, ny) = (((x1 - x0) / step) as usize + 2, ((y1 - y0) / step) as usize + 2);
    let mut grid = Grid { x0, y0, step, nx, ny, layers: HashMap::new() };
    for (&layer, shape) in copper {
        let (shape, mut inside) = (shape.grown(1e-6), vec![false; nx * ny]);
        for j in 0..ny {
            for w in shape.crossings(y0 + j as f64 * step).as_chunks::<2>().0 {
                let first = ((w[0] - x0) / step).ceil().max(0.0) as usize;
                for i in (first..nx).take_while(|&i| x0 + i as f64 * step <= w[1]) {
                    inside[j * nx + i] = true;
                }
            }
        }
        grid.layers.insert(layer, (shape, inside));
    }

    type Down = HashMap<(usize, usize), Vec<(usize, usize, u32)>>; // from a layer's cell to those of others, and vias
    let mut down = Down::new();
    for b in barrels {
        let on: Vec<_> = b.layers.iter().filter_map(|&n| Some((n, grid.cell(n, b.at)?))).collect();
        for &(n, c) in &on {
            let others = on.iter().filter(|o| o.0 != n).map(|&(m, d)| (m, d, u32::from(b.via)));
            down.entry((n, c)).or_default().extend(others);
        }
    }
    let goal: HashSet<_> = ends.iter().filter_map(|&(n, p)| Some((n, grid.cell(n, p)?))).collect();
    let left = |c: usize| ends.iter().map(|e| dist(grid.point(c), e.1)).fold(f64::INFINITY, f64::min);

    type At = (usize, usize, u32); // layer, cell, vias so far
    let (mut queue, mut best) = (BinaryHeap::new(), HashMap::<At, f64>::new());
    let mut came: HashMap<At, At> = HashMap::new();
    for &(n, p) in starts {
        if let Some(c) = grid.cell(n, p) {
            best.insert((n, c, 0), 0.0);
            queue.push(Reverse((Length(left(c)), Length(0.0), (n, c, 0))));
        }
    }
    let mut last = None;
    while let Some(Reverse((_, Length(g), at @ (n, c, v)))) = queue.pop() {
        if g > best[&at] {
            continue;
        }
        if goal.contains(&(n, c)) {
            last = Some(at);
            break;
        }
        let (i, j) = ((c % nx) as i64, (c / nx) as i64);
        let mut next: Vec<(At, f64)> = vec![];
        for (a, b) in [(-1, -1), (-1, 0), (-1, 1), (0, -1), (0, 1), (1, -1), (1, 0), (1, 1)] {
            let (p, q) = (i + a, j + b);
            if p >= 0 && q >= 0 && p < nx as i64 && q < ny as i64 {
                let d = q as usize * nx + p as usize;
                if grid.is_copper(n, d) {
                    next.push(((n, d, v), step * (a as f64).hypot(b as f64)));
                }
            }
        }
        for &(m, d, more) in down.get(&(n, c)).map_or(&[][..], |d| d) {
            if v + more <= vias {
                next.push(((m, d, v + more), 0.0));
            }
        }
        for (to, more) in next {
            if g + more < best.get(&to).copied().unwrap_or(f64::INFINITY) - 1e-12 {
                best.insert(to, g + more);
                came.insert(to, at);
                queue.push(Reverse((Length(g + more + left(to.1)), Length(g + more), to)));
            }
        }
    }
    let mut at = last?;
    let used = at.2;
    let mut runs: Vec<(usize, Vec<Point>)> = vec![];
    loop {
        if runs.last().is_none_or(|r| r.0 != at.0) {
            runs.push((at.0, vec![]));
        }
        runs.last_mut().expect("just pushed").1.push(grid.point(at.1));
        match came.get(&at) {
            Some(&before) => at = before,
            None => break,
        }
    }
    runs.reverse();
    for (n, points) in &mut runs {
        points.reverse();
        *points = grid.tight(*n, points);
    }
    let mm = runs.iter().map(|r| long(&r.1)).sum();
    Some(Way { mm, vias: used, runs })
}
