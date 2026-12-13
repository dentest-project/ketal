use crate::acceptance::world::AcceptanceWorld;
use cucumber::given;

#[given(regex = r#"^the project "(.+)" has the (given|when|then) step "(.+)"$"#)]
async fn has_step(
    world: &mut AcceptanceWorld,
    project: String,
    kind: String,
    sentence: String,
) -> Result<(), String> {
    world
        .background()
        .await?
        .create_step(&project, &kind, &sentence, "none")
        .await
}

#[given(
    regex = r#"^the project "(.+)" has the (given|when|then) step "(.+)" with a (multiline|table) parameter$"#
)]
async fn has_step_with_extra_parameter(
    world: &mut AcceptanceWorld,
    project: String,
    kind: String,
    sentence: String,
    extra_parameter: String,
) -> Result<(), String> {
    world
        .background()
        .await?
        .create_step(&project, &kind, &sentence, &extra_parameter)
        .await
}
