use crate::acceptance::world::AcceptanceWorld;
use cucumber::given;

#[given(regex = r#"^"(.+)" contains the folder "(.+)"$"#)]
async fn contains_folder(
    world: &mut AcceptanceWorld,
    parent: String,
    name: String,
) -> Result<(), String> {
    world
        .background()
        .await?
        .create_folder(&parent, &name)
        .await
}
