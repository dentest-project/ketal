mod feature_change;

pub use feature_change::FeatureChange;

use crate::database::shared_pg_pool;
use sqlx::postgres::PgListener;
use std::{sync::LazyLock, time::Duration};
use tokio::sync::{OnceCell, broadcast};

pub const CHANNEL: &str = "feature_changes";

static CHANGES: LazyLock<broadcast::Sender<FeatureChange>> =
    LazyLock::new(|| broadcast::channel(1024).0);
static RELAY: OnceCell<()> = OnceCell::const_new();

pub fn announce(change: FeatureChange) {
    let _ = CHANGES.send(change);
}

pub fn subscribe() -> broadcast::Receiver<FeatureChange> {
    CHANGES.subscribe()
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
