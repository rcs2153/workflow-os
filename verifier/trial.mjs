import { spawnSync } from 'node:child_process';
import { readFileSync, writeFileSync, readdirSync, lstatSync, mkdirSync, mkdtempSync, symlinkSync, existsSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
import assert from 'node:assert/strict';
import { expected, sha, assertNative, requireValue } from './collect.mjs';

export function executionEnvironment(home, install) {
  return { PATH: '/usr/local/bin:/usr/bin:/bin', HOME: home, LANG: 'C.UTF-8', WORKFLOW_OS_INSTALL_DIR: install };
}
function snapshot(root) {
  const result = {};
  function walk(dir, prefix = '') {
    for (const n of readdirSync(dir).sort()) {
      const p = join(dir,n), s = lstatSync(p);
      if (s.isDirectory()) walk(p,prefix+n+'/');
      else { requireValue(s.isFile(),'unexpected_state_entry'); result[prefix+n] = sha(readFileSync(p)); }
    }
  }
  walk(root); return result;
}
export function verifyEventTrail(j, runId) {
  assert.equal(j.run_id,runId); assert.equal(j.schema_version,'workflowos.dev/v0');
  assert.ok(j.events.length>0);
  assert.equal(j.events[0].kind,'RunCreated');
  assert.equal(new Set(j.events.map(e=>e.event_id)).size,j.events.length);
  for(const [i,e] of j.events.entries()) { assert.equal(e.sequence,i+1); assert.ok(typeof e.event_id==='string'&&e.event_id.length>0); assert.equal(e.schema_version,'workflowos.dev/v0'); }
}
export function verifyReport(j, runId) {
  verifyEventTrail(j,runId);
  assert.equal(j.status,'Completed');
  assert.deepEqual(j.events.map(e=>e.kind),['RunCreated','GovernanceAssessmentBound','RunValidated','RunStarted','StepScheduled','PolicyDecisionRecorded','SkillInvocationRequested','SkillInvocationStarted','SkillInvocationSucceeded','RunCompleted']);
  assert.equal(j.work_report_artifacts.length,1);
  const r = j.work_report_artifacts[0];
  assert.equal(r.run_id,runId); assert.equal(r.report_id,'report/'+runId);
  assert.equal(r.workflow_id,'local/first-run-report-artifact');
  assert.equal(r.schema_version,j.schema_version); assert.equal(r.workflow_version,j.workflow_version);
  assert.match(j.spec_hash,/^[0-9a-f]{64}$/); assert.equal(r.spec_hash,j.spec_hash);
  assert.equal(r.terminal_status,'completed');
  assert.equal(r.citation_count,1); assert.equal(r.missing_citation_count,0);
  assert.equal(r.local_check_citation_count,1); assert.equal(r.local_check_references.length,1);
  assert.equal(r.body_commitment_read_posture,'verified_persisted_envelope_anchor');
  assert.match(r.local_check_references[0],/^authoritative-check\/[0-9a-f]{64}$/);
  assert.equal(j.local_check_evidence_assurance.length,1);
  const assurance=j.local_check_evidence_assurance[0];
  assert.equal(assurance.result_id,r.local_check_references[0]); assert.equal(assurance.result_status,'passed');
  assert.equal(assurance.execution,'trusted_host_observed');
}
export function verifyNegative(kind, attempt, inspected, runId, terminalEvent) {
  if(kind==='changed_facts') {
    assert.equal(attempt.exit,3);
    assert.ok(attempt.stderr.startsWith('error[executor.selected_project_validation.immutable_request_mismatch]:'));
    return;
  }
  verifyEventTrail(inspected,runId); assert.equal(inspected.status,'Failed');
  assert.equal(inspected.events.at(-1).kind,'RunFailed');
  assert.ok(!inspected.events.some(e=>e.kind==='SkillInvocationSucceeded'));
  if(kind==='denied') {
    assert.equal(attempt.exit,0); assert.ok(attempt.stdout.includes('decision: denied'));
    assert.equal(inspected.events.at(-2).kind,'ApprovalDenied');
    assert.ok(!inspected.events.some(e=>e.kind==='SkillInvocationStarted'));
  } else {
    assert.equal(kind,'missing_handler'); assert.equal(attempt.exit,3);
    assert.ok(attempt.stderr.startsWith('error[cli.authoritative_governance.run_failed]:'));
    assert.equal(inspected.events.filter(e=>e.kind==='ApprovalGranted').length,2);
    assert.equal(terminalEvent.run_id,runId); assert.equal(terminalEvent.workflow_id,'local/first-run-governance');
    assert.equal(terminalEvent.schema_version,inspected.schema_version);
    assert.equal(terminalEvent.spec_content_hash,inspected.spec_hash);
    assert.equal(terminalEvent.event_id,inspected.events.at(-1).event_id);
    assert.equal(terminalEvent.sequence_number,inspected.events.at(-1).sequence);
    assert.equal(terminalEvent.kind.kind,'RunFailed'); assert.equal(terminalEvent.kind.code,'executor.skill_handler.missing');
  }
}
function readTerminalEvent(state, inspected) {
  const files=[];
  function walk(dir) {
    for(const n of readdirSync(dir).sort()) {
      const p=join(dir,n),s=lstatSync(p);
      if(s.isDirectory())walk(p);
      else { requireValue(s.isFile()&&s.size<=1024*1024,'unexpected_event_file'); files.push(p); requireValue(files.length<=128,'unexpected_event_volume'); }
    }
  }
  walk(join(state,'events'));
  const matches=files.map(p=>JSON.parse(readFileSync(p,'utf8'))).filter(e=>e.run_id===inspected.run_id&&e.event_id===inspected.events.at(-1).event_id);
  assert.equal(matches.length,1); return matches[0];
}
function main() {
  requireValue(process.argv.length===2,'arguments_not_supported');
  assertNative(process.platform,process.arch);
  requireValue(!process.env.GH_SOURCE_READ_TOKEN && !process.env.GITHUB_TOKEN,'execution_access_input_present');
  const interfaces=spawnSync('/usr/sbin/ip',['-json','link','show'],{env:{PATH:'/usr/bin:/bin'},encoding:'utf8',timeout:5000});
  requireValue(interfaces.status===0,'network_inspection_failed');
  assert.deepEqual(JSON.parse(interfaces.stdout).map(link=>link.ifname),['lo']);
  const out = resolve('out/linux-review');
  const receipt = JSON.parse(readFileSync(join(out,'transport.json'),'utf8'));
  for(const [k,v] of Object.entries(expected)) assert.equal(receipt[k],v);
  const pkg = join(out,'package');
  assert.equal(sha(readFileSync(join(pkg,'workflow-os'))),expected.binary);
  const work = mkdtempSync('/tmp/wos-native-linux-review-');
  const home = join(work,'home'), install = join(work,'bin'); mkdirSync(home);
  const env = executionEnvironment(home,install), commands=[];
  function run(label, executable, args=[], code=0, cwd=work, extra={}) {
    requireValue(Date.parse(receipt.expires_at)>Date.now(),'artifact_expired_before_execution');
    const start=performance.now();
    const r=spawnSync(executable,args,{cwd,env:{...env,...extra},encoding:'utf8',timeout:60000,maxBuffer:4*1024*1024});
    commands.push({label,args,exit:r.status,elapsed_ms:performance.now()-start,stdout:r.stdout,stderr:r.stderr});
    writeFileSync(join(out,'native-commands.json'),JSON.stringify(commands,null,2));
    assert.equal(r.status,code,label); return r.stdout;
  }
  run('install',join(pkg,'install.sh'));
  const cli=join(install,'workflow-os');
  assert.equal(run('version',cli,['--version']).trim(),`workflow-os ${expected.version}`);
  run('overwrite-refused',join(pkg,'install.sh'),[],1);
  const symlinkBin=join(work,'symlink-bin'); mkdirSync(symlinkBin);
  const sentinel=join(work,'sentinel'); writeFileSync(sentinel,'unchanged'); symlinkSync(sentinel,join(symlinkBin,'workflow-os'));
  run('symlink-refused',join(pkg,'install.sh'),['--force'],1,work,{WORKFLOW_OS_INSTALL_DIR:symlinkBin});
  assert.equal(readFileSync(sentinel,'utf8'),'unchanged');
  const results=[];
  for(const type of ['node','python']) {
    const start=performance.now(), project=join(work,type), state=join(work,type+'-state'); mkdirSync(project);
    const agents='# Existing project guidance\nPreserve this unmanaged instruction.\n'; writeFileSync(join(project,'AGENTS.md'),agents);
    if(type==='node')writeFileSync(join(project,'package.json'),JSON.stringify({name:'linux-review-fixture',version:'1.0.0',scripts:{test:'exit 37'}}));
    else writeFileSync(join(project,'pyproject.toml'),'[project]\nname="linux-review-fixture"\nversion="1.0.0"\n');
    run(type+'-git-init','/usr/bin/git',['-c','core.hooksPath=/dev/null','init','-q'],0,project);
    const base=['--project-dir',project,'--state-dir',state];
    const w=(label,args,code=0)=>run(type+'-'+label,cli,[...base,...args],code,project);
    const before=snapshot(project); w('dry',['init-repo-governance','--dry-run']); assert.deepEqual(snapshot(project),before);
    w('init',['init-repo-governance']); assert.ok(readFileSync(join(project,'AGENTS.md'),'utf8').startsWith(agents));
    w('validate',['validate']); w('summary',['first-run']); w('verbose',['first-run','--verbose']); w('json',['--json','first-run']);
    const id='linux-review-'+type, artifact=['first-run','--write-report-artifact','--run-id',id];
    w('real-report',artifact); const inspected=JSON.parse(w('inspect',['--json','inspect',id])); verifyReport(inspected,id);
    const durable=snapshot(state); const replay=w('cold-replay',artifact);
    assert.ok(replay.includes('existing_terminal')&&replay.includes('already_persisted')); assert.deepEqual(snapshot(state),durable);
    const terminal=JSON.parse(w('terminal-next',['--json','next-action',id]));
    assert.equal(terminal.mode,'terminal_summary');
    assert.equal(terminal.execution_authorized,false);
    assert.deepEqual(snapshot(state),durable);
    const database=join(work,type+'.sqlite'), receiptPath=join(work,type+'-receipt.json');
    w('stage',['state','migrate-sqlite','--destination',database,'--receipt-output',receiptPath,'--migration-id','migration/'+type,'--destination-id','destination/'+type,'--verified-by','user/separate-linux-review','--incompatible-older-writers-stopped']);
    assert.deepEqual(snapshot(state),durable);
    w('activate',['state','activate-sqlite','--destination',database,'--receipt',receiptPath]); assert.deepEqual(snapshot(state),durable);
    const migration=JSON.parse(readFileSync(receiptPath,'utf8'));
    assert.equal(migration.record_counts.find(x=>x.family==='work_report_artifacts').count,1);
    assert.equal(migration.record_counts.find(x=>x.family==='workflow_events').count,10);
    run(type+'-migration-payload-equality','/usr/bin/python3',[resolve('verifier/compare-migration.py'),state,database]);
    results.push({type,scripted_elapsed_ms:performance.now()-start,report_id:inspected.work_report_artifacts[0].report_id,migration:'stage_and_activation_only',human_usability:'not_tested'});
  }
  const controls=join(work,'approval-controls'); mkdirSync(controls);
  const controlState=join(work,'control-state');
  const args=['--project-dir',controls,'--state-dir',controlState];
  const w=(label,extra,code=0)=>run('control-'+label,cli,[...args,...extra],code,controls);
  w('init',['init-repo-governance']);
  const id='linux-approval-control';
  const started=w('start',['run','local/first-run-governance','--run-id',id]);
  const gate=started.match(/^approval_id: (.+)$/m)?.[1]; assert.ok(gate);
  const before=JSON.parse(w('inspect-wait',['--json','inspect',id]));
  const card=JSON.parse(w('pending-recovery',['--json','next-action',id]));
  assert.equal(card.approval_id,gate); assert.equal(card.execution_authorized,false);
  assert.deepEqual(JSON.parse(w('inspect-recovered',['--json','inspect',id])).events,before.events);
  const manifest=join(controls,'workflow-os.yml'), original=readFileSync(manifest,'utf8');
  const changed=original.replace('name: Existing Repo Governed Work','name: Changed Approval Context'); assert.notEqual(changed,original);
  writeFileSync(manifest,changed);
  const durable=snapshot(controlState);
  w('changed-facts-rejected',['approve',id,gate,'--actor','user/separate-linux-review','--reason','negative-control-current-facts'],3);
  verifyNegative('changed_facts',commands.at(-1));
  assert.deepEqual(snapshot(controlState),durable);
  writeFileSync(manifest,original);
  const approved=w('approve-original',['approve',id,gate,'--actor','user/separate-linux-review','--reason','reviewed-original-disposable-validation-only']);
  const stepGate=approved.match(/^approval_id: (.+)$/m)?.[1]; assert.ok(stepGate&&stepGate!==gate);
  const waiting=JSON.parse(w('inspect-step-wait',['--json','inspect',id])); assert.equal(waiting.status,'WaitingForApproval');
  assert.ok(waiting.events.some(e=>e.kind==='ApprovalGranted'&&e.approval_proof_marker?.status==='present'));
  assert.ok(!waiting.events.some(e=>e.kind==='SkillInvocationStarted'));
  w('deny-step',['approve',id,stepGate,'--deny','--actor','user/separate-linux-review','--reason','negative-control-step-denied']);
  const deniedAttempt=commands.at(-1);
  const failed=JSON.parse(w('inspect-denied',['--json','inspect',id])); assert.equal(failed.status,'Failed');
  verifyNegative('denied',deniedAttempt,failed,id);
  assert.ok(!failed.events.some(e=>e.kind==='SkillInvocationStarted'));
  const missingId='linux-missing-handler-control';
  const second=w('start-missing-handler',['run','local/first-run-governance','--run-id',missingId]);
  const secondGate=second.match(/^approval_id: (.+)$/m)?.[1]; assert.ok(secondGate);
  const secondApproved=w('approve-missing-handler-aggregate',['approve',missingId,secondGate,'--actor','user/separate-linux-review','--reason','reviewed-disposable-missing-handler-control']);
  const secondStep=secondApproved.match(/^approval_id: (.+)$/m)?.[1]; assert.ok(secondStep&&secondStep!==secondGate);
  w('missing-handler-fails-closed',['approve',missingId,secondStep,'--actor','user/separate-linux-review','--reason','reviewed-disposable-authored-step-only'],3);
  const missingAttempt=commands.at(-1);
  const missing=JSON.parse(w('inspect-missing-handler',['--json','inspect',missingId]));
  const terminalEvent=readTerminalEvent(controlState,missing);
  verifyNegative('missing_handler',missingAttempt,missing,missingId,terminalEvent);
  writeFileSync(join(out,'failure-observation.json'),JSON.stringify({run_id:missingId,event_id:terminalEvent.event_id,sequence:terminalEvent.sequence_number,diagnostic:terminalEvent.kind.code},null,2));
  for (const mode of ['complete', 'deny-aggregate', 'deny-authored']) {
    const project=join(work,'mock-'+mode); mkdirSync(project);
    const id='mock-'+mode;
    const call=(label,args)=>run(`${id}-${label}`,cli,args,0,project);
    call('scaffold',['init-repo-governance','--agent','codex']);
    const start=['--mock-all-local-skills','run','local/first-run-governance','--run-id',id];
    let response=call('start',start);
    const approvals=new Set();
    for (const gate of ['aggregate','authored']) {
      const approval=response.match(/^approval_id: (.+)$/m)?.[1];
      assert.ok(approval && !approvals.has(approval)); approvals.add(approval);
      const emitted=response.match(/^  next_action: workflow-os (.+)$/m)?.[1];
      assert.ok(emitted);
      const argv=emitted.split(/\s+/).map(arg=>({
        'user/<approver>':'user/maintainer-native-engineering',
        '<bounded-reason>':'synthetic-native-mock-probe',
      }[arg]??arg));
      assert.deepEqual(argv,['--mock-all-local-skills','approve',id,approval,'--actor','user/maintainer-native-engineering','--reason','synthetic-native-mock-probe']);
      if (mode===`deny-${gate}`) {
        assert.match(call('deny',[...argv,'--deny']),/^decision: denied$/m);
        break;
      }
      response=call('approve',argv);
      assert.match(response,/^decision: granted$/m);
    }
    const inspected=JSON.parse(call('inspect',['--json','inspect',id]));
    verifyEventTrail(inspected,id);
    if (mode==='complete') {
      assert.equal(inspected.status,'Completed');
      assert.equal(inspected.events.filter(e=>e.kind==='ApprovalGranted').length,2);
      call('replay',start);
      assert.deepEqual(JSON.parse(call('inspect-replay',['--json','inspect',id])).events,inspected.events);
    } else {
      verifyNegative('denied',{exit:0,stdout:'decision: denied'},inspected,id);
    }
  }
  const preserved=snapshot(join(work,'node-state'));
  run('uninstall',join(pkg,'uninstall.sh')); run('uninstall-again',join(pkg,'uninstall.sh')); assert.equal(existsSync(cli),false);
  assert.deepEqual(snapshot(join(work,'node-state')),preserved);
  writeFileSync(join(out,'result.json'),JSON.stringify({source:expected.source,artifact:expected.artifact,target:expected.target,native_platform:process.platform,native_arch:process.arch,operator_role:'maintainer',results,trial_passed:true,independent_acceptance:false,human_usability:'incomplete',forced_crash_recovery:'not_tested',approval_controls:'current_facts_separate_gates_and_denial_passed',mock_controls:'emitted_commands_completed_both_gates_and_denied_each_gate',publication_authorized:false},null,2));
  console.log('native_linux_bounded_trial_completed');
}
export async function entrypoint(operation) {
  try { await operation(); return 0; } catch { return 1; }
}
if(process.argv[1]&&pathToFileURL(process.argv[1]).href===import.meta.url) {
  entrypoint(main).then(code=>{if(code)console.error('native_linux_review_failed_closed');process.exitCode=code;});
}
