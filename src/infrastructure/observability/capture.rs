use std::cell::RefCell;

use log::{Level, LevelFilter, Log, Metadata, Record};

pub(crate) const FLUSHED: &str = "<flushed>";

thread_local! {
    static LINES: RefCell<Option<Vec<(Level, String)>>> = const { RefCell::new(None) };
}

struct Capture;

impl Log for Capture {
    fn enabled(&self, _metadata: &Metadata) -> bool {
        true
    }

    fn log(&self, record: &Record) {
        LINES.with_borrow_mut(|lines| {
            if let Some(lines) = lines {
                lines.push((record.level(), record.args().to_string()));
            }
        });
    }

    fn flush(&self) {
        LINES.with_borrow_mut(|lines| {
            if let Some(lines) = lines {
                lines.push((Level::Trace, FLUSHED.to_owned()));
            }
        });
    }
}

pub(crate) fn logged(run: impl FnOnce()) -> Vec<(Level, String)> {
    let _ = log::set_logger(&Capture);
    log::set_max_level(LevelFilter::Info);
    LINES.set(Some(Vec::new()));
    run();
    LINES.take().unwrap_or_default()
}
