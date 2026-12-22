import { test } from 'node:test';
import assert from 'node:assert/strict';
import { latestReleasedSet, createSetCatalog, SETS_URL } from '../server/swu-sets.js';

const rows = [
  {setId:'HMW',fullName:'Homeworlds',releaseDate:'10/9/26'},
  {setId:'IC27',fullName:'Icons 2027',releaseDate:'11/20/26'},
  {setId:'SKY',fullName:'Future Set',releaseDate:'2027-02-12'},
  {setId:'P26',fullName:'Homeworlds - OP Promo',releaseDate:'12/20/26'},
  {setId:'G26',fullName:'Gift Box 2026',releaseDate:'12/21/26'},
  {setId:'BAD',fullName:'Invalid Date',releaseDate:'2026-02-30'}
];
const december = Date.parse('2026-12-22T12:00:00Z');
test('season names use the latest released game set, excluding previews and promo collections', () => {
  assert.deepEqual(latestReleasedSet({data:rows},december),{name:'Icons 2027',code:'IC27',releasedOn:'2026-11-20'});
  assert.equal(latestReleasedSet(rows,Date.parse('2026-10-10')).name,'Homeworlds');
  assert.equal(latestReleasedSet(rows,Date.parse('2027-02-12')).name,'Future Set');
  assert.equal(latestReleasedSet([null,{}, {setId:'BAD',fullName:'Broken',releaseDate:'2/30/26'}],december),null);
});
test('a release switches at Amsterdam midnight rather than UTC midnight', () => {
  assert.equal(latestReleasedSet(rows,Date.parse('2026-11-19T22:59:59Z')).name,'Homeworlds');
  assert.equal(latestReleasedSet(rows,Date.parse('2026-11-19T23:00:00Z')).name,'Icons 2027');
});
test('the feed is cached and concurrent requests share one fetch', async () => {
  let calls=0,now=december;
  const current=createSetCatalog({seed:[],clock:()=>now,fetcher:async url=>{assert.equal(url,SETS_URL);calls++;return {ok:true,json:async()=>({data:rows})};}});
  const values=await Promise.all([current(),current(),current()]);
  assert.equal(calls,1);assert.ok(values.every(value=>value.name==='Icons 2027'));
  await current();assert.equal(calls,1);
  now+=6*60*60*1000;await current();assert.equal(calls,2);
});
test('metadata outages preserve the last valid catalogue and retry after five minutes', async () => {
  let now=december,calls=0;
  const current=createSetCatalog({seed:rows,clock:()=>now,fetcher:async()=>{calls++;throw Error('offline');}});
  assert.equal((await current()).name,'Icons 2027');
  await current();assert.equal(calls,1);
  now+=5*60*1000;assert.equal((await current()).name,'Icons 2027');assert.equal(calls,2);
});
test('a cached future release becomes current without another upstream request', async () => {
  let now=Date.parse('2026-11-19T22:00:00Z'),calls=0;
  const current=createSetCatalog({clock:()=>now,fetcher:async()=>{calls++;return {ok:true,json:async()=>rows};}});
  assert.equal((await current()).name,'Homeworlds');
  now=Date.parse('2026-11-19T23:00:00Z');assert.equal((await current()).name,'Icons 2027');assert.equal(calls,1);
});

test('failed HTTP responses and malformed feed payloads do not replace the known set', async () => {
  for (const response of [{ok:false},{ok:true,json:async()=>({data:[]})},{ok:true,json:async()=>{throw SyntaxError('invalid JSON');}}]) {
    const current=createSetCatalog({seed:rows,clock:()=>december,fetcher:async()=>response});
    assert.equal((await current()).name,'Icons 2027');
  }
});
