import { VenueError } from '../server/venues.js';
import { database } from '../server/database.js';
import { session, sameOrigin, body } from '../server/auth.js';
import { validateEvent } from '../server/events.js';
import { validDate, stamp } from '../server/recurrence.js';
import { listEvents, saveEvent } from '../server/calendar-store.js';
export default async function handler(req, res) {
  res.setHeader('Cache-Control', 'no-store');
  try {
    if (req.method === 'GET') {
      const query = new URL(req.url || '', 'https://localhost').searchParams;
      const year = query.get('year') || String(new Date().getUTCFullYear());
      const from = query.get('from') || `${year}-01-01`, to = query.get('to') || `${year}-12-31`;
      if (!validDate(from) || !validDate(to) || from > to || stamp(to) - stamp(from) > 365 * 86400000) return res.status(400).json({ error: 'Choose a valid date range of at most 366 days between 2020 and 2100.' });
      const includeCancelled = query.get('includeCancelled') === '1';
      if (includeCancelled && !await session(req)) return res.status(401).json({ error: 'Please sign in.' });
      return res.json(await listEvents(await database(), from, to, includeCancelled));
    }
    if (req.method !== 'POST') { res.setHeader('Allow', 'GET, POST'); return res.status(405).end(); }
    if (!sameOrigin(req)) return res.status(403).json({ error: 'Invalid origin.' });
    const user = await session(req);
    if (!user) return res.status(401).json({ error: 'Sign in and complete two-factor authentication.' });
    let event;
    try { event = validateEvent(body(req)); } catch (error) { return res.status(400).json({ error: error.message }); }
    try { return res.json(await saveEvent(await database(), event, user.subject)); }
    catch (error) { if (error.message.startsWith('This occurrence') || error.message.startsWith('Keep the original') || error.message.startsWith('The original') || error.message.startsWith('Edit this recurring')) return res.status(409).json({ error: error.message }); throw error; }
  } catch (error) {
    if (error instanceof VenueError) return res.status(400).json({ error: error.message });
    return res.status(503).json({ error: 'The calendar database is unavailable.' }); }
}
