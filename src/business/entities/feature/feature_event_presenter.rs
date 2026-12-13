use super::FeatureEvent;
use crate::business::{
    entities::user::User,
    error::UnexpectedError,
    usecases::outputs::{
        feature::{FeatureHistoryEntryOutput, FeatureHistoryOutput},
        user::UserListItemOutput,
    },
};
use chrono::SecondsFormat;

impl TryFrom<(&FeatureEvent, &[User])> for FeatureHistoryEntryOutput {
    type Error = UnexpectedError;

    fn try_from((event, authors): (&FeatureEvent, &[User])) -> Result<Self, Self::Error> {
        Ok(Self {
            id: event.id.to_string(),
            event: event.name()?,
            details: event.details()?,
            happened_at: event
                .happened_at()?
                .to_rfc3339_opts(SecondsFormat::Millis, true),
            author: authors
                .iter()
                .find(|author| Some(author.id) == event.author_id)
                .map(UserListItemOutput::from),
        })
    }
}

impl TryFrom<(&[FeatureEvent], &[User])> for FeatureHistoryOutput {
    type Error = UnexpectedError;

    fn try_from((events, authors): (&[FeatureEvent], &[User])) -> Result<Self, Self::Error> {
        events
            .iter()
            .map(|event| FeatureHistoryEntryOutput::try_from((event, authors)))
            .collect::<Result<_, _>>()
            .map(Self)
    }
}
