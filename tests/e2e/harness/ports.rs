//! Loopback ports for the servers of one test process: the standby relays,
//! the Worker and the feed servers. A relay that stops keeps its port to
//! start again on it, and a request to it meanwhile must be refused (a
//! network that is down). The OS can name a port that was just freed to the
//! next bind to port 0, so another test's relay could start on a stopped
//! relay's port and answer for it: in CI one answered a create with
//! `relay/unauthorized` (a create secret of its own) where none should have
//! answered. So a server holds its port from its start until it is dropped,
//! stopped or not, and no other server of the process is given a port that
//! one holds. Included by `tests/e2e/harness/mod.rs` and, by `#[path]`, by
//! `tests/desktop/standby.rs`.

use std::net::TcpListener;
use std::sync::{Mutex, MutexGuard, PoisonError};

/// The ports the servers of this process hold, running or stopped.
static HELD: Mutex<Vec<u16>> = Mutex::new(Vec::new());

fn held() -> MutexGuard<'static, Vec<u16>> {
    HELD.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A loopback port one server holds; other servers may have it once this is
/// dropped.
#[derive(Debug)]
pub struct Port(u16);

impl Port {
    pub fn number(&self) -> u16 {
        self.0
    }

    /// `port`, held, unless a server of this process holds it already.
    pub fn claim(port: u16) -> Option<Port> {
        let mut held = held();
        if held.contains(&port) {
            return None;
        }
        held.push(port);
        Some(Port(port))
    }
}

impl Drop for Port {
    fn drop(&mut self) {
        held().retain(|p| *p != self.0);
    }
}

/// The port the OS names for a bind to port 0 on loopback, free again when
/// this returns.
fn named_by_the_os() -> u16 {
    TcpListener::bind("127.0.0.1:0").expect("a loopback port").local_addr().expect("its address").port()
}

/// A loopback port the OS names, held: the port is free when this returns,
/// for the server to listen on.
pub fn reserve() -> Port {
    reserve_from(named_by_the_os)
}

/// [`reserve`] with the OS's choice given by `name`: a port a server of
/// this process holds is passed over.
pub fn reserve_from(mut name: impl FnMut() -> u16) -> Port {
    for _ in 0..1000 {
        if let Some(port) = Port::claim(name()) {
            return port;
        }
    }
    panic!("every loopback port the OS named was held by a server of this process");
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The OS names a stopped relay's port to the next server (as in CI):
    /// it is passed over, and that server gets a port of its own.
    #[test]
    fn a_held_port_is_not_given_to_another_server() {
        let stopped = reserve();
        let mut first = Some(stopped.number());
        let other = reserve_from(|| first.take().unwrap_or_else(named_by_the_os));
        assert!(first.is_none(), "the OS was asked");
        assert_ne!(other.number(), stopped.number(), "a port a server holds");
        assert!(Port::claim(stopped.number()).is_none(), "still held");
        assert!(Port::claim(other.number()).is_none(), "held as well");
    }

    /// A server's port is free for others once the server is dropped.
    #[test]
    fn a_dropped_port_is_free_again() {
        let number = reserve().number();
        assert!(Port::claim(number).is_some(), "free once dropped");
    }
}
