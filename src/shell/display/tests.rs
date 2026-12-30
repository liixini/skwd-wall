use std::io::{ErrorKind, Read, Write};
use std::os::unix::net::{SocketAddr, UnixListener, UnixStream};
use std::path::Path;
use std::time::Duration;

use super::{cut_off, is_display};

const UNHEARD: Duration = Duration::from_millis(100);

#[test]
fn reader_hears_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("display");
    let listener = UnixListener::bind(&path).unwrap();
    let mut client = UnixStream::connect(&path).unwrap();
    let mut second = client.try_clone().unwrap();
    let (mut server, _) = listener.accept().unwrap();
    client.set_read_timeout(Some(UNHEARD)).unwrap();

    let cut = cut_off(|peer| peer.as_pathname() == Some(path.as_path())).unwrap();

    assert_eq!(cut, 2, "both handles");
    assert_eq!(server.read(&mut [0]).unwrap(), 0, "server sees leave");
    drop(server);
    for reader in [&mut client, &mut second] {
        let heard = reader.read(&mut [0]).map_err(|err| err.kind());
        assert_eq!(heard, Err(ErrorKind::WouldBlock));
        reader.write_all(b"late").unwrap();
    }
}

#[test]
fn display_sockets_match() {
    let wayland = Path::new("/run/user/1000/wayland-1");
    for (path, display) in [
        ("/run/user/1000/wayland-1", true),
        ("/run/user/1000//wayland-1", true),
        ("/run/user/1000/wayland-2", false),
        ("/run/user/1000/skwd-wall-v2/wall.sock", false),
        ("/run/user/1000/bus", false),
        ("/run/.X11-unix/X0", false),
    ] {
        let named = SocketAddr::from_pathname(path).unwrap();
        assert_eq!(is_display(&named, wayland), display, "{path}");
    }
}
