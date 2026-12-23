import { PlayerError } from './players.js';
import { playerDatabase } from './players-store.js';
let ready;
export async function tournamentDatabase() {
  const sql = await playerDatabase();
  ready ||= (async () => {
    await sql`CREATE TABLE IF NOT EXISTS tournament_season (id INTEGER PRIMARY KEY CHECK(id=1), reset_at TIMESTAMPTZ NOT NULL DEFAULT '2020-01-01')`;
    await sql`INSERT INTO tournament_season(id) VALUES(1) ON CONFLICT DO NOTHING`;
    await sql`CREATE TABLE IF NOT EXISTS tournaments (id TEXT PRIMARY KEY, day DATE NOT NULL, started_at TIMESTAMPTZ NOT NULL, revision INTEGER NOT NULL, finished BOOLEAN NOT NULL, corrected BOOLEAN NOT NULL DEFAULT false, created_at TIMESTAMPTZ NOT NULL DEFAULT now())`;
    await sql`ALTER TABLE tournaments ADD COLUMN IF NOT EXISTS deleted_at TIMESTAMPTZ`;
    await sql`CREATE TABLE IF NOT EXISTS tournament_results (tournament_id TEXT NOT NULL REFERENCES tournaments(id) ON DELETE CASCADE, player_id INTEGER REFERENCES players(id) ON DELETE SET NULL, name TEXT NOT NULL, points INTEGER NOT NULL CHECK(points BETWEEN 0 AND 48), PRIMARY KEY(tournament_id,name))`;
  })().catch(error => { ready = null; throw error; });
  await ready;
  return sql;
}
export async function saveTournament(sql, t, admin = false) {
  // Upsert locks the tournament for this transaction. Public retries may never undo admin corrections or newer rounds.
  const allowed = admin;
  const results = JSON.stringify(t.results);
  const saved = await sql.transaction([
    sql`INSERT INTO tournaments(id,day,started_at,revision,finished,corrected) VALUES(${t.id},${t.day}::date,${t.startedAt}::timestamptz,${t.revision},${t.finished},${admin})
      ON CONFLICT(id) DO UPDATE SET day=EXCLUDED.day, started_at=EXCLUDED.started_at, revision=EXCLUDED.revision, finished=EXCLUDED.finished, corrected=EXCLUDED.corrected
      WHERE tournaments.deleted_at IS NULL AND (${allowed} OR (NOT tournaments.corrected AND tournaments.revision <= EXCLUDED.revision AND NOT tournaments.finished)) RETURNING id`,
    sql`INSERT INTO players(name,name_key) SELECT r.name,lower(r.name) FROM jsonb_to_recordset(${results}::jsonb) AS r(name text,points int,"playerId" int)
      WHERE NOT ${admin} AND r."playerId" IS NULL
      AND EXISTS(SELECT 1 FROM tournaments WHERE id=${t.id} AND deleted_at IS NULL)
      AND NOT EXISTS(SELECT 1 FROM tournament_results old WHERE old.tournament_id=${t.id} AND old.name=r.name) ON CONFLICT(name_key) DO NOTHING`,
    sql`DELETE FROM tournament_results WHERE ${admin} AND tournament_id=${t.id} AND EXISTS(SELECT 1 FROM tournaments WHERE id=${t.id} AND deleted_at IS NULL AND (${allowed} OR (NOT corrected AND revision=${t.revision} AND finished=${t.finished})))`,
    sql`INSERT INTO tournament_results(tournament_id,player_id,name,points)
      SELECT ${t.id},p.id,r.name,r.points FROM jsonb_to_recordset(${results}::jsonb) AS r(name text,points int,"playerId" int)
      LEFT JOIN players p ON CASE WHEN r."playerId" IS NOT NULL THEN p.id=r."playerId" ELSE NOT ${admin} AND p.name_key=lower(r.name) END
      WHERE EXISTS(SELECT 1 FROM tournaments WHERE id=${t.id} AND deleted_at IS NULL AND (${allowed} OR (NOT corrected AND revision=${t.revision} AND finished=${t.finished})))
      ON CONFLICT(tournament_id,name) DO UPDATE SET points=EXCLUDED.points`
  ]);
  if (admin && !saved[0].length) throw new PlayerError('This tournament no longer exists. Reload the tournament list.', 404);
}

export async function deleteTournament(sql, id) {
  // Retain a deletion marker so queued browser snapshots cannot recreate this tournament.
  // The update locks the same row as snapshot saves; removing all results is part of the same transaction.
  const [removed] = await sql.transaction([
    sql`UPDATE tournaments SET deleted_at=now(), finished=false, corrected=true
      WHERE id=${id} AND deleted_at IS NULL RETURNING id`,
    sql`DELETE FROM tournament_results WHERE tournament_id=${id}`
  ]);
  if (!removed.length) throw new PlayerError('This tournament no longer exists. Reload the tournament list.', 404);
  return {ok:true, id:removed[0].id};
}
export async function listTournaments(sql) {
  return sql`SELECT t.id,to_char(t.day,'YYYY-MM-DD') AS day,t.started_at AS "startedAt",t.revision,t.finished,
    COALESCE(jsonb_agg(jsonb_build_object('name',COALESCE(p.name,r.name),'playerId',r.player_id,'points',r.points) ORDER BY r.points DESC,r.name) FILTER(WHERE r.name IS NOT NULL),'[]'::jsonb) AS results
    FROM tournaments t LEFT JOIN tournament_results r ON r.tournament_id=t.id LEFT JOIN players p ON p.id=r.player_id WHERE t.deleted_at IS NULL GROUP BY t.id ORDER BY t.day DESC,t.created_at DESC`;
}
export async function seasonScores(sql) {
  return sql`SELECT p.id,COALESCE(sum(r.points),0)::int AS "seasonPoints" FROM players p
    LEFT JOIN tournament_results r ON r.player_id=p.id AND r.tournament_id IN
      (SELECT t.id FROM tournaments t,tournament_season s WHERE t.finished AND t.deleted_at IS NULL AND t.day >= date_trunc('year',now() AT TIME ZONE 'Europe/Amsterdam')::date
       AND t.day <= (now() AT TIME ZONE 'Europe/Amsterdam')::date AND t.started_at > s.reset_at
       AND t.day >= (s.reset_at AT TIME ZONE 'Europe/Amsterdam')::date)
    GROUP BY p.id`;
}

// Attendance follows saved tournament identities, independently of season cutoffs.
// Legacy day reports are retained for older clients but are not authoritative.
export async function playerAttendance(sql) {
  return sql`SELECT p.id, count(DISTINCT t.id)::int AS played,
    to_char(max(t.day), 'YYYY-MM-DD') AS "lastPlayed"
    FROM players p
    LEFT JOIN tournament_results r ON r.player_id=p.id
    LEFT JOIN tournaments t ON t.id=r.tournament_id AND t.deleted_at IS NULL
    GROUP BY p.id`;
}
