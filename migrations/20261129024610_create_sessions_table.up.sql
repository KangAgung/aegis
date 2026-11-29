CREATE TABLE sessions (
    id uuid PRIMARY KEY,
    user_id uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    refresh_token_hash bytea NOT NULL,
    remember_me bool NOT NULL DEFAULT false,
    ip_address inet NULL,
    user_agent text NULL,
    city varchar(100) NULL,
    country_code varchar(2) NULL,
    latitude float8 NULL,
    longitude float8 NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    last_used_at timestamptz NOT NULL DEFAULT now(),
    expires_at timestamptz NOT NULL
);

CREATE INDEX sessions_user_id_idx ON sessions (user_id);
CREATE INDEX sessions_expires_at_idx ON sessions (expires_at);