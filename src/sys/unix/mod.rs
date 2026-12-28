#[cfg(any(target_os = "linux", target_os = "android"))]
mod epoll;

#[cfg(any(target_os = "linux", target_os = "android"))]
pub use self::epoll::{Events, Selector};

#[cfg(any(target_os = "macos", target_os = "ios", target_os = "freebsd",
    target_os = "dragonfly", target_os = "netbsd",))]
mod kqueue;

#[cfg(any(target_os = "macos", target_os = "ios", target_os = "freebsd",
    target_os = "dragonfly", target_os = "netbsd",))]
pub use self::kqueue::{Events, Selector};

mod awakener;
mod eventedfd;
mod io;
mod net;
mod socket;
mod tcp;
mod udp;
mod uds;

pub use self::awakener::Awakener;
pub use self::eventedfd::EventedFd;
pub use self::io::Io;
pub use self::socket::Socket;
pub use self::tcp::{TcpStream, TcpListener};
pub use self::udp::UdpSocket;
pub use self::uds::UnixSocket;

use std::os::unix::io::RawFd;

pub fn pipe() -> ::io::Result<(Io, Io)> {
    // Create pipe without flags
    let (rd, wr) = nix::pipe().map_err(from_nix_error)?;

    // Set FD_CLOEXEC and O_NONBLOCK manually
    for &fd in &[rd, wr] {
        let flags = nix::OFlag::from_bits_truncate(nix::fcntl(fd, nix::FcntlArg::F_GETFL).map_err(from_nix_error)?);
        nix::fcntl(fd, nix::FcntlArg::F_SETFL(flags | nix::OFlag::O_NONBLOCK)).map_err(from_nix_error)?;
        set_cloexec(fd)?;
    }

    Ok((Io::from_raw_fd(rd), Io::from_raw_fd(wr)))
}

pub fn set_cloexec(fd: RawFd) -> ::io::Result<()> {
    nix::fcntl(fd, nix::FcntlArg::F_SETFD(nix::FdFlag::FD_CLOEXEC))
        .map(|_| ())
        .map_err(from_nix_error)
}

pub fn from_nix_error(err: ::nix::Error) -> ::io::Error {
    match err {
        nix::Error::EINVAL
        | nix::Error::EAGAIN
        | nix::Error::EINTR
        | nix::Error::EIO
        | nix::Error::ECONNRESET
        | nix::Error::EADDRINUSE
        | nix::Error::EADDRNOTAVAIL
        | nix::Error::EPIPE
        | nix::Error::ETIMEDOUT
        | nix::Error::EINPROGRESS
        | nix::Error::ECONNREFUSED
        | nix::Error::ENOENT => std::io::Error::from_raw_os_error(err as i32),
        _ => std::io::Error::new(std::io::ErrorKind::Other, err),
    }
}

mod nix {
    pub use nix::{cmsg_space, Error};
    pub use nix::libc::{c_int, linger};
    pub use nix::fcntl::{fcntl, FcntlArg, FdFlag, OFlag};
    pub use nix::sys::socket::MsgFlags;
    pub use nix::errno::Errno;
    pub use nix::sys::socket::{
        sockopt,
        AddressFamily,
        SockAddr,
        SockFlag,
        SockType,
        InetAddr,
        IpMembershipRequest,
        Ipv6MembershipRequest,
        Ipv4Addr,
        Ipv6Addr,
        ControlMessage,
        ControlMessageOwned,
        accept,
        bind,
        connect,
        getsockname,
        getsockopt,
        listen,
        recvfrom,
        recvmsg,
        sendto,
        sendmsg,
        setsockopt,
        socket,
    };
    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    pub use nix::sys::socket::accept4;
    pub use nix::sys::time::TimeVal;
    pub use nix::sys::uio::IoVec;
    pub use nix::unistd::pipe;
}
