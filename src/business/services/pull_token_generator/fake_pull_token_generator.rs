#![cfg(test)]

use super::PullTokenGenerator;
use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Default)]
pub(crate) struct FakePullTokenGenerator {
    generated: AtomicUsize,
}

impl PullTokenGenerator for FakePullTokenGenerator {
    fn generate(&self) -> String {
        let number = self.generated.fetch_add(1, Ordering::SeqCst) + 1;

        format!("pull token {number}")
    }
}
