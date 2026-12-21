import { session, sameOrigin, body, admins, setCookie, random, hash } from '../../server/auth.js';
import { database } from '../../server/database.js';
export default async function handler(req, res) {
  res.setHeader('Cache-Control', 'no-store');
  try {
    if (!['GET', 'POST', 'DELETE'].includes(req.method)) return res.status(405).end();
    if (req.method !== 'GET' && !sameOrigin(req)) return res.status(403).json({ error: 'Invalid origin.' });
    const user = await session(req, false);
    if (!user) return res.status(401).json({ error: 'Please sign in.' });
    if (req.method === 'GET') return res.json({ verified: user.verified });
    const sql = await database();
    if (req.method === 'DELETE') {
      await sql`DELETE FROM admin_sessions WHERE token=${user.token}`;
      setCookie(res, '__Host-admin', '', 0);
      return res.json({ ok: true });
    }
    if (user.verified) return res.json({ verified: true });
    await sql`INSERT INTO admin_otp_limits (subject) VALUES (${user.subject}) ON CONFLICT DO NOTHING`;
    const [limit] = await sql`UPDATE admin_otp_limits SET attempts=CASE WHEN reset_at < now() - interval '15 minutes' THEN 1 ELSE attempts+1 END, reset_at=CASE WHEN reset_at < now() - interval '15 minutes' THEN now() ELSE reset_at END WHERE subject=${user.subject} RETURNING *`;
    if (limit.attempts > 5) return res.status(429).json({ error: 'Too many attempts. Try again in 15 minutes.' });
    const code = body(req).code;
    if (typeof code !== 'string' || !/^\d{6}$/.test(code)) return res.status(400).json({ error: 'Enter a six-digit code.' });
    const OTPAuth = await import('otpauth');
    const totp = new OTPAuth.TOTP({ secret: admins()[user.subject], algorithm: 'SHA1', digits: 6, period: 30 });
    const timestamp = Date.now();
    const delta = totp.validate({ token: code, window: 1, timestamp });
    const step = Math.floor(timestamp / 30000) + (delta ?? 0);
    if (delta === null) return res.status(401).json({ error: 'Invalid authenticator code.' });
    const used = await sql`UPDATE admin_otp_limits SET last_otp=${step} WHERE subject=${user.subject} AND last_otp < ${step} RETURNING subject`;
    if (!used.length) return res.status(401).json({ error: 'This code has already been used. Wait for the next code.' });
    const token = random();
    const updated = await sql`UPDATE admin_sessions SET token=${hash(token)}, verified=true, expires_at=now() + interval '8 hours' WHERE token=${user.token} AND verified=false AND expires_at > now() RETURNING token`;
    if (!updated.length) return res.status(401).json({ error: 'Sign-in expired. Please sign in again.' });
    setCookie(res, '__Host-admin', token, 28800);
    return res.json({ verified: true });
  } catch { return res.status(503).json({ error: 'Authentication is unavailable.' }); }
}
