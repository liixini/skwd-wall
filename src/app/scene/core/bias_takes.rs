use crate::frontend::animation::{ease_in_out_cubic, lerp};
use crate::frontend::scene::bias::{Lines, TAKES};
use crate::frontend::scene::handover::{HANDOVER, leave};
use crate::frontend::scene::nest::ripple;

use super::model::SceneCore;
use super::view_bias::{Piece, Still, clip, draw};

type Depths = Vec<((u32, i64), f32)>;

struct Band {
    depth: usize,
    at: f32,
}

fn eased(share: f32) -> f32 {
    ease_in_out_cubic(share.clamp(0.0, 1.0))
}

impl SceneCore {
    fn level<'a>(&'a self, filtered: &'a [u32], before: usize, exiting: bool) -> Still<'a> {
        match self.bias.changes.get(before) {
            Some(change) => self.still(&change.prev, false, change.pos, exiting),
            None => self.still(filtered, true, self.drift(), exiting),
        }
    }

    fn burst(&self, before: usize, time: f32, depth: usize) -> Option<(usize, f32)> {
        let changes = &self.bias.changes;
        let last = before.checked_sub(1).filter(|_| depth < TAKES.recall)?;
        let mut first = last;
        while first > 0 && changes[first - 1].age - changes[first].age < TAKES.settle {
            first -= 1;
        }
        let ago = changes.get(before).map_or(0.0, |change| change.age + TAKES.prior);
        let hold = if changes[last].search { TAKES.settle } else { 0.0 };
        let age = changes[last].age - ago - hold;
        (age < time).then(|| (first, (age / time).max(0.0)))
    }

    pub(super) fn sweep(
        &self,
        filtered: &[u32],
        lines: &Lines,
        before: usize,
        depth: usize,
    ) -> Vec<Piece> {
        let now = self.level(filtered, before, false);
        let Some((first, share)) = self.burst(before, TAKES.sweep, depth) else {
            return draw(&now, lines);
        };
        let mut pieces = self.sweep(filtered, lines, first, depth + 1);
        let front = lerp(lines.out(), lines.full(), eased(share.max(now.shut)));
        pieces.extend(clip(&draw(&now, lines), front, share > 0.0, lines));
        pieces
    }

    pub(super) fn relay(
        &self,
        filtered: &[u32],
        lines: &Lines,
        before: usize,
        depth: usize,
    ) -> Vec<Piece> {
        let now = self.level(filtered, before, false);
        let Some((first, share)) = self.burst(before, TAKES.relay, depth) else {
            return draw(&now, lines);
        };
        let old = self.relay(filtered, lines, first, depth + 1);
        let count = now.total(lines);
        let progress = share.max(now.shut) * TAKES.relay;
        let wipe = |strip: usize| {
            let span = count.max(1) as f32;
            let delay = strip.min(count) as f32 / span * (TAKES.relay - TAKES.relay_wipe);
            eased((progress - delay) / TAKES.relay_wipe)
        };
        let mut pieces = old.clone();
        let mut fronts = Vec::new();
        for strip in 0..=count {
            let done = wipe(strip);
            if done <= 0.0 {
                continue;
            }
            let top = if strip > 0 { now.line(lines, strip) } else { lines.full() };
            let low = if strip < count { now.line(lines, strip + 1) } else { lines.out() };
            let high = lerp(low, top.min(lines.full()), done);
            pieces.push(now.pane(lines, strip, high, false));
            if strip < count && wipe(strip + 1) < 1.0 {
                pieces.extend(clip(&old, low, false, lines));
            }
            if done < 1.0 {
                fronts.push(high);
            }
        }
        let seams = (1..=count).map(|strip| now.line(lines, strip)).chain(fronts);
        let shown = seams.filter(|at| !lines.covers(*at) && !lines.faint(*at));
        pieces.extend(shown.map(Piece::Seam));
        pieces
    }

    fn depths(now: &Still<'_>, lines: &Lines) -> Depths {
        let span = now.list.len();
        (0..=now.total(lines))
            .map(|depth| ((now.item(depth).0, (depth / span) as i64), now.depth(depth)))
            .collect()
    }

    fn rippling(&self, filtered: &[u32], lines: &Lines, before: usize, depth: usize) -> Depths {
        let now = self.level(filtered, before, false);
        let Some((first, share)) = self.burst(before, TAKES.ripple, depth) else {
            return Self::depths(&now, lines);
        };
        let from = self.rippling(filtered, lines, first, depth + 1);
        let far = now.total(lines) as f32 + 1.0;
        ripple(&from, &Self::depths(&now, lines), share.max(now.shut), far)
    }

    pub(super) fn rippled(&self, filtered: &[u32], lines: &Lines) -> Vec<Piece> {
        let now = self.level(filtered, self.bias.changes.len(), false);
        let mut map = self.rippling(filtered, lines, self.bias.changes.len(), 0);
        map.sort_by(|left, right| left.1.total_cmp(&right.1));
        let behind = map.iter().rposition(|(_, depth)| *depth <= 0.0).unwrap_or(0);
        let slots: Vec<(u32, Option<usize>)> =
            (0..=now.total(lines)).map(|depth| now.item(depth)).collect();
        let place =
            |store: u32| slots.iter().find(|(key, _)| *key == store).and_then(|slot| slot.1);
        let store = map[behind].0.0;
        let mut pieces = vec![Piece::Pane { store, filtered: place(store), at: None, seam: false }];
        for &((store, _), depth) in map.iter().filter(|(_, depth)| *depth > 0.0) {
            let factor = if depth < 1.0 { lerp(1.0, now.scale, depth) } else { now.scale };
            let at = lines.line(depth, factor);
            if lines.faint(at) {
                continue;
            }
            let at = (!lines.covers(at)).then_some(at);
            pieces.push(Piece::Pane { store, filtered: place(store), at, seam: true });
        }
        pieces
    }

    fn leaving<'a>(
        &'a self,
        filtered: &'a [u32],
        lines: &Lines,
    ) -> (Still<'a>, Vec<Band>, Vec<Piece>) {
        let now = self.level(filtered, self.bias.changes.len(), true);
        let mut head = vec![now.pane(lines, 0, lines.full(), false)];
        let mut bands: Vec<Band> = (1..=now.total(lines))
            .map(|depth| Band { depth, at: now.line(lines, depth) })
            .collect();
        let arriving = bands
            .iter()
            .take_while(|band| {
                Some(now.item(band.depth).0) == self.nest.picked && now.depth(band.depth) < 1.0
            })
            .count();
        for band in bands.drain(..arriving) {
            head.push(now.pane(lines, band.depth, band.at, true));
        }
        (now, bands, head)
    }

    pub(super) fn home(&self, filtered: &[u32], lines: &Lines, share: f32) -> Vec<Piece> {
        let gone = leave(share);
        if gone >= 1.0 {
            return Vec::new();
        }
        let now = self.level(filtered, self.bias.changes.len(), true);
        let run = lines.extent() * HANDOVER.overrun * gone;
        let total = now.total(lines);
        let edge = |depth: usize| match depth {
            0 => lines.full(),
            _ if depth > total => lines.out() + run,
            _ => now.line(lines, depth) + run,
        };
        (0..=total)
            .map(|depth| (now.item(depth), [edge(depth + 1), edge(depth)]))
            .filter(|(_, [near, _])| !lines.covers(*near))
            .map(|((store, filtered), edges)| Piece::Band { store, filtered, edges })
            .collect()
    }

    pub(super) fn cascade(&self, filtered: &[u32], lines: &Lines, share: f32) -> Vec<Piece> {
        let (now, bands, mut pieces) = self.leaving(filtered, lines);
        let wide = now.total(lines).max(1);
        let reach = wide.saturating_sub(1).max(1) as f32;
        for (at, band) in bands.iter().enumerate() {
            let delay = wide.saturating_sub(1 + at) as f32 / reach * TAKES.cascade;
            let gone = eased((share - delay) / (1.0 - TAKES.cascade));
            let line = lerp(band.at, lines.out(), gone);
            if !lines.faint(line) {
                pieces.push(now.pane(lines, band.depth, line, true));
            }
        }
        pieces
    }

    pub(super) fn pass(&self, filtered: &[u32], lines: &Lines, share: f32) -> Vec<Piece> {
        let (now, bands, mut pieces) = self.leaving(filtered, lines);
        let run = lerp(0.0, lines.full() - lines.out(), eased(share));
        for band in &bands {
            pieces.push(now.pane(lines, band.depth, band.at + run, true));
        }
        pieces.push(now.pane(lines, 0, lines.out() + run, true));
        pieces
    }
}
