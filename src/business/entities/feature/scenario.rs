use super::{ScenarioStep, StepParameter};
use crate::business::{
    entities::tag::Tag,
    error::{BackgroundNotEmptyError, ScenarioNotABackgroundError},
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ScenarioType {
    Background,
    Outline,
    Regular,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scenario {
    pub(super) id: Uuid,
    pub(super) background: bool,
    pub(super) title: String,
    pub(super) steps: Vec<ScenarioStep>,
    pub(super) examples: Vec<(String, Vec<String>)>,
    pub(super) tags: Vec<Tag>,
}

impl Scenario {
    pub(crate) fn ensure_is_background(&self) -> Result<(), ScenarioNotABackgroundError> {
        if self.background {
            Ok(())
        } else {
            Err(ScenarioNotABackgroundError)
        }
    }

    pub(crate) fn ensure_is_empty(&self) -> Result<(), BackgroundNotEmptyError> {
        if self.steps.is_empty() {
            Ok(())
        } else {
            Err(BackgroundNotEmptyError)
        }
    }

    pub(super) fn kind(&self) -> ScenarioType {
        if !self.placeholders().is_empty() {
            ScenarioType::Outline
        } else if self.background {
            ScenarioType::Background
        } else {
            ScenarioType::Regular
        }
    }

    pub(super) fn examples(&self) -> Vec<(String, Vec<String>)> {
        let length = self
            .examples
            .first()
            .map(|(_, values)| values.len())
            .unwrap_or(1);

        self.placeholders()
            .into_iter()
            .map(|name| {
                let values = self
                    .examples
                    .iter()
                    .find(|(existing, _)| *existing == name)
                    .map(|(_, values)| values.clone())
                    .unwrap_or_else(|| vec![String::new(); length]);
                (name, values)
            })
            .collect()
    }

    pub(super) fn placeholders(&self) -> Vec<String> {
        let mut placeholders: Vec<String> = Vec::new();
        let texts = self
            .steps
            .iter()
            .flat_map(|step| step.parameters.iter())
            .flat_map(StepParameter::texts);
        for name in texts.filter_map(first_placeholder_in) {
            if !placeholders.contains(&name) {
                placeholders.push(name);
            }
        }

        placeholders
    }
}

fn first_placeholder_in(text: &str) -> Option<String> {
    text.match_indices('<').find_map(|(start, _)| {
        let rest = &text[start + 1..];
        let end = rest.find(['<', '>'])?;
        (end > 0 && rest[end..].starts_with('>')).then(|| rest[..end].to_owned())
    })
}
