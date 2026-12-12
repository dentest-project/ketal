use super::table_of;
use crate::acceptance::world::AcceptanceWorld;
use cucumber::{gherkin::Step, given};

#[given(regex = r#"^(\S+) created the organization "(.+)"$"#)]
async fn created_organization(
    world: &mut AcceptanceWorld,
    creator: String,
    name: String,
) -> Result<(), String> {
    world
        .background()
        .await?
        .create_organization(&creator, &name)
        .await
}

#[given(
    regex = r#"^(\S+) is a member of the organization "(.+?)"(?: with the permissions? (.+))?$"#
)]
async fn member_of_organization(
    world: &mut AcceptanceWorld,
    username: String,
    organization: String,
    permissions: String,
) -> Result<(), String> {
    world
        .background()
        .await?
        .join_organization(&username, &organization, &permissions)
        .await
}

#[given(regex = r#"^the organization "(.+)" uses these issue trackers:$"#)]
async fn uses_issue_trackers(
    world: &mut AcceptanceWorld,
    step: &Step,
    organization: String,
) -> Result<(), String> {
    for row in table_of(step)?.iter().skip(1) {
        let [issue_tracker, api_url, user_identifier, access_token] = row.as_slice() else {
            return Err("Each issue tracker needs its api url, user and token".to_owned());
        };
        world
            .background()
            .await?
            .connect_issue_tracker(
                &organization,
                issue_tracker,
                api_url,
                user_identifier,
                access_token,
            )
            .await?;
    }

    Ok(())
}

#[given(regex = r#"^the organization "(.+)" is archived$"#)]
async fn archived_organization(
    world: &mut AcceptanceWorld,
    organization: String,
) -> Result<(), String> {
    world
        .background()
        .await?
        .archive_organization(&organization)
        .await
}
