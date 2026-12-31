//! Prevent separate windows or reader advice from concurrently using the same provider slot.
//! Normal tab requests wait in the renderer before authorization. A second window must retry
//! explicitly because its approved request cannot be left waiting without live draft checks.
use std::{
    collections::HashSet,
    sync::{LazyLock, Mutex},
};

/// The process remembers only server identities, never payloads, paths or credentials.
static BUSY: LazyLock<Mutex<HashSet<(String, u16)>>> = LazyLock::new(Mutex::default);

/// RAII keeps the slot for the entire operation, including all retries and repairs.
pub(crate) struct ServerSlot((String, u16));

impl Drop for ServerSlot {
    fn drop(&mut self) {
        if let Ok(mut busy) = BUSY.lock() {
            busy.remove(&self.0);
        }
    }
}

/// Profiles may change model or API path without opening another server port.
pub(crate) fn reserve_server(destination: &str) -> Result<ServerSlot, String> {
    let url = reqwest::Url::parse(destination).map_err(|_| "invalid_destination")?;
    let port = url.port_or_known_default().ok_or("invalid_destination")?;
    let host = url.host_str().ok_or("invalid_destination")?.trim_end_matches('.');
    let key = if host == "localhost"
        || host == "[::1]"
        || host.parse::<std::net::Ipv4Addr>().is_ok_and(|address| address.is_loopback())
    {
        ("[loopback]".to_owned(), port)
    } else {
        (host.to_owned(), port)
    };
    let mut busy = BUSY.lock().map_err(|_| "Model server scheduling is unavailable.")?;
    if !busy.insert(key.clone()) {
        return Err(
            "Another operation is using this model server. Review and retry after it finishes."
                .into(),
        );
    }
    Ok(ServerSlot(key))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Same server under a different profile must wait, independent providers may proceed.
    #[test]
    fn alias_conflicts_end_on_release() {
        let active = reserve_server("http://localhost:42741/v1").unwrap();
        assert!(reserve_server("http://127.0.0.1:42741/other").is_err());
        assert!(reserve_server("http://[::1]:42741/").is_err());
        let other = reserve_server("http://localhost:42742/").unwrap();
        drop(active);
        let _next = reserve_server("http://127.0.0.1:42741/").unwrap();
        drop(other);
    }
}
