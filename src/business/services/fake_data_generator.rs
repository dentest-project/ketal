#[cfg(test)]
pub mod predictable_fake_data_generator;

#[cfg(test)]
pub(crate) use predictable_fake_data_generator::PredictableFakeDataGenerator;

use crate::business::entities::step::FakeDataType;

pub trait FakeDataGenerator: Send + Sync {
    fn generate(&self, kind: FakeDataType) -> String;
}
