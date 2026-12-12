use crate::business::services::{PasswordDecoder, PasswordDecoderResult};
use std::sync::Arc;

pub struct MultiplePasswordDecoder {
    decoders: Vec<Arc<dyn PasswordDecoder>>,
}

impl MultiplePasswordDecoder {
    pub fn new(decoders: Vec<Arc<dyn PasswordDecoder>>) -> Self {
        Self { decoders }
    }
}

impl PasswordDecoder for MultiplePasswordDecoder {
    fn matches(&self, password: &str, encoded_password: &str) -> PasswordDecoderResult<bool> {
        for decoder in &self.decoders {
            if decoder.matches(password, encoded_password)? {
                return Ok(true);
            }
        }

        Ok(false)
    }
}
