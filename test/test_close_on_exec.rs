use amio::udp::UdpSocket;
use amio::unix::{pipe, UnixListener, UnixStream};
use libc;
use localhost;
use std::os::unix::io::AsRawFd;
use tempdir::TempDir;

fn assert_close_on_exec<T: AsRawFd>(io: &T) {
    let flags = unsafe { libc::fcntl(io.as_raw_fd(), libc::F_GETFD) };
    assert!(flags >= 0, "fcntl failed");
    assert_eq!(flags & libc::FD_CLOEXEC, libc::FD_CLOEXEC);
}

#[test]
pub fn test_udp_socket_is_close_on_exec() {
    let socket = UdpSocket::bound(&localhost()).unwrap();
    assert_close_on_exec(&socket);
    assert_close_on_exec(&socket.try_clone().unwrap());
}

#[test]
pub fn test_unix_sockets_are_close_on_exec() {
    let dir = TempDir::new("amio").unwrap();
    let path = dir.path().join("sock");

    let listener = UnixListener::bind(&path).unwrap();
    assert_close_on_exec(&listener);
    assert_close_on_exec(&listener.try_clone().unwrap());

    let client = UnixStream::connect(&path).unwrap();
    assert_close_on_exec(&client);

    let accepted = loop {
        if let Some(stream) = listener.accept().unwrap() {
            break stream;
        }
    };
    assert_close_on_exec(&accepted);
}

#[test]
pub fn test_pipe_is_close_on_exec() {
    let (reader, writer) = pipe().unwrap();
    assert_close_on_exec(&reader);
    assert_close_on_exec(&writer);
}
