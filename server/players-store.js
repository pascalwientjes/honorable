import { PlayerError } from './players.js';
let sql;
let ready;
export async function playerDatabase() {
  const url = process.env.DATABASE_URL || process.env.POSTGRES_URL || process.env.POSTGRES_DATABASE_URL || process.env.POSTGRESS_DATABASE_URL;
  if (!url) throw new Error('Player database is not configured.');
  if (!sql) {
    const { neon } = await import('@neondatabase/serverless');
    sql = neon(url);
  }
  ready ||= initialize().catch(error => { ready = null; throw error; });
  await ready;
  return sql;
}
async function initialize() {
  await sql`CREATE TABLE IF NOT EXISTS players (
    id SERIAL PRIMARY KEY,
    name VARCHAR(28) NOT NULL,
    name_key VARCHAR(28) NOT NULL UNIQUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
  )`;
  await sql`ALTER TABLE players ADD COLUMN IF NOT EXISTS played INTEGER NOT NULL DEFAULT 0,
    ADD COLUMN IF NOT EXISTS last_played DATE`;
}
export async function listAdminPlayers(sql) {
  return sql`SELECT id, name, played, to_char(last_played, 'YYYY-MM-DD') AS "lastPlayed",
    to_char(created_at AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS"Z"') AS "createdAt"
    FROM players ORDER BY lower(name), name, id`;
}
export async function updatePlayer(sql, player) {
  let rows;
  try {
    rows = await sql`UPDATE players SET name=${player.name}, name_key=${player.name.toLocaleLowerCase()},
      played=${player.played}, last_played=${player.lastPlayed}::date WHERE id=${player.id}
      RETURNING id, name, played, to_char(last_played, 'YYYY-MM-DD') AS "lastPlayed",
      to_char(created_at AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS"Z"') AS "createdAt"`;
  } catch (error) {
    if (error.code === '23505') throw new PlayerError('A player with this name already exists. Choose another name.', 409);
    throw error;
  }
  if (!rows.length) throw new PlayerError('This player no longer exists. Reload the player list.', 404);
  return rows[0];
}
export async function deletePlayer(sql, id) {
  const rows = await sql`DELETE FROM players WHERE id=${id} RETURNING id`;
  if (!rows.length) throw new PlayerError('This player no longer exists. Reload the player list.', 404);
  return { ok: true, id: rows[0].id };
}
