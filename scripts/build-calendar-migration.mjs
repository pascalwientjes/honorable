// Run once when deliberately updating the initial migration, never during deployment.
// First export the frozen legacy calendar: cargo run --manifest-path web/Cargo.toml --bin calendar_seed -- /tmp/calendar-legacy
import { readFileSync, writeFileSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { validateSeries } from '../server/events.js';
import { expandSchedule, occursOn, makeOccurrence } from '../server/recurrence.js';
const directory = process.argv[2];
if (!directory) throw new Error('Provide the directory exported by calendar_seed.');
const readYear = year => JSON.parse(readFileSync(`${directory}/${year}.json`, 'utf8'));
const source = readYear(2020);
const template = id => { const event = source.find(e => e.id === id); if (!event) throw new Error(`Missing ${id}`); return event; };
function rule(frequency, extra) { return { frequency, interval: 1, until: '', weekdays: [5], monthMode: 'weekday', monthWeeks: [1], resetYearly: false, weekOffset: 0, ...extra }; }
function series(id, prefix, original, recurrence) {
  const record = validateSeries({ ...template(original), id, recurrence });
  return { ...record, idPrefix: prefix, identity: { date: record.date, recurrence: record.recurrence } };
}
const recurring = [
  series('gamerz-twin-suns-second', 'twin-suns', 'twin-suns-2020-01-10', rule('monthly', { monthWeeks: [2] })),
  series('gamerz-twin-suns-fourth', 'twin-suns', 'twin-suns-2020-01-24', rule('monthly', { monthWeeks: [4] })),
  series('gamerz-premier', 'premier', 'premier-2020-01-03', rule('monthly', { monthWeeks: [1, 3, 5] })),
  ...[1, 8, 15, 22].map((day, offset) => series(`spelkwartier-rotation-${offset + 1}`, 'spelkwartier', `spelkwartier-2020-01-${String(day).padStart(2, '0')}`, rule('weekly', { interval: 4, weekdays: [3], monthMode: 'day', resetYearly: true, weekOffset: offset }))),
];
const events = [2026, 2027].flatMap(readYear).filter(e => !/^(twin-suns|premier|spelkwartier)-/.test(e.id));
for (const date of ['2026-10-30', '2026-12-18', '2026-12-25', '2027-01-01', '2027-02-05', '2027-02-10']) {
  const master = recurring.find(s => occursOn(s, date) && (date === '2027-02-10' ? s.venue === 'Spelkwartier' : s.venue === 'GamerzParadize'));
  if (!master) throw new Error(`Missing recurring date ${date}`);
  events.push({ ...makeOccurrence(master, date), deleted: true });
}
const seed = { version: 'calendar-database-v1', series: recurring, events };
const fields = ['id', 'date', 'kind', 'venue', 'titleEn', 'titleNl', 'descriptionEn', 'descriptionNl', 'start', 'end', 'url', 'deleted'];
const digest = items => createHash('sha256').update(JSON.stringify(items.map(e => Object.fromEntries(fields.map(k => [k, e[k]]))).sort((a, b) => a.id.localeCompare(b.id)))).digest('hex');
const expected = {};
for (let year = 2020; year <= 2100; year++) {
  const old = readYear(year), migrated = expandSchedule(recurring, events, `${year}-01-01`, `${year}-12-31`);
  if (digest(old) !== digest(migrated)) throw new Error(`Migration changed dates or details in ${year}`);
  expected[year] = { count: old.length, sha256: digest(old) };
}
writeFileSync(new URL('../server/calendar-seed.json', import.meta.url), JSON.stringify(seed, null, 2) + '\n');
writeFileSync(new URL('../tests/fixtures/legacy-calendar-digests.json', import.meta.url), JSON.stringify(expected, null, 2) + '\n');
console.log(`Created ${recurring.length} series and ${events.length} standalone events/exceptions; exact parity checked for 2020–2100.`);
