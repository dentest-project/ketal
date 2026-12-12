#![cfg(test)]

use super::{PasswordDecoder, PasswordDecoderResult};
use crate::business::services::password_encoder::FakePasswordEncoder;

#[derive(Default)]
pub(crate) struct FakePasswordDecoder;

impl PasswordDecoder for FakePasswordDecoder {
    fn matches(&self, password: &str, encoded_password: &str) -> PasswordDecoderResult<bool> {
        Ok(FakePasswordEncoder::encoded(password) == encoded_password)
    }
}
