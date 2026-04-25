CREATE TABLE Users
(
    id            BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    username      TEXT      NOT NULL,
    email         TEXT      NOT NULL,
    password_hash TEXT      NOT NULL,
    created_on    timestamp NOT NULL DEFAULT now(),
    updated_on    timestamp NOT NULL DEFAULT now()
);