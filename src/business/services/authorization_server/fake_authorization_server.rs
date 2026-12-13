#![cfg(test)]

use super::AuthorizationServer;

pub(crate) const FAKE_ISSUER: &str = "https://dentest.test";

#[derive(Default)]
pub(crate) struct FakeAuthorizationServer;

impl AuthorizationServer for FakeAuthorizationServer {
    fn issuer(&self) -> String {
        FAKE_ISSUER.to_owned()
    }

    fn protected_resource(&self) -> String {
        format!("{FAKE_ISSUER}/mcp")
    }
}
