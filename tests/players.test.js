import { test } from 'node:test';
import assert from 'node:assert/strict';
import { cleanName, isDay, playerId, validatePlayerEdit } from '../server/players.js';
import { updatePlayer, deletePlayer } from '../server/players-store.js';
const now = Date.parse('2026-12-21T12:00:00Z');
const valid = { id: 12, name: '  José   Smith ', played: 4, lastPlayed: '2024-02-29' };
test('admin edits normalize names while preserving player identity and statistics', () => {
  assert.deepEqual(validatePlayerEdit(valid, now), { ...valid, name: 'José Smith' });
  assert.equal(validatePlayerEdit({ ...valid, lastPlayed: '' }, now).lastPlayed, null);
  assert.equal(cleanName('  A   B  '), 'A B');
  assert.equal(cleanName('x'.repeat(40)).length, 28);
});
test('player edits reject invalid identities, names, statistics and dates', () => {
  for (const id of [0, -1, 1.5, '01', '1x', [], 2147483648]) assert.throws(() => playerId(id));
  assert.equal(playerId('12'), 12);
  for (const change of [{name:''}, {name:'x'.repeat(29)}, {name:'a\0b'}, {played:-1}, {played:1.5}, {played:'2'}, {lastPlayed:'2025-02-29'}, {lastPlayed:'2026-12-23'}, {lastPlayed:'2019-12-31'}]) {
    assert.throws(() => validatePlayerEdit({ ...valid, ...change }, now));
  }
  assert.equal(isDay('2024-02-29', now), true);
  assert.equal(isDay('2026-12-22', now), true);
  assert.equal(isDay('2024-02-30', now), false);
});
test('database updates use stable IDs and report collisions without merging players', async () => {
  const player = validatePlayerEdit(valid, now);
  let query, values;
  const result = await updatePlayer(async (parts, ...params) => { query = parts.join('?'); values = params; return [player]; }, player);
  assert.equal(result.id, 12);
  assert.match(query, /WHERE id=\?/);
  assert.deepEqual(values, ['José Smith', 'josé smith', 4, '2024-02-29', 12]);
  await assert.rejects(updatePlayer(async () => { throw Object.assign(new Error(), {code:'23505'}); }, player), {status:409});
  await assert.rejects(updatePlayer(async () => [], player), {status:404});
});
test('deletion targets one stable player ID and reports a stale player', async () => {
  let query, values;
  assert.deepEqual(await deletePlayer(async (parts, ...params) => { query=parts.join('?'); values=params; return [{id:12}]; }, 12), {ok:true,id:12});
  assert.match(query, /WHERE id=\? RETURNING id/); assert.deepEqual(values, [12]);
  await assert.rejects(deletePlayer(async () => [], 12), {status:404});
});
