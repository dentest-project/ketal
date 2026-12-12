#[cfg(test)]
pub mod fake_password_decoder;

use crate::business::error::PasswordDecoderError;

#[cfg(test)]
pub(crate) use fake_password_decoder::FakePasswordDecoder;

pub type PasswordDecoderResult<T> = Result<T, PasswordDecoderError>;

pub trait PasswordDecoder: Send + Sync {
    fn matches(&self, password: &str, encoded_password: &str) -> PasswordDecoderResult<bool>;
}
