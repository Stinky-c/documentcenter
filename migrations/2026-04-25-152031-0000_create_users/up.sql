CREATE TABLE users
(
    id            BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    username      TEXT      NOT NULL,
    email         TEXT      NOT NULL,
    password_hash TEXT      NOT NULL,
    created_at    timestamp NOT NULL DEFAULT now(),
    updated_on    timestamp NOT NULL DEFAULT now()
);

COMMENT ON COLUMN users.created_at IS 'Time is stored at UTC';
COMMENT ON COLUMN users.updated_on IS 'Time is stored at UTC';
