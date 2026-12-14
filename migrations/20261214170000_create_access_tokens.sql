CREATE TABLE access_token (
    id UUID NOT NULL,
    user_id UUID NOT NULL REFERENCES app_user (id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    scopes JSON NOT NULL,
    secret_hash TEXT NOT NULL,
    created_at TIMESTAMP(6) WITH TIME ZONE NOT NULL,
    expires_at TIMESTAMP(6) WITH TIME ZONE DEFAULT NULL,
    last_used_at TIMESTAMP(6) WITH TIME ZONE DEFAULT NULL,
    PRIMARY KEY(id)
);
CREATE UNIQUE INDEX access_token_secret_hash ON access_token (secret_hash);
CREATE INDEX access_token_user ON access_token (user_id);
