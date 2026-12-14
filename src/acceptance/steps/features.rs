use crate::acceptance::world::AcceptanceWorld;
use cucumber::given;

#[given(regex = r#"^"(.+)" contains the feature "(.+)"$"#)]
async fn contains_feature(
    world: &mut AcceptanceWorld,
    folder: String,
    title: String,
) -> Result<(), String> {
    world
        .background()
        .await?
        .create_feature(&folder, &title)
        .await
}

#[given(regex = r#"^the feature "(.+)" is (ready to dev|live)$"#)]
async fn has_status(
    world: &mut AcceptanceWorld,
    title: String,
    status: String,
) -> Result<(), String> {
    world
        .background()
        .await?
        .change_feature_status(&title, &status)
        .await
}

#[given(regex = r#"^"(.+)" has the scenario "(.+)"$"#)]
async fn has_scenario(
    world: &mut AcceptanceWorld,
    feature: String,
    title: String,
) -> Result<(), String> {
    world
        .background()
        .await?
        .add_scenario(&feature, &title)
        .await
}

#[given(regex = r#"^the scenario "(.+)" of "(.+)" uses the step "(.+)"$"#)]
async fn uses_step(
    world: &mut AcceptanceWorld,
    scenario: String,
    feature: String,
    sentence: String,
) -> Result<(), String> {
    world
        .background()
        .await?
        .use_step(&feature, &scenario, &sentence)
        .await
}

#[given(regex = r#"^the scenario "(.+)" of "(.+)" is the background$"#)]
async fn is_background(
    world: &mut AcceptanceWorld,
    scenario: String,
    feature: String,
) -> Result<(), String> {
    world
        .background()
        .await?
        .turn_into_background(&feature, &scenario)
        .await
}

#[given(regex = r#"^the feature "(.+)" uses the fixture "(.+)"$"#)]
async fn uses_fixture(
    world: &mut AcceptanceWorld,
    feature: String,
    fixture: String,
) -> Result<(), String> {
    world
        .background()
        .await?
        .use_fixture(&feature, &fixture)
        .await
}
