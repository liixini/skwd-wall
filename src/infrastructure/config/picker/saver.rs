use std::cell::{OnceCell, RefCell};
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, SendError, Sender};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::{Duration, Instant, SystemTime};

use log::warn;
use serde_json::Value;

use super::document::canonicalize_picker_config;
use super::state::{Legacy, restore};
use super::transaction::merge;

const THREAD: &str = "skwd-config-writer";
const CALLS_THREAD: &str = "skwd-config-calls";
const PANIC_THREAD: &str = "skwd-config-panic";
const PANIC_LIMIT: Duration = Duration::from_secs(5);
pub(crate) const CALL_LIMIT: Duration = Duration::from_secs(10);

static SHARED: OnceLock<Option<Saver>> = OnceLock::new();

thread_local! {
    static INBOX: OnceCell<Receiver<Order>> = const { OnceCell::new() };
    static UNWRITTEN: RefCell<VecDeque<Batch>> = const { RefCell::new(VecDeque::new()) };
    static WRITING: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
}

pub(super) type Written = Result<bool, String>;

#[derive(Clone, Default)]
pub(super) struct Settled {
    document: Value,
    written: Option<SystemTime>,
    edited: Option<SystemTime>,
}

impl Settled {
    pub(super) fn holding(document: Value) -> Self {
        Self { document, written: None, edited: None }
    }

    pub(super) fn document(&self) -> &Value {
        &self.document
    }

    pub(super) fn edited_at(&self, modified: SystemTime) -> Option<SystemTime> {
        if self.written == Some(modified) { self.edited } else { Some(modified) }
    }
}

pub(super) type SharedSettled = Arc<Mutex<Settled>>;

pub(super) struct Job {
    path: PathBuf,
    document: Value,
    settled: Option<SharedSettled>,
    queued: SystemTime,
    mode: u32,
    done: fn(&Path, Result<bool, String>),
    next: Option<Box<Job>>,
    restores: Option<Legacy>,
    releases: Option<(Legacy, Value)>,
}

impl Job {
    pub(super) fn new(
        path: &Path,
        document: Value,
        mode: u32,
        done: fn(&Path, Result<bool, String>),
    ) -> Self {
        Self {
            path: path.to_path_buf(),
            document,
            settled: None,
            queued: SystemTime::now(),
            mode,
            done,
            next: None,
            restores: None,
            releases: None,
        }
    }

    pub(super) fn then(mut self, next: Self) -> Self {
        self.next = Some(Box::new(next));
        self
    }

    fn adopt(&mut self, earlier: &mut Self) {
        let Some(mut chain) = earlier.next.take() else { return };
        let mut tail = &mut chain.next;
        while let Some(step) = tail {
            tail = &mut step.next;
        }
        *tail = self.next.take();
        self.next = Some(chain);
    }

    fn refresh(&mut self, newer: &Self) {
        let mut step = &mut self.next;
        while let Some(job) = step {
            if job.path == newer.path {
                job.document.clone_from(&newer.document);
                job.queued = newer.queued;
            }
            step = &mut job.next;
        }
    }

    pub(super) fn onto(mut self, settled: &SharedSettled) -> Self {
        self.settled = Some(Arc::clone(settled));
        self
    }

    pub(super) fn restoring(mut self, legacy: &Legacy) -> Self {
        self.restores = Some(Arc::clone(legacy));
        self
    }

    pub(super) fn releasing(mut self, legacy: &Legacy, moved: Value) -> Self {
        self.releases = Some((Arc::clone(legacy), moved));
        self
    }

    fn mine(&self) -> Value {
        let mut document = self.document.clone();
        if let Some(moved) = self.restores.as_ref().and_then(|legacy| lock(legacy).clone()) {
            restore(&moved, &mut document);
        }
        document
    }

    fn merged(&self, mine: &Value, settled: &Settled) -> (Value, Option<SystemTime>) {
        let Some((mut latest, modified)) = on_disk(&self.path) else {
            return (mine.clone(), None);
        };
        canonicalize_picker_config(&mut latest);
        if latest == settled.document {
            return (mine.clone(), None);
        }
        let edited = settled.edited_at(modified);
        let keep_mine = edited.is_none_or(|edited| edited <= self.queued);
        let document = merge(Some(&settled.document), Some(mine), Some(&latest), Some(keep_mine))
            .ok()
            .flatten()
            .unwrap_or_else(|| mine.clone());
        (document, edited)
    }

    #[cfg_attr(feature = "obs-trace", tracing::instrument(name = "config_write", skip_all))]
    fn write(&self) -> Result<bool, String> {
        let mine = self.mine();
        let settled = self.settled.as_ref().map(|settled| lock(settled).clone());
        let (document, edited) = match &settled {
            Some(settled) => self.merged(&mine, settled),
            None => (mine.clone(), None),
        };
        let mut bytes = serde_json::to_vec_pretty(&document)
            .map_err(|err| format!("serialize failed: {err}"))?;
        bytes.push(b'\n');
        if let Some(dir) = self.path.parent() {
            std::fs::create_dir_all(dir).map_err(|err| format!("mkdir failed: {err}"))?;
        }
        let changed = skwd_config::write_if_changed(&self.path, &bytes, Some(self.mode))
            .map_err(|err| format!("write failed: {err}"))?;
        if let Some(shared) = &self.settled {
            let written = std::fs::metadata(&self.path).and_then(|meta| meta.modified()).ok();
            *lock(shared) = Settled { document: mine, written, edited };
        }
        Ok(changed)
    }

    pub(super) fn settle(&self) -> Written {
        let result = self.write();
        (self.done)(&self.path, result.clone());
        let changed = result?;
        if let Some((legacy, moved)) = &self.releases {
            let mut held = lock(legacy);
            if held.as_ref() == Some(moved) {
                *held = None;
            }
        }
        if let Some(next) = &self.next {
            let _ = next.settle();
        }
        Ok(changed)
    }
}

pub(super) fn on_disk(path: &Path) -> Option<(Value, SystemTime)> {
    let modified = std::fs::metadata(path).and_then(|meta| meta.modified()).ok()?;
    let latest = serde_json::from_slice(&std::fs::read(path).ok()?).ok()?;
    Some((latest, modified))
}

type Reply = Box<dyn FnOnce(&Written) + Send>;
type Task = Box<dyn FnOnce() + Send>;
type Batch = (Job, Vec<Reply>);

enum Order {
    Write(Job, Option<Reply>),
    Run(Task),
    Call(u64),
    Drain(Sender<()>),
}

struct Call {
    id: u64,
    task: Option<Task>,
    queued: Instant,
}

#[derive(Default)]
struct Calls {
    issued: AtomicU64,
    queue: Mutex<VecDeque<Call>>,
    changed: Condvar,
    sending: Mutex<()>,
}

impl Calls {
    fn push(&self, task: Task) -> u64 {
        let id = self.issued.fetch_add(1, Ordering::Relaxed);
        lock(&self.queue).push_back(Call { id, task: Some(task), queued: Instant::now() });
        self.changed.notify_all();
        id
    }

    fn send_one(&self, id: u64) {
        let _turn = lock(&self.sending);
        let task = lock(&self.queue)
            .iter_mut()
            .find(|call| call.id == id)
            .and_then(|call| call.task.take());
        if let Some(task) = task {
            task();
            lock(&self.queue).retain(|call| call.id != id);
            self.changed.notify_all();
        }
    }

    fn release(&self, limit: Duration) {
        let started = Instant::now();
        let mut queue = lock(&self.queue);
        while let Some(front) = queue.front().filter(|front| front.queued <= started) {
            let since = if front.task.is_some() { front.queued } else { started };
            if let Some(left) = limit.checked_sub(since.elapsed()) {
                queue = self
                    .changed
                    .wait_timeout(queue, left)
                    .unwrap_or_else(PoisonError::into_inner)
                    .0;
                continue;
            }
            if front.task.is_none() {
                return;
            }
            let due = front.id;
            drop(queue);
            self.send_one(due);
            queue = lock(&self.queue);
        }
    }

    fn watch(&self, limit: Duration) {
        loop {
            let mut queue = lock(&self.queue);
            while queue.front().is_none_or(|call| call.task.is_none()) {
                queue = self.changed.wait(queue).unwrap_or_else(PoisonError::into_inner);
            }
            drop(queue);
            self.release(limit);
        }
    }
}

pub(crate) struct Saver {
    orders: Sender<Order>,
    outstanding: Arc<Mutex<usize>>,
    calls: Arc<Calls>,
}

impl Saver {
    pub(super) fn spawn() -> std::io::Result<Self> {
        Self::spawn_bounded(CALL_LIMIT)
    }

    pub(super) fn spawn_bounded(limit: Duration) -> std::io::Result<Self> {
        let (orders, inbox) = mpsc::channel();
        let outstanding = Arc::new(Mutex::new(0));
        let calls = Arc::new(Calls::default());
        let (done, due) = (Arc::clone(&outstanding), Arc::clone(&calls));
        std::thread::Builder::new().name(THREAD.into()).spawn(move || serve(inbox, &done, &due))?;
        let watched = Arc::clone(&calls);
        std::thread::Builder::new()
            .name(CALLS_THREAD.into())
            .spawn(move || watched.watch(limit))?;
        Ok(Self { orders, outstanding, calls })
    }

    fn queue(&self, job: Job) {
        self.send(Order::Write(job, None));
    }

    fn report(&self, job: Job, reply: Reply) {
        self.send(Order::Write(job, Some(reply)));
    }

    #[cfg(test)]
    fn wait(&self, job: Job) -> Written {
        let (reply, result) = mpsc::channel();
        self.report(job, Box::new(move |written| reply.send(written.clone()).unwrap()));
        result.recv().map_err(|err| format!("write lost: {err}"))?
    }

    fn run(&self, task: Task) {
        self.send(Order::Run(task));
    }

    fn rescue(&self, limit: Duration) {
        if INBOX.with(|inbox| inbox.get().is_none()) {
            self.drain_within(limit);
            return;
        }
        let jobs = unwritten();
        let (done, finished) = mpsc::channel();
        let spawned = std::thread::Builder::new().name(PANIC_THREAD.into()).spawn(move || {
            for job in jobs {
                let _ = job.settle();
            }
            let _ = done.send(());
        });
        if spawned.is_ok() {
            let _ = finished.recv_timeout(limit);
        }
    }

    fn after<R>(&self, task: impl FnOnce() -> R + Send + 'static) -> Option<R> {
        let mut outstanding = lock(&self.outstanding);
        if *outstanding == 0 {
            drop(outstanding);
            return Some(task());
        }
        let id = self.calls.push(Box::new(move || {
            task();
        }));
        self.push(&mut outstanding, Order::Call(id));
        None
    }

    pub(super) fn release(&self, limit: Duration) {
        self.calls.release(limit);
    }

    fn pending(&self) -> bool {
        *lock(&self.outstanding) > 0
    }

    pub(super) fn drain(&self) {
        let (done, finished) = mpsc::channel();
        self.send(Order::Drain(done));
        let _ = finished.recv();
    }

    fn drain_within(&self, limit: Duration) -> bool {
        let (done, finished) = mpsc::channel();
        self.send(Order::Drain(done));
        finished.recv_timeout(limit).is_ok()
    }

    fn send(&self, order: Order) {
        self.push(&mut lock(&self.outstanding), order);
    }

    fn push(&self, outstanding: &mut usize, order: Order) {
        match self.orders.send(order) {
            Ok(()) => *outstanding += 1,
            Err(SendError(order)) => run(vec![order], &self.calls),
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) enum Writer {
    Inline,
    Queued(&'static Saver),
}

impl Writer {
    pub(crate) fn shared() -> Self {
        SHARED
            .get_or_init(|| {
                Saver::spawn().inspect_err(|err| warn!("config: writer thread: {err}")).ok()
            })
            .as_ref()
            .map_or(Self::Inline, Self::Queued)
    }

    pub(super) fn queue(self, job: Job) {
        match self {
            Self::Inline => {
                let _ = job.settle();
            }
            Self::Queued(saver) => saver.queue(job),
        }
    }

    pub(super) fn report(self, job: Job, reply: impl FnOnce(&Written) + Send + 'static) {
        match self {
            Self::Inline => reply(&job.settle()),
            Self::Queued(saver) => saver.report(job, Box::new(reply)),
        }
    }

    pub(crate) fn run(self, task: impl FnOnce() + Send + 'static) {
        match self {
            Self::Inline => task(),
            Self::Queued(saver) => saver.run(Box::new(task)),
        }
    }

    pub(crate) fn save_on_panic(self) {
        let Self::Queued(saver) = self else { return };
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |panic| {
            saver.rescue(PANIC_LIMIT);
            previous(panic);
        }));
    }

    pub(super) fn pending(self) -> bool {
        matches!(self, Self::Queued(saver) if saver.pending())
    }

    pub(crate) fn drain(self) {
        if let Self::Queued(saver) = self {
            saver.drain();
        }
    }

    pub(crate) fn after<R>(self, task: impl FnOnce() -> R + Send + 'static) -> Option<R> {
        match self {
            Self::Inline => Some(task()),
            Self::Queued(saver) => saver.after(task),
        }
    }

    #[cfg(test)]
    pub(crate) fn spawned() -> Self {
        Self::Queued(Box::leak(Box::new(Saver::spawn().expect("saver"))))
    }

    #[cfg(test)]
    pub(crate) fn queue_value(self, path: &Path, document: &Value) {
        self.queue(Job::new(path, document.clone(), 0o600, |_, _| {}));
    }

    #[cfg(test)]
    pub(crate) fn settle(self) {
        self.drain();
    }
}

pub(crate) fn drain_saves_within(limit: Duration) -> bool {
    match SHARED.get() {
        Some(Some(saver)) => saver.drain_within(limit),
        _ => true,
    }
}

pub(crate) fn release_calls(limit: Duration) {
    if let Some(Some(saver)) = SHARED.get() {
        saver.release(limit);
    }
}

#[cfg(test)]
pub(crate) fn queue_shared(path: &Path, document: &Value) {
    Writer::shared().queue(Job::new(path, document.clone(), 0o600, |_, _| {}));
}

pub(super) fn lock<T>(shared: &Mutex<T>) -> MutexGuard<'_, T> {
    shared.lock().unwrap_or_else(PoisonError::into_inner)
}

fn serve(inbox: Receiver<Order>, outstanding: &Mutex<usize>, calls: &Calls) {
    INBOX.with(|own| {
        let inbox = own.get_or_init(|| inbox);
        while let Ok(first) = inbox.recv() {
            let orders: Vec<Order> = std::iter::once(first).chain(inbox.try_iter()).collect();
            let finished = orders.len();
            run(orders, calls);
            *lock(outstanding) -= finished;
        }
    });
}

fn unwritten() -> Vec<Job> {
    let interrupted = WRITING.take();
    let batches = UNWRITTEN.take().into_iter().map(|(job, _)| job);
    let sent: Vec<Order> =
        INBOX.with(|inbox| inbox.get().map_or_else(Vec::new, |inbox| inbox.try_iter().collect()));
    let sent = sent.into_iter().filter_map(|order| match order {
        Order::Write(job, _) => Some(job),
        _ => None,
    });
    batches.chain(sent).filter(|job| interrupted.as_ref() != Some(&job.path)).collect()
}

fn run(orders: Vec<Order>, calls: &Calls) {
    let mut jobs: Vec<Batch> = Vec::new();
    let mut drains = Vec::new();
    for order in orders {
        match order {
            Order::Write(mut job, reply) => {
                for (queued, _) in &mut jobs {
                    queued.refresh(&job);
                }
                let mut replies = Vec::new();
                if let Some(at) = jobs.iter().position(|(queued, _)| queued.path == job.path) {
                    let (mut earlier, waiting) = jobs.remove(at);
                    job.adopt(&mut earlier);
                    replies = waiting;
                }
                replies.extend(reply);
                jobs.push((job, replies));
            }
            Order::Run(task) => {
                flush(std::mem::take(&mut jobs));
                task();
            }
            Order::Call(id) => {
                flush(std::mem::take(&mut jobs));
                calls.send_one(id);
            }
            Order::Drain(done) => drains.push(done),
        }
    }
    flush(jobs);
    for done in drains {
        let _ = done.send(());
    }
}

fn flush(jobs: Vec<Batch>) {
    UNWRITTEN.with_borrow_mut(|unwritten| unwritten.extend(jobs));
    while let Some((job, replies)) = UNWRITTEN.with_borrow_mut(VecDeque::pop_front) {
        WRITING.set(Some(job.path.clone()));
        let written = job.settle();
        WRITING.set(None);
        for reply in replies {
            reply(&written);
        }
    }
}

#[cfg(all(test, unix))]
mod tests;
