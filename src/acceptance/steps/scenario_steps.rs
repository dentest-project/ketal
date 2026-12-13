use crate::acceptance::world::AcceptanceWorld;
use cucumber::given;

#[given(regex = r#"^the project "(.+)" has the (given|when|then) step "([^"]+)"$"#)]
async fn has_step(
    world: &mut AcceptanceWorld,
    project: String,
    kind: String,
    sentence: String,
) -> Result<(), String> {
    world
        .background()
        .await?
        .create_step(&project, &kind, &sentence, "none", None)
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
        .create_step(&project, &kind, &sentence, &extra_parameter, None)
        .await
}

#[given(
    regex = r#"^the project "(.+)" has the (given|when|then) step "(.+)" with the table template "(.+)"$"#
)]
async fn has_step_with_table_template(
    world: &mut AcceptanceWorld,
    project: String,
    kind: String,
    sentence: String,
    template: String,
) -> Result<(), String> {
    world
        .background()
        .await?
        .create_step(&project, &kind, &sentence, "table", Some(&template))
        .await
}
