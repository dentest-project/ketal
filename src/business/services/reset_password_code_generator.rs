#[cfg(test)]
pub mod reset_password_code_generator_double;

#[cfg(test)]
pub(crate) use reset_password_code_generator_double::ResetPasswordCodeGeneratorDouble;

pub trait ResetPasswordCodeGenerator: Send + Sync {
    fn generate(&self) -> String;
}
