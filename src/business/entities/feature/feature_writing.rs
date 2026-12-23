use super::{Feature, Scenario, ScenarioStep, ScenarioType, StepAdverb, StepParameter};
use crate::business::entities::{
    step::{StepExtraParamType, StepPartType},
    tag::Tag,
};
use uuid::Uuid;

pub enum FeatureWriting {
    Gherkin { inline_parameter_wrapper: String },
    JiraPanels,
}

impl FeatureWriting {
    pub(super) fn write(&self, feature: &Feature) -> String {
        match self {
            Self::Gherkin { .. } => format!(
                "{}Feature: {}\n{}\n{}\n",
                gherkin_tags(&feature.tags),
                feature.title,
                self.description(&feature.description),
                self.scenarios(feature)
            ),
            Self::JiraPanels => format!(
                "{}\n{}",
                self.description(&feature.description),
                self.scenarios(feature)
            ),
        }
    }

    fn description(&self, description: &str) -> String {
        let lines = description.split('\n');
        match self {
            Self::Gherkin { .. } => {
                let lines: Vec<String> = lines.map(|line| format!("  {line}")).collect();
                format!("{}\n", lines.join("\n"))
            }
            Self::JiraPanels => {
                let lines: Vec<String> = lines.map(|line| format!("*{line}*")).collect();
                format!("{{panel:bgColor=#e3fcef}}\n{}\n{{panel}}", lines.join("\n"))
            }
        }
    }

    fn scenarios(&self, feature: &Feature) -> String {
        let fixtures = self.fixture_steps(feature);
        let background_of_fixtures = Scenario {
            id: Uuid::nil(),
            background: true,
            title: String::new(),
            steps: Vec::new(),
            examples: Vec::new(),
            tags: Vec::new(),
        };
        let has_background = feature.scenarios.iter().any(|scenario| scenario.background);
        let opening = (!fixtures.is_empty() && !has_background)
            .then(|| self.scenario(&background_of_fixtures, &fixtures));
        let written = feature.scenarios.iter().map(|scenario| {
            if scenario.background {
                self.scenario(scenario, &fixtures)
            } else {
                self.scenario(scenario, &[])
            }
        });

        opening
            .into_iter()
            .chain(written)
            .collect::<Vec<_>>()
            .join("\n\n")
    }

    fn fixture_steps(&self, feature: &Feature) -> Vec<String> {
        feature
            .fixture_tables()
            .iter()
            .enumerate()
            .map(|(position, table)| {
                let adverb = if position == 0 {
                    StepAdverb::Given
                } else {
                    StepAdverb::And
                };
                format!(
                    "{} {}\n{}",
                    self.adverb(adverb),
                    table.sentence(),
                    self.table(&table.rows())
                )
            })
            .collect()
    }

    fn scenario(&self, scenario: &Scenario, fixtures: &[String]) -> String {
        match self {
            Self::Gherkin { .. } => {
                let tags = gherkin_tags(&scenario.tags);
                format!(
                    "{}{}\n{}{}",
                    if tags.is_empty() {
                        String::new()
                    } else {
                        format!("  {tags}")
                    },
                    self.headline(scenario),
                    self.steps(scenario, fixtures),
                    self.examples(scenario)
                )
            }
            Self::JiraPanels => format!(
                "{}\n{}{}\n{{panel}}",
                self.headline(scenario),
                self.steps(scenario, fixtures),
                self.examples(scenario)
            ),
        }
    }

    fn headline(&self, scenario: &Scenario) -> String {
        let kind = match scenario.kind() {
            ScenarioType::Background => None,
            ScenarioType::Regular => Some("Scenario"),
            ScenarioType::Outline => Some("Scenario Outline"),
        };
        match (self, kind) {
            (Self::Gherkin { .. }, None) => "  Background:".to_owned(),
            (Self::Gherkin { .. }, Some(kind)) => format!("  {kind}: {}", scenario.title),
            (Self::JiraPanels, None) => "{panel:bgColor=#eae6ff}\n*Background:*\n\n".to_owned(),
            (Self::JiraPanels, Some(kind)) => {
                format!(
                    "{{panel:bgColor=#deebff}}\n*{kind}: {}*\n\n",
                    scenario.title
                )
            }
        }
    }

    fn steps(&self, scenario: &Scenario, fixtures: &[String]) -> String {
        let written = scenario.steps.iter().enumerate().map(|(position, step)| {
            let follows_fixtures =
                position == 0 && !fixtures.is_empty() && step.adverb == StepAdverb::Given;
            let adverb = if follows_fixtures {
                StepAdverb::And
            } else {
                step.adverb
            };
            format!(
                "{} {}{}",
                self.adverb(adverb),
                self.sentence(step),
                self.extra_parameter(step)
            )
        });

        fixtures
            .iter()
            .cloned()
            .chain(written)
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn adverb(&self, adverb: StepAdverb) -> String {
        let word = match adverb {
            StepAdverb::Given => "Given",
            StepAdverb::When => "When",
            StepAdverb::Then => "Then",
            StepAdverb::And => "And",
            StepAdverb::But => "But",
        };
        match self {
            Self::Gherkin { .. } => format!("    {word}"),
            Self::JiraPanels => format!("*{word}*"),
        }
    }

    fn sentence(&self, step: &ScenarioStep) -> String {
        step.step
            .parts
            .iter()
            .map(|part| match part.kind {
                StepPartType::Sentence => part.content.clone(),
                StepPartType::Param => step
                    .parameters
                    .iter()
                    .find_map(|parameter| match parameter {
                        StepParameter::Inline {
                            step_part_id,
                            content,
                            ..
                        } if *step_part_id == part.id => Some(self.inline_parameter(content)),
                        _ => None,
                    })
                    .unwrap_or_default(),
            })
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn inline_parameter(&self, content: &str) -> String {
        match self {
            Self::Gherkin {
                inline_parameter_wrapper,
            } => format!("{inline_parameter_wrapper}{content}{inline_parameter_wrapper}"),
            Self::JiraPanels => format!("_{content}_"),
        }
    }

    fn extra_parameter(&self, step: &ScenarioStep) -> String {
        match step.step.extra_param_type {
            StepExtraParamType::None => String::new(),
            StepExtraParamType::Multiline => {
                let content = step
                    .parameters
                    .iter()
                    .rev()
                    .find_map(|parameter| match parameter {
                        StepParameter::Multiline { content, .. } => Some(content.as_str()),
                        _ => None,
                    })
                    .unwrap_or_default();
                self.multiline(content)
            }
            StepExtraParamType::Table => step
                .parameters
                .iter()
                .find_map(|parameter| match parameter {
                    StepParameter::Table { content, .. } => {
                        Some(format!("\n{}", self.table(content)))
                    }
                    _ => None,
                })
                .unwrap_or_default(),
        }
    }

    fn multiline(&self, content: &str) -> String {
        let lines = content.split('\n');
        match self {
            Self::Gherkin { .. } => {
                let lines: Vec<String> = lines.map(|line| format!("      {line}")).collect();
                format!("\n      \"\"\"\n{}\n      \"\"\"", lines.join("\n"))
            }
            Self::JiraPanels => {
                let lines: Vec<String> = lines.map(|line| format!("{{{{{line}}}}}")).collect();
                format!("\n{}", lines.join("\n"))
            }
        }
    }

    fn examples(&self, scenario: &Scenario) -> String {
        if scenario.kind() != ScenarioType::Outline {
            return String::new();
        }
        let examples = scenario.examples();
        let header: Vec<String> = examples.iter().map(|(name, _)| name.clone()).collect();
        let length = examples
            .first()
            .map(|(_, values)| values.len())
            .unwrap_or(0);
        let mut table = vec![header];
        table.extend((0..length).map(|row| {
            examples
                .iter()
                .map(|(_, values)| values.get(row).cloned().unwrap_or_default())
                .collect()
        }));
        match self {
            Self::Gherkin { .. } => format!("\n    Examples:\n{}", self.table(&table)),
            Self::JiraPanels => format!("\n+Examples:+\n\n{}", self.table(&table)),
        }
    }

    fn table(&self, table: &[Vec<String>]) -> String {
        let mut widths: Vec<usize> = Vec::new();
        for row in table {
            for (column, cell) in row.iter().enumerate() {
                let length = cell.chars().count();
                match widths.get_mut(column) {
                    Some(width) => *width = (*width).max(length),
                    None => widths.push(length),
                }
            }
        }
        table
            .iter()
            .map(|row| {
                let cells: Vec<String> = row
                    .iter()
                    .zip(&widths)
                    .map(|(cell, width)| {
                        format!(" {cell}{} ", " ".repeat(width - cell.chars().count()))
                    })
                    .collect();
                match self {
                    Self::Gherkin { .. } => format!("      |{}|", cells.join("|")),
                    Self::JiraPanels => format!("{{{{|{}|}}}}", cells.join("|")),
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

fn gherkin_tags(tags: &[Tag]) -> String {
    if tags.is_empty() {
        return String::new();
    }
    let tags: Vec<String> = tags
        .iter()
        .map(|tag| format!("@{}", tag.name.replace(' ', "")))
        .collect();

    format!("{}\n", tags.join(" "))
}
