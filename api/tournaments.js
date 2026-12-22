import { body, sameOrigin, session } from '../server/auth.js';
import { PlayerError } from '../server/players.js';
import { validateTournament, validateTournamentDelete } from '../server/tournaments.js';
import { tournamentDatabase, saveTournament, listTournaments, deleteTournament } from '../server/tournaments-store.js';
export default async function handler(req,res) {
  res.setHeader('Cache-Control','no-store');
  try {
    if (!['GET','POST','PATCH','DELETE'].includes(req.method)) { res.setHeader('Allow','GET, POST, PATCH, DELETE'); return res.status(405).end(); }
    const admin = req.method !== 'POST';
    if (admin) {
      if (req.method !== 'GET' && !sameOrigin(req)) return res.status(403).json({error:'Invalid origin.'});
      if (!await session(req)) return res.status(401).json({error:'Sign in and complete two-factor authentication.'});
    }
    const value = req.method === 'GET' ? null : body(req);
    const resetSeason = req.method === 'DELETE' && value?.confirm === 'RESET SEASON' && value?.id === undefined;
    const deleteId = req.method === 'DELETE' && !resetSeason ? validateTournamentDelete(value) : null;
    const t = ['POST','PATCH'].includes(req.method) ? validateTournament(value,admin) : null;
    const sql = await tournamentDatabase();
    if (req.method === 'GET') return res.json(await listTournaments(sql));
    if (deleteId) return res.json(await deleteTournament(sql, deleteId));
    if (resetSeason) await sql`UPDATE tournament_season SET reset_at=now() WHERE id=1`;
    else await saveTournament(sql,t,admin);
    return res.json({ok:true});
  } catch(error) {
    if (error instanceof PlayerError || error instanceof SyntaxError) return res.status(error.status || 400).json({error:error.message});
    return res.status(503).json({error:'The tournament database is unavailable. Please retry.'});
  }
}
