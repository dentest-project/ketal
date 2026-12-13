use super::{Feature, FeatureProjectionContext};
use crate::business::error::UnexpectedError;
use uuid::Uuid;

pub enum FeatureProjection {
    NotCreated(Uuid),
    Created(Box<Feature>),
}

impl FeatureProjection {
    pub(super) fn created(self) -> Result<Feature, UnexpectedError> {
        match self {
            Self::Created(feature) => Ok(*feature),
            Self::NotCreated(_) => Err(UnexpectedError),
        }
    }
}

pub trait FeatureEventProcessor {
    type Payload;

    fn process(
        &self,
        projection: FeatureProjection,
        payload: &Self::Payload,
        context: &FeatureProjectionContext,
    ) -> Result<Feature, UnexpectedError>;
}
