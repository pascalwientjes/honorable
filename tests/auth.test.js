import { test } from 'node:test';
import assert from 'node:assert/strict';
import { admins, origin, sameOrigin, setCookie, session } from '../server/auth.js';
import events from '../api/events.js';
import authSession from '../api/auth/session.js';
import series from '../api/series.js';
import venues from '../api/venues.js';
function response() {
  return { headers: {}, statusCode: 200, setHeader(key, value) { this.headers[key] = value; }, status(value) { this.statusCode = value; return this; }, json(value) { this.data = value; return this; }, end() { return this; } };
}
test('authentication configuration fails closed and only accepts a canonical HTTPS origin', () => {
  process.env.ADMIN_TOTP_SECRETS = '{}';
  assert.equal(Object.keys(admins()).length, 0);
  process.env.ADMIN_TOTP_SECRETS = '{"user":"weak"}';
  assert.throws(admins);
  process.env.ADMIN_TOTP_SECRETS = '{"user":"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567"}';
  assert.equal(admins().user, 'ABCDEFGHIJKLMNOPQRSTUVWXYZ234567');
  assert.equal(admins().toString, undefined);
  for (const value of ['http://example.com', 'https://example.com/', 'https://example.com/path', 'https://user@example.com']) {
    process.env.ADMIN_ORIGIN = value;
    assert.throws(origin);
  }
  process.env.ADMIN_ORIGIN = 'https://example.com';
  assert.equal(origin(), 'https://example.com');
  assert.equal(sameOrigin({ headers: { origin: 'https://evil.example' } }), false);
  assert.equal(sameOrigin({ headers: {} }), false);
  assert.equal(sameOrigin({ headers: { origin: 'https://example.com' } }), true);
});
test('session cookies are host-only, HttpOnly, Secure and have a fixed lifetime', () => {
  const res = response(); setCookie(res, '__Host-admin', 'opaque-token', 600);
  assert.equal(res.headers['Set-Cookie'], '__Host-admin=opaque-token; Path=/; HttpOnly; Secure; SameSite=Lax; Max-Age=600');
});
test('anonymous or malformed session cookies cannot grant a session', async () => {
  assert.equal(await session({ headers: {} }), null);
  assert.equal(await session({ headers: { cookie: '__Host-admin=bad' } }), null);
});
test('event writes and two-factor endpoints reject cross-origin and anonymous requests before database access', async () => {
  process.env.ADMIN_ORIGIN = 'https://example.com';
  for (const handler of [events, authSession, series, venues]) {
    for (const requestOrigin of ['https://evil.example', undefined]) {
      const res = response(); await handler({ method: 'POST', headers: { origin: requestOrigin }, body: {} }, res);
      assert.equal(res.statusCode, 403);
    }
    const res = response(); await handler({ method: 'POST', headers: { origin: 'https://example.com' }, body: {} }, res);
    assert.equal(res.statusCode, 401);
    assert.equal(res.headers['Cache-Control'], 'no-store');
    const unsupported = response(); await handler({ method: 'PATCH', headers: {} }, unsupported);
    assert.equal(unsupported.statusCode, 405);
  }
});

test('series details and cancelled occurrences require full authentication', async () => {
  for (const [handler, url] of [[series, '/api/series'], [venues, '/api/venues?includeArchived=1'], [events, '/api/events?year=2027&includeCancelled=1']]) {
    const res = response(); await handler({ method: 'GET', url, headers: {} }, res);
    assert.equal(res.statusCode, 401);
  }
});
test('calendar reads reject invalid and excessive date ranges before database access', async () => {
  for (const query of ['from=2027-01-01&to=2028-01-02', 'from=2027-02-29&to=2027-03-01', 'from=2028-01-01&to=2027-01-01', 'year=unknown', 'year=2019']) {
    const res = response(); await events({ method: 'GET', url: '/api/events?' + query, headers: {} }, res);
    assert.equal(res.statusCode, 400);
  }
});

test('player administration rejects anonymous reads and protects edit/delete requests', async () => {
  const { default: handler } = await import('../api/admin-players.js');
  process.env.ADMIN_ORIGIN = 'https://example.com';
  const read = response(); await handler({method:'GET',headers:{}}, read);
  assert.equal(read.statusCode,401); assert.equal(read.headers['Cache-Control'],'no-store');
  for (const method of ['PATCH','DELETE']) {
    for (const requestOrigin of ['https://evil.example', undefined]) {
      const res = response(); await handler({method,headers:{origin:requestOrigin}},res);
      assert.equal(res.statusCode,403);
    }
    const res = response(); await handler({method,headers:{origin:'https://example.com'}},res);
    assert.equal(res.statusCode,401);
  }
  const unsupported = response(); await handler({method:'POST',headers:{}},unsupported);
  assert.equal(unsupported.statusCode,405);
});

test('the public player endpoint rejects deletion before connecting to the database', async () => {
  const {default:handler}=await import('../api/players.js');
  const res=response();
  await handler({method:'DELETE',query:{name:'Leia'},headers:{}},res);
  assert.equal(res.statusCode,405);
  assert.equal(res.headers.Allow,'GET, POST');
  assert.equal(res.headers['Cache-Control'],'no-store');
});
