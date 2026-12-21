import { database } from '../server/database.js';
try {
  const sql = await database();
  const [counts] = await sql`SELECT
    (SELECT count(*)::int FROM calendar_series) AS series,
    (SELECT count(*)::int FROM calendar_venues) AS venues,
    (SELECT count(*)::int FROM calendar_events) AS events_and_exceptions`;
  console.log('Calendar migration applied (or already present).', counts);
} catch {
  console.error('Calendar migration failed. Check DATABASE_URL, database connectivity and schema permissions. No credentials were printed.');
  process.exitCode = 1;
}
