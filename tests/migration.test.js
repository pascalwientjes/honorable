import { test } from 'node:test';
import assert from 'node:assert/strict';
import seed from '../server/calendar-seed.json' with { type: 'json' };
import { linkLegacyEdits, migrateCalendar } from '../server/calendar-migration.js';
import { prepareSeries } from '../server/calendar-store.js';
import { validateSeries } from '../server/events.js';
import { expandSchedule, makeOccurrence } from '../server/recurrence.js';

test('migration links previous edits using their original ID, even if moved to another year', () => {
  const rows = [
    { id: 'twin-suns-2027-01-08', data: { date: '2028-07-12', titleEn: 'My edited event', deleted: false } },
    { id: 'spelkwartier-2027-01-13', data: { date: '2027-01-13', deleted: true } },
    { id: 'my-custom-date', data: { date: '2027-01-08' } },
    { id: 'premier-2027-01-15', data: { seriesId: 'already-linked', occurrenceDate: '2027-01-15' } },
  ];
  const original = structuredClone(rows);
  assert.deepEqual(linkLegacyEdits(rows, seed.series), [
    { id: 'twin-suns-2027-01-08', seriesId: 'gamerz-twin-suns-second', occurrenceDate: '2027-01-08' },
    { id: 'spelkwartier-2027-01-13', seriesId: 'spelkwartier-rotation-2', occurrenceDate: '2027-01-13' },
  ]);
  assert.deepEqual(rows, original, 'Migration must not replace the saved event content.');
});
test('an applied migration never reimports or overwrites administrator changes', async () => {
  let calls = 0;
  const sql = async () => { calls++; return [{ version: seed.version }]; };
  sql.transaction = () => { throw new Error('An applied migration must not write.'); };
  await migrateCalendar(sql);
  assert.equal(calls, 1);
});
test('converting a standalone event keeps its ID on the first actual occurrence, not an unmatched start date', () => {
  const original = seed.events.find(e => !e.seriesId);
  const event = { ...original, id: 'original-standalone', date: '2027-01-01' };
  const series = validateSeries({ ...event, recurrence: { frequency: 'monthly', interval: 1, weekdays: [5], monthMode: 'weekday', monthWeeks: [2] } });
  const { saved, converting } = prepareSeries(series, null, event);
  assert.equal(converting, true);
  const dates = expandSchedule([saved], [], '2027-01-01', '2027-02-28');
  assert.equal(dates[0].date, '2027-01-08');
  assert.equal(dates[0].id, event.id);
  assert.equal(dates[1].id, 'original-standalone-2027-02-12');
  const firstOverride = { ...makeOccurrence(saved, '2027-01-08'), titleEn: 'Edited once' };
  const updated = prepareSeries({ ...series, titleEn: 'Changed whole series' }, saved, firstOverride);
  assert.equal(updated.converting, false);
  assert.deepEqual(updated.saved.idOverrides, saved.idOverrides);
});
test('series edits retain imported identity and existing exceptions, and reject invalid conversions', () => {
  const old = seed.series[0];
  const changed = validateSeries({ ...old, recurrence: { ...old.recurrence, monthWeeks: [1, 2, 4] }, titleEn: 'New series title' });
  const { saved } = prepareSeries(changed, old, null);
  assert.deepEqual(saved.identity, old.identity);
  assert.equal(saved.idPrefix, old.idPrefix);
  assert.equal(saved.titleEn, 'New series title');
  const exception = makeOccurrence(old, '2027-01-08');
  assert.throws(() => prepareSeries({ ...changed, id: exception.id }, null, exception));
  const tooShort = { ...changed, date: '2027-01-01', recurrence: { ...changed.recurrence, monthWeeks: [2], until: '2027-01-02' } };
  assert.throws(() => prepareSeries(tooShort, null, { id: tooShort.id }));
});
