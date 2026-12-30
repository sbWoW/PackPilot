use anyhow::Result;
use std::cell::RefCell;
use zeroize::Zeroizing;

// App is already serialized by its mutex. Keep this value out of Config and View.
#[derive(Default)]
pub(super) struct DeviceAccess(RefCell<Option<(String, Zeroizing<String>)>>);

pub(super) fn denied(error: &anyhow::Error) -> bool {
    error.root_cause().to_string() == "Server HTTP 401"
}

impl DeviceAccess {
    pub fn clear(&self) {
        self.0.take();
    }

    pub fn remember(&self, server: &str, token: Zeroizing<String>) {
        self.0.replace(Some((server.to_owned(), token)));
    }

    pub fn request<T>(&self, server: &str, send: impl FnOnce(&str) -> Result<T>) -> Result<T> {
        self.request_with(server, || Ok(super::entry(server)?.get_password()?), send)
    }

    fn request_with<T>(
        &self,
        server: &str,
        read: impl FnOnce() -> Result<String>,
        send: impl FnOnce(&str) -> Result<T>,
    ) -> Result<T> {
        let mut cache = self.0.borrow_mut();
        if cache.as_ref().is_none_or(|(scope, _)| scope != server) {
            *cache = None;
            *cache = Some((server.to_owned(), Zeroizing::new(read()?)));
        }
        let result = send(&cache.as_ref().expect("loaded device access").1);
        // Never replay a failed request, including an upload. A later action can read a replacement.
        if result.as_ref().is_err_and(denied) {
            *cache = None;
        }
        result
    }
}

#[cfg(target_os = "linux")]
pub(super) fn check_store() -> Result<()> {
    use anyhow::Context;
    // Verify that a persistent store is usable before redeeming a one-time invitation.
    let probe = || -> Result<()> {
        let account = format!("preflight-{}", std::process::id());
        let open = || keyring::Entry::new("io.github.sbwow.packpilot.check", &account);
        open()?.set_password("check")?;
        let read = open()?.get_password();
        open()?.delete_credential()?;
        anyhow::ensure!(read? == "check", "Keyring check failed");
        Ok(())
    };
    probe().context("Secret Service unavailable")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn one_read_per_server_until_disconnect_or_revocation() -> Result<()> {
        let access = DeviceAccess::default();
        let reads = Cell::new(0);
        let read = || {
            reads.set(reads.get() + 1);
            Ok(format!("example-{}", reads.get()))
        };
        for _ in 0..4 {
            access.request_with("first", read, |v| {
                assert_eq!(v, "example-1");
                Ok(())
            })?;
        }
        assert!(access
            .request_with::<()>("first", read, |_| anyhow::bail!("offline"))
            .is_err());
        assert!(access
            .request_with::<()>("first", read, |_| anyhow::bail!("Server HTTP 401"))
            .is_err());
        assert_eq!(reads.get(), 1);
        access.request_with("first", read, |v| {
            assert_eq!(v, "example-2");
            Ok(())
        })?;
        access.request_with("second", read, |v| {
            assert_eq!(v, "example-3");
            Ok(())
        })?;
        access.clear();
        access.request_with("second", read, |_| Ok(()))?;
        assert_eq!(reads.get(), 4);
        access.remember("third", Zeroizing::new("activated".into()));
        access.request_with("third", read, |v| {
            assert_eq!(v, "activated");
            Ok(())
        })?;
        assert_eq!(reads.get(), 4);
        Ok(())
    }
}
