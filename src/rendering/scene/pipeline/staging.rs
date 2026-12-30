use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

const LABEL: &str = "skwd sharp staging";
const USAGE: wgpu::BufferUsages = wgpu::BufferUsages::MAP_WRITE.union(wgpu::BufferUsages::COPY_SRC);
pub(super) const KEPT: usize = 2;
pub(super) const KEPT_BYTES: u64 = 3840 * 2160 * 4;

struct Slot {
    buffer: wgpu::Buffer,
    mapped: Arc<AtomicBool>,
    used: bool,
}

impl Slot {
    fn free(&self) -> bool {
        !self.used && self.mapped.load(Ordering::Acquire)
    }
}

#[derive(Default)]
pub(super) struct Staging {
    slots: Vec<Slot>,
    once: Vec<wgpu::Buffer>,
}

impl Staging {
    pub(super) fn take(&mut self, device: &wgpu::Device, size: u64) -> &wgpu::Buffer {
        if size > KEPT_BYTES {
            self.once.push(device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(LABEL),
                size,
                usage: USAGE,
                mapped_at_creation: true,
            }));
            return &self.once[self.once.len() - 1];
        }
        let fits = self.slots.iter().position(|slot| slot.free() && slot.buffer.size() >= size);
        let at = fits.unwrap_or_else(|| {
            let fresh = Slot {
                buffer: device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some(LABEL),
                    size,
                    usage: USAGE,
                    mapped_at_creation: true,
                }),
                mapped: Arc::new(AtomicBool::new(true)),
                used: false,
            };
            if let Some(small) = self.slots.iter().position(Slot::free) {
                self.slots[small] = fresh;
                return small;
            }
            self.slots.push(fresh);
            self.slots.len() - 1
        });
        let slot = &mut self.slots[at];
        slot.used = true;
        &slot.buffer
    }

    pub(super) fn finish(&mut self) {
        for slot in self.slots.iter().filter(|slot| slot.used) {
            slot.buffer.unmap();
            slot.mapped.store(false, Ordering::Release);
        }
        for buffer in &self.once {
            buffer.unmap();
        }
    }

    pub(super) fn recall(&mut self) {
        self.once.clear();
        self.slots.truncate(KEPT);
        for slot in self.slots.iter_mut().filter(|slot| slot.used) {
            slot.used = false;
            let mapped = Arc::clone(&slot.mapped);
            slot.buffer.slice(..).map_async(wgpu::MapMode::Write, move |result| {
                mapped.store(result.is_ok(), Ordering::Release);
            });
        }
    }

    #[cfg(test)]
    pub(super) fn held(&self) -> usize {
        self.slots.len() + self.once.len()
    }

    #[cfg(test)]
    pub(super) fn largest(&self) -> u64 {
        self.slots.iter().map(|slot| slot.buffer.size()).max().unwrap_or(0)
    }
}
