// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use std::io::{self, Read, Write};
use std::net::{Ipv4Addr, Shutdown, SocketAddr, SocketAddrV4, TcpListener, TcpStream};
#[cfg(target_os = "linux")]
use std::os::unix::fs::PermissionsExt;
#[cfg(target_os = "linux")]
use std::os::unix::net::{UnixListener, UnixStream};
#[cfg(target_os = "linux")]
use std::path::Path;
use std::time::Duration;

#[cfg(target_os = "linux")]
pub(crate) const ISOLATED_SOCKET: &str = "/run/kasanagi/session";

pub(super) struct Binding {
    pub(super) listener: Listener,
    pub(super) destination: Destination,
    #[cfg(target_os = "linux")]
    pub(super) lease: Option<SocketLease>,
}

impl Binding {
    pub(super) fn loopback() -> io::Result<Self> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
        listener.set_nonblocking(true)?;
        Ok(Self {
            destination: Destination::Loopback(listener.local_addr()?.port()),
            listener: Listener::Loopback(listener),
            #[cfg(target_os = "linux")]
            lease: None,
        })
    }

    #[cfg(target_os = "linux")]
    pub(super) fn isolated() -> io::Result<Self> {
        let directory = tempfile::Builder::new()
            .prefix("ksg-")
            .permissions(std::fs::Permissions::from_mode(0o700))
            .tempdir_in("/tmp")?;
        let socket = directory.path().join("session");
        let listener = UnixListener::bind(&socket)?;
        std::fs::set_permissions(&socket, std::fs::Permissions::from_mode(0o600))?;
        listener.set_nonblocking(true)?;
        Ok(Self {
            destination: Destination::Isolated,
            listener: Listener::Isolated(listener),
            lease: Some(SocketLease {
                _directory: directory,
                socket,
            }),
        })
    }

    #[cfg(not(target_os = "linux"))]
    pub(super) fn isolated() -> io::Result<Self> {
        Err(unsupported())
    }
}

#[cfg(target_os = "linux")]
pub(super) struct SocketLease {
    _directory: tempfile::TempDir,
    socket: std::path::PathBuf,
}

#[cfg(target_os = "linux")]
impl SocketLease {
    pub(super) fn socket(&self) -> &Path {
        &self.socket
    }
}

#[derive(Clone, Copy)]
pub(super) enum Destination {
    Loopback(u16),
    Isolated,
}

impl Destination {
    pub(super) fn connect(self, timeout: Duration) -> io::Result<Socket> {
        match self {
            Self::Loopback(port) => {
                let address = SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::LOCALHOST, port));
                TcpStream::connect_timeout(&address, timeout).map(Socket::Loopback)
            }
            Self::Isolated => connect_isolated(timeout),
        }
    }
}

#[cfg(target_os = "linux")]
fn connect_isolated(timeout: Duration) -> io::Result<Socket> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let stream = runtime
        .block_on(async {
            tokio::time::timeout(timeout, tokio::net::UnixStream::connect(ISOLATED_SOCKET)).await
        })
        .map_err(|_| io::Error::from(io::ErrorKind::TimedOut))??;
    stream.into_std().map(Socket::Isolated)
}

#[cfg(not(target_os = "linux"))]
fn connect_isolated(_timeout: Duration) -> io::Result<Socket> {
    Err(unsupported())
}

#[cfg(not(target_os = "linux"))]
fn unsupported() -> io::Error {
    io::Error::new(
        io::ErrorKind::Unsupported,
        "Agent launch requires verified operating-system isolation",
    )
}

pub(super) enum Listener {
    Loopback(TcpListener),
    #[cfg(target_os = "linux")]
    Isolated(UnixListener),
}

impl Listener {
    pub(super) fn accept(&self) -> io::Result<Socket> {
        match self {
            Self::Loopback(listener) => {
                let (stream, peer) = listener.accept()?;
                if !peer.ip().is_loopback() {
                    return Err(io::Error::from(io::ErrorKind::PermissionDenied));
                }
                Ok(Socket::Loopback(stream))
            }
            #[cfg(target_os = "linux")]
            Self::Isolated(listener) => {
                let (stream, _) = listener.accept()?;
                Ok(Socket::Isolated(stream))
            }
        }
    }
}

pub(super) enum Socket {
    Loopback(TcpStream),
    #[cfg(target_os = "linux")]
    Isolated(UnixStream),
}

impl Socket {
    pub(super) fn configure(&self) -> io::Result<()> {
        match self {
            Self::Loopback(stream) => {
                stream.set_nonblocking(false)?;
                stream.set_nodelay(true)
            }
            #[cfg(target_os = "linux")]
            Self::Isolated(stream) => stream.set_nonblocking(false),
        }
    }

    pub(super) fn try_clone(&self) -> io::Result<Self> {
        match self {
            Self::Loopback(stream) => stream.try_clone().map(Self::Loopback),
            #[cfg(target_os = "linux")]
            Self::Isolated(stream) => stream.try_clone().map(Self::Isolated),
        }
    }

    pub(super) fn shutdown(&self) -> io::Result<()> {
        match self {
            Self::Loopback(stream) => stream.shutdown(Shutdown::Both),
            #[cfg(target_os = "linux")]
            Self::Isolated(stream) => stream.shutdown(Shutdown::Both),
        }
    }

    pub(super) fn read_timeout(&self, duration: Duration) -> io::Result<()> {
        match self {
            Self::Loopback(stream) => stream.set_read_timeout(Some(duration)),
            #[cfg(target_os = "linux")]
            Self::Isolated(stream) => stream.set_read_timeout(Some(duration)),
        }
    }

    pub(super) fn write_timeout(&self, duration: Duration) -> io::Result<()> {
        match self {
            Self::Loopback(stream) => stream.set_write_timeout(Some(duration)),
            #[cfg(target_os = "linux")]
            Self::Isolated(stream) => stream.set_write_timeout(Some(duration)),
        }
    }
}

impl Read for Socket {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        match self {
            Self::Loopback(stream) => stream.read(buffer),
            #[cfg(target_os = "linux")]
            Self::Isolated(stream) => stream.read(buffer),
        }
    }
}

impl Write for Socket {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        match self {
            Self::Loopback(stream) => stream.write(buffer),
            #[cfg(target_os = "linux")]
            Self::Isolated(stream) => stream.write(buffer),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
