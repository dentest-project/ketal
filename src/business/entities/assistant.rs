pub mod assistant_builder;
pub mod assistant_gateway;
pub mod assistant_presenter;

#[cfg(test)]
mod assistant_test_stub;

pub use assistant_builder::AssistantBuilder;

use crate::business::error::InvalidRedirectUriError;
use url::Url;

const LOOPBACK_HOSTS: [&str; 3] = ["localhost", "127.0.0.1", "[::1]"];
const METADATA_DOCUMENT_SCHEME: &str = "https://";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Assistant {
    pub(super) id: String,
    pub(super) name: String,
    redirect_uris: Vec<String>,
}

impl Assistant {
    pub(crate) fn is_described_by_a_metadata_document(id: &str) -> bool {
        id.starts_with(METADATA_DOCUMENT_SCHEME)
    }

    pub(crate) fn ensure_redirect_uris_are_safe(&self) -> Result<(), InvalidRedirectUriError> {
        if self.redirect_uris.is_empty() || !self.redirect_uris.iter().all(|uri| is_safe(uri)) {
            return Err(InvalidRedirectUriError);
        }

        Ok(())
    }

    pub(crate) fn ensure_redirects_to(
        &self,
        redirect_uri: &str,
    ) -> Result<(), InvalidRedirectUriError> {
        if self.redirect_uris.iter().any(|uri| uri == redirect_uri) && is_safe(redirect_uri) {
            Ok(())
        } else {
            Err(InvalidRedirectUriError)
        }
    }
}

fn is_safe(uri: &str) -> bool {
    let Ok(uri) = Url::parse(uri) else {
        return false;
    };
    if uri.fragment().is_some() {
        return false;
    }

    match (uri.scheme(), uri.host_str()) {
        ("https", Some(_)) => true,
        ("http", Some(host)) => LOOPBACK_HOSTS.contains(&host),
        _ => false,
    }
}
