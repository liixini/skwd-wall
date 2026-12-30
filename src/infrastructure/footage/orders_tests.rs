use std::sync::mpsc::RecvTimeoutError;
use std::time::Duration;

use super::{Order, channel};
use crate::infrastructure::footage::player::Job;

fn job(token: u64) -> Job {
    Job { token, path: "clip.mp4".into(), start: Duration::ZERO, anchor: None }
}

#[test]
fn cancelled_starts_disappear() {
    let (sender, inbox) = channel();
    sender.send(Order::Show(job(1))).unwrap();
    sender.send(Order::Play(job(2))).unwrap();
    sender.send(Order::Stop(1)).unwrap();
    sender.send(Order::Stop(2)).unwrap();
    assert!(matches!(inbox.recv_timeout(Duration::ZERO), Err(RecvTimeoutError::Timeout)));
    assert!(inbox.0.pending.lock().unwrap().active.is_empty());
}

#[test]
fn inflight_stop_survives() {
    let (sender, inbox) = channel();
    sender.send(Order::Play(job(1))).unwrap();
    assert!(matches!(inbox.recv(), Ok(Order::Play(_))));
    sender.send(Order::Stop(1)).unwrap();
    sender.send(Order::Stop(1)).unwrap();
    inbox.finish([1].into_iter());
    assert!(matches!(inbox.recv(), Ok(Order::Stop(1))));
    inbox.finish(std::iter::empty());
    assert!(inbox.0.pending.lock().unwrap().active.is_empty());
    assert!(matches!(inbox.recv_timeout(Duration::ZERO), Err(RecvTimeoutError::Timeout)));
}

#[test]
fn completion_clears_bookkeeping() {
    let (sender, inbox) = channel();
    sender.send(Order::Show(job(1))).unwrap();
    assert!(matches!(inbox.recv(), Ok(Order::Show(_))));
    inbox.finish(std::iter::empty());
    sender.send(Order::Stop(1)).unwrap();
    assert!(inbox.0.pending.lock().unwrap().active.is_empty());
    assert!(matches!(inbox.recv_timeout(Duration::ZERO), Err(RecvTimeoutError::Timeout)));
}

#[test]
fn drop_clears_backlog() {
    let (sender, inbox) = channel();
    sender.send(Order::Play(job(1))).unwrap();
    assert!(matches!(inbox.recv(), Ok(Order::Play(_))));
    sender.send(Order::Show(job(2))).unwrap();
    drop(sender);
    assert!(inbox.0.pending.lock().unwrap().orders.is_empty());
    assert!(matches!(inbox.recv(), Err(RecvTimeoutError::Disconnected)));
}

#[test]
fn latest_requests_win() {
    let (sender, inbox) = channel();
    sender.send(Order::Show(job(1))).unwrap();
    sender.send(Order::Play(job(1))).unwrap();
    sender.send(Order::Limit(30)).unwrap();
    sender.send(Order::Limit(60)).unwrap();
    assert!(matches!(inbox.recv(), Ok(Order::Play(_))));
    assert!(matches!(inbox.recv(), Ok(Order::Limit(60))));
    assert!(matches!(inbox.recv_timeout(Duration::ZERO), Err(RecvTimeoutError::Timeout)));
}
