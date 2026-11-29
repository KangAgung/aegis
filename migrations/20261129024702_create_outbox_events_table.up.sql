CREATE TABLE outbox_events (
    id uuid PRIMARY KEY,
    subject varchar(100) NOT NULL,
    payload jsonb NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    attempts int4 NOT NULL DEFAULT 0,
    last_error text NULL
);

CREATE INDEX outbox_events_created_at_idx ON outbox_events (created_at);