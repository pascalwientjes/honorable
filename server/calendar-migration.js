import seed from './calendar-seed.json' with { type: 'json' };
import { occursOn, occurrenceId } from './recurrence.js';

// Run in a single transaction under an advisory lock. The marker is checked inside
// every statement as a second function instance can have passed the initial check.
export async function migrateCalendar(sql) {
  const applied = await sql`SELECT version FROM calendar_migrations WHERE version=${seed.version}`;
  if (applied.length) return;
  const existing = await sql`SELECT id, data FROM calendar_events`;
  const links = linkLegacyEdits(existing, seed.series);
  await sql.transaction([
    sql`SELECT pg_advisory_xact_lock(733921842)`,
    sql`INSERT INTO calendar_series (id, data, updated_by)
        SELECT item->>'id', item, 'migration-v1' FROM jsonb_array_elements(${JSON.stringify(seed.series)}::jsonb) item
        WHERE NOT EXISTS (SELECT 1 FROM calendar_migrations WHERE version=${seed.version})
        ON CONFLICT (id) DO NOTHING`,
    sql`INSERT INTO calendar_events (id, data, updated_by)
        SELECT item->>'id', item, 'migration-v1' FROM jsonb_array_elements(${JSON.stringify(seed.events)}::jsonb) item
        WHERE NOT EXISTS (SELECT 1 FROM calendar_migrations WHERE version=${seed.version})
        ON CONFLICT (id) DO NOTHING`,
    sql`UPDATE calendar_events e SET data=e.data || (item - 'id')
        FROM jsonb_array_elements(${JSON.stringify(links)}::jsonb) item
        WHERE e.id=item->>'id' AND NOT (e.data ? 'seriesId')
        AND NOT EXISTS (SELECT 1 FROM calendar_migrations WHERE version=${seed.version})`,
    sql`INSERT INTO calendar_migrations (version) VALUES (${seed.version}) ON CONFLICT DO NOTHING`,
  ]);
}

export function linkLegacyEdits(existing, series) {
  const links = [];
  for (const row of existing) {
    if (row.data.seriesId) continue;
    const originalDate = row.id.slice(-10);
    const master = series.find(s => occurrenceId(s, originalDate) === row.id && occursOn(s, originalDate));
    if (master) links.push({ id: row.id, seriesId: master.id, occurrenceDate: originalDate });
  }
  return links;
}
