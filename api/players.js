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
  let body;
  if (typeof request.json === 'function') body = await request.json();
  else if (request.body && typeof request.body === 'string') body = JSON.parse(request.body);
  else body = request.body;
  return body && typeof body === 'object' ? body : {};
}

function getQueryParam(request, name) {
  if (request.query && typeof request.query[name] === 'string') return request.query[name];
  const requestUrl = request.url || '';
  return new URL(requestUrl, 'http://localhost').searchParams.get(name) || '';
}

// The table and its columns are checked once per function instance: ALTER TABLE locks the table even when there is
// nothing to add.
let tableReady = null;
function ensureTable() {
  tableReady ??= createTable().catch((error) => {
    tableReady = null;
    throw error;
  });
  return tableReady;
}

async function createTable() {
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

// A real date from 2020 up to tomorrow (UTC): a phone with a wrong clock must not pin "played last time" for good,
// since last_played never moves back.
function isDay(value) {
  if (typeof value !== 'string' || !/^\d{4}-\d{2}-\d{2}$/.test(value)) return false;
  const date = new Date(`${value}T00:00:00Z`);
  if (Number.isNaN(date.getTime()) || !date.toISOString().startsWith(value)) return false;
  const tomorrow = Date.now() + 24 * 60 * 60 * 1000;
  return value >= '2020-01-01' && date.getTime() <= tomorrow;
}

// The players of a tournament that started on `day` (the organiser's date). Each counts once per day; a name not in
// the database yet is added. A late report of an earlier day still counts, but never moves last_played back.
async function recordPlayed(body) {
  const day = body.day;
  const given = Array.isArray(body.played) ? body.played : [];
  const names = given.length > 64 ? [] : given.map(cleanName).filter(Boolean);
  if (!isDay(day) || names.length === 0) {
    return { error: 'A day (YYYY-MM-DD) and 1 to 64 player names are required.', status: 400 };
  }
  await ensureTable();
  const seen = new Set();
  for (const name of names) {
    const nameKey = name.toLocaleLowerCase();
    if (seen.has(nameKey)) continue;
    seen.add(nameKey);
    await getDatabase()`
      INSERT INTO players (name, name_key, played, last_played) VALUES (${name}, ${nameKey}, 1, ${day}::date)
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
