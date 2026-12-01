INSERT INTO teloxide_dialogues (chat_id, business_scope, dialogue) VALUES ($1, $2, $3)
ON CONFLICT (chat_id, business_scope) DO UPDATE SET dialogue = excluded.dialogue
