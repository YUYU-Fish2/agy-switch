// Local executable acceptance. Never invoke agy or point the helper at real accounts.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, mkdirSync, readFileSync, writeFileSync, readdirSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';

const binary = resolve(process.argv[2]);
const root = mkdtempSync(join(tmpdir(), 'switch-statusline-'));
const run = (args, input) => spawnSync(binary, args, {
  cwd: root, env: { ...process.env, ABV_DATA_DIR: root }, input, encoding: 'utf8',
  windowsHide: true, timeout: 5000,
});
function send(payload) {
  const r = run(['statusline'], typeof payload === 'string' ? payload : JSON.stringify(payload));
  assert.equal(r.stdout, '');
  assert.equal(r.stderr, '');
  assert.equal(r.status, 0);
}
const save = (name, value) => writeFileSync(join(root, name), JSON.stringify(value));
const files = () => readdirSync(root).filter(name => name.startsWith('statusline-'));
const row = id => ({ id, email: id + '@example.invalid', created_at: 1, last_used: 1 });
const index = { version:'2.0', current_account_id:'a', accounts:[row('a'), row('b')] };
const bucket = remaining_fraction => ({ remaining_fraction, reset_time:'2099-01-01T00:00:00Z' });
const event = { product:'antigravity', email:'B@example.invalid', conversation_title:'private-title',
  cwd:'private-path', agent_state:'idle', quota: {
    'gemini-5h':bucket(0), 'gemini-weekly':bucket(.7), '3p-5h':bucket(.25), '3p-weekly':bucket(.85),
  } };
try {
  mkdirSync(join(root,'accounts'));
  save('accounts.json', index);
  for (const account of index.accounts) save('accounts/'+account.id+'.json', {
    ...account, token:{access_token:'private-token'}, quota:{models:[], last_updated:1, subscription_tier:'PRO'},
  });
  const originals = ['accounts.json','accounts/a.json','accounts/b.json'].map(name => [name,readFileSync(join(root,name))]);
  for (const patch of [{email:null},{email:'other@example.invalid'},{product:'different'},
    {api_key:'ignored'}, {agent_state:'authenticating'}, {quota:{}}, {quota:{'gemini-5h':bucket(1.1)}},
    {quota:{'gemini-5h':{...bucket(.5),reset_time:'2000-01-01T00:00:00Z'}}}]) send({...event,...patch});
  send('invalid'); send(' '.repeat(270000));
  save('accounts.json',{...index,accounts:[...index.accounts,{...row('b'),id:'c'}]});
  send(event);
  save('accounts.json',{...index,accounts:[{...row('b'),disabled:true}]});
  send(event);
  assert.deepEqual(files(),[]);
  save('accounts.json',index);
  send(event);
  assert.equal(files().length,1);
  const cache = join(root,files()[0]);
  const first = readFileSync(cache,'utf8');
  assert.doesNotMatch(first,/private-|@|conversation|cwd|token|email/);
  const result = run(['accounts','list','--json']);
  assert.equal(result.status,0);
  const [a,b] = JSON.parse(result.stdout).accounts;
  assert.equal(a.quota.last_updated,1);
  assert.equal(b.quota.subscription_tier,'PRO');
  const values = Object.fromEntries(b.quota.quota_groups.flatMap(g=>g.buckets.map(x=>[x.bucket_id,x.remaining_fraction])));
  assert.deepEqual(values,{'gemini-5h':0,'gemini-weekly':.7,'3p-5h':.25,'3p-weekly':.85});
  await new Promise(resolve=>setTimeout(resolve,1100));
  send({...event,agent_state:'working'});
  assert.equal(readFileSync(cache,'utf8'),first);
  const expired = JSON.parse(first);
  expired.quota_groups[0].buckets[0].reset_time = '2000-01-01T00:00:00Z';
  const partial = structuredClone(event);
  delete partial.quota[expired.quota_groups[0].buckets[0].bucket_id];
  writeFileSync(cache,JSON.stringify(expired));
  send(partial);
  assert.equal(JSON.parse(readFileSync(cache,'utf8')).last_updated, expired.last_updated);
  send({...event,email:'a@example.invalid'});
  assert.equal(files().length,2);
  for (const [name,bytes] of originals) assert.deepEqual(readFileSync(join(root,name)),bytes);
  console.log('PASS isolated StatusLine input, privacy, matching, four windows, deduplication and independent accounts');
} finally {
  rmSync(root,{recursive:true,force:true});
}
