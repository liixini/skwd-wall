use std::collections::{HashSet, VecDeque};
use std::sync::mpsc::RecvTimeoutError;
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::{Duration, Instant};

use super::player::Order;

#[derive(Default)]
struct Pending {
    orders: VecDeque<Order>,
    active: HashSet<u64>,
    closed: bool,
}

#[derive(Default)]
struct Shared {
    pending: Mutex<Pending>,
    wake: Condvar,
}

pub(super) struct Sender(Arc<Shared>);
pub(super) struct Receiver(Arc<Shared>);

pub(super) fn channel() -> (Sender, Receiver) {
    let shared = Arc::new(Shared::default());
    (Sender(Arc::clone(&shared)), Receiver(shared))
}

impl Sender {
    pub(super) fn send(&self, order: Order) -> Result<(), ()> {
        let mut pending = self.0.pending.lock().unwrap_or_else(PoisonError::into_inner);
        if pending.closed {
            return Err(());
        }
        match &order {
            Order::Show(job) | Order::Play(job) => {
                pending.orders.retain(|queued| {
                    !matches!(queued,
                    Order::Show(old) | Order::Play(old) if old.token == job.token)
                });
            }
            Order::Stop(token) => {
                pending.orders.retain(|queued| match queued {
                    Order::Show(job) | Order::Play(job) => job.token != *token,
                    Order::Stop(old) => old != token,
                    Order::Limit(_) => true,
                });
                if !pending.active.contains(token) {
                    return Ok(());
                }
            }
            Order::Limit(_) => {
                pending.orders.retain(|queued| !matches!(queued, Order::Limit(_)));
            }
        }
        pending.orders.push_back(order);
        drop(pending);
        self.0.wake.notify_one();
        Ok(())
    }
}

impl Drop for Sender {
    fn drop(&mut self) {
        let mut pending = self.0.pending.lock().unwrap_or_else(PoisonError::into_inner);
        pending.closed = true;
        pending.orders.clear();
        pending.active.clear();
        drop(pending);
        self.0.wake.notify_one();
    }
}

impl Receiver {
    pub(super) fn recv(&self) -> Result<Order, RecvTimeoutError> {
        self.receive(None)
    }

    pub(super) fn recv_timeout(&self, wait: Duration) -> Result<Order, RecvTimeoutError> {
        self.receive(Some(Instant::now() + wait))
    }

    fn receive(&self, due: Option<Instant>) -> Result<Order, RecvTimeoutError> {
        let mut pending = self.0.pending.lock().unwrap_or_else(PoisonError::into_inner);
        loop {
            if pending.closed {
                return Err(RecvTimeoutError::Disconnected);
            }
            if let Some(order) = pending.orders.pop_front() {
                if let Order::Show(job) | Order::Play(job) = &order {
                    pending.active.insert(job.token);
                }
                return Ok(order);
            }
            pending = match due {
                Some(due) => {
                    let wait = due.saturating_duration_since(Instant::now());
                    if wait.is_zero() {
                        return Err(RecvTimeoutError::Timeout);
                    }
                    self.0
                        .wake
                        .wait_timeout(pending, wait)
                        .unwrap_or_else(PoisonError::into_inner)
                        .0
                }
                None => self.0.wake.wait(pending).unwrap_or_else(PoisonError::into_inner),
            };
        }
    }

    pub(super) fn finish(&self, active: impl Iterator<Item = u64>) {
        let mut pending = self.0.pending.lock().unwrap_or_else(PoisonError::into_inner);
        pending.active.clear();
        pending.active.extend(active);
    }
}

#[cfg(test)]
#[path = "orders_tests.rs"]
mod tests;
