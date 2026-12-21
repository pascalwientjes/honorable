import { jwtVerify, createRemoteJWKSet } from 'jose';
import { cookie, setCookie, origin, admins, random, hash } from '../../server/auth.js';
import { database } from '../../server/database.js';
const keys = createRemoteJWKSet(new URL('https://vercel.com/.well-known/jwks'));
export default async function handler(req, res) {
  res.setHeader('Cache-Control', 'no-store');
  if (req.method !== 'GET') return res.status(405).end();
  try {
    if (!process.env.ADMIN_SESSION_SECRET || process.env.ADMIN_SESSION_SECRET.length < 32 || !process.env.VERCEL_APP_CLIENT_ID || !process.env.VERCEL_APP_CLIENT_SECRET) throw new Error('Configuration missing');
    const { payload: flow } = await jwtVerify(cookie(req, '__Host-admin-flow') || '', new TextEncoder().encode(process.env.ADMIN_SESSION_SECRET), { algorithms: ['HS256'], audience: 'admin-oauth' });
    setCookie(res, '__Host-admin-flow', '', 0);
    if (!req.query.code || req.query.state !== flow.state) throw new Error('Invalid callback');
    const response = await fetch('https://api.vercel.com/login/oauth/token', { method: 'POST', signal: AbortSignal.timeout(10000), headers: { 'Content-Type': 'application/x-www-form-urlencoded' }, body: new URLSearchParams({ grant_type: 'authorization_code', client_id: process.env.VERCEL_APP_CLIENT_ID, client_secret: process.env.VERCEL_APP_CLIENT_SECRET, code: req.query.code, redirect_uri: origin() + '/api/auth/callback', code_verifier: flow.verifier }) });
    if (!response.ok) throw new Error('Token exchange failed');
    const tokens = await response.json();
    const { payload } = await jwtVerify(tokens.id_token, keys, { issuer: 'https://vercel.com', audience: process.env.VERCEL_APP_CLIENT_ID, algorithms: ['RS256'] });
    if (payload.nonce !== flow.nonce || !payload.sub || !admins()[payload.sub]) throw new Error('Not an administrator');
    const token = random();
    const sql = await database();
    await sql`DELETE FROM admin_sessions WHERE expires_at < now()`;
    await sql`INSERT INTO admin_sessions (token, subject, auth_key, expires_at) VALUES (${hash(token)}, ${payload.sub}, ${hash(admins()[payload.sub])}, now() + interval '10 minutes')`;
    setCookie(res, '__Host-admin', token, 600);
    res.redirect(302, '/swu-beheer/');
  } catch { res.redirect(302, '/swu-beheer/?error=login'); }
}
