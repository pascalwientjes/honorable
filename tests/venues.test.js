import { test } from 'node:test';
import assert from 'node:assert/strict';
import { validateVenue, attachVenues, validateVenueSelection } from '../server/venues.js';
import { initialVenues, migrateVenues } from '../server/venue-migration.js';
import calendarSeed from '../server/calendar-seed.json' with { type: 'json' };
import { expandSchedule, makeOccurrence } from '../server/recurrence.js';
const valid = { id: 'my-new-venue', name: 'A new venue', address: 'Example street 12, Arnhem', location: '', website: 'https://example.com/', description: 'Accessible entrance\nArrive ten minutes early.', email: 'events@example.com', phone: '+31 (0)26 123 4567', online: false, archived: false };

test('new venues accept an address, named location or coordinates, and support online venues', () => {
  assert.equal(validateVenue(valid).name, valid.name);
  assert.equal(validateVenue({ ...valid, address: '', location: '51.9851,5.8987' }).location, '51.9851,5.8987');
  assert.equal(validateVenue({ ...valid, address: '', location: 'Example Hall, Arnhem, Netherlands' }).address, '');
  assert.equal(validateVenue({ ...valid, online: true, address: '', location: '' }).online, true);
});
test('venue validation rejects unsafe links, contact data, map lengths and invalid identities', () => {
  for (const change of [{ id: '../bad' }, { id: '' }, { name: ' ' }, { name: 'a'.repeat(161) }, { address: '', location: '' }, { location: 'Bad\nlocation' }, { location: '界'.repeat(500) }, { website: 'javascript:alert(1)' }, { website: 'http://example.com' }, { website: 'https://user:password@example.com' }, { email: 'a@example.com\r\nBcc: other@example.com' }, { email: 'not-an-email' }, { phone: 'tel:alert(1)' }, { online: 'false' }, { archived: 0 }]) {
    assert.throws(() => validateVenue({ ...valid, ...change }), JSON.stringify(change));
  }
});
test('migration retains all existing venue IDs and date/series/exception references', () => {
  const ids = new Set(initialVenues.map(venue => validateVenue(venue).id));
  assert.equal(ids.size, 4);
  for (const event of [...calendarSeed.series, ...calendarSeed.events]) assert(ids.has(event.venue), event.id);
  const dates = expandSchedule(calendarSeed.series, calendarSeed.events, '2027-01-01', '2027-12-31');
  const withVenues = attachVenues(dates, initialVenues);
  assert.deepEqual(withVenues.map(e => e.id), dates.map(e => e.id));
  assert(withVenues.every(e => e.venueDetails.id === e.venue));
});
test('editing a venue updates its information on singles, recurring dates and exceptions without rewriting event records', () => {
  const master = calendarSeed.series.find(s => s.venue === 'GamerzParadize');
  const exception = { ...makeOccurrence(master, '2027-01-08'), titleEn: 'An exception' };
  const single = { ...exception, id: 'standalone', seriesId: undefined, occurrenceDate: undefined, date: '2027-01-09' };
  const dates = expandSchedule([master], [exception, single], '2027-01-01', '2027-01-31');
  const before = structuredClone(dates);
  const changed = initialVenues.map(v => v.id === master.venue ? { ...v, name: 'Renamed venue', address: 'New address 4', location: '52.1,5.2', website: 'https://new.example.com' } : v);
  const updated = attachVenues(dates, changed);
  assert(updated.every(e => e.venueDetails.name === 'Renamed venue' && e.venueDetails.address === 'New address 4'));
  assert(updated.some(e => e.id === exception.id)); assert(updated.some(e => e.id === single.id));
  assert.deepEqual(dates, before);
});
test('archiving a venue prevents new assignments and preserves existing dates and series', () => {
  const archived = { ...validateVenue(valid), archived: true };
  assert.throws(() => validateVenueSelection(archived));
  assert.throws(() => validateVenueSelection(archived, 'somewhere-else'));
  assert.doesNotThrow(() => validateVenueSelection(archived, archived.id));
  assert.doesNotThrow(() => validateVenueSelection({ ...archived, archived: false }));
  assert.throws(() => validateVenueSelection(undefined));
  assert.equal(attachVenues([{ id: 'event', venue: archived.id }], [archived])[0].venueDetails.archived, true);
  assert.throws(() => attachVenues([{ id: 'broken', venue: 'missing' }], [archived]));
});
test('venue migration is skipped once applied and never reseeds edited venues', async () => {
  let calls = 0;
  const sql = async () => { calls++; return [{ version: 'calendar-venues-v1' }]; };
  sql.transaction = () => { throw new Error('Already applied migration must not write.'); };
  await migrateVenues(sql); assert.equal(calls, 1);
});
