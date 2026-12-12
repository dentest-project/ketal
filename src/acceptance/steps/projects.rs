use crate::acceptance::world::AcceptanceWorld;
use cucumber::given;

#[given(
    regex = r#"^(\S+) created the (public|internal|private) project "(.+?)"(?: in the organization "(.+)")?$"#
)]
async fn created_project(
    world: &mut AcceptanceWorld,
    creator: String,
    visibility: String,
    title: String,
    organization: String,
) -> Result<(), String> {
    let organization = Some(organization).filter(|organization| !organization.is_empty());

    world
        .background()
        .await?
        .create_project(&creator, &visibility, &title, organization.as_deref())
        .await
}

#[given(regex = r#"^(\S+) is a member of the project "(.+?)"(?: with the permissions? (.+))?$"#)]
async fn member_of_project(
    world: &mut AcceptanceWorld,
    username: String,
    project: String,
    permissions: String,
) -> Result<(), String> {
    world
        .background()
        .await?
        .join_project(&username, &project, &permissions)
        .await
}

#[given(regex = r#"^the project "(.+)" is archived$"#)]
async fn archived_project(world: &mut AcceptanceWorld, project: String) -> Result<(), String> {
    world.background().await?.archive_project(&project).await
}
