use super::table_of;
use crate::{
    acceptance::{
        answer::Answer,
        use_case_call::{meaning_of, use_case_named, words_of},
        world::AcceptanceWorld,
    },
    infrastructure::live::FeatureNews,
};
use cucumber::{gherkin::Step, given, then};
use serde_json::Value;

#[given(regex = r#"^(\S+) follows the feature "(.+)"$"#)]
async fn follows_the_feature(
    world: &mut AcceptanceWorld,
    actor: String,
    feature: String,
) -> Result<(), String> {
    world.follow(actor, &feature).await
}

#[then(regex = r"^(\S+) sees the feature with:$")]
fn sees_the_feature(world: &mut AcceptanceWorld, step: &Step, actor: String) -> Result<(), String> {
    let (follower, names) = world.follower(&actor)?;

    Answer::new(follower.feature()?, names).ensure_contains(table_of(step)?)
}

#[then(regex = r"^(\S+) is told that (\S+) wanted to (.+?), the feature now reading:$")]
async fn is_told_about_a_change(
    world: &mut AcceptanceWorld,
    step: &Step,
    actor: String,
    author: String,
    action: String,
) -> Result<(), String> {
    let (follower, names) = world.follower(&actor)?;
    let news = follower.next_news().await?;
    let FeatureNews::Changed {
        event,
        author_id,
        feature,
    } = &news
    else {
        return Err(format!("{actor} was told {news:?}"));
    };
    if *event != use_case_named(&action) {
        return Err(format!("{actor} was told about {event}"));
    }
    if *author_id != Some(names.identifier_of(&author)?) {
        return Err(format!(
            "{actor} was told the change came from {author_id:?}"
        ));
    }

    Answer::new(feature, names).ensure_contains(table_of(step)?)
}

#[then(regex = r"^(\S+) stops following the feature because (.+)$")]
async fn stops_following(
    world: &mut AcceptanceWorld,
    actor: String,
    reason: String,
) -> Result<(), String> {
    let (follower, _) = world.follower(&actor)?;
    match follower.next_news().await? {
        FeatureNews::Unfollowed { error, .. } => ensure_means(&error, &reason),
        news => Err(format!("{actor} was told {news:?}")),
    }
}

#[then(regex = r"^(\S+) cannot follow the feature because (.+)$")]
fn cannot_follow(world: &mut AcceptanceWorld, actor: String, reason: String) -> Result<(), String> {
    let (follower, _) = world.follower(&actor)?;

    ensure_means(follower.refusal()?, &reason)
}

#[then(regex = r"^(\S+) is told nothing$")]
async fn is_told_nothing(world: &mut AcceptanceWorld, actor: String) -> Result<(), String> {
    let (follower, _) = world.follower(&actor)?;

    follower.ensure_told_nothing().await
}

fn ensure_means(error: &Value, reason: &str) -> Result<(), String> {
    let message = words_of(
        error
            .get("message")
            .and_then(Value::as_str)
            .unwrap_or_default(),
    );
    if meaning_of(&message) == meaning_of(reason) {
        Ok(())
    } else {
        Err(format!("It failed because {message}"))
    }
}
