#[cfg(test)]
pub mod fake_pull_token_generator;

#[cfg(test)]
pub(crate) use fake_pull_token_generator::FakePullTokenGenerator;

pub trait PullTokenGenerator: Send + Sync {
    fn generate(&self) -> String;
}
