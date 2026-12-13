-- Holotable player-name database
-- Safe to run more than once.

CREATE TABLE IF NOT EXISTS players (
  id SERIAL PRIMARY KEY,
  name VARCHAR(28) NOT NULL,
  name_key VARCHAR(28) NOT NULL UNIQUE,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- How many tournaments someone played and the day of the last one (the manager's check-in list).
-- api/players.js adds these columns itself when they are missing.
ALTER TABLE players
  ADD COLUMN IF NOT EXISTS played INTEGER NOT NULL DEFAULT 0,
  ADD COLUMN IF NOT EXISTS last_played DATE;

-- Helpful for the alphabetical list used by the app.
CREATE INDEX IF NOT EXISTS players_name_idx ON players (name);
