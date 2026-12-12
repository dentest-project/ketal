#[cfg(test)]
pub mod fake_reset_password_code_generator;

#[cfg(test)]
pub(crate) use fake_reset_password_code_generator::FakeResetPasswordCodeGenerator;

pub trait ResetPasswordCodeGenerator: Send + Sync {
    fn generate(&self) -> String;
}
