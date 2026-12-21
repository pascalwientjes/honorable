import { VenueError } from '../server/venues.js';
import { database } from '../server/database.js';
import { session, sameOrigin, body } from '../server/auth.js';
import { validateSeries } from '../server/events.js';
import { saveSeries } from '../server/calendar-store.js';
export default async function handler(req, res) {
  res.setHeader('Cache-Control', 'no-store');
  try {
    if (!['GET', 'POST'].includes(req.method)) { res.setHeader('Allow', 'GET, POST'); return res.status(405).end(); }
    if (req.method === 'POST' && !sameOrigin(req)) return res.status(403).json({ error: 'Invalid origin.' });
    const user = await session(req);
    if (!user) return res.status(401).json({ error: 'Sign in and complete two-factor authentication.' });
    const sql = await database();
    if (req.method === 'GET') {
      const rows = await sql`SELECT data FROM calendar_series ORDER BY data->>'titleEn', id`;
      return res.json(rows.map(r => r.data));
    }
    let series;
    try { series = validateSeries(body(req)); } catch (error) { return res.status(400).json({ error: error.message }); }
    try { return res.json(await saveSeries(sql, series, user.subject)); }
    catch (error) { if (error.message.startsWith('A single occurrence') || error.message.startsWith('The repeat pattern')) return res.status(409).json({ error: error.message }); throw error; }
  } catch (error) {
    if (error instanceof VenueError) return res.status(400).json({ error: error.message });
    return res.status(503).json({ error: 'The calendar database is unavailable.' }); }
}
