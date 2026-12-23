import { tournamentDatabase, seasonScores, playerAttendance } from '../server/tournaments-store.js';
import { session, sameOrigin, body } from '../server/auth.js';
import { playerId, validatePlayerEdit, PlayerError } from '../server/players.js';
import { listAdminPlayers, updatePlayer, deletePlayer } from '../server/players-store.js';
export default async function handler(req, res) {
  res.setHeader('Cache-Control', 'no-store');
  try {
    if (!['GET', 'PATCH', 'DELETE'].includes(req.method)) { res.setHeader('Allow', 'GET, PATCH, DELETE'); return res.status(405).end(); }
    if (req.method !== 'GET' && !sameOrigin(req)) return res.status(403).json({ error: 'Invalid origin.' });
    if (!await session(req)) return res.status(401).json({ error: 'Sign in and complete two-factor authentication.' });
    if (req.method === 'GET') {
      const sql = await tournamentDatabase();
      const attendance = new Map((await playerAttendance(sql)).map(p => [p.id,p]));
      const scores = new Map((await seasonScores(sql)).map(p => [p.id,p.seasonPoints]));
      return res.json((await listAdminPlayers(sql)).map(p => ({...p,...attendance.get(p.id),seasonPoints:scores.get(p.id) || 0})));
    }
    if (req.method === 'PATCH') {
      const player = validatePlayerEdit(body(req));
      const sql = await tournamentDatabase();
      const updated = await updatePlayer(sql, player);
      const attendance = (await playerAttendance(sql)).find(p => p.id === updated.id);
      return res.json({...updated,...attendance});
    }
    const queryId = req.query?.id ?? new URL(req.url || '', 'https://localhost').searchParams.get('id');
    const id = playerId(queryId);
    return res.json(await deletePlayer(await tournamentDatabase(), id));
  } catch (error) {
    if (error instanceof PlayerError) return res.status(error.status).json({ error: error.message });
    if (error instanceof SyntaxError) return res.status(400).json({ error: 'Invalid player data.' });
    return res.status(503).json({ error: 'The player database is unavailable.' });
  }
}
