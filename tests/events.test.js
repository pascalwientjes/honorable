import { test } from 'node:test';
import assert from 'node:assert/strict';
import { validateEvent } from '../server/events.js';
const valid = { id: 'premier-2027-01-08', date: '2027-01-08', kind: 'Premier', venue: 'GamerzParadize', titleEn: 'Premier', titleNl: 'Premier', descriptionEn: 'A night\nfor everyone', descriptionNl: '', start: '19:00', end: '23:00', url: 'https://example.com/event', deleted: false };
test('valid edits retain the original event ID even when moved', () => {
  assert.equal(validateEvent({ ...valid, date: '2028-02-29' }).id, valid.id);
  assert.equal(validateEvent({ ...valid, deleted: true }).deleted, true);
  assert.equal(validateEvent({ ...valid, start: '', end: '' }).start, '');
  assert.equal(validateEvent({ ...valid, venue: 'new-venue-123' }).venue, 'new-venue-123');
});
test('rejects invalid dates, fields, links and times', () => {
  for (const change of [{ date: '2027-02-29' }, { date: '2027-02-31' }, { date: '2027-13-01' }, { date: '2101-01-01' }, { id: '../bad' }, { kind: 'Unknown' }, { venue: '../bad' }, { titleEn: '' }, { titleNl: 'a'.repeat(161) }, { url: 'javascript:alert(1)' }, { url: 'http://example.com' }, { start: '19:00', end: '' }, { start: '23:00', end: '19:00' }, { start: '24:00' }, { deleted: 'false' }, { titleEn: 'Bad\r\nURL:bad' }, { url: 'https://example.com\nATTENDEE:bad' }, { titleEn: 'Bad\nTitle' }]) {
    assert.throws(() => validateEvent({ ...valid, ...change }), JSON.stringify(change));
  }
});
