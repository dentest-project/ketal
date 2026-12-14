use super::{Step, StepPart};
use crate::business::usecases::outputs::{
    step::{StepListOutput, StepOutput, StepPartOutput},
    tag::TagOutput,
};

impl StepPartOutput {
    fn of(part: &StepPart, priority: usize) -> Self {
        Self {
            id: part.id.to_string(),
            kind: part.kind,
            content: part.content.clone(),
            priority,
            strategy: part.strategy,
            choices: part.choices.clone(),
            fake_data_type: part.fake_data_type,
            fixture_element: part.fixture_element,
        }
    }
}

impl From<&Step> for StepOutput {
    fn from(step: &Step) -> Self {
        Self {
            id: step.id.to_string(),
            kind: step.kind,
            extra_param_type: step.extra_param_type,
            extra_param_template: step.extra_param_template.clone(),
            parts: step
                .parts
                .iter()
                .enumerate()
                .map(|(priority, part)| StepPartOutput::of(part, priority))
                .collect(),
            tags: step.tags.iter().map(TagOutput::from).collect(),
        }
    }
}

impl From<&[Step]> for StepListOutput {
    fn from(steps: &[Step]) -> Self {
        Self(steps.iter().map(StepOutput::from).collect())
    }
}
