import { test } from 'node:test';
import assert from 'node:assert/strict';
import { validateTournament } from '../server/tournaments.js';
import { saveTournament, seasonScores } from '../server/tournaments-store.js';
import handler from '../api/tournaments.js';
const valid = {id:'HT-unique-1234',day:'2026-01-02',startedAt:'2026-01-02T18:00:00Z',revision:3,finished:true,results:[{name:'Leia',points:9},{name:'Rex',points:0}]};
test('tournament validation preserves zero scores, identities and complete status', () => {
  const t = validateTournament({...valid,results:[{name:'Leia',points:0,playerId:42}]},true);
  assert.equal(t.results[0].playerId,42); assert.equal(t.results[0].points,0);
  assert.equal(validateTournament({...valid,results:[{name:'Leia',points:1,playerId:42}]}).results[0].playerId,undefined);
});
test('invalid dates, duplicate players, excessive scores and invalid rounds are rejected', () => {
  for (const change of [{day:'2026-02-30'},{startedAt:''},{id:'../oops'},{revision:13},{finished:'true'},{results:[]},{results:[null]},{results:[{name:'Leia',points:-1}]},{results:[{name:'Leia',points:49}]},{results:[{name:'Leia',points:1.5}]},{results:[{name:'Leia',points:1},{name:'leia',points:2}]}]) assert.throws(() => validateTournament({...valid,...change}));
});
test('snapshot writes are atomic, protect corrections, preserve player links, and reject stale rounds', async () => {
  const statements=[];
  const sql=(parts,...params) => {const q={query:parts.join('?'),params}; statements.push(q); return q;};
  sql.transaction=async queries => assert.equal(queries.length,4);
  await saveTournament(sql,validateTournament(valid));
  assert.match(statements[0].query,/NOT tournaments.corrected/);
  assert.match(statements[0].query,/tournaments.revision <= EXCLUDED.revision/);
  assert.match(statements[2].query,/WHERE \? AND tournament_id/);
  assert.equal(statements[2].params[0],false);
  assert.match(statements[3].query,/DO UPDATE SET points=EXCLUDED.points/);
  assert.doesNotMatch(statements[3].query,/SET player_id/);
});
test('season scores require completion, current year and start after the reset, including delayed uploads', async () => {
  let query;
  await seasonScores(async parts => {query=parts.join('?');return [];});
  assert.match(query,/t.finished/); assert.match(query,/date_trunc\('year'/); assert.match(query,/t.started_at > s.reset_at/);
});
function response() {return {code:200,headers:{},setHeader(k,v){this.headers[k]=v;},status(c){this.code=c;return this;},json(v){this.value=v;return this;},end(){return this;}};}
test('tournament administration requires login and writes require the configured origin', async () => {
  process.env.ADMIN_ORIGIN='https://example.test';
  for (const method of ['GET','PATCH','DELETE']) {
    const res=response(); await handler({method,headers:{origin:'https://example.test'}},res); assert.equal(res.code,401);
  }
  for (const method of ['PATCH','DELETE']) {
    const res=response(); await handler({method,headers:{origin:'https://other.test'}},res); assert.equal(res.code,403);
  }
  const res=response();await handler({method:'POST',headers:{},body:{...valid,results:[]}},res);assert.equal(res.code,400);
});

test('admin results reject duplicate profile IDs even under different supplied names', () => {
  assert.throws(() => validateTournament({...valid,results:[{name:'Leia',points:4,playerId:1},{name:'Rex',points:2,playerId:1}]},true));
});
