#[cfg(test)]
pub mod fake_authorization_server;

#[cfg(test)]
pub(crate) use fake_authorization_server::FakeAuthorizationServer;

pub trait AuthorizationServer: Send + Sync {
    fn issuer(&self) -> String;
    fn protected_resource(&self) -> String;

    fn protects(&self, resource: Option<&str>) -> bool {
        resource.is_none_or(|resource| resource.trim_end_matches('/') == self.protected_resource())
    }
}
