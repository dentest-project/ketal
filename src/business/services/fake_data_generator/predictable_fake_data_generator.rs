#![cfg(test)]

use super::FakeDataGenerator;
use crate::business::entities::step::FakeDataType;
use serde_json::Value;

pub(crate) struct PredictableFakeDataGenerator;

impl FakeDataGenerator for PredictableFakeDataGenerator {
    fn generate(&self, kind: FakeDataType) -> String {
        match serde_json::to_value(kind) {
            Ok(Value::String(name)) => format!("fake {}", name.replace('_', " ")),
            _ => String::new(),
        }
    }
}
