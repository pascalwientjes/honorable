import { currentSet } from '../server/swu-sets.js';
import { tournamentDatabase } from '../server/tournaments-store.js';

// A public view of the same completed results and season cutoff used by player administration.
export default async function handler(req, res) {
  res.setHeader('Cache-Control', 'no-store');
  if (req.method !== 'GET') {
    res.setHeader('Allow', 'GET');
    return res.status(405).end();
  }
  try {
    const sql = await tournamentDatabase();
    const setName = currentSet();
    const [season] = await sql`WITH eligible AS (
      SELECT t.id FROM tournaments t, tournament_season s
      WHERE t.finished AND t.deleted_at IS NULL AND t.day >= date_trunc('year', now() AT TIME ZONE 'Europe/Amsterdam')::date
        AND t.day <= (now() AT TIME ZONE 'Europe/Amsterdam')::date
        AND t.started_at > s.reset_at
        AND t.day >= (s.reset_at AT TIME ZONE 'Europe/Amsterdam')::date
    ), scores AS (
      SELECT p.id, p.name, sum(r.points)::int AS points, count(*)::int AS played
      FROM players p JOIN tournament_results r ON r.player_id=p.id
      JOIN eligible e ON e.id=r.tournament_id GROUP BY p.id
    ) SELECT extract(year FROM now() AT TIME ZONE 'Europe/Amsterdam')::int AS year,
      (SELECT count(*)::int FROM eligible) AS tournaments,
      COALESCE((SELECT jsonb_agg(scores ORDER BY points DESC,lower(name),id) FROM scores),'[]'::jsonb) AS players`;
    return res.json({...season, seasonName: (await setName).name});
  } catch {
    return res.status(503).json({ error: 'Season standings are temporarily unavailable. Please try again.' });
  }
}
