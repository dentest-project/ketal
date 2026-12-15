mod feature_change;

pub use feature_change::FeatureChange;

use crate::database::shared_pg_pool;
use sqlx::postgres::PgListener;
use std::{
    collections::HashMap,
    sync::{LazyLock, Mutex, MutexGuard, PoisonError},
    time::Duration,
};
use tokio::sync::{OnceCell, broadcast};
use uuid::Uuid;

pub const CHANNEL: &str = "feature_changes";
const CHANGES_KEPT_FOR_A_LATE_FOLLOWER: usize = 64;

type Followings = HashMap<Uuid, broadcast::Sender<FeatureChange>>;

static FOLLOWINGS: LazyLock<Mutex<Followings>> = LazyLock::new(Mutex::default);
static RELAY: OnceCell<()> = OnceCell::const_new();

pub fn announce(change: FeatureChange) {
    let mut followings = followings();
    let feature_id = change.feature_id;
    let is_heard = followings
        .get(&feature_id)
        .is_some_and(|followers| followers.send(change).is_ok());
    if !is_heard {
        followings.remove(&feature_id);
    }
}

pub fn subscribe(feature_id: Uuid) -> broadcast::Receiver<FeatureChange> {
    let mut followings = followings();
    followings.retain(|_, followers| followers.receiver_count() > 0);

    followings
        .entry(feature_id)
        .or_insert_with(|| broadcast::channel(CHANGES_KEPT_FOR_A_LATE_FOLLOWER).0)
        .subscribe()
}

fn followings() -> MutexGuard<'static, Followings> {
    FOLLOWINGS.lock().unwrap_or_else(PoisonError::into_inner)
}

pub async fn relay_postgres_notifications() {
    RELAY
        .get_or_init(|| async {
            let listener = listening().await;
            tokio::spawn(relay(listener));
        })
        .await;
}

async fn listening() -> PgListener {
    loop {
        match try_listening().await {
            Ok(listener) => return listener,
            Err(error) => {
                eprintln!("Cannot listen to the feature changes: {error}");
                tokio::time::sleep(Duration::from_secs(1)).await;
            }
        }
    }
}

async fn try_listening() -> Result<PgListener, sqlx::Error> {
    let mut listener = PgListener::connect_with(shared_pg_pool()).await?;
    listener.listen(CHANNEL).await?;

    Ok(listener)
}

async fn relay(mut listener: PgListener) {
    loop {
        match listener.recv().await {
            Ok(notification) => match serde_json::from_str(notification.payload()) {
                Ok(change) => announce(change),
                Err(error) => eprintln!("A feature change is unreadable: {error}"),
            },
            Err(error) => {
                eprintln!("The feature changes stopped: {error}");
                listener = listening().await;
            }
        }
    }
}
