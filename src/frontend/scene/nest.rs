use crate::frontend::animation::{ease_in_out_cubic, ease_out_cubic, lerp, linear};

pub struct RippleSpec {
    pub time: f32,
    pub leave: [f32; 2],
    pub stay: [f32; 2],
    pub arrive: [f32; 2],
    pub behind: f32,
    pub yields: f32,
    pub settle: f32,
}

pub const RIPPLE: RippleSpec = RippleSpec {
    time: 1.15,
    leave: [0.0, 0.42],
    stay: [0.22, 0.86],
    arrive: [0.3, 1.0],
    behind: 1.0,
    yields: 1e-3,
    settle: 0.3,
};

pub struct NestSpec {
    pub open: f32,
    pub omega: f32,
    pub zeta: f32,
    pub chrome_apply: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Curve {
    pub first: f32,
    pub reach: f32,
    pub ratio: f32,
}

impl Curve {
    pub fn fall(&self) -> f32 {
        -self.ratio.ln()
    }

    pub fn at(&self, depth: f32) -> f32 {
        if depth <= 0.0 {
            return self.reach;
        }
        if depth >= 1.0 {
            return self.first * self.ratio.powf(depth - 1.0);
        }
        let fall = self.fall();
        let x = 1.0 - depth;
        self.first * (fall * x + ((self.reach / self.first).ln() - fall) * x * x).exp()
    }
}

pub fn closed(open: f32) -> f32 {
    1.0 - ease_out_cubic(open.clamp(0.0, 1.0))
}

pub fn stack(first: i64, count: usize, behind: Option<usize>) -> impl Iterator<Item = i64> {
    let span = count as i64;
    let mut last = behind.map(|slot| slot as i64);
    (first..first + span).filter(move |step| {
        let slot = step.rem_euclid(span);
        let fresh = last != Some(slot);
        last = Some(slot);
        fresh
    })
}

fn span(u: f32, [from, to]: [f32; 2]) -> f32 {
    linear(u, from, to - from)
}

pub fn ripple<K: Copy + PartialEq>(
    from: &[(K, f32)],
    to: &[(K, f32)],
    u: f32,
    far: f32,
) -> Vec<(K, f32)> {
    let stay = ease_in_out_cubic(span(u, RIPPLE.stay));
    let arrive = ease_out_cubic(span(u, RIPPLE.arrive));
    let leave = ease_in_out_cubic(span(u, RIPPLE.leave));
    let depth_in = |map: &[(K, f32)], store: K| {
        map.iter().find(|(key, _)| *key == store).map(|(_, depth)| *depth)
    };
    let mut out: Vec<(K, f32)> = to
        .iter()
        .map(|&(store, depth)| {
            let moved = depth_in(from, store)
                .map_or_else(|| lerp(far, depth, arrive), |was| lerp(was, depth, stay));
            (store, moved)
        })
        .collect();
    let mut order = from.to_vec();
    order.sort_by(|left, right| left.1.total_cmp(&right.1));
    for (at, &(store, depth)) in order.iter().enumerate() {
        if depth_in(to, store).is_some() {
            continue;
        }
        let moved = if depth <= 0.0 {
            depth - RIPPLE.behind
        } else {
            let next = order[at + 1..]
                .iter()
                .find(|(key, _)| depth_in(to, *key).is_some())
                .and_then(|(key, _)| depth_in(&out, *key));
            lerp(depth, next.unwrap_or(far) - RIPPLE.yields, leave)
        };
        out.push((store, moved));
    }
    out
}

#[cfg(test)]
#[path = "nest_tests.rs"]
mod tests;
