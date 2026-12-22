import { readFileSync } from 'node:fs';

// SWUDB (swudb.com) and SWU-DB are separate services. This is SWU-DB's documented, public set feed.
export const SETS_URL = 'https://api.swu-db.com/sets';
const verifiedSets = JSON.parse(readFileSync(new URL('./swu-sets.json', import.meta.url), 'utf8'));
const SIX_HOURS = 6 * 60 * 60 * 1000;
const RETRY_DELAY = 5 * 60 * 1000;
const NON_GAME_SET = /promo|prerelease|organized play|qualifier|showdown|convention|exclusive|gift box|gamegenic|judge|intro battle/i;

function releaseDay(value) {
  if (typeof value !== 'string') return null;
  let year, month, day;
  let match = /^(\d{4})-(\d{2})-(\d{2})(?:T.*)?$/.exec(value);
  if (match) [, year, month, day] = match.map(Number);
  else {
    match = /^(\d{1,2})\/(\d{1,2})\/(\d{2}|\d{4})$/.exec(value);
    if (!match) return null;
    [, month, day, year] = match.map(Number);
    if (year < 100) year += 2000;
  }
  if (year < 2024 || year > 2100) return null;
  const date = new Date(Date.UTC(year, month - 1, day));
  if (date.getUTCFullYear() !== year || date.getUTCMonth() !== month - 1 || date.getUTCDate() !== day) return null;
  return date.toISOString().slice(0, 10);
}

function amsterdamDay(now) {
  const parts = new Intl.DateTimeFormat('en', {timeZone:'Europe/Amsterdam',year:'numeric',month:'2-digit',day:'2-digit'}).formatToParts(new Date(now));
  const get = type => parts.find(part => part.type === type).value;
  return `${get('year')}-${get('month')}-${get('day')}`;
}

export function latestReleasedSet(payload, now = Date.now()) {
  const rows = Array.isArray(payload) ? payload : payload?.data ?? payload?.sets;
  if (!Array.isArray(rows)) return null;
  const today = amsterdamDay(now);
  return rows.flatMap(row => {
    if (!row || typeof row.fullName !== 'string' || typeof row.setId !== 'string') return [];
    const name = row.fullName.trim();
    const releasedOn = releaseDay(row.releaseDate);
    if (!name || name.length > 120 || /[\u0000-\u001f]/.test(name) || !/^[A-Z0-9]{2,12}$/i.test(row.setId) || NON_GAME_SET.test(name) || !releasedOn || releasedOn > today) return [];
    return [{name, code:row.setId.toUpperCase(), releasedOn}];
  }).sort((a,b) => b.releasedOn.localeCompare(a.releasedOn) || a.code.localeCompare(b.code))[0] ?? null;
}

export function createSetCatalog({fetcher = fetch, clock = Date.now, seed = verifiedSets} = {}) {
  let catalog = seed, nextFetch = 0, pending;
  return async function currentSet() {
    const now = clock();
    if (now >= nextFetch) {
      pending ||= Promise.resolve().then(async () => {
        try {
          const response = await fetcher(SETS_URL, {headers:{Accept:'application/json'}, signal:AbortSignal.timeout(3500)});
          if (!response.ok) throw new Error('Set feed unavailable.');
          const payload = await response.json();
          if (!latestReleasedSet(payload, now)) throw new Error('No released sets in feed.');
          catalog = payload;
          nextFetch = clock() + SIX_HOURS;
        } catch {
          // A metadata outage must not prevent live scores from loading. Keep the last good catalogue.
          nextFetch = clock() + RETRY_DELAY;
        } finally { pending = null; }
      });
      await pending;
    }
    // Re-evaluate the release date even while the catalogue is cached, including at Amsterdam midnight.
    return latestReleasedSet(catalog, clock()) ?? {name:'Current season', code:null, releasedOn:null};
  };
}

export const currentSet = createSetCatalog();
