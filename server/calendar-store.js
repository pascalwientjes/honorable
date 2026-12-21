import { attachVenues, requireVenue } from './venues.js';
import { expandSchedule, occursOn, occurrenceId, firstOccurrenceDate } from './recurrence.js';

export async function listEvents(sql, from, to, includeCancelled = false) {
  // One database snapshot prevents a series conversion from appearing twice or disappearing mid-read.
  const [snapshot] = await sql`SELECT
    COALESCE((SELECT jsonb_agg(data ORDER BY id) FROM calendar_series), '[]'::jsonb) AS series,
    COALESCE((SELECT jsonb_agg(data ORDER BY id) FROM calendar_events), '[]'::jsonb) AS events,
    COALESCE((SELECT jsonb_agg(data ORDER BY id) FROM calendar_venues), '[]'::jsonb) AS venues`;
  return attachVenues(expandSchedule(snapshot.series, snapshot.events, from, to, includeCancelled), snapshot.venues);
}
export async function saveEvent(sql, event, subject) {
  const [existing] = await sql`SELECT data FROM calendar_events WHERE id=${event.id}`;
  if (existing?.data.seriesId && !event.seriesId) throw new Error('Keep the original series link when editing an occurrence.');
  let previousVenueId = existing?.data.venue;
  if (event.seriesId) {
    const [row] = await sql`SELECT data FROM calendar_series WHERE id=${event.seriesId}`;
    if (!row || occurrenceId(row.data, event.occurrenceDate) !== event.id) throw new Error('This occurrence does not belong to the series.');
    previousVenueId ||= row.data.venue;
    const saved = existing?.data;
    if (!saved && !occursOn(row.data, event.occurrenceDate)) throw new Error('This occurrence is no longer in the series. Reload the calendar.');
    if (saved?.seriesId && (saved.seriesId !== event.seriesId || saved.occurrenceDate !== event.occurrenceDate)) throw new Error('The original occurrence cannot be changed.');
  }
  await requireVenue(sql, event.venue, previousVenueId);
  const [master] = await sql`SELECT id FROM calendar_series WHERE id=${event.id}`;
  if (master && !event.seriesId) throw new Error('Edit this recurring series through its series editor.');
  await sql`INSERT INTO calendar_events (id, data, updated_by) VALUES (${event.id}, ${JSON.stringify(event)}::jsonb, ${subject})
    ON CONFLICT (id) DO UPDATE SET data=EXCLUDED.data, updated_by=EXCLUDED.updated_by, updated_at=now()`;
  return event;
}
export async function saveSeries(sql, series, subject) {
  const [existing] = await sql`SELECT data FROM calendar_series WHERE id=${series.id}`;
  const [single] = await sql`SELECT data FROM calendar_events WHERE id=${series.id}`;
  await requireVenue(sql, series.venue, existing?.data.venue || single?.data.venue);
  const { saved, converting } = prepareSeries(series, existing?.data, single?.data);
  await sql.transaction([
    sql`INSERT INTO calendar_series (id, data, updated_by) VALUES (${series.id}, ${JSON.stringify(saved)}::jsonb, ${subject})
        ON CONFLICT (id) DO UPDATE SET data=EXCLUDED.data, updated_by=EXCLUDED.updated_by, updated_at=now()`,
    ...(converting ? [sql`DELETE FROM calendar_events WHERE id=${series.id}`] : []),
  ]);
  return saved;
}

export function prepareSeries(series, existing, single) {
  if (single?.seriesId && !existing) throw new Error('A single occurrence cannot be converted into a separate series. Create a new date instead.');
  const saved = { ...series, idPrefix: existing?.idPrefix || series.id };
  if (existing?.identity) saved.identity = existing.identity;
  if (existing?.idOverrides) saved.idOverrides = existing.idOverrides;
  const converting = Boolean(single && !existing);
  if (converting) {
    const first = firstOccurrenceDate(saved);
    if (!first) throw new Error('The repeat pattern has no occurrence before its end date.');
    saved.idOverrides = { [first]: series.id };
  }
  return { saved, converting };
}
