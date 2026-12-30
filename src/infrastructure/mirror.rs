use std::collections::HashMap;
use std::io;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::time::{Duration, Instant};

use paper_runtime::mirror::{AB24, AR24, Layout, Memory, Message, PACKET, XB24, XR24};

use super::runtime_file::{Kind, RuntimeFile};

const SOCKET: Kind = Kind { name: "skwd-wall-mirror", ext: "sock" };
const THREAD: &str = "mirror-feed";
const BACKLOG: i32 = 4;
const CONTROL: usize = 64;
const CHANNELS: usize = 4;
const RED: usize = 0;
const BLUE: usize = 2;
const ALPHA: usize = 3;

type Packet = ([u8; PACKET], Vec<OwnedFd>);

#[derive(Debug, Clone)]
pub struct Picture {
    pub size: [u32; 2],
    pub rgba: Vec<u8>,
    pub fourcc: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Miss {
    TimedOut,
    Unusable,
    Failed,
    Stopped,
}

pub struct Feed {
    socket: RuntimeFile,
    _stop: OwnedFd,
}

impl Feed {
    pub fn open(
        dir: &Path,
        wait: Duration,
        deliver: impl FnOnce(u64, Result<Picture, Miss>) + Send + 'static,
    ) -> io::Result<Self> {
        let socket = RuntimeFile::claim(dir, &SOCKET);
        let id = socket.id();
        let listener = listen(socket.path())?;
        let (stopped, stop) = pipe()?;
        let feed = Self { socket, _stop: stop };
        let deadline = Instant::now() + wait;
        std::thread::Builder::new().name(THREAD.into()).spawn(move || {
            let result = receive(&listener, &stopped, deadline);
            if result.as_ref().err() != Some(&Miss::Stopped) {
                deliver(id, result);
            }
        })?;
        Ok(feed)
    }

    pub fn path(&self) -> &Path {
        self.socket.path()
    }

    pub fn id(&self) -> u64 {
        self.socket.id()
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Gap {
    pub pixels: usize,
    pub largest: u8,
}

pub fn compare(picture: &Picture, size: [u32; 2], rgba: &[u8]) -> Gap {
    if picture.size != size || picture.rgba.len() != rgba.len() {
        return Gap { pixels: picture.rgba.len() / CHANNELS, largest: u8::MAX };
    }
    picture.rgba.chunks_exact(CHANNELS).zip(rgba.chunks_exact(CHANNELS)).fold(
        Gap { pixels: 0, largest: 0 },
        |gap, (mirrored, sharp)| {
            let largest = mirrored[..ALPHA]
                .iter()
                .zip(&sharp[..ALPHA])
                .fold(0, |most, (left, right)| most.max(left.abs_diff(*right)));
            Gap { pixels: gap.pixels + usize::from(largest > 0), largest: gap.largest.max(largest) }
        },
    )
}

fn listen(path: &Path) -> io::Result<OwnedFd> {
    let mut address: libc::sockaddr_un = unsafe { std::mem::zeroed() };
    let bytes = path.as_os_str().as_bytes();
    if bytes.len() >= address.sun_path.len() {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    address.sun_family = libc::AF_UNIX as libc::sa_family_t;
    for (target, byte) in address.sun_path.iter_mut().zip(bytes) {
        *target = *byte as libc::c_char;
    }
    let _ = std::fs::remove_file(path);
    let raw = unsafe { libc::socket(libc::AF_UNIX, libc::SOCK_SEQPACKET | libc::SOCK_CLOEXEC, 0) };
    if raw < 0 {
        return Err(io::Error::last_os_error());
    }
    let socket = unsafe { OwnedFd::from_raw_fd(raw) };
    let size = std::mem::size_of::<libc::sockaddr_un>() as libc::socklen_t;
    if unsafe { libc::bind(raw, std::ptr::from_ref(&address).cast(), size) } < 0 {
        return Err(io::Error::last_os_error());
    }
    if unsafe { libc::listen(raw, BACKLOG) } < 0 {
        let error = io::Error::last_os_error();
        let _ = std::fs::remove_file(path);
        return Err(error);
    }
    Ok(socket)
}

fn pipe() -> io::Result<(OwnedFd, OwnedFd)> {
    let mut ends = [0; 2];
    if unsafe { libc::pipe2(ends.as_mut_ptr(), libc::O_CLOEXEC) } < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(unsafe { (OwnedFd::from_raw_fd(ends[0]), OwnedFd::from_raw_fd(ends[1])) })
}

fn receive(listener: &OwnedFd, stopped: &OwnedFd, deadline: Instant) -> Result<Picture, Miss> {
    let mut buffers: HashMap<u8, (Layout, OwnedFd)> = HashMap::new();
    let mut peer: Option<OwnedFd> = None;
    loop {
        if !ready(peer.as_ref().unwrap_or(listener), stopped, deadline)? {
            continue;
        }
        let Some(conn) = peer.as_ref() else {
            peer = Some(accept(listener)?);
            continue;
        };
        let Some((bytes, fds)) = read(conn)? else {
            peer = None;
            buffers.clear();
            continue;
        };
        match Message::decode(&bytes) {
            Some(Message::Buffer { id, layout }) => {
                if let Some(fd) = fds.into_iter().next() {
                    buffers.insert(id, (layout, fd));
                }
            }
            Some(Message::Show { id, source }) => {
                if let Some((layout, fd)) = buffers.get(&id) {
                    return copy(fd, layout, source).ok_or(Miss::Unusable);
                }
            }
            Some(Message::Forget { id }) => {
                buffers.remove(&id);
            }
            Some(Message::Fail) => return Err(Miss::Unusable),
            Some(Message::Release { .. }) | None => {}
        }
    }
}

fn ready(fd: &OwnedFd, stopped: &OwnedFd, deadline: Instant) -> Result<bool, Miss> {
    let left = deadline.saturating_duration_since(Instant::now());
    if left.is_zero() {
        return Err(Miss::TimedOut);
    }
    let watch =
        |fd: &OwnedFd| libc::pollfd { fd: fd.as_raw_fd(), events: libc::POLLIN, revents: 0 };
    let mut polls = [watch(fd), watch(stopped)];
    let timeout = left.as_millis().clamp(1, i32::MAX as u128) as i32;
    match unsafe { libc::poll(polls.as_mut_ptr(), polls.len() as libc::nfds_t, timeout) } {
        0 => Ok(false),
        _ if polls[1].revents != 0 => Err(Miss::Stopped),
        count if count > 0 => Ok(true),
        _ if io::Error::last_os_error().kind() == io::ErrorKind::Interrupted => Ok(false),
        _ => Err(Miss::Failed),
    }
}

fn accept(listener: &OwnedFd) -> Result<OwnedFd, Miss> {
    let raw = unsafe {
        libc::accept4(
            listener.as_raw_fd(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            libc::SOCK_CLOEXEC,
        )
    };
    if raw < 0 {
        return Err(Miss::Failed);
    }
    Ok(unsafe { OwnedFd::from_raw_fd(raw) })
}

fn read(peer: &OwnedFd) -> Result<Option<Packet>, Miss> {
    let mut bytes = [0u8; PACKET];
    let mut control = [0usize; CONTROL / std::mem::size_of::<usize>()];
    let mut iov = libc::iovec { iov_base: bytes.as_mut_ptr().cast(), iov_len: PACKET };
    let mut msg: libc::msghdr = unsafe { std::mem::zeroed() };
    msg.msg_iov = &raw mut iov;
    msg.msg_iovlen = 1;
    msg.msg_control = control.as_mut_ptr().cast();
    msg.msg_controllen = CONTROL;
    let read = unsafe { libc::recvmsg(peer.as_raw_fd(), &raw mut msg, libc::MSG_CMSG_CLOEXEC) };
    if read < 0 {
        return Err(Miss::Failed);
    }
    let mut fds = Vec::new();
    let mut header = unsafe { libc::CMSG_FIRSTHDR(&raw const msg) };
    while !header.is_null() {
        let cmsg = unsafe { &*header };
        if cmsg.cmsg_level == libc::SOL_SOCKET && cmsg.cmsg_type == libc::SCM_RIGHTS {
            let data = unsafe { libc::CMSG_DATA(header) };
            let count = (cmsg.cmsg_len as usize - unsafe { libc::CMSG_LEN(0) } as usize)
                / std::mem::size_of::<RawFd>();
            for index in 0..count {
                let mut raw = [0u8; std::mem::size_of::<RawFd>()];
                unsafe {
                    std::ptr::copy_nonoverlapping(
                        data.add(index * raw.len()),
                        raw.as_mut_ptr(),
                        raw.len(),
                    );
                }
                fds.push(unsafe { OwnedFd::from_raw_fd(RawFd::from_ne_bytes(raw)) });
            }
        }
        header = unsafe { libc::CMSG_NXTHDR(&raw const msg, header) };
    }
    Ok((read > 0).then_some((bytes, fds)))
}

struct Mapping {
    base: *mut libc::c_void,
    len: usize,
}

impl Mapping {
    fn new(fd: &OwnedFd, len: usize) -> Option<Self> {
        let base = unsafe {
            libc::mmap(
                std::ptr::null_mut(),
                len,
                libc::PROT_READ,
                libc::MAP_SHARED,
                fd.as_raw_fd(),
                0,
            )
        };
        (base != libc::MAP_FAILED).then_some(Self { base, len })
    }

    fn bytes(&self) -> &[u8] {
        unsafe { std::slice::from_raw_parts(self.base.cast::<u8>(), self.len) }
    }
}

impl Drop for Mapping {
    fn drop(&mut self) {
        unsafe { libc::munmap(self.base, self.len) };
    }
}

fn file_len(fd: &OwnedFd) -> Option<usize> {
    let mut stat: libc::stat = unsafe { std::mem::zeroed() };
    (unsafe { libc::fstat(fd.as_raw_fd(), &raw mut stat) } == 0)
        .then(|| usize::try_from(stat.st_size).ok())
        .flatten()
}

fn copy(fd: &OwnedFd, layout: &Layout, source: [u32; 4]) -> Option<Picture> {
    if layout.memory != Memory::Shm || !matches!(layout.fourcc, AR24 | XR24 | AB24 | XB24) {
        return None;
    }
    let plane = layout.planes[0];
    let [x, y, w, h] = source.map(|side| side as usize);
    let (width, height, stride) =
        (layout.width as usize, layout.height as usize, plane.stride as usize);
    if w == 0 || h == 0 || x + w > width || y + h > height || stride < width * CHANNELS {
        return None;
    }
    let len = plane.offset as usize + stride * height;
    if file_len(fd)? < len {
        return None;
    }
    let mapping = Mapping::new(fd, len)?;
    let bytes = mapping.bytes();
    let swap = matches!(layout.fourcc, AR24 | XR24);
    let mut rgba = Vec::with_capacity(w * h * CHANNELS);
    for row in y..y + h {
        let start = plane.offset as usize + row * stride + x * CHANNELS;
        for pixel in bytes[start..start + w * CHANNELS].chunks_exact(CHANNELS) {
            let mut out: [u8; CHANNELS] = pixel.try_into().ok()?;
            if swap {
                out.swap(RED, BLUE);
            }
            out[ALPHA] = u8::MAX;
            rgba.extend_from_slice(&out);
        }
    }
    Some(Picture { size: [w as u32, h as u32], rgba, fourcc: layout.fourcc })
}

#[cfg(test)]
#[path = "mirror_tests.rs"]
pub(crate) mod tests;
