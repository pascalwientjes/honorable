// Existing IDs are retained so every single date, recurring series and exception stays linked.
export const initialVenues = [
  { id: 'GamerzParadize', name: 'GamerzParadize', address: 'Looierstraat 50, 6811 AZ Arnhem', location: 'Looierstraat 50, 6811 AZ Arnhem', website: 'https://gamerzparadize.nl/', online: false },
  { id: 'Spelkwartier', name: 'Spelkwartier', address: 'Steenstraat 4, 6828 CJ Arnhem', location: 'Steenstraat 4, 6828 CJ Arnhem', website: 'https://spelkwartier.nl/', online: false },
  { id: 'Jaarbeurs', name: 'Jaarbeurs', address: 'Jaarbeursplein, 3521 AL Utrecht', location: 'Jaarbeursplein, 3521 AL Utrecht', website: 'https://www.fanfinity.gg/event/star-wars-unlimited-regional-championship-utrecht-2026/', online: false },
  { id: 'Online', name: 'Online', address: '', location: '', website: 'https://starwarsunlimited.com/articles/unlimited-icons', online: true },
].map(venue => ({ ...venue, description: '', email: '', phone: '', archived: false }));
export async function migrateVenues(sql) {
  const version = 'calendar-venues-v1';
  const applied = await sql`SELECT version FROM calendar_migrations WHERE version=${version}`;
  if (applied.length) return;
  await sql.transaction([
    sql`SELECT pg_advisory_xact_lock(733921842)`,
    sql`INSERT INTO calendar_venues (id, data, updated_by)
      SELECT item->>'id', item, 'migration-v1' FROM jsonb_array_elements(${JSON.stringify(initialVenues)}::jsonb) item
      WHERE NOT EXISTS (SELECT 1 FROM calendar_migrations WHERE version=${version}) ON CONFLICT (id) DO NOTHING`,
    sql`INSERT INTO calendar_migrations (version) VALUES (${version}) ON CONFLICT DO NOTHING`,
  ]);
}
