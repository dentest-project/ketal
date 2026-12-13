use crate::business::{entities::step::FakeDataType, services::FakeDataGenerator};
use fake::{
    Fake,
    faker::{
        address::en::{
            BuildingNumber, CityName, CountryName, Latitude, Longitude, StreetName, ZipCode,
        },
        internet::en::{DomainSuffix, SafeEmail},
        job::en::Title,
        lorem::en::Word,
        name::en::{FirstName, LastName, Name},
        phone_number::en::PhoneNumber,
    },
};
use uuid::Uuid;

const LARGEST_SAFE_NUMBER: u64 = 9_007_199_254_740_991;

#[derive(Default)]
pub struct RandomFakeDataGenerator;

impl RandomFakeDataGenerator {
    pub fn new() -> Self {
        Self
    }
}

impl FakeDataGenerator for RandomFakeDataGenerator {
    fn generate(&self, kind: FakeDataType) -> String {
        match kind {
            FakeDataType::FirstName => FirstName().fake(),
            FakeDataType::LastName => LastName().fake(),
            FakeDataType::FullName => Name().fake(),
            FakeDataType::JobTitle => Title().fake(),
            FakeDataType::Email => SafeEmail().fake(),
            FakeDataType::Phone => PhoneNumber().fake(),
            FakeDataType::Number => (0..=LARGEST_SAFE_NUMBER).fake::<u64>().to_string(),
            FakeDataType::Uuid => Uuid::new_v4().to_string(),
            FakeDataType::StreetAddress => format!(
                "{} {}",
                BuildingNumber().fake::<String>(),
                StreetName().fake::<String>()
            ),
            FakeDataType::City => CityName().fake(),
            FakeDataType::ZipCode => ZipCode().fake(),
            FakeDataType::Country => CountryName().fake(),
            FakeDataType::Latitude => Latitude().fake(),
            FakeDataType::Longitude => Longitude().fake(),
            FakeDataType::Url => format!(
                "https://{}.{}",
                Word().fake::<String>().to_lowercase(),
                DomainSuffix().fake::<String>()
            ),
        }
    }
}
