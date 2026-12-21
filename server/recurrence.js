// Calendar rules use UTC date arithmetic only: venue-local clock times stay unchanged across DST.
export const MIN_DATE = '2020-01-01';
export const MAX_DATE = '2100-12-31';
const DAY = 86400000;
export const stamp = date => Date.parse(`${date}T00:00:00Z`);
export const iso = timestamp => new Date(timestamp).toISOString().slice(0, 10);
export function validDate(date) {
  return typeof date === 'string' && /^\d{4}-\d{2}-\d{2}$/.test(date)
    && date >= MIN_DATE && date <= MAX_DATE && Number.isFinite(stamp(date)) && iso(stamp(date)) === date;
}
export function validateRecurrence(input, start) {
  if (!input || !['daily', 'weekly', 'monthly', 'yearly'].includes(input.frequency)) throw new Error('Choose a repeat frequency.');
  if (!Number.isInteger(input.interval) || input.interval < 1 || input.interval > 365) throw new Error('Repeat interval must be between 1 and 365.');
  const until = input.until || '';
  if (until && (!validDate(until) || until < start)) throw new Error('The repeat end date must be on or after the start date.');
  const monthMode = input.frequency === 'monthly' ? input.monthMode || 'day' : 'day';
  if (!['day', 'weekday'].includes(monthMode)) throw new Error('Choose a monthly repeat pattern.');
  const usesWeekdays = input.frequency === 'weekly' || (input.frequency === 'monthly' && monthMode === 'weekday');
  const weekdays = usesWeekdays ? input.weekdays ?? [new Date(stamp(start)).getUTCDay()] : [new Date(stamp(start)).getUTCDay()];
  if (!Array.isArray(weekdays) || weekdays.length < 1 || weekdays.length > 7 || weekdays.some(d => !Number.isInteger(d) || d < 0 || d > 6)) throw new Error('Choose at least one valid weekday.');
  const monthWeeks = input.frequency === 'monthly' && monthMode === 'weekday' ? input.monthWeeks ?? [1] : [1];
  if (!Array.isArray(monthWeeks) || !monthWeeks.length || monthWeeks.length > 6 || monthWeeks.some(n => ![1, 2, 3, 4, 5, -1].includes(n))) throw new Error('Choose valid weeks of the month.');
  if (input.resetYearly !== undefined && typeof input.resetYearly !== 'boolean') throw new Error('Invalid yearly reset.');
  const resetYearly = input.resetYearly === true;
  const weekOffset = input.weekOffset ?? 0;
  if (!Number.isInteger(weekOffset) || weekOffset < 0 || weekOffset >= input.interval) throw new Error('The cycle week must be within the repeat interval.');
  if (resetYearly && input.frequency !== 'weekly') throw new Error('Yearly cycle reset is only available for weekly rules.');
  return { frequency: input.frequency, interval: input.interval, until, weekdays: [...new Set(weekdays)].sort(), monthMode, monthWeeks: [...new Set(monthWeeks)], resetYearly, weekOffset };
}
export function occursOn(series, date) {
  if (date < series.date || (series.recurrence.until && date > series.recurrence.until)) return false;
  const rule = series.recurrence, time = stamp(date), anchor = stamp(series.date);
  const day = new Date(time), start = new Date(anchor);
  const days = (time - anchor) / DAY;
  if (rule.frequency === 'daily') return days % rule.interval === 0;
  if (rule.frequency === 'weekly') {
    if (!rule.weekdays.includes(day.getUTCDay())) return false;
    if (rule.resetYearly) {
      const january = Date.UTC(day.getUTCFullYear(), 0, 1);
      const first = january + (day.getUTCDay() - new Date(january).getUTCDay() + 7) % 7 * DAY;
      return ((time - first) / DAY / 7) % rule.interval === rule.weekOffset;
    }
    const monday = anchor - (start.getUTCDay() + 6) % 7 * DAY;
    return Math.floor((time - monday) / DAY / 7) % rule.interval === 0;
  }
  if (rule.frequency === 'monthly') {
    const months = (day.getUTCFullYear() - start.getUTCFullYear()) * 12 + day.getUTCMonth() - start.getUTCMonth();
    if (months % rule.interval !== 0) return false;
    if (rule.monthMode === 'day') return day.getUTCDate() === start.getUTCDate();
    if (!rule.weekdays.includes(day.getUTCDay())) return false;
    const nth = Math.ceil(day.getUTCDate() / 7);
    const last = new Date(time + 7 * DAY).getUTCMonth() !== day.getUTCMonth();
    return rule.monthWeeks.includes(nth) || (last && rule.monthWeeks.includes(-1));
  }
  return (day.getUTCFullYear() - start.getUTCFullYear()) % rule.interval === 0
    && day.getUTCMonth() === start.getUTCMonth() && day.getUTCDate() === start.getUTCDate();
}
export function occurrenceId(series, date) {
  if (series.idOverrides?.[date]) return series.idOverrides[date];
  // Imported series share historical ID prefixes. Keep those IDs on their original
  // dates; new dates added by a rule edit use the series' unique ID instead.
  const originalDate = !series.identity || occursOn(series.identity, date);
  return `${originalDate ? series.idPrefix || series.id : series.id}-${date}`;
}
export function firstOccurrenceDate(series) {
  const end = stamp(series.recurrence.until || MAX_DATE);
  for (let time = stamp(series.date); time <= end; time += DAY) {
    const date = iso(time);
    if (occursOn(series, date)) return date;
  }
  return null;
}
export function repeatLabel(rule, nl = false) {
  const unit = { daily: nl ? 'dag(en)' : 'day(s)', weekly: nl ? 'week/weken' : 'week(s)', monthly: nl ? 'maand(en)' : 'month(s)', yearly: nl ? 'jaar/jaren' : 'year(s)' }[rule.frequency];
  return `${nl ? 'Elke' : 'Every'} ${rule.interval} ${unit}${rule.until ? ` ${nl ? 't/m' : 'until'} ${rule.until}` : ''}`;
}
export function makeOccurrence(series, date) {
  const { recurrence, idPrefix, idOverrides, identity, ...event } = series;
  return { ...event, id: occurrenceId(series, date), date, seriesId: series.id, occurrenceDate: date, repeatEn: repeatLabel(recurrence), repeatNl: repeatLabel(recurrence, true) };
}
export function expandSchedule(series, singles, from, to, includeCancelled = false) {
  const events = new Map();
  const masters = new Map(series.map(s => [s.id, s]));
  const exceptions = new Set(singles.filter(e => e.seriesId && e.occurrenceDate).map(e => `${e.seriesId}:${e.occurrenceDate}`));
  for (const item of series) {
    if (item.deleted && !includeCancelled) continue;
    for (let time = stamp(from > item.date ? from : item.date), end = stamp(to); time <= end; time += DAY) {
      const date = iso(time);
      if (occursOn(item, date) && !exceptions.has(`${item.id}:${date}`)) {
        const event = makeOccurrence(item, date);
        if (events.has(event.id)) throw new Error('Recurring series generate duplicate event IDs.');
        events.set(event.id, event);
      }
    }
  }
  for (const event of singles) {
    // An override survives series edits; cancellation of the whole series hides its overrides too.
    const master = event.seriesId ? masters.get(event.seriesId) : null;
    const deleted = event.deleted || Boolean(master?.deleted);
    if (event.date >= from && event.date <= to && (includeCancelled || !deleted)) {
      events.set(event.id, { ...event, deleted, repeatEn: event.seriesId ? 'This occurrence only' : 'Once', repeatNl: event.seriesId ? 'Alleen deze datum' : 'Eenmalig' });
    }
  }
  return [...events.values()].sort((a, b) => a.date.localeCompare(b.date) || a.titleEn.localeCompare(b.titleEn) || a.id.localeCompare(b.id));
}
