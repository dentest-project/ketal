use super::{
    FakeDataType, FixtureElement, Step, StepExtraParamType, StepPart, StepPartStrategy,
    StepPartType, StepTableColumn, StepType,
};
use crate::business::{
    EntityBuilder, OwnedEntityBuilder,
    entities::{project::Project, tag::Tag},
};
use uuid::Uuid;

pub struct StepBuilder {
    entity: Step,
}

impl StepBuilder {
    pub fn of_type(mut self, kind: StepType) -> Self {
        self.entity.kind = kind;
        self
    }

    pub fn with_extra_param_type(mut self, extra_param_type: StepExtraParamType) -> Self {
        self.entity.extra_param_type = extra_param_type;
        self
    }

    pub fn with_extra_param_template(
        mut self,
        extra_param_template: Option<Vec<StepTableColumn>>,
    ) -> Self {
        self.entity.extra_param_template = extra_param_template;
        self
    }

    pub fn with_parts(mut self, parts: Vec<StepPart>) -> Self {
        self.entity.parts = parts
            .into_iter()
            .map(|mut part| {
                part.id = Uuid::new_v4();
                part
            })
            .collect();
        self
    }

    pub fn with_tags(mut self, tags: Vec<Tag>) -> Self {
        self.entity.tags = tags;
        self
    }
}

impl OwnedEntityBuilder<Step, Project> for StepBuilder {
    fn within(project: &Project) -> Self {
        Self {
            entity: Step {
                id: Uuid::new_v4(),
                project: project.clone(),
                kind: StepType::Given,
                extra_param_type: StepExtraParamType::None,
                extra_param_template: None,
                parts: Vec::new(),
                tags: Vec::new(),
            },
        }
    }

    fn build(self) -> Step {
        self.entity
    }
}

pub struct StepPartBuilder {
    entity: StepPart,
}

impl StepPartBuilder {
    pub fn identified_by(mut self, id: Option<Uuid>) -> Self {
        if let Some(id) = id {
            self.entity.id = id;
        }
        self
    }

    pub fn of_type(mut self, kind: StepPartType) -> Self {
        self.entity.kind = kind;
        self
    }

    pub fn with_content(mut self, content: String) -> Self {
        self.entity.content = content;
        self
    }

    pub fn with_strategy(mut self, strategy: Option<StepPartStrategy>) -> Self {
        self.entity.strategy = strategy;
        self
    }

    pub fn with_choices(mut self, choices: Option<Vec<String>>) -> Self {
        self.entity.choices = choices;
        self
    }

    pub fn with_fake_data_type(mut self, fake_data_type: Option<FakeDataType>) -> Self {
        self.entity.fake_data_type = fake_data_type;
        self
    }

    pub fn with_fixture_element(mut self, fixture_element: Option<FixtureElement>) -> Self {
        self.entity.fixture_element = fixture_element;
        self
    }
}

impl EntityBuilder<StepPart> for StepPartBuilder {
    fn init() -> Self {
        Self {
            entity: StepPart {
                id: Uuid::new_v4(),
                kind: StepPartType::Sentence,
                content: String::new(),
                strategy: None,
                choices: None,
                fake_data_type: None,
                fixture_element: None,
            },
        }
    }

    fn build(self) -> StepPart {
        self.entity
    }
}
