use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

const RUNTIME_DIR: &str = "XDG_RUNTIME_DIR";

static NEXT: AtomicU64 = AtomicU64::new(1);

pub struct Kind {
    pub name: &'static str,
    pub ext: &'static str,
}

#[derive(Debug)]
pub struct RuntimeFile {
    path: PathBuf,
    id: u64,
}

impl RuntimeFile {
    pub fn claim(dir: &Path, kind: &Kind) -> Self {
        sweep(dir, kind);
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = dir.join(format!("{}-{}-{id}.{}", kind.name, std::process::id(), kind.ext));
        Self { path, id }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn id(&self) -> u64 {
        self.id
    }
}

impl Drop for RuntimeFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

pub fn directory() -> Option<PathBuf> {
    std::env::var_os(RUNTIME_DIR).map(PathBuf::from).filter(|dir| dir.is_absolute())
}

fn sweep(dir: &Path, kind: &Kind) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    let prefix = format!("{}-", kind.name);
    let suffix = format!(".{}", kind.ext);
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(pid) = name
            .to_str()
            .and_then(|name| name.strip_prefix(&prefix)?.strip_suffix(&suffix))
            .and_then(|rest| rest.split('-').next()?.parse::<libc::pid_t>().ok())
        else {
            continue;
        };
        if gone(pid) {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

fn gone(pid: libc::pid_t) -> bool {
    pid > 0
        && unsafe { libc::kill(pid, 0) } < 0
        && io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH)
}
