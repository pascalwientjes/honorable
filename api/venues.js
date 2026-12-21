import { database } from '../server/database.js';
import { session, sameOrigin, body } from '../server/auth.js';
import { validateVenue, VenueError } from '../server/venues.js';
export default async function handler(req, res) {
  res.setHeader('Cache-Control', 'no-store');
  try {
    if (!['GET', 'POST'].includes(req.method)) { res.setHeader('Allow', 'GET, POST'); return res.status(405).end(); }
    const includeArchived = new URL(req.url || '', 'https://localhost').searchParams.get('includeArchived') === '1';
    if (req.method === 'POST' && !sameOrigin(req)) return res.status(403).json({ error: 'Invalid origin.' });
    const user = req.method === 'POST' || includeArchived ? await session(req) : null;
    if ((req.method === 'POST' || includeArchived) && !user) return res.status(401).json({ error: 'Sign in and complete two-factor authentication.' });
    if (req.method === 'GET') {
      const sql = await database();
      const rows = await sql`SELECT data FROM calendar_venues ORDER BY lower(data->>'name'), id`;
      return res.json(rows.map(row => row.data).filter(venue => includeArchived || !venue.archived));
    }
    const venue = validateVenue(body(req));
    const sql = await database();
    await sql`INSERT INTO calendar_venues (id, data, updated_by) VALUES (${venue.id}, ${JSON.stringify(venue)}::jsonb, ${user.subject})
      ON CONFLICT (id) DO UPDATE SET data=EXCLUDED.data, updated_by=EXCLUDED.updated_by, updated_at=now()`;
    return res.json(venue);
  } catch (error) {
    if (error instanceof VenueError || error instanceof SyntaxError) return res.status(400).json({ error: error instanceof SyntaxError ? 'Invalid venue data.' : error.message });
    return res.status(503).json({ error: 'The venue database is unavailable.' });
  }
}
