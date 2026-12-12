use super::{Step, StepPartType};
use uuid::Uuid;

impl Step {
    pub(crate) fn id(&self) -> Uuid {
        self.id
    }

    pub(crate) fn param_parts(&self) -> Vec<(Uuid, String)> {
        self.parts
            .iter()
            .filter(|part| part.kind == StepPartType::Param)
            .map(|part| (part.id, part.content.clone()))
            .collect()
    }

    pub(crate) fn param_part_ids(&self) -> Vec<Uuid> {
        self.param_parts().into_iter().map(|(id, _)| id).collect()
    }
}
