use std::io::{self, PipeReader, Read};
use std::os::fd::IntoRawFd;
use std::sync::Once;
use std::sync::atomic::{AtomicI32, Ordering};

const EXIT_SIGNALS: [libc::c_int; 3] = [libc::SIGTERM, libc::SIGINT, libc::SIGHUP];
const THREAD: &str = "skwd-signals";
const NO_PIPE: i32 = -1;
const NO_SIGNAL: i32 = 0;

static PIPE: AtomicI32 = AtomicI32::new(NO_PIPE);
static CAUGHT: AtomicI32 = AtomicI32::new(NO_SIGNAL);
static INSTALL: Once = Once::new();

pub fn save_before_signals() {
    INSTALL.call_once(|| {
        if let Err(error) = install() {
            log::warn!("signals: {error}, saves may be lost on exit");
        }
    });
}

fn install() -> Result<(), String> {
    let (reader, writer) = io::pipe().map_err(|error| format!("pipe failed: {error}"))?;
    std::thread::Builder::new()
        .name(String::from(THREAD))
        .spawn(move || listen(reader))
        .map_err(|error| format!("thread failed: {error}"))?;
    PIPE.store(writer.into_raw_fd(), Ordering::Release);
    let mut action = unsafe { std::mem::zeroed::<libc::sigaction>() };
    action.sa_sigaction = caught as extern "C" fn(libc::c_int) as libc::sighandler_t;
    action.sa_flags = libc::SA_RESTART;
    unsafe { libc::sigemptyset(&raw mut action.sa_mask) };
    for signal in EXIT_SIGNALS {
        if ignored(signal) {
            continue;
        }
        if unsafe { libc::sigaction(signal, &raw const action, std::ptr::null_mut()) } != 0 {
            return Err(format!("sigaction {signal} failed"));
        }
    }
    Ok(())
}

fn ignored(signal: libc::c_int) -> bool {
    let mut current = unsafe { std::mem::zeroed::<libc::sigaction>() };
    let read = unsafe { libc::sigaction(signal, std::ptr::null(), &raw mut current) };
    read == 0 && current.sa_sigaction == libc::SIG_IGN
}

extern "C" fn caught(signal: libc::c_int) {
    if CAUGHT.swap(signal, Ordering::AcqRel) != NO_SIGNAL {
        die(signal);
        return;
    }
    let byte = signal as u8;
    let errno = unsafe { *libc::__errno_location() };
    unsafe { libc::write(PIPE.load(Ordering::Acquire), (&raw const byte).cast(), 1) };
    unsafe { *libc::__errno_location() = errno };
}

fn received(reader: &mut impl Read) -> io::Result<libc::c_int> {
    let mut byte = [0];
    reader.read_exact(&mut byte)?;
    Ok(libc::c_int::from(byte[0]))
}

fn listen(mut reader: PipeReader) {
    let signal = match received(&mut reader) {
        Ok(signal) => signal,
        Err(error) => {
            log::warn!("signals: pipe closed: {error}");
            return;
        }
    };
    log::info!("signals: {signal} received, saving before exit");
    super::wind_down();
    die(signal);
}

pub fn obey_caught() {
    for signal in EXIT_SIGNALS {
        if !ignored(signal) {
            unsafe { libc::signal(signal, libc::SIG_DFL) };
        }
    }
    let signal = CAUGHT.load(Ordering::Acquire);
    if signal != NO_SIGNAL {
        log::info!("signals: {signal} caught, not restarting");
        die(signal);
    }
}

fn die(signal: libc::c_int) {
    unsafe {
        libc::signal(signal, libc::SIG_DFL);
        libc::raise(signal);
    }
}

#[cfg(test)]
mod tests;
