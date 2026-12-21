import { SignJWT } from 'jose';
import { random, hash, origin, setCookie } from '../../server/auth.js';
export default async function handler(req, res) {
  res.setHeader('Cache-Control', 'no-store');
  if (req.method !== 'GET') return res.status(405).end();
  try {
    const state = random(), nonce = random(), verifier = random();
    const secret = process.env.ADMIN_SESSION_SECRET;
    if (!secret || secret.length < 32 || !process.env.VERCEL_APP_CLIENT_ID || !process.env.VERCEL_APP_CLIENT_SECRET) throw new Error('Configuration missing');
    const flow = await new SignJWT({ state, nonce, verifier }).setProtectedHeader({ alg: 'HS256' }).setIssuedAt().setExpirationTime('10m').setAudience('admin-oauth').sign(new TextEncoder().encode(secret));
    setCookie(res, '__Host-admin-flow', flow, 600);
    const url = new URL('https://vercel.com/oauth/authorize');
    url.search = new URLSearchParams({ client_id: process.env.VERCEL_APP_CLIENT_ID, redirect_uri: origin() + '/api/auth/callback', response_type: 'code', scope: 'openid profile', state, nonce, code_challenge: Buffer.from(hash(verifier), 'hex').toString('base64url'), code_challenge_method: 'S256' });
    return res.redirect(302, url.toString());
  } catch { return res.status(503).json({ error: 'Admin sign-in is not configured. See the setup guide.' }); }
}
