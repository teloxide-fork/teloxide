CREATE TABLE IF NOT EXISTS teloxide_dialogues (
    chat_id BIGINT NOT NULL,
    business_scope TEXT NOT NULL DEFAULT '',
    dialogue BYTEA NOT NULL,
    PRIMARY KEY (chat_id, business_scope)
)
