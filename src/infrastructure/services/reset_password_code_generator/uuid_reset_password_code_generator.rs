use crate::business::services::ResetPasswordCodeGenerator;
use uuid::Uuid;

#[derive(Default)]
pub struct UuidResetPasswordCodeGenerator;

impl UuidResetPasswordCodeGenerator {
    pub fn new() -> Self {
        Self
    }
}

impl ResetPasswordCodeGenerator for UuidResetPasswordCodeGenerator {
    fn generate(&self) -> String {
        Uuid::new_v4().simple().to_string()
    }
}
