use super::FixtureCell;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(
    tag = "type",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
pub enum StepParameter {
    Inline {
        id: Uuid,
        step_part_id: Uuid,
        content: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        fixture_id: Option<Uuid>,
    },
    Multiline {
        id: Uuid,
        content: String,
    },
    Table {
        id: Uuid,
        content: Vec<Vec<String>>,
        header_row: bool,
        header_column: bool,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        fixture_cells: Vec<FixtureCell>,
    },
}

impl StepParameter {
    pub(super) fn identify_as(&mut self, new_id: Uuid) {
        match self {
            Self::Inline { id, .. } | Self::Multiline { id, .. } | Self::Table { id, .. } => {
                *id = new_id;
            }
        }
    }

    pub(super) fn copied(&self) -> Self {
        let mut copy = self.clone();
        copy.identify_as(Uuid::new_v4());

        copy
    }

    pub(super) fn step_part_id(&self) -> Option<Uuid> {
        match self {
            Self::Inline { step_part_id, .. } => Some(*step_part_id),
            Self::Multiline { .. } | Self::Table { .. } => None,
        }
    }

    pub(super) fn texts(&self) -> Vec<&str> {
        match self {
            Self::Inline { content, .. } | Self::Multiline { content, .. } => vec![content],
            Self::Table { content, .. } => content.iter().flatten().map(String::as_str).collect(),
        }
    }
}
