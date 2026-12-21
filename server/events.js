import { validDate, validateRecurrence } from './recurrence.js';
export function validateEvent(value) {
  const fields = { id: 100, date: 10, kind: 20, venue: 30, titleEn: 160, titleNl: 160, descriptionEn: 4000, descriptionNl: 4000, start: 5, end: 5, url: 2000 };
  if (!value || typeof value !== 'object') throw new Error('An event is required.');
  const event = {};
  for (const [field, length] of Object.entries(fields)) {
    if (typeof value[field] !== 'string' || value[field].length > length || /[\u0000-\u0008\u000b-\u001f\u007f]/.test(value[field])) throw new Error(`Invalid ${field}.`);
    if (!field.startsWith('description') && value[field].includes('\n')) throw new Error(`Invalid ${field}.`);
    event[field] = value[field].trim();
  }
  if (!/^[a-zA-Z0-9_-]+$/.test(event.id)) throw new Error('Invalid event ID.');
  if (!validDate(event.date)) throw new Error('Enter a valid date between 2020 and 2100.');
  if (!['TwinSuns', 'Premier', 'Draft', 'Regional', 'Release', 'Prerelease'].includes(event.kind)) throw new Error('Invalid event type.');
  if (!['GamerzParadize', 'Spelkwartier', 'Jaarbeurs', 'Online'].includes(event.venue)) throw new Error('Invalid venue.');
  if (!event.titleEn || !event.titleNl) throw new Error('Both titles are required.');
  if (event.start || event.end) {
    if (![event.start, event.end].every(v => /^([01]\d|2[0-3]):[0-5]\d$/.test(v)) || event.start >= event.end) throw new Error('End time must be after start time.');
  }
  if (event.url && new URL(event.url).protocol !== 'https:') throw new Error('Use an HTTPS event link.');
  if (typeof value.deleted !== 'boolean') throw new Error('Invalid cancellation flag.');
  event.deleted = value.deleted;
  if (value.seriesId !== undefined || value.occurrenceDate !== undefined) {
    if (typeof value.seriesId !== 'string' || !/^[a-zA-Z0-9_-]{1,60}$/.test(value.seriesId) || !validDate(value.occurrenceDate)) throw new Error('Invalid recurring occurrence.');
    event.seriesId = value.seriesId;
    event.occurrenceDate = value.occurrenceDate;
  }
  return event;
}

export function validateSeries(value) {
  const event = validateEvent(value);
  if (event.id.length > 60 || event.seriesId) throw new Error('Invalid series ID.');
  return { ...event, recurrence: validateRecurrence(value.recurrence, event.date) };
}
