use crate::business::{
    EntityBuilder,
    entities::assistant::AssistantBuilder,
    error::InvalidAssistantMetadataError,
    services::{AssistantMetadataDocuments, assistant_metadata_documents::MetadataFuture},
};
use reqwest::{Client, redirect::Policy};
use serde::Deserialize;
use std::{net::IpAddr, time::Duration};
use url::{Host, Url};

const TIMEOUT: Duration = Duration::from_secs(5);
const MAXIMUM_SIZE: usize = 16 * 1024;
const PUBLIC_CLIENT_AUTHENTICATION: &str = "none";

pub struct HttpAssistantMetadataDocuments {
    client: Option<Client>,
}

impl HttpAssistantMetadataDocuments {
    pub fn new() -> Self {
        Self {
            client: Client::builder()
                .redirect(Policy::none())
                .timeout(TIMEOUT)
                .build()
                .ok(),
        }
    }

    async fn document_at(
        &self,
        address: &str,
    ) -> Result<MetadataDocument, InvalidAssistantMetadataError> {
        let client = self.client.as_ref().ok_or(InvalidAssistantMetadataError)?;
        let response = client
            .get(public_address(address)?)
            .send()
            .await
            .map_err(|_| InvalidAssistantMetadataError)?
            .error_for_status()
            .map_err(|_| InvalidAssistantMetadataError)?;
        let body = response
            .bytes()
            .await
            .map_err(|_| InvalidAssistantMetadataError)?;
        if body.len() > MAXIMUM_SIZE {
            return Err(InvalidAssistantMetadataError);
        }

        serde_json::from_slice(&body).map_err(|_| InvalidAssistantMetadataError)
    }
}

impl Default for HttpAssistantMetadataDocuments {
    fn default() -> Self {
        Self::new()
    }
}

impl AssistantMetadataDocuments for HttpAssistantMetadataDocuments {
    fn fetch<'a>(&'a self, address: &'a str) -> MetadataFuture<'a> {
        Box::pin(async move {
            let document = self.document_at(address).await?;
            let is_public = document
                .token_endpoint_auth_method
                .as_deref()
                .is_none_or(|method| method == PUBLIC_CLIENT_AUTHENTICATION);
            if document.client_id != address || document.client_name.trim().is_empty() || !is_public
            {
                return Err(InvalidAssistantMetadataError);
            }

            Ok(AssistantBuilder::init()
                .identified_by(document.client_id)
                .with_name(document.client_name)
                .with_redirect_uris(document.redirect_uris)
                .build())
        })
    }
}

#[derive(Deserialize)]
struct MetadataDocument {
    client_id: String,
    client_name: String,
    redirect_uris: Vec<String>,
    token_endpoint_auth_method: Option<String>,
}

fn public_address(address: &str) -> Result<Url, InvalidAssistantMetadataError> {
    let url = Url::parse(address).map_err(|_| InvalidAssistantMetadataError)?;
    let is_public = match url.host() {
        Some(Host::Domain(domain)) => domain != "localhost" && !domain.ends_with(".localhost"),
        Some(Host::Ipv4(address)) => is_public_ip(IpAddr::V4(address)),
        Some(Host::Ipv6(address)) => is_public_ip(IpAddr::V6(address)),
        None => false,
    };
    if url.scheme() != "https" || url.path().len() <= 1 || !is_public {
        return Err(InvalidAssistantMetadataError);
    }

    Ok(url)
}

fn is_public_ip(address: IpAddr) -> bool {
    match address {
        IpAddr::V4(address) => {
            !(address.is_private()
                || address.is_loopback()
                || address.is_link_local()
                || address.is_unspecified()
                || address.is_broadcast())
        }
        IpAddr::V6(address) => !(address.is_loopback() || address.is_unspecified()),
    }
}
