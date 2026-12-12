#[cfg(test)]
pub mod fake_password_encoder;

use crate::business::error::PasswordEncoderError;

#[cfg(test)]
pub(crate) use fake_password_encoder::FakePasswordEncoder;

pub type PasswordEncoderResult<T> = Result<T, PasswordEncoderError>;

pub trait PasswordEncoder: Send + Sync {
    fn encode(&self, password: &str) -> PasswordEncoderResult<String>;
}
