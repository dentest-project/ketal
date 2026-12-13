CREATE TABLE IF NOT EXISTS feature_event (
    id UUID NOT NULL PRIMARY KEY,
    feature_id UUID NOT NULL,
    user_id UUID DEFAULT NULL REFERENCES app_user (id) ON DELETE SET NULL,
    event VARCHAR(255) NOT NULL,
    payload JSONB NOT NULL
);
CREATE INDEX IF NOT EXISTS feature_event_feature_id_idx ON feature_event (feature_id, id);
