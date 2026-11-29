//! Android's validated network state. Desktop keeps its existing request behaviour.

use std::sync::atomic::{AtomicBool, Ordering};

static ONLINE: AtomicBool = AtomicBool::new(true);

pub fn online() -> bool {
    ONLINE.load(Ordering::Relaxed)
}

#[cfg(target_os = "android")]
pub fn set_online(online: bool) {
    ONLINE.store(online, Ordering::Relaxed);
}

/// Only transport errors are expected offline. Disk, decoding and authentication
/// errors must still be reported rather than silently hidden.
pub fn transport_error(error: &anyhow::Error) -> bool {
    error.chain().any(|e| {
        e.downcast_ref::<reqwest::Error>().is_some_and(|e| e.is_connect() || e.is_timeout())
            || e.downcast_ref::<std::io::Error>().is_some_and(|e| matches!(
                e.kind(),
                std::io::ErrorKind::NotConnected
                    | std::io::ErrorKind::NetworkDown
                    | std::io::ErrorKind::NetworkUnreachable
                    | std::io::ErrorKind::HostUnreachable
                    | std::io::ErrorKind::ConnectionRefused
                    | std::io::ErrorKind::ConnectionReset
                    | std::io::ErrorKind::ConnectionAborted
                    | std::io::ErrorKind::TimedOut
            ))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn network_failures_are_not_confused_with_local_errors() {
        let error = |kind| anyhow::Error::new(std::io::Error::from(kind)).context("request failed");
        assert!(transport_error(&error(std::io::ErrorKind::NotConnected)));
        assert!(transport_error(&error(std::io::ErrorKind::NetworkUnreachable)));
        assert!(!transport_error(&error(std::io::ErrorKind::PermissionDenied)));
        assert!(!transport_error(&error(std::io::ErrorKind::StorageFull)));
        assert!(!transport_error(&anyhow::anyhow!("Your sign-in expired")));
    }
}
