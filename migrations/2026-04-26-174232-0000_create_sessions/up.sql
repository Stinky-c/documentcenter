CREATE TABLE sessions(
    id TEXT NOT NULL PRIMARY KEY,
    secret_hash BYTEA NOT NULL,
    created_at TIMESTAMP NOT NULL
);

COMMENT ON COLUMN sessions.created_at IS 'Time is stored at UTC';