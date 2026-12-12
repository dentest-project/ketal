#![cfg(test)]

use super::{PasswordEncoder, PasswordEncoderResult};

#[derive(Default)]
pub(crate) struct FakePasswordEncoder;

impl FakePasswordEncoder {
    pub(crate) fn encoded(password: &str) -> String {
        format!("encoded {password}")
    }
}

impl PasswordEncoder for FakePasswordEncoder {
    fn encode(&self, password: &str) -> PasswordEncoderResult<String> {
        Ok(Self::encoded(password))
    }
}
