use std::io;
use std::mem::ManuallyDrop;
use std::net::Shutdown;
use std::os::fd::{AsRawFd, FromRawFd, RawFd};
use std::os::unix::net::{SocketAddr, UnixStream};
use std::path::{Path, PathBuf};

const OPEN_FILES: &str = "/proc/self/fd";
const WAYLAND_DISPLAY: &str = "WAYLAND_DISPLAY";
const RUNTIME_DIR: &str = "XDG_RUNTIME_DIR";

pub fn close_display() {
    let wayland = wayland_socket();
    let closed = wayland.map_or(Ok(0), |wayland| cut_off(|peer| is_display(peer, &wayland)));
    match closed {
        Ok(0) => log::warn!("exit: no display connection found, window stays until exit"),
        Ok(_) => {}
        Err(err) => log::warn!("exit: cannot close the display, window stays until exit: {err}"),
    }
}

fn cut_off(wanted: impl Fn(&SocketAddr) -> bool) -> io::Result<usize> {
    let (silent, far) = UnixStream::pair()?;
    silent.set_nonblocking(true)?;
    let mut cut = 0;
    for file in open_files() {
        let socket = borrowed(file);
        if socket.peer_addr().is_ok_and(|peer| wanted(&peer)) {
            silence(&socket, file, &silent)?;
            cut += 1;
        }
    }
    std::mem::forget(far);
    Ok(cut)
}

fn silence(socket: &UnixStream, file: RawFd, silent: &UnixStream) -> io::Result<()> {
    let server = socket.try_clone()?;
    if unsafe { libc::dup3(silent.as_raw_fd(), file, libc::O_CLOEXEC) } < 0 {
        return Err(io::Error::last_os_error());
    }
    server.shutdown(Shutdown::Both)
}

fn borrowed(file: RawFd) -> ManuallyDrop<UnixStream> {
    ManuallyDrop::new(unsafe { UnixStream::from_raw_fd(file) })
}

fn open_files() -> Vec<RawFd> {
    let Ok(files) = std::fs::read_dir(OPEN_FILES) else { return Vec::new() };
    files.flatten().filter_map(|file| file.file_name().to_str()?.parse().ok()).collect()
}

fn wayland_socket() -> Option<PathBuf> {
    let display = std::env::var_os(WAYLAND_DISPLAY)?;
    Some(PathBuf::from(std::env::var_os(RUNTIME_DIR).unwrap_or_default()).join(display))
}

fn is_display(peer: &SocketAddr, wayland: &Path) -> bool {
    peer.as_pathname() == Some(wayland)
}

#[cfg(test)]
mod tests;
