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
        .create_step(&project, &kind, &sentence)
        .await
}

#[given(regex = r#"^the step "(.+)" is used in a scenario$"#)]
async fn is_used_in_a_scenario(
    world: &mut AcceptanceWorld,
    sentence: String,
) -> Result<(), String> {
    world.use_step_in_a_scenario(&sentence).await
}
