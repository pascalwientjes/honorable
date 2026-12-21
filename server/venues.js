export class VenueError extends Error {}
export const venueIdPattern = /^[a-zA-Z0-9_-]{1,60}$/;
export function validateVenue(value) {
  if (!value || typeof value !== 'object') throw new VenueError('A venue is required.');
  const venue = {};
  for (const [field, length] of Object.entries({ id: 60, name: 160, address: 500, location: 500, website: 2000, description: 4000, email: 254, phone: 40 })) {
    if (typeof value[field] !== 'string' || value[field].length > length || /[\u0000-\u0008\u000b-\u001f\u007f]/.test(value[field]) || (field !== 'description' && value[field].includes('\n'))) throw new VenueError(`Invalid venue ${field}.`);
    venue[field] = value[field].trim();
  }
  if (!venueIdPattern.test(venue.id) || !venue.name) throw new VenueError('A venue ID and name are required.');
  if (typeof value.online !== 'boolean' || typeof value.archived !== 'boolean') throw new VenueError('Invalid venue status.');
  venue.online = value.online; venue.archived = value.archived;
  const mapQuery = encodeURIComponent(venue.location || venue.address).replace(/[!'()*]/g, character => '%' + character.charCodeAt(0).toString(16).toUpperCase());
  if (!venue.online && mapQuery.length + 60 > 2048) throw new VenueError('The map location is too long. Use a shorter address or coordinates.');
  if (!venue.online && !venue.location && !venue.address) throw new VenueError('Enter an address or Google Maps location for a physical venue.');
  if (venue.website) {
    let url;
    try { url = new URL(venue.website); } catch { throw new VenueError('Enter a valid HTTPS venue website.'); }
    if (url.protocol !== 'https:' || url.username || url.password) throw new VenueError('Enter a valid HTTPS venue website.');
  }
  if (venue.email && !/^[a-zA-Z0-9.!#$%&'*+/=?^_`{|}~-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,63}$/.test(venue.email)) throw new VenueError('Enter a valid venue email address.');
  if (venue.phone && !/^[+0-9(). -]{3,40}$/.test(venue.phone)) throw new VenueError('Enter a valid venue phone number.');
  return venue;
}
export function attachVenues(events, venues) {
  const byId = new Map(venues.map(venue => [venue.id, venue]));
  return events.map(event => {
    const venueDetails = byId.get(event.venue);
    if (!venueDetails) throw new VenueError('A date refers to a venue that no longer exists.');
    return { ...event, venueDetails };
  });
}
export function validateVenueSelection(venue, previousVenueId) {
  if (!venue) throw new VenueError('Select an existing venue.');
  if (venue.archived && venue.id !== previousVenueId) throw new VenueError('This venue is archived. Restore it before selecting it for a new date.');
}
export async function requireVenue(sql, id, previousVenueId) {
  const [row] = await sql`SELECT data FROM calendar_venues WHERE id=${id}`;
  validateVenueSelection(row?.data, previousVenueId);
}
