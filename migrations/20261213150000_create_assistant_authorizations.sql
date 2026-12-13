CREATE TABLE assistant (
    id TEXT NOT NULL,
    name TEXT NOT NULL,
    redirect_uris JSON NOT NULL,
    PRIMARY KEY(id)
);

CREATE TABLE assistant_authorization_request (
    id UUID NOT NULL,
    assistant_id TEXT NOT NULL,
    assistant_name TEXT NOT NULL,
    redirect_uri TEXT NOT NULL,
    state TEXT DEFAULT NULL,
    code_challenge TEXT NOT NULL,
    scopes JSON NOT NULL,
    requested_at TIMESTAMP(6) WITH TIME ZONE NOT NULL,
    PRIMARY KEY(id)
);

CREATE TABLE assistant_authorization_code (
    id UUID NOT NULL,
    code_hash TEXT NOT NULL,
    user_id UUID NOT NULL REFERENCES app_user (id) ON DELETE CASCADE,
    assistant_id TEXT NOT NULL,
    assistant_name TEXT NOT NULL,
    redirect_uri TEXT NOT NULL,
    state TEXT DEFAULT NULL,
    code_challenge TEXT NOT NULL,
    scopes JSON NOT NULL,
    issued_at TIMESTAMP(6) WITH TIME ZONE NOT NULL,
    PRIMARY KEY(id)
);
CREATE UNIQUE INDEX assistant_authorization_code_hash ON assistant_authorization_code (code_hash);

CREATE TABLE assistant_connection (
    id UUID NOT NULL,
    user_id UUID NOT NULL REFERENCES app_user (id) ON DELETE CASCADE,
    assistant_id TEXT NOT NULL,
    assistant_name TEXT NOT NULL,
    scopes JSON NOT NULL,
    refresh_token_hash TEXT NOT NULL,
    refreshable_until TIMESTAMP(6) WITH TIME ZONE NOT NULL,
    connected_at TIMESTAMP(6) WITH TIME ZONE NOT NULL,
    PRIMARY KEY(id)
);
CREATE UNIQUE INDEX assistant_connection_refresh_token_hash ON assistant_connection (refresh_token_hash);
CREATE INDEX assistant_connection_user ON assistant_connection (user_id);
