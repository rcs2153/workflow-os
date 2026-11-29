import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { expected, validateMetadata, assertNative, retrieve, boundedBody } from './collect.mjs';
import { executionEnvironment, verifyReport, verifyNegative, entrypoint } from './trial.mjs';

const now=Date.parse('2026-11-22T00:00:00Z');
function fixture() {
  return [{id:expected.artifact,size_in_bytes:expected.size,name:`workflow-os-v${expected.version}-linux-${expected.source}`,expired:false,expires_at:'2026-11-27T08:15:27Z',digest:`sha256:${expected.zip}`,workflow_run:{id:expected.run,head_sha:expected.source,repository_id:expected.repository_id,head_repository_id:expected.repository_id}},
    {id:expected.run,head_sha:expected.source,head_branch:'main',path:'.github/workflows/final-candidate-linux.yml',event:'workflow_dispatch',run_attempt:1,status:'completed',conclusion:'success'}];
}
test('accepts only the pinned successful source and live artifact',()=>{const [a,r]=fixture();assert.doesNotThrow(()=>validateMetadata(a,r,now));});
for(const [name,mutate] of [
  ['artifact ID',a=>a.id++],['size',a=>a.size_in_bytes++],['name',a=>a.name+='x'],['expired',a=>a.expired=true],['invalid expiry',a=>a.expires_at='invalid'],['digest',a=>a.digest='sha256:'+'0'.repeat(64)],['source',a=>a.workflow_run.head_sha='0'.repeat(40)],['repository',a=>a.workflow_run.repository_id++],['run reference',a=>a.workflow_run.id++],
]) test('rejects changed '+name,()=>{const [a,r]=fixture();mutate(a);assert.throws(()=>validateMetadata(a,r,now));});
for(const [key,value] of Object.entries({id:0,head_sha:'0'.repeat(40),head_branch:'other',path:'other.yml',event:'push',run_attempt:2,status:'in_progress',conclusion:'failure'})) test('rejects run '+key,()=>{const [a,r]=fixture();r[key]=value;assert.throws(()=>validateMetadata(a,r,now));});
test('expiry boundary is closed',()=>{const [a,r]=fixture();assert.throws(()=>validateMetadata(a,r,Date.parse(a.expires_at)));});
test('only native Linux x64 admitted',()=>{assert.doesNotThrow(()=>assertNative('linux','x64'));for(const pair of [['darwin','arm64'],['linux','arm64'],['darwin','x64']])assert.throws(()=>assertNative(...pair));});
test('empty source access input fails before networking',async()=>{let calls=0;await assert.rejects(retrieve('',{fetchImpl:()=>{calls++;}}));assert.equal(calls,0);});
test('response size bounded',async()=>{await assert.rejects(boundedBody(new Response('oversized'),2));});
test('download does not forward API authorization; mismatched bytes rejected',async()=>{
  const [a,r]=fixture();const calls=[];
  const fake=async(url,options)=>{
    calls.push({url:String(url),options});
    if(calls.length===1)return Response.json(a);
    if(calls.length===2)return Response.json(r);
    if(calls.length===3)return new Response(null,{status:302,headers:{location:'https://test.blob.core.windows.net/fixed?opaque=value'}});
    assert.equal(options.headers,undefined);assert.equal(options.redirect,'error');return new Response('wrong archive');
  };
  await assert.rejects(retrieve('unit-test-value',{fetchImpl:fake,now}),/artifact_bytes_mismatch/);
  assert.equal(calls.length,4);assert.equal(calls[0].options.headers.authorization,'Bearer unit-test-value');
});
test('unexpected redirect origin rejected before retrieval',async()=>{const [a,r]=fixture();let n=0;await assert.rejects(retrieve('test',{now,fetchImpl:async()=>{n++;return n===1?Response.json(a):n===2?Response.json(r):new Response(null,{status:302,headers:{location:'https://example.com/fixed'}});}}),/artifact_storage_origin/);assert.equal(n,3);});
test('candidate execution receives a minimal allowlist, not process environment',()=>{const e=executionEnvironment('/tmp/home','/tmp/bin');assert.deepEqual(Object.keys(e).sort(),['HOME','LANG','PATH','WORKFLOW_OS_INSTALL_DIR']);assert.equal(e.GH_SOURCE_READ_TOKEN,undefined);assert.equal(e.GITHUB_TOKEN,undefined);});
const runId='fixture-real-report';
function events(kinds) { return kinds.map((kind,i)=>({kind,sequence:i+1,event_id:'fixture-event-'+i,schema_version:'workflowos.dev/v0'})); }
function report() {
  const ref='authoritative-check/'+'a'.repeat(64), hash='b'.repeat(64);
  return {run_id:runId,schema_version:'workflowos.dev/v0',workflow_version:'v0',spec_hash:hash,status:'Completed',
    events:events(['RunCreated','GovernanceAssessmentBound','RunValidated','RunStarted','StepScheduled','PolicyDecisionRecorded','SkillInvocationRequested','SkillInvocationStarted','SkillInvocationSucceeded','RunCompleted']),
    work_report_artifacts:[{run_id:runId,report_id:'report/'+runId,workflow_id:'local/first-run-report-artifact',schema_version:'workflowos.dev/v0',workflow_version:'v0',spec_hash:hash,terminal_status:'completed',citation_count:1,missing_citation_count:0,local_check_citation_count:1,local_check_references:[ref],body_commitment_read_posture:'verified_persisted_envelope_anchor'}],
    local_check_evidence_assurance:[{result_id:ref,result_status:'passed',execution:'trusted_host_observed'}]};
}
test('accepts a run-bound real report and matching passed assurance',()=>assert.doesNotThrow(()=>verifyReport(report(),runId)));
for(const [name,mutate] of [
  ['wrong run',j=>j.run_id='other'], ['wrong report',j=>j.work_report_artifacts[0].report_id='report/other'], ['wrong artifact run',j=>j.work_report_artifacts[0].run_id='other'],
  ['missing success event',j=>j.events[8].kind='SkillInvocationFailed'], ['empty events',j=>j.events=[]], ['fabricated empty events',j=>j.events=Array(10).fill({})],
  ['missing assurance',j=>j.local_check_evidence_assurance=[]], ['failed assurance',j=>j.local_check_evidence_assurance[0].result_status='failed'],
  ['unbound citation',j=>j.work_report_artifacts[0].local_check_references[0]='authoritative-check/'+'c'.repeat(64)],
  ['wrong spec',j=>j.work_report_artifacts[0].spec_hash='c'.repeat(64)], ['missing local check',j=>j.work_report_artifacts[0].local_check_citation_count=0],
]) test('rejects report '+name,()=>{const j=report();mutate(j);assert.throws(()=>verifyReport(j,runId));});
test('synchronous successful entrypoint returns zero',async()=>{let called=false;assert.equal(await entrypoint(()=>{called=true;}),0);assert.ok(called);});
test('synchronous assertion and rejected async entrypoints return failure',async()=>{assert.equal(await entrypoint(()=>assert.fail('control')),1);assert.equal(await entrypoint(async()=>{throw new Error('control');}),1);});
function failed(kinds) { return {run_id:runId,schema_version:'workflowos.dev/v0',spec_hash:'b'.repeat(64),status:'Failed',events:events(kinds)}; }
function terminal(j,code='executor.skill_handler.missing') {return {run_id:runId,workflow_id:'local/first-run-governance',schema_version:j.schema_version,spec_content_hash:j.spec_hash,event_id:j.events.at(-1)?.event_id,sequence_number:j.events.at(-1)?.sequence,kind:{kind:'RunFailed',code}};}
test('negative controls require exact diagnostic and durable decision events',()=>{
  verifyNegative('changed_facts',{exit:3,stderr:'error[executor.selected_project_validation.immutable_request_mismatch]: bounded'});
  verifyNegative('denied',{exit:0,stdout:'decision: denied'},failed(['RunCreated','ApprovalDenied','RunFailed']),runId);
  const j=failed(['RunCreated','ApprovalGranted','ApprovalGranted','RunFailed']);
  verifyNegative('missing_handler',{exit:3,stderr:'error[cli.authoritative_governance.run_failed]: bounded'},j,runId,terminal(j));
});
test('unrelated error cannot pass changed-facts or missing-handler controls',()=>{
  assert.throws(()=>verifyNegative('changed_facts',{exit:3,stderr:'error[state.corrupt]: control'}));
  const j=failed(['RunCreated','ApprovalGranted','ApprovalGranted','RunFailed']);
  assert.throws(()=>verifyNegative('missing_handler',{exit:3,stderr:'error[state.corrupt]: control'},j,runId,terminal(j)));
  assert.throws(()=>verifyNegative('missing_handler',{exit:3,stderr:'error[cli.authoritative_governance.run_failed]: control'},j,runId,terminal(j,'other.error')));
});
test('empty histories and missing denial or grants are rejected',()=>{
  assert.throws(()=>verifyNegative('missing_handler',{exit:3,stderr:'error[cli.authoritative_governance.run_failed]: bounded'},failed([]),runId,{}));
  assert.throws(()=>verifyNegative('denied',{exit:0,stdout:'decision: denied'},failed(['RunCreated','RunFailed']),runId));
  const j=failed(['RunCreated','ApprovalGranted','RunFailed']);
  assert.throws(()=>verifyNegative('missing_handler',{exit:3,stderr:'error[cli.authoritative_governance.run_failed]: bounded'},j,runId,terminal(j)));
});
test('workflow remains on the one isolated branch; job access is read-only and collection-only',()=>{
  const branch='codex/preview-native-linux-08798a0a-trial';
  const w=JSON.parse(readFileSync(new URL('../.github/workflows/preview-native-linux-08798a0a-trial.yml',import.meta.url),'utf8'));
  assert.deepEqual(w.on,{push:{branches:[branch]}});
  assert.equal(w.jobs.review['runs-on'],'ubuntu-24.04');assert.deepEqual(w.permissions,{actions:'read',contents:'read'});
  assert.ok(w.jobs.review.if.includes(`refs/heads/${branch}`));
  assert.ok(w.jobs.review.if.includes("github.run_attempt == '1'"));
  const steps=w.jobs.review.steps;assert.equal(steps.filter(s=>s.env?.GH_SOURCE_READ_TOKEN).length,1);
  assert.equal(steps.find(s=>s.env?.GH_SOURCE_READ_TOKEN).run,'node verifier/collect.mjs');
  assert.equal(steps.find(s=>s.env?.GH_SOURCE_READ_TOKEN).env.GH_SOURCE_READ_TOKEN,'${{ github.token }}');
  assert.equal(steps[0].with['persist-credentials'],false);
  assert.ok(steps.filter(s=>s.uses).every(s=>/@[0-9a-f]{40}$/.test(s.uses)));
  assert.ok(steps.some(s=>s.run?.includes('unshare --net -- runuser')));
  assert.ok(!steps.at(-1).with.path.includes('artifact.zip'));
  assert.ok(!JSON.stringify(w).includes('gh release'));assert.ok(!JSON.stringify(w).includes('cargo build'));
});
