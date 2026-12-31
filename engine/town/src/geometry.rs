//! The little geometry a town needs, on flat ground: x to the east, z to the south, in metres.

/// A spot, a corner or a direction.
pub type V2 = [f32; 2];

pub(crate) fn sub(a: V2, b: V2) -> V2 {
    [a[0] - b[0], a[1] - b[1]]
}

pub(crate) fn dot(a: V2, b: V2) -> f32 {
    a[0] * b[0] + a[1] * b[1]
}

/// How far apart two spots are.
pub(crate) fn gap(a: V2, b: V2) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// A spot part of the way from one to another.
pub(crate) fn along(a: V2, b: V2, t: f32) -> V2 {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}

/// The nearest spot on the edge of an oblong: straight on, for something inside.
pub fn over_the_edge(at: V2, low: V2, high: V2) -> V2 {
    let all = [
        ([low[0], at[1]], at[0] - low[0]),
        ([high[0], at[1]], high[0] - at[0]),
        ([at[0], low[1]], at[1] - low[1]),
        ([at[0], high[1]], high[1] - at[1]),
    ];
    let near = all.into_iter().min_by(|a, b| a.1.total_cmp(&b.1));
    near.map_or(at, |n| n.0)
}

/// The middle of some corners.
pub fn middle(points: &[V2]) -> V2 {
    let n = points.len().max(1) as f32;
    let sum = points
        .iter()
        .fold([0.0, 0.0], |a, p| [a[0] + p[0], a[1] + p[1]]);
    [sum[0] / n, sum[1] / n]
}

/// The nearest spot of a line with bends, how far it is, and which way the line runs there.
pub(crate) fn nearest_on(line: &[V2], p: V2) -> Option<(V2, f32, V2)> {
    let mut best: Option<(V2, f32, V2)> = None;
    for s in line.windows(2) {
        let d = sub(s[1], s[0]);
        let long = dot(d, d);
        if long < 1e-9 {
            continue;
        }
        let t = (dot(sub(p, s[0]), d) / long).clamp(0.0, 1.0);
        let q = along(s[0], s[1], t);
        let far = gap(p, q);
        if best.is_none_or(|b| far < b.1) {
            let l = long.sqrt();
            best = Some((q, far, [d[0] / l, d[1] / l]));
        }
    }
    best
}

/// Is a spot inside an area?
pub(crate) fn inside(area: &[V2], [x, z]: V2) -> bool {
    let mut within = false;
    for i in 0..area.len() {
        let (a, b) = (area[i], area[(i + 1) % area.len()]);
        if (a[1] > z) != (b[1] > z) && x < a[0] + (b[0] - a[0]) * (z - a[1]) / (b[1] - a[1]) {
            within = !within;
        }
    }
    within
}

/// Walks a line: a spot every `step` metres, with the direction there and how far along it is.
pub(crate) fn walk(line: &[V2], step: f32, mut each: impl FnMut(V2, V2, f32)) {
    let (mut next, mut done) = (0.0, 0.0);
    for s in line.windows(2) {
        let long = gap(s[0], s[1]);
        if long < 1e-4 {
            continue;
        }
        let way = [(s[1][0] - s[0][0]) / long, (s[1][1] - s[0][1]) / long];
        while next <= done + long {
            each(along(s[0], s[1], (next - done) / long), way, next);
            next += step;
        }
        done += long;
    }
}

/// How long a line is.
pub(crate) fn length(line: &[V2]) -> f32 {
    line.windows(2).map(|s| gap(s[0], s[1])).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn walking_a_bent_line_keeps_its_step() {
        let mut at = vec![];
        walk(&[[0.0, 0.0], [5.0, 0.0], [5.0, 5.0]], 2.0, |p, _, _| {
            at.push(p);
        });
        assert_eq!(
            at,
            [
                [0.0, 0.0],
                [2.0, 0.0],
                [4.0, 0.0],
                [5.0, 1.0],
                [5.0, 3.0],
                [5.0, 5.0]
            ]
        );
    }

    #[test]
    fn inside_an_area_with_a_notch() {
        let l = [
            [0.0, 0.0],
            [4.0, 0.0],
            [4.0, 4.0],
            [2.0, 4.0],
            [2.0, 2.0],
            [0.0, 2.0],
        ];
        assert!(inside(&l, [1.0, 1.0]));
        assert!(inside(&l, [3.0, 3.0]));
        assert!(!inside(&l, [1.0, 3.0]));
    }
}
