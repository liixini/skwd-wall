#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stream {
    pub store: u32,
    pub token: u64,
}

#[derive(Debug, Default)]
pub(super) struct Streams {
    open: Vec<Stream>,
    next: u64,
}

impl Streams {
    pub(super) fn plan(&mut self, picked: Option<u32>, playing: &[u32], cap: usize) -> Vec<Stream> {
        self.open.retain(|stream| picked == Some(stream.store) || playing.contains(&stream.store));
        let mut started = Vec::new();
        if let Some(store) = picked
            && !self.open.iter().any(|stream| stream.store == store)
        {
            if self.open.len() >= cap
                && let Some(last) = self.extra(picked)
            {
                self.open.remove(last);
            }
            started.push(self.start(store));
        }
        for &store in playing {
            if self.open.len() >= cap {
                break;
            }
            if picked != Some(store) && !self.open.iter().any(|stream| stream.store == store) {
                started.push(self.start(store));
            }
        }
        started
    }

    fn extra(&self, picked: Option<u32>) -> Option<usize> {
        self.open.iter().rposition(|stream| picked != Some(stream.store))
    }

    fn start(&mut self, store: u32) -> Stream {
        self.next += 1;
        let stream = Stream { store, token: self.next };
        self.open.push(stream);
        stream
    }

    pub(super) fn detach_play(&mut self) -> Option<Stream> {
        (!self.open.is_empty()).then(|| self.open.remove(0))
    }

    pub(super) fn play_of(&self, store: u32) -> Option<u64> {
        self.open.iter().find(|stream| stream.store == store).map(|stream| stream.token)
    }

    pub(super) fn find(&self, token: u64) -> Option<Stream> {
        self.open.iter().copied().find(|stream| stream.token == token)
    }

    pub(super) fn ended(&mut self, token: u64) -> Option<Stream> {
        let at = self.open.iter().position(|stream| stream.token == token)?;
        Some(self.open.remove(at))
    }

    pub(super) fn tokens(&self) -> impl Iterator<Item = u64> + '_ {
        self.open.iter().map(|stream| stream.token)
    }

    pub(super) fn playing(&self) -> bool {
        !self.open.is_empty()
    }

    pub(super) fn clear(&mut self) {
        self.open.clear();
    }
}

#[cfg(test)]
#[path = "footage_state_tests.rs"]
mod tests;
