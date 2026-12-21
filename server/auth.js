import { randomBytes, createHash } from 'node:crypto';
import { database } from './database.js';
export const random = () => randomBytes(32).toString('base64url');
export const hash = value => createHash('sha256').update(value).digest('hex');
export function origin() {
  const value = process.env.ADMIN_ORIGIN;
  if (!value || new URL(value).origin !== value || !value.startsWith('https://')) throw new Error('ADMIN_ORIGIN must be an HTTPS origin');
  return value;
}
export function admins() {
  const configured = JSON.parse(process.env.ADMIN_TOTP_SECRETS || '{}');
  if (!configured || typeof configured !== 'object' || Array.isArray(configured)) throw new Error('Invalid admin configuration');
  const result = Object.create(null);
  for (const [subject, secret] of Object.entries(configured)) {
    if (typeof secret !== 'string' || !/^[A-Z2-7]{32,}$/.test(secret)) throw new Error('Invalid authenticator secret');
    result[subject] = secret;
  }
  return result;
}
export function cookie(req, name) { return (req.headers.cookie || '').split(';').map(x => x.trim()).find(x => x.startsWith(name + '='))?.slice(name.length + 1); }
export function setCookie(res, name, value, seconds) { res.setHeader('Set-Cookie', `${name}=${value}; Path=/; HttpOnly; Secure; SameSite=Lax; Max-Age=${seconds}`); }
export function sameOrigin(req) { return req.headers.origin === origin(); }
export function body(req) { return typeof req.body === 'string' ? JSON.parse(req.body) : req.body || {}; }
export async function session(req, verified = true) {
  const token = cookie(req, '__Host-admin');
  if (!token || !/^[\w-]{43}$/.test(token)) return null;
  const sql = await database();
  const [row] = await sql`SELECT * FROM admin_sessions WHERE token=${hash(token)} AND expires_at > now()`;
  const secret = row && admins()[row.subject];
  return secret && row.auth_key === hash(secret) && (!verified || row.verified) ? row : null;
}
