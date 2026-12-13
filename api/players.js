import { neon } from '@neondatabase/serverless';

const databaseUrl = process.env.DATABASE_URL
  || process.env.POSTGRES_URL
  || process.env.POSTGRES_DATABASE_URL
  || process.env.POSTGRESS_DATABASE_URL;
const sql = databaseUrl ? neon(databaseUrl) : null;

function getDatabase() {
  if (!sql) throw new Error('DATABASE_URL or POSTGRES_URL is not configured.');
  return sql;
}

function cleanName(value) {
  return typeof value === 'string' ? value.trim().replace(/\s+/g, ' ').slice(0, 28) : '';
}

async function getRequestBody(request) {
  // Vercel's Node serverless runtime exposes the parsed payload as `body`,
  // while Fetch-style requests expose it through `json()`.
  if (typeof request.json === 'function') return request.json();
  if (request.body && typeof request.body === 'string') return JSON.parse(request.body);
  return request.body || {};
}

function getQueryParam(request, name) {
  if (request.query && typeof request.query[name] === 'string') return request.query[name];
  const requestUrl = request.url || '';
  return new URL(requestUrl, 'http://localhost').searchParams.get(name) || '';
}

async function ensureTable() {
  await getDatabase()`CREATE TABLE IF NOT EXISTS players (
    id SERIAL PRIMARY KEY,
    name VARCHAR(28) NOT NULL,
    name_key VARCHAR(28) NOT NULL UNIQUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  )`;
  // How many tournaments someone played and the day of the last one, for the manager's check-in list.
  await getDatabase()`ALTER TABLE players
    ADD COLUMN IF NOT EXISTS played INTEGER NOT NULL DEFAULT 0,
    ADD COLUMN IF NOT EXISTS last_played DATE`;
}

// A plain list of names, as the old manager reads it; with ?details=1 also how often and when each played.
async function listPlayers(request) {
  try {
    await ensureTable();
    if (getQueryParam(request, 'details') !== '1') {
      const rows = await getDatabase()`SELECT name FROM players ORDER BY name ASC`;
      return rows.map((row) => row.name);
    }
    const rows = await getDatabase()`
      SELECT name, played, to_char(last_played, 'YYYY-MM-DD') AS last_played FROM players ORDER BY name ASC
    `;
    return rows.map((row) => ({ name: row.name, played: row.played, lastPlayed: row.last_played }));
  } catch (error) {
    console.error(error);
    throw new Error('Player database is not configured.');
  }
}

function isDay(value) {
  if (typeof value !== 'string' || !/^\d{4}-\d{2}-\d{2}$/.test(value)) return false;
  const date = new Date(`${value}T00:00:00Z`);
  return !Number.isNaN(date.getTime()) && date.toISOString().startsWith(value);
}

// The players of a tournament that started on `day` (the organiser's date). Each counts once per day; a name not in
// the database yet is added. A late report of an earlier day still counts, but never moves last_played back.
async function recordPlayed(body) {
  const day = body.day;
  const names = Array.isArray(body.played) ? body.played.map(cleanName).filter(Boolean) : [];
  if (!isDay(day) || names.length === 0 || names.length > 64) {
    return { error: 'A day (YYYY-MM-DD) and 1 to 64 player names are required.', status: 400 };
  }
  await ensureTable();
  const seen = new Set();
  for (const name of names) {
    const nameKey = name.toLocaleLowerCase();
    if (seen.has(nameKey)) continue;
    seen.add(nameKey);
    await getDatabase()`
      INSERT INTO players (name, name_key, played, last_played) VALUES (${name}, ${nameKey}, 1, ${day})
      ON CONFLICT (name_key) DO UPDATE SET
        played = players.played + CASE WHEN players.last_played IS DISTINCT FROM EXCLUDED.last_played THEN 1 ELSE 0 END,
        last_played = GREATEST(players.last_played, EXCLUDED.last_played)
    `;
  }
  return { ok: true };
}

async function addPlayer(request) {
  try {
    const body = await getRequestBody(request);
    if (body.played !== undefined) return await recordPlayed(body);
    const name = cleanName(body.name);
    if (!name) return { error: 'Enter a player name.', status: 400 };
    await ensureTable();
    const nameKey = name.toLocaleLowerCase();
    const result = await getDatabase()`
      INSERT INTO players (name, name_key) VALUES (${name}, ${nameKey})
      ON CONFLICT (name_key) DO UPDATE SET name = players.name
      RETURNING name
    `;
    return { name: result[0].name };
  } catch (error) {
    console.error(error);
    throw new Error('Could not save player.');
  }
}

async function removePlayer(request) {
  try {
    const name = cleanName(getQueryParam(request, 'name'));
    if (!name) return { error: 'Player name is required.', status: 400 };
    await ensureTable();
    await getDatabase()`DELETE FROM players WHERE name_key = ${name.toLocaleLowerCase()}`;
    return { ok: true };
  } catch (error) {
    console.error(error);
    throw new Error('Could not delete player.');
  }
}

export default async function handler(request, response) {
  try {
    if (request.method === 'GET') return response.status(200).json(await listPlayers(request));
    if (request.method === 'POST') {
      const result = await addPlayer(request);
      return response.status(result.status || 200).json(result.status ? { error: result.error } : result);
    }
    if (request.method === 'DELETE') {
      const result = await removePlayer(request);
      return response.status(result.status || 200).json(result.status ? { error: result.error } : result);
    }
    return response.status(405).json({ error: 'Method not allowed.' });
  } catch (error) {
    console.error(error);
    return response.status(500).json({ error: error.message || 'Player database error.' });
  }
}
