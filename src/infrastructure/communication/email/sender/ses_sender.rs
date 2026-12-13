use super::{Sender, SenderError, SenderFuture, SenderResult};
use crate::infrastructure::communication::email::Mail;
use aws_config::BehaviorVersion;
use aws_sdk_sesv2::{
    Client,
    types::{Body, Content, Destination, EmailContent, Message},
};
use aws_smithy_http_client::{
    Builder,
    tls::{Provider, rustls_provider::CryptoMode},
};

const CHARSET: &str = "UTF-8";
const FROM_EMAIL_ADDRESS: &str = "Dentest <noreply@dentest.tech>";

pub struct SesSender {
    from_email_address: String,
}

impl SesSender {
    pub fn new() -> Self {
        let _ = dotenvy::dotenv();

        Self {
            from_email_address: FROM_EMAIL_ADDRESS.to_owned(),
        }
    }

    fn destination(to: String) -> SenderResult<Destination> {
        let to = to.trim().to_owned();

        if to.is_empty() {
            return Err(SenderError::address("recipient address must not be empty"));
        }

        Ok(Destination::builder().to_addresses(to).build())
    }

    fn content(subject: String, plain: String) -> SenderResult<EmailContent> {
        let subject = Content::builder()
            .data(subject)
            .charset(CHARSET)
            .build()
            .map_err(SenderError::message)?;
        let text = Content::builder()
            .data(plain)
            .charset(CHARSET)
            .build()
            .map_err(SenderError::message)?;
        let body = Body::builder().text(text).build();
        let message = Message::builder().subject(subject).body(body).build();

        Ok(EmailContent::builder().simple(message).build())
    }
}

impl Sender for SesSender {
    fn send<'a>(&'a self, mail: &'a dyn Mail, to: String) -> SenderFuture<'a> {
        let subject = mail.subject();
        let plain = mail.plain();

        Box::pin(async move {
            let http_client = Builder::new()
                .tls_provider(Provider::Rustls(CryptoMode::Ring))
                .build_https();
            let config = aws_config::defaults(BehaviorVersion::latest())
                .http_client(http_client)
                .load()
                .await;
            let client = Client::new(&config);

            client
                .send_email()
                .from_email_address(self.from_email_address.clone())
                .destination(Self::destination(to)?)
                .content(Self::content(subject, plain)?)
                .send()
                .await
                .map(|_| ())
                .map_err(SenderError::transport)
        })
    }
}
