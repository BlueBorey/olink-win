//! One running copy at a time (the phone ports can only be ours once).

use std::io::Write;

#[cfg(unix)]
pub type Listener = std::os::unix::net::UnixListener;

#[cfg(windows)]
pub type Listener = (std::net::TcpListener, String);

pub enum Instance {
    First(Option<Listener>),
    Other,
}

#[cfg(unix)]
pub fn claim(show: bool) -> Instance {
    use std::os::unix::net::{UnixListener, UnixStream};
    let Ok(path) = crate::ipc::socket_path() else { return Instance::First(None) };
    if let Ok(mut s) = UnixStream::connect(&path) {
        let _ = s.write_all(if show { b"show\n" } else { b"ping\n" });
        return Instance::Other;
    }
    let _ = std::fs::remove_file(&path);
    match UnixListener::bind(&path) {
        Ok(l) => Instance::First(Some(l)),
        Err(e) => {
            tracing::warn!("single-instance socket: {e}");
            Instance::First(None)
        }
    }
}

#[cfg(windows)]
pub fn claim(show: bool) -> Instance {
    if let Some((addr, token)) = crate::ipc::read_endpoint() {
        if let Ok(mut s) = std::net::TcpStream::connect_timeout(
            &addr,
            std::time::Duration::from_millis(500),
        ) {
            let cmd = if show { "show" } else { "ping" };
            let _ = writeln!(s, "{token} {cmd}");
            return Instance::Other;
        }
    }
    match std::net::TcpListener::bind("127.0.0.1:0") {
        Ok(l) => {
            let token = uuid::Uuid::new_v4().simple().to_string();
            if let Ok(addr) = l.local_addr() {
                let _ = crate::ipc::write_endpoint(addr.port(), &token);
            }
            Instance::First(Some((l, token)))
        }
        Err(e) => {
            tracing::warn!("single-instance tcp listener: {e}");
            Instance::First(None)
        }
    }
}
