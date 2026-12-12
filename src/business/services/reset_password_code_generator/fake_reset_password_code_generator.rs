#![cfg(test)]

use super::ResetPasswordCodeGenerator;
use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Default)]
pub(crate) struct FakeResetPasswordCodeGenerator {
    generated: AtomicUsize,
}

impl ResetPasswordCodeGenerator for FakeResetPasswordCodeGenerator {
    fn generate(&self) -> String {
        let number = self.generated.fetch_add(1, Ordering::SeqCst) + 1;

        format!("reset code {number}")
    }
}
