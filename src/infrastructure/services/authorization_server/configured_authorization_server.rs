use crate::{business::services::AuthorizationServer, infrastructure::config::mcp_public_url};

const PROTECTED_RESOURCE_PATH: &str = "/mcp";

pub struct ConfiguredAuthorizationServer {
    issuer: String,
}

impl ConfiguredAuthorizationServer {
    pub fn new() -> Self {
        Self {
            issuer: mcp_public_url(),
        }
    }
}

impl Default for ConfiguredAuthorizationServer {
    fn default() -> Self {
        Self::new()
    }
}

impl AuthorizationServer for ConfiguredAuthorizationServer {
    fn issuer(&self) -> String {
        self.issuer.clone()
    }

    fn protected_resource(&self) -> String {
        format!("{}{PROTECTED_RESOURCE_PATH}", self.issuer)
    }
}
