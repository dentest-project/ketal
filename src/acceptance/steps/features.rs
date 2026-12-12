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
