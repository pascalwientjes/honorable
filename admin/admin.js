const $ = id => document.getElementById(id);
const form = $('event-form');
const venueForm = $('venue-form');
const playerForm = $('player-form');
let players = [], editingPlayer = null, playerBusy = false;
const requestedSection = () => ['venues', 'players', 'tournaments'].includes(location.hash.slice(1)) ? location.hash.slice(1) : 'dates';
const venueFields = ['name', 'address', 'location', 'website', 'description', 'email', 'phone'];
const eventFields = ['date', 'kind', 'venue', 'titleEn', 'titleNl', 'descriptionEn', 'descriptionNl', 'start', 'end', 'url'];
let month = new Date(new Date().getFullYear(), new Date().getMonth(), 1);
let venues = [], authenticated = false, route = 'dates', editingVenue = null;
let series = [], editing = null, selectedOccurrence = null, editingSeries = false, dirty = false, renderId = 0;
async function api(url, options = {}) {
  const response = await fetch(url, { credentials: 'same-origin', cache: 'no-store', ...options });
  const data = await response.json();
  if (!response.ok) throw new Error(data.error || 'The request failed.');
  return data;
}
function show(id) {
  const sectionName = id.startsWith('tournament') ? 'tournaments' : id.startsWith('venue') ? 'venues' : id.startsWith('player') ? 'players' : 'dates';
  for (const name of ['dates', 'venues', 'players', 'tournaments']) {
    const link = $('nav-' + name);
    if (name === sectionName) link.setAttribute('aria-current', 'page'); else link.removeAttribute('aria-current');
  }
  $('section-label').textContent = ({ dates: 'Calendar management', venues: 'Venue management', players: 'Player management', tournaments: 'Tournament management' })[sectionName];
  for (const section of ['login', 'mfa', 'overview', 'editor', 'venues-overview', 'venue-editor', 'players-overview', 'player-editor', 'tournaments-overview', 'tournament-editor']) $(section).hidden = section !== id;
}
function status(message = '') { $('status').textContent = message; }
const dateString = date => `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, '0')}-${String(date.getDate()).padStart(2, '0')}`;
async function start() {
  if (new URLSearchParams(location.search).has('error')) status('Sign-in failed or this account is not an approved administrator.');
  try {
    const user = await api('/api/auth/session');
    $('signout').hidden = false;
    if (!user.verified) { show('mfa'); status(); return; }
    authenticated = true;
    await navigate(requestedSection(), false);
  } catch (error) {
    show('login');
    if (!location.search) status(error.message === 'Please sign in.' ? '' : error.message);
  }
}
async function overview() { show('overview'); await render(); }
async function render() {
  const requestId = ++renderId, displayMonth = new Date(month);
  status('Loading dates…');
  $('month').textContent = month.toLocaleDateString('en-GB', { month: 'long', year: 'numeric' });
  $('jump').value = dateString(month).slice(0, 7);
  $('grid').replaceChildren(); $('series-list').replaceChildren();
  $('prev').disabled = month.getFullYear() === 2020 && month.getMonth() === 0;
  $('next').disabled = month.getFullYear() === 2100 && month.getMonth() === 11;
  const first = new Date(displayMonth); first.setDate(1 - (first.getDay() + 6) % 7);
  const last = new Date(first); last.setDate(last.getDate() + 41);
  const from = dateString(first) < '2020-01-01' ? '2020-01-01' : dateString(first);
  const to = dateString(last) > '2100-12-31' ? '2100-12-31' : dateString(last);
  try {
    const [events, masters, venueRecords] = await Promise.all([
      api(`/api/events?${new URLSearchParams({ from, to, includeCancelled: '1' })}`),
      api('/api/series'),
      api('/api/venues?includeArchived=1'),
    ]);
    if (requestId !== renderId) return false;
    series = masters; venues = venueRecords;
    for (let i = 0; i < 42; i++) {
      const date = new Date(first); date.setDate(first.getDate() + i);
      const day = dateString(date), cell = document.createElement('div');
      cell.className = 'day' + (date.getMonth() !== displayMonth.getMonth() ? ' outside' : '') + (day === dateString(new Date()) ? ' current' : '');
      const add = document.createElement('button');
      add.type = 'button'; add.className = 'day-number'; add.textContent = date.getDate();
      add.setAttribute('aria-label', `Add date on ${day}`);
      add.disabled = date.getFullYear() < 2020 || date.getFullYear() > 2100 || !venues.some(venue => !venue.archived);
      add.onclick = () => edit(null, day); cell.append(add);
      for (const event of events.filter(e => e.date === day).sort((a, b) => a.start.localeCompare(b.start))) {
        const button = document.createElement('button');
        button.type = 'button'; button.className = `event ${event.kind}${event.deleted ? ' cancelled' : ''}`;
        button.textContent = (event.deleted ? 'Cancelled · ' : '') + (event.seriesId ? '↻ ' : '') + event.titleEn;
        const detail = document.createElement('small');
        detail.textContent = `${event.start || 'All day'} · ${venueName(event.venue)}`;
        button.append(detail); button.onclick = () => edit(event); cell.append(button);
      }
      $('grid').append(cell);
    }
    for (const master of series) {
      const row = document.createElement('div'); row.className = `series-row${master.deleted ? ' cancelled' : ''}`;
      const text = document.createElement('div'), title = document.createElement('strong'), detail = document.createElement('p');
      title.textContent = (master.deleted ? 'Cancelled · ' : '') + master.titleEn;
      detail.textContent = `${venueName(master.venue)} · Every ${master.recurrence.interval} ${({ daily: 'day(s)', weekly: 'week(s)', monthly: 'month(s)', yearly: 'year(s)' })[master.recurrence.frequency]} · From ${master.date}${master.recurrence.until ? ' until ' + master.recurrence.until : ' · No end date'}`;
      const button = document.createElement('button'); button.type = 'button'; button.textContent = 'Edit series';
      button.onclick = () => editMaster(master);
      text.append(title, detail); row.append(text, button); $('series-list').append(row);
    }
    if (!series.length) $('series-list').textContent = 'No recurring series yet.';
    $('new').disabled = $('new-series').disabled = !venues.some(venue => !venue.archived);
    status(); return true;
  } catch (error) {
    if (requestId === renderId) status(`Could not load dates: ${error.message}`);
    return false;
  }
}
function defaults(day) {
  return { id: crypto.randomUUID(), date: day, kind: 'TwinSuns', venue: venues.find(venue => !venue.archived)?.id || '', titleEn: '', titleNl: '', descriptionEn: '', descriptionNl: '', start: '19:00', end: '23:00', url: '', deleted: false };
}
function fill(event) {
  editing = { ...event }; form.reset();
  fillVenueOptions(event.venue);
  for (const field of eventFields) form.elements.namedItem(field).value = event[field] || '';
  form.elements.deleted.checked = event.deleted;
  const weekday = new Date(event.date + 'T12:00:00').getDay();
  const rule = event.recurrence || { frequency: 'none', interval: 1, until: '', weekdays: [weekday], monthMode: 'day', monthWeeks: [Math.ceil(Number(event.date.slice(8)) / 7)], resetYearly: false, weekOffset: 0 };
  for (const field of ['frequency', 'interval', 'until', 'monthMode']) form.elements.namedItem(field).value = rule[field];
  form.elements.resetYearly.checked = rule.resetYearly;
  form.elements.weekOffset.value = rule.weekOffset + 1;
  for (const field of ['weekdays', 'monthWeeks']) {
    for (const input of form.querySelectorAll(`input[name="${field}"]`)) input.checked = rule[field].includes(Number(input.value));
  }
  form.elements.frequency.querySelector('option[value="none"]').disabled = editingSeries;
  $('editor-title').textContent = editingSeries ? 'Edit recurring series' : selectedOccurrence ? 'Edit occurrence' : event.titleEn ? 'Edit date' : 'New date';
  $('cancel-label').textContent = editingSeries ? 'Cancel this entire series (hide all its dates and exceptions)' : 'Cancel this date (hide it from the public calendar)';
  $('repeat-controls').hidden = Boolean(selectedOccurrence) && !editingSeries;
  $('occurrence-hint').hidden = !selectedOccurrence || editingSeries;
  updateRuleControls();
  dirty = false; status(); show('editor'); form.elements.date.focus();
}
function edit(event, day = dateString(new Date())) {
  selectedOccurrence = event?.seriesId ? event : null;
  editingSeries = false;
  $('scope-wrap').hidden = !selectedOccurrence;
  $('scope').value = 'occurrence';
  fill(event || defaults(day));
}
function editMaster(master) {
  selectedOccurrence = null; editingSeries = true;
  $('scope-wrap').hidden = true; fill(master);
}
function updateRuleControls() {
  const frequency = form.elements.frequency.value, monthlyWeekday = frequency === 'monthly' && form.elements.monthMode.value === 'weekday';
  $('recurrence-options').hidden = frequency === 'none';
  $('recurrence-options').disabled = frequency === 'none';
  $('interval-unit').textContent = { daily: 'days', weekly: 'weeks', monthly: 'months', yearly: 'years' }[frequency] || '';
  $('monthly-options').hidden = frequency !== 'monthly';
  $('weekday-options').hidden = frequency !== 'weekly' && !monthlyWeekday;
  $('month-week-options').hidden = !monthlyWeekday;
  $('annual-options').hidden = frequency !== 'weekly';
  form.elements.weekOffset.disabled = frequency !== 'weekly' || !form.elements.resetYearly.checked;
  form.elements.weekOffset.max = form.elements.interval.value;
  $('cycle-offset').hidden = !form.elements.resetYearly.checked;
  form.elements.until.min = form.elements.date.value;
}
$('scope').onchange = () => {
  const mode = $('scope').value;
  if (dirty && !confirm('Discard current changes and switch editing scope?')) { $('scope').value = editingSeries ? 'series' : 'occurrence'; return; }
  const master = series.find(s => s.id === selectedOccurrence?.seriesId);
  if (!master) { status('Reload the calendar to edit this series.'); $('scope').value = 'occurrence'; return; }
  editingSeries = mode === 'series';
  fill(editingSeries ? master : selectedOccurrence);
};
function back() { if (dirty && !confirm('Discard your unsaved changes?')) return; dirty = false; show('overview'); status(); }
form.addEventListener('input', () => { dirty = true; updateRuleControls(); });
form.addEventListener('change', updateRuleControls);
window.addEventListener('beforeunload', event => { if (dirty) { event.preventDefault(); event.returnValue = ''; } });
form.addEventListener('submit', async event => {
  event.preventDefault(); $('save').disabled = true; status('Saving…');
  try {
    const value = { id: editing.id, ...Object.fromEntries(eventFields.map(field => [field, form.elements.namedItem(field).value])), deleted: form.elements.deleted.checked };
    const frequency = form.elements.frequency.value;
    const recurring = !selectedOccurrence || editingSeries;
    const isSeries = recurring && frequency !== 'none';
    if (isSeries) {
      const checkedNumbers = name => [...form.querySelectorAll(`input[name="${name}"]:checked`)].map(input => Number(input.value));
      value.recurrence = { frequency, interval: Number(form.elements.interval.value), until: form.elements.until.value,
        weekdays: checkedNumbers('weekdays'), monthMode: form.elements.monthMode.value, monthWeeks: checkedNumbers('monthWeeks'),
        resetYearly: frequency === 'weekly' && form.elements.resetYearly.checked, weekOffset: frequency === 'weekly' && form.elements.resetYearly.checked ? Number(form.elements.weekOffset.value) - 1 : 0 };
    } else if (selectedOccurrence) {
      value.seriesId = selectedOccurrence.seriesId; value.occurrenceDate = selectedOccurrence.occurrenceDate;
    }
    await api(isSeries ? '/api/series' : '/api/events', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(value) });
    dirty = false;
    // Series often started years ago; keep the month the administrator was viewing.
    if (!editingSeries) month = new Date(Number(value.date.slice(0, 4)), Number(value.date.slice(5, 7)) - 1, 1);
    show('overview');
    if (await render()) status(isSeries ? 'Recurring series saved. Individual exceptions are kept.' : 'Date saved.');
  } catch (error) { status(error.message); } finally { $('save').disabled = false; }
});
$('otp').addEventListener('submit', async event => {
  event.preventDefault(); const button = event.currentTarget.querySelector('button'); button.disabled = true;
  try {
    await api('/api/auth/session', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ code: new FormData(event.currentTarget).get('code') }) });
    authenticated = true;
    await navigate(requestedSection(), false);
  } catch (error) { status(error.message); } finally { button.disabled = false; }
});
$('signout').onclick = async () => {
  if (dirty && !confirm('Discard changes and sign out?')) return;
  try { await api('/api/auth/session', { method: 'DELETE' }); dirty = false; location.replace('/swu-beheer/'); } catch (error) { status(error.message); }
};
$('prev').onclick = () => { month.setMonth(month.getMonth() - 1); render(); };
$('next').onclick = () => { month.setMonth(month.getMonth() + 1); render(); };
$('today').onclick = () => { month = new Date(new Date().getFullYear(), new Date().getMonth(), 1); render(); };
$('jump').onchange = event => {
  if (/^(20\d\d|2100)-(0[1-9]|1[0-2])$/.test(event.target.value) && event.target.value >= '2020-01') { month = new Date(event.target.value + '-01T12:00:00'); render(); }
};
$('new').onclick = () => edit(null);
$('new-series').onclick = () => { edit(null); form.elements.frequency.value = 'weekly'; updateRuleControls(); };
$('back').onclick = back; $('cancel').onclick = back;
function venueName(id) { return venues.find(venue => venue.id === id)?.name || id; }
function fillVenueOptions(currentId) {
  const select = form.elements.namedItem('venue');
  select.replaceChildren();
  for (const venue of venues.filter(venue => !venue.archived || venue.id === currentId)) {
    const option = document.createElement('option'); option.value = venue.id;
    option.textContent = venue.name + (venue.archived ? ' (archived)' : ''); select.append(option);
  }
  select.value = currentId;
}
function discardChanges() {
  if (dirty && !confirm('Discard your unsaved changes?')) return false;
  dirty = false; return true;
}
async function navigate(section, updateHistory = true) {
  if (!authenticated || playerBusy) return;
  if (!discardChanges()) { history.replaceState(null, '', '#' + route); return; }
  route = section; renderId++;
  if (updateHistory && location.hash !== '#' + section) history.pushState(null, '', '#' + section);
  if (section === 'tournaments') await tournamentOverview(); else if (section === 'venues') await venueOverview(); else if (section === 'players') await playerOverview(); else await overview();
}
$('nav-dates').onclick = event => { event.preventDefault(); navigate('dates'); };
$('nav-players').onclick = event => { event.preventDefault(); navigate('players'); };
$('nav-venues').onclick = event => { event.preventDefault(); navigate('venues'); };
window.addEventListener('popstate', () => navigate(requestedSection(), false));
async function venueOverview() {
  const requestId = ++renderId;
  show('venues-overview'); status('Loading venues…'); $('venue-list').replaceChildren();
  try {
    const records = await api('/api/venues?includeArchived=1');
    if (requestId !== renderId || route !== 'venues') return false;
    venues = records;
    for (const venue of venues) {
      const row = document.createElement('div'); row.className = 'series-row' + (venue.archived ? ' cancelled' : '');
      const text = document.createElement('div'), title = document.createElement('strong'), detail = document.createElement('p');
      title.textContent = venue.name + (venue.archived ? ' · Archived' : '');
      detail.className = 'venue-meta';
      detail.textContent = [venue.online ? 'Online venue' : venue.address || venue.location, venue.description, venue.website, venue.email, venue.phone].filter(Boolean).join('\n');
      const actions = document.createElement('div'); actions.className = 'venue-actions';
      const button = document.createElement('button'); button.type = 'button'; button.textContent = 'Edit venue'; button.onclick = () => editVenue(venue); actions.append(button);
      const url = mapsUrl(venue);
      if (url) { const map = document.createElement('a'); map.className = 'button'; map.textContent = 'Google Maps ↗'; map.href = url; map.target = '_blank'; map.rel = 'noopener'; actions.append(map); }
      text.append(title, detail); row.append(text, actions); $('venue-list').append(row);
    }
    if (!venues.length) $('venue-list').textContent = 'No venues yet. Add your first venue to start adding dates.';
    status(); return true;
  } catch (error) { if (requestId === renderId) status(error.message); return false; }
}
function editVenue(venue = null) {
  editingVenue = venue ? { ...venue } : { id: crypto.randomUUID(), name: '', address: '', location: '', website: '', description: '', email: '', phone: '', online: false, archived: false };
  venueForm.reset();
  for (const field of venueFields) venueForm.elements.namedItem(field).value = editingVenue[field];
  for (const field of ['online', 'archived']) venueForm.elements.namedItem(field).checked = editingVenue[field];
  $('venue-editor-title').textContent = venue ? 'Edit venue' : 'New venue';
  updateMapPreview(); dirty = false; status(); show('venue-editor'); venueForm.elements.namedItem('name').focus();
}
function venueValue() {
  return { id: editingVenue.id, ...Object.fromEntries(venueFields.map(field => [field, venueForm.elements.namedItem(field).value.trim()])), online: venueForm.elements.namedItem('online').checked, archived: venueForm.elements.namedItem('archived').checked };
}
function mapsUrl(venue) {
  const location = venue.location.trim() || venue.address.trim();
  return !venue.online && location ? 'https://www.google.com/maps/search/?api=1&query=' + encodeURIComponent(location) : '';
}
function updateMapPreview() {
  const venue = venueValue(), url = mapsUrl(venue), link = $('venue-map-preview');
  link.hidden = !url; if (url) link.href = url; else link.removeAttribute('href');
  venueForm.elements.namedItem('location').setCustomValidity(!venue.online && !venue.location && !venue.address ? 'Enter an address or map location for a physical venue.' : '');
}
venueForm.addEventListener('input', () => { dirty = true; updateMapPreview(); });
venueForm.addEventListener('change', updateMapPreview);
venueForm.addEventListener('submit', async event => {
  event.preventDefault(); $('venue-save').disabled = true; status('Saving venue…');
  try {
    await api('/api/venues', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(venueValue()) });
    dirty = false; if (await venueOverview()) status('Venue saved. All linked dates use its updated information.');
  } catch (error) { status(error.message); } finally { $('venue-save').disabled = false; }
});
$('new-venue').onclick = () => editVenue();
$('venue-back').onclick = $('venue-cancel').onclick = () => { if (discardChanges()) venueOverview(); };
const playerDate = value => value ? new Date(value + 'T12:00:00').toLocaleDateString('en-GB') : 'Never';
async function playerOverview() {
  const requestId = ++renderId;
  show('players-overview'); status('Loading players…');
  $('player-rows').replaceChildren(); $('player-count').textContent = '';
  try {
    const records = await api('/api/admin-players');
    if (requestId !== renderId || route !== 'players') return false;
    players = records; renderPlayers(); status(); return true;
  } catch (error) { if (requestId === renderId) status(`Could not load players: ${error.message}`); return false; }
}
function renderPlayers() {
  const query = $('player-search').value.trim().toLocaleLowerCase();
  const matches = players.filter(player => player.name.toLocaleLowerCase().includes(query));
  $('player-count').textContent = `${matches.length} of ${players.length} players`;
  $('player-rows').replaceChildren();
  $('player-empty').hidden = matches.length > 0;
  $('player-empty').textContent = players.length ? 'No players match your search.' : 'Players added in the tournament manager appear here.';
  for (const player of matches) {
    const row = document.createElement('tr');
    for (const value of [player.name, player.played, player.seasonPoints || 0, playerDate(player.lastPlayed)]) {
      const cell = document.createElement('td'); cell.textContent = value; row.append(cell);
    }
    const actions = document.createElement('td');
    const edit = document.createElement('button'); edit.textContent = 'Edit'; edit.type = 'button';
    edit.setAttribute('aria-label', `Edit ${player.name}`); edit.onclick = () => editPlayer(player);
    const remove = document.createElement('button'); remove.textContent = 'Delete'; remove.type = 'button'; remove.className = 'danger';
    remove.setAttribute('aria-label', `Delete ${player.name}`); remove.onclick = () => removePlayer(player);
    actions.className = 'player-actions'; actions.append(edit, remove); row.append(actions); $('player-rows').append(row);
  }
}
function editPlayer(player) {
  editingPlayer = player; playerForm.reset();
  for (const field of ['name', 'played', 'lastPlayed']) playerForm.elements.namedItem(field).value = player[field] ?? '';
  playerForm.elements.lastPlayed.max = new Date(Date.now() + 86400000).toISOString().slice(0, 10);
  $('player-created').textContent = player.createdAt ? `Added ${new Date(player.createdAt).toLocaleDateString('en-GB')}` : '';
  dirty = false; status(); show('player-editor'); playerForm.elements.namedItem('name').focus();
}
function playerControls(busy) {
  playerBusy = busy;
  playerForm.querySelector('fieldset').disabled = busy;
  for (const id of ['player-save', 'player-delete', 'player-cancel', 'player-back']) $(id).disabled = busy;
  for (const button of $('player-rows').querySelectorAll('button')) button.disabled = busy;
}
async function removePlayer(player) {
  if (playerBusy || !confirm(`Permanently delete “${player.name}” and their participation statistics? Existing tournaments saved in browsers keep their players and results.`)) return;
  playerControls(true); status('Deleting player…');
  try {
    await api(`/api/admin-players?id=${encodeURIComponent(player.id)}`, { method: 'DELETE' });
    dirty = false; if (await playerOverview()) status('Player deleted.');
  } catch (error) { status(error.message); } finally { playerControls(false); }
}
function refreshVisiblePlayers() {
  if (authenticated && !playerBusy && !$('players-overview').hidden) playerOverview();
}
window.addEventListener('focus', refreshVisiblePlayers);
window.addEventListener('storage', event => {
  if (event.key === 'twin_suns.season.changed.v1') refreshVisiblePlayers();
});
$('player-search').addEventListener('input', renderPlayers);
playerForm.addEventListener('input', () => { dirty = true; });
playerForm.addEventListener('submit', async event => {
  event.preventDefault(); if (playerBusy) return;
  const value = { id: editingPlayer.id, name: playerForm.elements.namedItem('name').value,
    played: Number(playerForm.elements.played.value), lastPlayed: playerForm.elements.lastPlayed.value || null };
  playerControls(true); status('Saving player…');
  try {
    await api('/api/admin-players', { method: 'PATCH', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(value) });
    dirty = false; if (await playerOverview()) status('Player saved.');
  } catch (error) { status(error.message); } finally { playerControls(false); }
});
$('player-delete').onclick = () => removePlayer(editingPlayer);
$('player-back').onclick = $('player-cancel').onclick = () => { if (!playerBusy && discardChanges()) playerOverview(); };
let editingTournament;
$('nav-tournaments').onclick = event => { event.preventDefault(); navigate('tournaments'); };
async function tournamentOverview() {
  const requestId = ++renderId;
  show('tournaments-overview'); status('Loading tournaments…');
  try {
    const [records, profiles] = await Promise.all([api('/api/tournaments'), api('/api/admin-players')]);
    if (requestId !== renderId || route !== 'tournaments') return false;
    players = profiles;
    $('tournament-list').replaceChildren();
    if (!records.length) $('tournament-list').textContent = 'Tournaments appear here when the manager starts them.';
    for (const t of records) {
      const button = document.createElement('button');
      button.textContent = `${t.day} · ${t.results.length} players · ${t.finished ? 'Completed' : 'In progress'} · ${t.id.split('-').at(-1)}`;
      button.onclick = () => editTournament(t);
      const p = document.createElement('p'); p.append(button); $('tournament-list').append(p);
    }
    status(); return true;
  } catch(error) { if (requestId === renderId) status(error.message); return false; }
}
function tournamentRow(result = {}) {
  const row = document.createElement('div'); row.className = 'actions';
  const select = document.createElement('select'); select.required = true; select.setAttribute('aria-label','Player');
  const empty = document.createElement('option'); empty.value = ''; empty.textContent = 'Select player'; select.append(empty);
  for (const player of players) {
    const option = document.createElement('option'); option.value = player.id; option.textContent = player.name; select.append(option);
  }
  if (result.playerId) select.value = result.playerId;
  else if (result.name) {
    const option = document.createElement('option'); option.value = 'deleted'; option.textContent = result.name + ' (deleted profile)'; select.append(option); select.value = 'deleted';
  }
  const points = document.createElement('input'); points.type = 'number'; points.min = 0; points.max = 48; points.step = 1; points.required = true; points.value = result.points ?? 0; points.setAttribute('aria-label','Points');
  const remove = document.createElement('button'); remove.type = 'button'; remove.textContent = 'Remove'; remove.onclick = () => { row.remove(); dirty = true; };
  row.dataset.originalName = result.name || ''; row.append(select,points,remove); $('tournament-results').append(row);
}
function editTournament(t) {
  editingTournament = t; const f = $('tournament-form'); f.elements.day.value = t.day; f.elements.finished.checked = t.finished;
  $('tournament-results').replaceChildren(); t.results.forEach(tournamentRow); dirty = false; show('tournament-editor'); status();
}
$('tournament-add').onclick = () => { tournamentRow(); dirty = true; };
$('tournament-back').onclick = () => { if (!playerBusy && discardChanges()) tournamentOverview(); };
$('tournament-form').oninput = () => { dirty = true; };
$('tournament-form').onsubmit = async event => {
  event.preventDefault(); if (playerBusy) return;
  const f = event.currentTarget;
  const results = [...$('tournament-results').children].map(row => {
    const id = row.querySelector('select').value;
    const player = players.find(p => p.id === Number(id));
    return { name: player?.name || row.dataset.originalName, playerId: player?.id ?? null, points: Number(row.querySelector('input').value) };
  });
  tournamentControls(true);
  try {
    await api('/api/tournaments', {method:'PATCH', headers:{'Content-Type':'application/json'}, body:JSON.stringify({...editingTournament,day:f.elements.day.value,finished:f.elements.finished.checked,results})});
    notifySeasonChange();
    dirty = false; if (await tournamentOverview()) status('Tournament saved. Season points updated.');
  } catch(error) { status(error.message); }
  finally { tournamentControls(false); }
};
// Other open pages reload scores after an admin changes the results they are showing.
function notifySeasonChange() {
  try { localStorage.setItem('twin_suns.season.changed.v1', `${Date.now()}-${Math.random()}`); } catch {}
}
function tournamentControls(busy) {
  playerBusy = busy;
  $('tournament-form').querySelector('fieldset').disabled = busy;
  for (const button of $('tournament-form').querySelectorAll('button')) button.disabled = busy;
  $('tournament-back').disabled = busy;
}
$('tournament-delete').onclick = async () => {
  if (playerBusy || !editingTournament) return;
  const tournament = editingTournament;
  if (!confirm(`Delete the entire tournament from ${tournament.day} (${tournament.id})? All its player results will be removed and season points recalculated. Player profiles are kept. This cannot be undone.`)) return;
  tournamentControls(true); status('Deleting tournament…');
  try {
    await api('/api/tournaments', {method:'DELETE', headers:{'Content-Type':'application/json'}, body:JSON.stringify({id:tournament.id, confirm:'DELETE TOURNAMENT'})});
    notifySeasonChange();
    dirty = false; editingTournament = null;
    if (await tournamentOverview()) status('Tournament deleted. Season points updated.');
  } catch(error) { status(error.message); }
  finally { tournamentControls(false); }
};
$('season-reset').onclick = async () => {
  if (playerBusy || !confirm('Reset all current season points to zero? Tournament history is kept. This cannot be undone.')) return;
  playerBusy = true; $('season-reset').disabled = true;
  try {
    await api('/api/tournaments', {method:'DELETE',headers:{'Content-Type':'application/json'},body:JSON.stringify({confirm:'RESET SEASON'})});
    notifySeasonChange();
    status('Season reset. New tournaments will count towards season points.');
  } catch(error) { status(error.message); }
  finally { playerBusy = false; $('season-reset').disabled = false; }
};
start();
