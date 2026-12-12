use crate::acceptance::world::AcceptanceWorld;
use cucumber::given;

#[given(regex = r#"^the project "(.+)" has the tag "(.+)" coloured "(.+)"$"#)]
async fn has_tag(
    world: &mut AcceptanceWorld,
    project: String,
    name: String,
    color: String,
) -> Result<(), String> {
    world
        .background()
        .await?
        .create_tag(&project, &name, &color)
        .await
}
