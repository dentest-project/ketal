#![cfg(test)]

use super::SecretGenerator;
use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Default)]
pub(crate) struct FakeSecretGenerator {
    generated: AtomicUsize,
}

impl SecretGenerator for FakeSecretGenerator {
    fn generate(&self) -> String {
        let number = self.generated.fetch_add(1, Ordering::SeqCst) + 1;

        format!("secret {number}")
    }
}
