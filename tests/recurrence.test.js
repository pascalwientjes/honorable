import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import seed from '../server/calendar-seed.json' with { type: 'json' };
import expected from './fixtures/legacy-calendar-digests.json' with { type: 'json' };
import { validateSeries } from '../server/events.js';
import { expandSchedule, validateRecurrence, makeOccurrence } from '../server/recurrence.js';
const base = { id: 'test-series', date: '2027-01-01', kind: 'Premier', venue: 'GamerzParadize', titleEn: 'Premier', titleNl: 'Premier', descriptionEn: '', descriptionNl: '', start: '19:00', end: '23:00', url: '', deleted: false };
const master = (rule, extra = {}) => validateSeries({ ...base, ...extra, recurrence: { frequency: 'weekly', interval: 1, ...rule } });
const dates = (item, from, to) => expandSchedule([item], [], from, to).map(e => e.date);

test('migration preserves every existing event ID, date, detail and count for 2020–2100', () => {
  const fields = ['id', 'date', 'kind', 'venue', 'titleEn', 'titleNl', 'descriptionEn', 'descriptionNl', 'start', 'end', 'url', 'deleted'];
  for (const [year, known] of Object.entries(expected)) {
    const events = expandSchedule(seed.series, seed.events, `${year}-01-01`, `${year}-12-31`);
    assert.equal(events.length, known.count, year);
    const canonical = events.map(e => Object.fromEntries(fields.map(k => [k, e[k]]))).sort((a, b) => a.id.localeCompare(b.id));
    assert.equal(createHash('sha256').update(JSON.stringify(canonical)).digest('hex'), known.sha256, year);
  }
});
test('daily intervals keep venue-local times across daylight saving changes and have inclusive end dates', () => {
  const item = master({ frequency: 'daily', interval: 2, until: '2027-03-31' }, { date: '2027-03-25' });
  const events = expandSchedule([item], [], '2027-03-25', '2027-04-04');
  assert.deepEqual(events.map(e => e.date), ['2027-03-25', '2027-03-27', '2027-03-29', '2027-03-31']);
  assert(events.every(e => e.start === '19:00' && e.end === '23:00'));
});
test('weekly intervals use Monday weeks and support multiple weekdays', () => {
  const item = master({ frequency: 'weekly', interval: 2, weekdays: [1, 3] }, { date: '2027-01-06' });
  assert.deepEqual(dates(item, '2027-01-01', '2027-02-01'), ['2027-01-06', '2027-01-18', '2027-01-20', '2027-02-01']);
});
test('monthly rules support second/fourth weekdays, a fifth weekday and the last weekday', () => {
  const item = master({ frequency: 'monthly', monthMode: 'weekday', weekdays: [5], monthWeeks: [2, 4] });
  assert.deepEqual(dates(item, '2027-01-01', '2027-02-28'), ['2027-01-08', '2027-01-22', '2027-02-12', '2027-02-26']);
  const fifth = master({ frequency: 'monthly', monthMode: 'weekday', weekdays: [5], monthWeeks: [5] });
  assert.deepEqual(dates(fifth, '2027-01-01', '2027-03-31'), ['2027-01-29']);
  const last = master({ frequency: 'monthly', monthMode: 'weekday', weekdays: [5], monthWeeks: [-1, 4] });
  assert.deepEqual(dates(last, '2027-02-01', '2027-02-28'), ['2027-02-26']);
});
test('day-of-month and yearly intervals skip dates that do not exist', () => {
  const item = master({ frequency: 'monthly', monthMode: 'day' }, { date: '2027-01-31' });
  assert.deepEqual(dates(item, '2027-01-01', '2027-04-30'), ['2027-01-31', '2027-03-31']);
  const leap = master({ frequency: 'yearly', interval: 1 }, { date: '2024-02-29' });
  assert.deepEqual(dates(leap, '2024-01-01', '2030-12-31'), ['2024-02-29', '2028-02-29']);
  const biennial = master({ frequency: 'yearly', interval: 2 }, { date: '2024-03-01' });
  assert.deepEqual(dates(biennial, '2024-01-01', '2030-12-31'), ['2024-03-01', '2026-03-01', '2028-03-01', '2030-03-01']);
});
test('annual weekly rotations restart even after a year with 53 Wednesdays', () => {
  const rotating = seed.series.filter(s => s.id.startsWith('spelkwartier-rotation'));
  for (const [year, first] of [[2021, '2021-01-06'], [2027, '2027-01-06']]) {
    const events = expandSchedule(rotating, [], `${year}-01-01`, `${year}-02-01`);
    assert.equal(events[0].date, first);
    assert.deepEqual(events.slice(0, 4).map(e => e.kind), ['Premier', 'TwinSuns', 'Premier', 'Draft']);
  }
});
test('moved and cancelled occurrences override originals across year boundaries and survive series edits', () => {
  const item = master({ frequency: 'weekly', weekdays: [5] });
  const moved = { ...makeOccurrence(item, '2027-01-01'), date: '2028-01-03', titleEn: 'Moved one' };
  const cancelled = { ...makeOccurrence(item, '2027-01-08'), deleted: true };
  assert.equal(expandSchedule([item], [moved, cancelled], '2027-01-01', '2027-01-08').length, 0);
  const edited = { ...item, titleEn: 'Updated series' };
  const events = expandSchedule([edited], [moved, cancelled], '2028-01-01', '2028-01-07');
  assert.equal(events.filter(e => e.id === moved.id).length, 1);
  assert.equal(events.find(e => e.id === moved.id).titleEn, 'Moved one');
  assert.equal(events.find(e => e.date === '2028-01-07').titleEn, 'Updated series');
  assert.equal(expandSchedule([item], [cancelled], '2027-01-08', '2027-01-08', true)[0].deleted, true);
});
test('cancelling and restoring the whole series includes its individually edited dates', () => {
  const item = master({ frequency: 'weekly', weekdays: [5] });
  const exception = { ...makeOccurrence(item, '2027-01-01'), titleEn: 'An exception' };
  const cancelled = { ...item, deleted: true };
  assert.equal(expandSchedule([cancelled], [exception], '2027-01-01', '2027-01-08').length, 0);
  assert(expandSchedule([cancelled], [exception], '2027-01-01', '2027-01-08', true).every(e => e.deleted));
  assert.equal(expandSchedule([item], [exception], '2027-01-01', '2027-01-08').length, 2);
});
test('conversion of a standalone event preserves its first calendar ID', () => {
  const item = { ...master({ frequency: 'weekly', weekdays: [5] }), idOverrides: { '2027-01-01': 'old-imported-id' } };
  const events = expandSchedule([item], [], '2027-01-01', '2027-01-08');
  assert.deepEqual(events.map(e => e.id), ['old-imported-id', 'test-series-2027-01-08']);
});
test('empty database stays empty: deleted schedules are never regenerated from code', () => {
  assert.deepEqual(expandSchedule([], [], '2027-01-01', '2027-12-31'), []);
});
test('invalid recurrence, dates and exception metadata are rejected', () => {
  for (const rule of [{ frequency: 'hourly' }, { interval: 0 }, { interval: 1.5 }, { interval: 366 }, { until: '2027-02-29' }, { until: '2026-12-31' }, { weekdays: [] }, { weekdays: [7] }, { weekOffset: -1 }, { weekOffset: 1 }, { resetYearly: 'true' }, { frequency: 'daily', resetYearly: true }, { frequency: 'monthly', monthMode: 'other' }, { frequency: 'monthly', monthMode: 'weekday', monthWeeks: [6] }]) {
    assert.throws(() => master(rule), JSON.stringify(rule));
  }
  assert.throws(() => validateSeries({ ...base, seriesId: 'other', occurrenceDate: '2027-01-01', recurrence: { frequency: 'weekly', interval: 1 } }));
  // Hidden weekday controls must not prevent switching a rule to daily.
  assert.equal(validateRecurrence({ frequency: 'daily', interval: 1, weekdays: [] }, base.date).frequency, 'daily');
});

test('editing imported patterns keeps original IDs and gives added dates unique IDs', () => {
  const originals = seed.series.filter(s => s.id.startsWith('gamerz-twin-suns'));
  const second = { ...originals[0], recurrence: { ...originals[0].recurrence, monthWeeks: [2, 4] } };
  const events = expandSchedule([second, originals[1]], [], '2027-01-01', '2027-01-31');
  assert(events.some(e => e.id === 'twin-suns-2027-01-08'));
  assert(events.some(e => e.id === 'twin-suns-2027-01-22'));
  assert(events.some(e => e.id === 'gamerz-twin-suns-second-2027-01-22'));
  assert.equal(new Set(events.map(e => e.id)).size, events.length);
});
