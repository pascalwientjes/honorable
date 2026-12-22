import { PlayerError, isDay, cleanName, playerId } from './players.js';
export function tournamentId(id) {
  if (typeof id !== 'string' || !/^[\w-]{4,100}$/.test(id)) throw new PlayerError('Invalid tournament ID.');
  return id;
}
export function validateTournamentDelete(value) {
  const id = tournamentId(value?.id);
  if (value.confirm !== 'DELETE TOURNAMENT') throw new PlayerError('Confirm tournament deletion.');
  return id;
}
export function validateTournament(value, admin = false) {
  tournamentId(value?.id);
  if (typeof value.startedAt !== 'string' || !Number.isFinite(Date.parse(value.startedAt)) || Date.parse(value.startedAt) > Date.now() + 86400000) throw new PlayerError('Invalid start time.');
  if (!isDay(value.day)) throw new PlayerError('Enter a valid tournament date.');
  if (!Number.isInteger(value.revision) || value.revision < 0 || value.revision > 12) throw new PlayerError('Invalid round count.');
  if (typeof value.finished !== 'boolean') throw new PlayerError('Select the tournament status.');
  if (!Array.isArray(value.results) || value.results.length < 1 || value.results.length > 64) throw new PlayerError('A tournament needs 1–64 players.');
  const seen = new Set();
  const ids = new Set();
  const results = value.results.map(row => {
    if (!row || typeof row !== 'object') throw new PlayerError('Invalid player result.');
    const name = cleanName(row.name);
    if (!name || name !== row.name || /[\u0000-\u001f\u007f]/.test(name) || seen.has(name.toLowerCase())) throw new PlayerError('Enter distinct player names of 1–28 characters.');
    seen.add(name.toLowerCase());
    if (admin && row.playerId != null) {
      const id = playerId(row.playerId);
      if (ids.has(id)) throw new PlayerError('A player can only appear once per tournament.');
      ids.add(id);
    }
    if (!Number.isInteger(row.points) || row.points < 0 || row.points > 48) throw new PlayerError('Points must be a whole number from 0 to 48.');
    return { name, points: row.points, ...(admin && row.playerId != null ? {playerId: playerId(row.playerId)} : {}) };
  });
  return { startedAt: new Date(value.startedAt).toISOString(), id: value.id, day: value.day, revision: value.revision, finished: value.finished, results };
}
