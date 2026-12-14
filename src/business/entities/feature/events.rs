mod add_scenario;
mod add_step_to_scenario;
mod change_step_adverb;
mod copy_background_from_feature;
mod create_feature;
mod describe_feature;
mod duplicate_scenario;
mod fill_examples;
mod fill_inline_parameter;
mod fill_table_parameter;
mod import_legacy_feature;
mod link_issue;
mod mark_feature_live;
mod mark_feature_ready_to_dev;
mod move_feature;
mod move_scenario_down;
mod move_scenario_up;
mod move_step_in_scenario;
mod remove_scenario;
mod remove_step_from_scenario;
mod rename_feature;
mod rename_scenario;
mod return_feature_to_draft;
mod stop_using_fixture_in_feature;
mod tag_feature;
mod tag_scenario;
mod turn_background_into_scenario;
mod turn_scenario_into_background;
mod unlink_issue;
mod untag_feature;
mod untag_scenario;
mod use_fixture_in_feature;
mod write_multiline_parameter;

pub(super) use add_scenario::{AddScenarioPayload, AddScenarioProcessor};
pub(super) use add_step_to_scenario::{AddStepToScenarioPayload, AddStepToScenarioProcessor};
pub(super) use change_step_adverb::{ChangeStepAdverbPayload, ChangeStepAdverbProcessor};
pub(super) use copy_background_from_feature::{
    CopyBackgroundFromFeaturePayload, CopyBackgroundFromFeatureProcessor,
};
pub(super) use create_feature::{CreateFeaturePayload, CreateFeatureProcessor};
pub(super) use describe_feature::{DescribeFeaturePayload, DescribeFeatureProcessor};
pub(super) use duplicate_scenario::{DuplicateScenarioPayload, DuplicateScenarioProcessor};
pub(super) use fill_examples::{FillExamplesPayload, FillExamplesProcessor};
pub(super) use fill_inline_parameter::{FillInlineParameterPayload, FillInlineParameterProcessor};
pub(super) use fill_table_parameter::{FillTableParameterPayload, FillTableParameterProcessor};
pub(super) use import_legacy_feature::{ImportLegacyFeaturePayload, ImportLegacyFeatureProcessor};
pub(super) use link_issue::{LinkIssuePayload, LinkIssueProcessor};
pub(super) use mark_feature_live::{MarkFeatureLivePayload, MarkFeatureLiveProcessor};
pub(super) use mark_feature_ready_to_dev::{
    MarkFeatureReadyToDevPayload, MarkFeatureReadyToDevProcessor,
};
pub(super) use move_feature::{MoveFeaturePayload, MoveFeatureProcessor};
pub(super) use move_scenario_down::{MoveScenarioDownPayload, MoveScenarioDownProcessor};
pub(super) use move_scenario_up::{MoveScenarioUpPayload, MoveScenarioUpProcessor};
pub(super) use move_step_in_scenario::{MoveStepInScenarioPayload, MoveStepInScenarioProcessor};
pub(super) use remove_scenario::{RemoveScenarioPayload, RemoveScenarioProcessor};
pub(super) use remove_step_from_scenario::{
    RemoveStepFromScenarioPayload, RemoveStepFromScenarioProcessor,
};
pub(super) use rename_feature::{RenameFeaturePayload, RenameFeatureProcessor};
pub(super) use rename_scenario::{RenameScenarioPayload, RenameScenarioProcessor};
pub(super) use return_feature_to_draft::{
    ReturnFeatureToDraftPayload, ReturnFeatureToDraftProcessor,
};
use serde::{Deserialize, Serialize};
pub(super) use stop_using_fixture_in_feature::{
    StopUsingFixtureInFeaturePayload, StopUsingFixtureInFeatureProcessor,
};
pub(super) use tag_feature::{TagFeaturePayload, TagFeatureProcessor};
pub(super) use tag_scenario::{TagScenarioPayload, TagScenarioProcessor};
pub(super) use turn_background_into_scenario::{
    TurnBackgroundIntoScenarioPayload, TurnBackgroundIntoScenarioProcessor,
};
pub(super) use turn_scenario_into_background::{
    TurnScenarioIntoBackgroundPayload, TurnScenarioIntoBackgroundProcessor,
};
pub(super) use unlink_issue::{UnlinkIssuePayload, UnlinkIssueProcessor};
pub(super) use untag_feature::{UntagFeaturePayload, UntagFeatureProcessor};
pub(super) use untag_scenario::{UntagScenarioPayload, UntagScenarioProcessor};
pub(super) use use_fixture_in_feature::{UseFixtureInFeaturePayload, UseFixtureInFeatureProcessor};
pub(super) use write_multiline_parameter::{
    WriteMultilineParameterPayload, WriteMultilineParameterProcessor,
};

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(tag = "event", content = "payload")]
pub enum FeatureEventPayload {
    CreateFeature(CreateFeaturePayload),
    ImportLegacyFeature(ImportLegacyFeaturePayload),
    RenameFeature(RenameFeaturePayload),
    DescribeFeature(DescribeFeaturePayload),
    TagFeature(TagFeaturePayload),
    UntagFeature(UntagFeaturePayload),
    LinkIssue(LinkIssuePayload),
    UnlinkIssue(UnlinkIssuePayload),
    MarkFeatureReadyToDev(MarkFeatureReadyToDevPayload),
    MarkFeatureLive(MarkFeatureLivePayload),
    ReturnFeatureToDraft(ReturnFeatureToDraftPayload),
    MoveFeature(MoveFeaturePayload),
    AddScenario(AddScenarioPayload),
    RenameScenario(RenameScenarioPayload),
    MoveScenarioUp(MoveScenarioUpPayload),
    MoveScenarioDown(MoveScenarioDownPayload),
    DuplicateScenario(DuplicateScenarioPayload),
    RemoveScenario(RemoveScenarioPayload),
    TurnScenarioIntoBackground(TurnScenarioIntoBackgroundPayload),
    TurnBackgroundIntoScenario(TurnBackgroundIntoScenarioPayload),
    CopyBackgroundFromFeature(CopyBackgroundFromFeaturePayload),
    TagScenario(TagScenarioPayload),
    UntagScenario(UntagScenarioPayload),
    FillExamples(FillExamplesPayload),
    AddStepToScenario(AddStepToScenarioPayload),
    MoveStepInScenario(MoveStepInScenarioPayload),
    RemoveStepFromScenario(RemoveStepFromScenarioPayload),
    ChangeStepAdverb(ChangeStepAdverbPayload),
    FillInlineParameter(FillInlineParameterPayload),
    WriteMultilineParameter(WriteMultilineParameterPayload),
    FillTableParameter(FillTableParameterPayload),
    UseFixtureInFeature(UseFixtureInFeaturePayload),
    StopUsingFixtureInFeature(StopUsingFixtureInFeaturePayload),
}
