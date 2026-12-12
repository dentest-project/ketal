use crate::business::services::PullTokenGenerator;
use uuid::Uuid;

#[derive(Default)]
pub struct UuidPullTokenGenerator;

impl UuidPullTokenGenerator {
    pub fn new() -> Self {
        Self
    }
}

impl PullTokenGenerator for UuidPullTokenGenerator {
    fn generate(&self) -> String {
        Uuid::new_v4().to_string()
    }
}
