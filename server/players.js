export class PlayerError extends Error {
  constructor(message, status = 400) { super(message); this.status = status; }
}
// Keep the tournament manager's existing name normalization and length limit.
export function cleanName(value) {
  return typeof value === 'string' ? value.trim().replace(/\s+/g, ' ').slice(0, 28) : '';
}
export function isDay(value, now = Date.now()) {
  if (typeof value !== 'string' || !/^\d{4}-\d{2}-\d{2}$/.test(value)) return false;
  const date = new Date(`${value}T00:00:00Z`);
  return Number.isFinite(date.getTime()) && date.toISOString().slice(0, 10) === value
    && value >= '2020-01-01' && date.getTime() <= now + 86400000;
}
export function playerId(value) {
  if (typeof value === 'string' && /^[1-9]\d{0,9}$/.test(value)) value = Number(value);
  if (!Number.isInteger(value) || value < 1 || value > 2147483647) throw new PlayerError('Select a valid player.');
  return value;
}
export function validatePlayerEdit(value, now = Date.now()) {
  if (!value || typeof value !== 'object') throw new PlayerError('Player details are required.');
  const id = playerId(value.id);
  const normalized = typeof value.name === 'string' ? value.name.trim().replace(/\s+/g, ' ') : '';
  if (!normalized || normalized.length > 28 || /[\u0000-\u001f\u007f]/.test(normalized)) throw new PlayerError('Enter a player name of 1–28 characters.');
  if (!Number.isInteger(value.played) || value.played < 0 || value.played > 2147483647) throw new PlayerError('Tournaments played must be a non-negative whole number.');
  const lastPlayed = value.lastPlayed === '' ? null : value.lastPlayed;
  if (lastPlayed !== null && !isDay(lastPlayed, now)) throw new PlayerError('Enter a valid last-played date from 2020 through tomorrow, or leave it empty.');
  return { id, name: cleanName(normalized), played: value.played, lastPlayed };
}
