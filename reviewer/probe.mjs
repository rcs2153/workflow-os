import fs from 'node:fs';
import path from 'node:path';
import os from 'node:os';
import crypto from 'node:crypto';
import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import {fileURLToPath} from 'node:url';
import {expected} from './collect.mjs';

const here=path.dirname(fileURLToPath(import.meta.url));
const out=path.resolve('out/reviewer-reproduction');
let work, pkg, minimalEnv, provenance, metadata, ownsOutput=false;
const source='08798a0ac82c96f1e0ae3e64f6f7543091755a08';
const binaryHash='182ae9e7ac35c672670bff83e28fd27b50e4d41bdabc6ae16bbe9a324fef74c3';
const commands=[];
const checks=[];
const began=new Date().toISOString();
const hash=b=>crypto.createHash('sha256').update(b).digest('hex');
export function executionEnvironment(home,workRoot,install){return Object.freeze({PATH:'/usr/bin:/bin:/usr/sbin:/sbin',HOME:home,LANG:'C.UTF-8',TMPDIR:workRoot+'/',WORKFLOW_OS_INSTALL_DIR:install});}
export function executionGuard(platform,arch,uid,env,interfaces){assert.equal(platform,'linux');assert.equal(arch,'x64');assert.ok(Number.isInteger(uid)&&uid>0);assert.ok(!env.GITHUB_TOKEN&&!env.GH_SOURCE_READ_TOKEN);assert.deepEqual(interfaces,['lo']);}
function write(name,value){fs.writeFileSync(path.join(out,name),JSON.stringify(value,null,2));}
function checkpoint(){write('commands.json',commands);write('checks.json',checks);}
function check(name,operation){const value=operation();checks.push({name,passed:true,observed_at:new Date().toISOString(),value:value??null});checkpoint();return value;}
function run(label,executable,args=[],{cwd=work,env={},exit=0}={}){
  assert.ok(Date.parse(provenance.expires_at)>Date.now(),'artifact expiry before '+label);
  const start=performance.now();
  const result=spawnSync(executable,args,{cwd,env:{...minimalEnv,...env},encoding:'utf8',timeout:60000,maxBuffer:8*1024*1024});
  const record={label,executable,args,cwd,environment_override:env,exit:result.status,expected_exit:exit,signal:result.signal,error:result.error?.message,elapsed_ms:performance.now()-start,stdout:result.stdout??'',stderr:result.stderr??''};
  commands.push(record);checkpoint();assert.equal(result.status,exit,label);assert.equal(result.signal,null,label+' signal');return record;
}
function snap(root){const result={};if(!fs.existsSync(root))return result;function walk(dir){for(const n of fs.readdirSync(dir).sort()){const p=path.join(dir,n),s=fs.lstatSync(p);if(s.isDirectory())walk(p);else {assert.ok(s.isFile(),'unexpected snapshot entry');result[path.relative(root,p)]=hash(fs.readFileSync(p));}}}walk(root);return result;}
export function eventTrail(j,id){assert.equal(j.run_id,id);assert.equal(j.schema_version,'workflowos.dev/v0');assert.ok(j.events.length>0);assert.equal(j.events[0].kind,'RunCreated');assert.equal(new Set(j.events.map(e=>e.event_id)).size,j.events.length);j.events.forEach((e,i)=>{assert.equal(e.sequence,i+1);assert.equal(e.schema_version,j.schema_version);assert.ok(e.event_id.length>0);});}
function retainCanonical(label,state){const records={};for(const family of ['events','work_reports']){const root=path.join(state,family);records[family]=[];if(fs.existsSync(root)){function walk(dir){for(const n of fs.readdirSync(dir).sort()){const p=path.join(dir,n),s=fs.lstatSync(p);if(s.isDirectory())walk(p);else {assert.ok(s.isFile()&&s.size<2*1024*1024);records[family].push({relative_path:path.relative(state,p),sha256:hash(fs.readFileSync(p)),record:JSON.parse(fs.readFileSync(p,'utf8'))});}}}walk(root);}}write(label+'-canonical.json',records);return records;}
function parsed(record){return JSON.parse(record.stdout);}
function cliCall(label,cli,project,state,args,exit=0){return run(label,cli,['--project-dir',project,'--state-dir',state,...args],{cwd:project,exit});}
export function validateReport(j,id,canonical){eventTrail(j,id);assert.equal(j.status,'Completed');assert.deepEqual(j.events.map(e=>e.kind),['RunCreated','GovernanceAssessmentBound','RunValidated','RunStarted','StepScheduled','PolicyDecisionRecorded','SkillInvocationRequested','SkillInvocationStarted','SkillInvocationSucceeded','RunCompleted']);assert.equal(j.work_report_artifacts.length,1);assert.equal(j.local_check_evidence_assurance.length,1);const r=j.work_report_artifacts[0],a=j.local_check_evidence_assurance[0];assert.equal(r.report_id,'report/'+id);assert.equal(r.run_id,id);assert.equal(r.workflow_id,'local/first-run-report-artifact');assert.equal(r.workflow_version,'v0');assert.equal(r.spec_hash,j.spec_hash);assert.equal(r.schema_version,j.schema_version);assert.equal(r.terminal_status,'completed');assert.equal(r.body_commitment_read_posture,'verified_persisted_envelope_anchor');assert.equal(r.citation_count,1);assert.equal(r.missing_citation_count,0);assert.equal(r.local_check_citation_count,1);assert.deepEqual(r.local_check_references,[a.result_id]);assert.equal(a.result_status,'passed');assert.equal(a.execution,'trusted_host_observed');assert.equal(a.producer,'operator_selected_content_bound');assert.equal(a.attestation,'unattested');assert.equal(a.external_verifiability,'unavailable');assert.equal(canonical.work_reports.length,1);const full=canonical.work_reports[0].record;assert.equal(full.metadata.run_id,id);assert.equal(full.metadata.report_id,'report/'+id);const cited=full.work_report.sections.flatMap(s=>s.citations).filter(c=>c.target.kind==='local_check_result');assert.equal(cited.length,1);assert.equal(cited[0].target.reference,a.result_id);assert.equal(cited[0].missing,false);return {run_id:id,report_id:r.report_id,spec_hash:j.spec_hash,events:j.events.length,check_reference:a.result_id,assurance:a};}
export function emittedMockApproval(response,id,seen){const gate=response.match(/^approval_id: (.+)$/m)?.[1];assert.ok(gate&&!seen.has(gate));seen.add(gate);const text=response.match(/^  next_action: workflow-os (.+)$/m)?.[1];assert.ok(text,'missing emitted mock approval');const args=text.split(/\s+/).map(a=>({'user/<approver>':'user/separate-linux-reviewer','<bounded-reason>':'disposable-mock-review-only'}[a]??a));assert.deepEqual(args,['--mock-all-local-skills','approve',id,gate,'--actor','user/separate-linux-reviewer','--reason','disposable-mock-review-only']);return {gate,args};}

function main(){
 assert.equal(process.argv.length,2);assert.equal(os.platform(),'linux');assert.equal(os.arch(),'x64');
 const networkProbe=spawnSync('/usr/sbin/ip',['-json','link','show'],{env:{PATH:'/usr/bin:/bin'},encoding:'utf8',timeout:5000,maxBuffer:65536});
 assert.equal(networkProbe.status,0);const interfaces=JSON.parse(networkProbe.stdout).map(link=>link.ifname);
 executionGuard(os.platform(),os.arch(),process.getuid(),process.env,interfaces);
 provenance=JSON.parse(fs.readFileSync(path.resolve('out/linux-review/transport.json'),'utf8'));
 for(const [key,value] of Object.entries(expected))assert.equal(provenance[key],value);
 assert.ok(Date.parse(provenance.expires_at)>Date.now());
 pkg=path.resolve('out/linux-review/package');assert.equal(hash(fs.readFileSync(path.join(pkg,'workflow-os'))),binaryHash);
 fs.mkdirSync(out,{mode:0o700});ownsOutput=true;work=fs.mkdtempSync('/tmp/wos-reviewer-linux-');minimalEnv=executionEnvironment(path.join(work,'home'),work,path.join(work,'unused-install'));fs.mkdirSync(minimalEnv.HOME);
 metadata={source,artifact:14801088033,producer_run:45139216332,platform:os.platform(),arch:os.arch(),os_release:os.release(),node:process.version,uid:process.getuid(),interfaces,work,started_at:began,child_environment_keys:Object.keys(minimalEnv),operator_role:'separate reviewer; shared maintainer account and GitHub infrastructure',parent:{workflow:'dg/review',run:'run-1795935110473960000-2',approval:'approval/run-1795935110473960000-2/review-scope-approved',presentation:'presentation/ea5db2dc934f3646',parent_state_changed:false}};
 write('environment.json',metadata);write('transport.json',provenance);
 check('native_uname',()=>{const r=run('native-uname','/usr/bin/uname',['-m']);assert.equal(r.stdout.trim(),'x86_64');return r.stdout.trim();});
 check('native_binary_shape',()=>{const r=run('binary-shape','/usr/bin/file',['-b',path.join(pkg,'workflow-os')]);assert.match(r.stdout,/ELF.*x86-64.*static/);return r.stdout.trim();});
 const fixtures=[];
 for(const type of ['node','python']){
  const start=performance.now(),project=path.join(work,type+'-repository'),state=path.join(work,type+'-state'),install=path.join(work,type+'-bin');
  fs.mkdirSync(project);const agents='# Existing synthetic project guidance\nPreserve exactly this unmanaged prefix.\n';fs.writeFileSync(path.join(project,'AGENTS.md'),agents);
  if(type==='node')fs.writeFileSync(path.join(project,'package.json'),JSON.stringify({name:'linux-reviewer-fixture',version:'1.0.0',scripts:{test:'touch SHOULD_NOT_EXIST; exit 37'}}));
  else fs.writeFileSync(path.join(project,'pyproject.toml'),'[project]\nname="linux-reviewer-fixture"\nversion="1.0.0"\n');
  run(type+'-git-init','/usr/bin/git',['-c','core.hooksPath=/dev/null','init','-q'],{cwd:project});
  run(type+'-install',path.join(pkg,'install.sh'),[],{cwd:pkg,env:{WORKFLOW_OS_INSTALL_DIR:install}});
  const cli=path.join(install,'workflow-os');
  check(type+'_installed_version',()=>{const r=run(type+'-version',cli,['--version']);assert.equal(r.stdout.trim(),'workflow-os 0.4.0-preview.1');assert.equal(hash(fs.readFileSync(cli)),binaryHash);return {binary_sha256:binaryHash};});
  const w=(label,args,exit=0)=>cliCall(type+'-'+label,cli,project,state,args,exit);
  const before=snap(project);w('dry-run',['init-repo-governance','--agent','codex','--dry-run']);check(type+'_dry_run_nonmutating',()=>{assert.deepEqual(snap(project),before);assert.equal(fs.existsSync(state),false);return {before,after:snap(project)};});
  w('scaffold',['init-repo-governance','--agent','codex']);
  check(type+'_unmanaged_agents_preserved',()=>{const full=fs.readFileSync(path.join(project,'AGENTS.md'),'utf8');assert.ok(full.startsWith(agents));assert.equal(full.split('<!-- BEGIN WORKFLOW OS AGENT HARNESS -->').length,2);assert.equal(full.split('<!-- END WORKFLOW OS AGENT HARNESS -->').length,2);return {original_sha256:hash(agents),result_sha256:hash(full),original_prefix:agents};});
  w('validate',['validate']);const prePreview=snap(project);w('first-run-summary',['first-run']);w('first-run-verbose',['first-run','--verbose']);w('first-run-json',['--json','first-run']);
  check(type+'_analysis_only_nonmutating',()=>{assert.deepEqual(snap(project),prePreview);assert.equal(fs.existsSync(state),false);assert.equal(fs.existsSync(path.join(project,'SHOULD_NOT_EXIST')),false);return {project_hashes:snap(project)};});
  const id='linux-reviewer-'+type,args=['first-run','--write-report-artifact','--run-id',id];
  w('real-report',args);const j=parsed(w('inspect-real-report',['--json','inspect',id]));const canonical=retainCanonical(type,state);
  const report=check(type+'_real_bound_report_and_check',()=>validateReport(j,id,canonical));
  const durable=snap(state);const replay=w('exact-replay',args);
  check(type+'_exact_replay_no_duplicate_state',()=>{assert.match(replay.stdout,/route: existing_terminal/);assert.match(replay.stdout,/report_artifact_posture: already_persisted/);assert.deepEqual(snap(state),durable);return {before:durable,after:snap(state)};});
  const afterReplay=parsed(w('inspect-after-replay',['--json','inspect',id]));check(type+'_replay_events_identical',()=>{assert.deepEqual(afterReplay.events,j.events);return {before:j.events,after:afterReplay.events};});
  const terminal=parsed(w('terminal-next-action',['--json','next-action',id]));check(type+'_terminal_no_action',()=>{assert.equal(terminal.mode,'terminal_summary');assert.equal(terminal.run_id,id);assert.equal(terminal.execution_authorized,false);assert.equal(terminal.next_action,'none');assert.deepEqual(snap(state),durable);return terminal;});
  const db=path.join(work,type+'.sqlite'),receipt=path.join(work,type+'-receipt.json');
  const stage=w('migration-stage',['state','migrate-sqlite','--destination',db,'--receipt-output',receipt,'--migration-id','migration/reviewer-'+type,'--destination-id','destination/reviewer-'+type,'--verified-by','user/separate-linux-reviewer','--incompatible-older-writers-stopped']);
  check(type+'_migration_verified_inactive',()=>{assert.match(stage.stdout,/migration_status: verified_inactive/);assert.match(stage.stdout,/runtime_selected: false/);assert.deepEqual(snap(state),durable);return {before:durable,after:snap(state),receipt:JSON.parse(fs.readFileSync(receipt,'utf8'))};});
  const active=w('migration-activate',['state','activate-sqlite','--destination',db,'--receipt',receipt]);
  check(type+'_migration_separate_activation',()=>{assert.match(active.stdout,/migration_status: ready/);assert.match(active.stdout,/healthy: true/);assert.match(active.stdout,/automatic_selection: false/);assert.deepEqual(snap(state),durable);return {before:durable,after:snap(state),sqlite_sha256:hash(fs.readFileSync(db))};});
  const comparison=parsed(run(type+'-migration-readonly-compare','/usr/bin/python3',['-B',path.join(here,'compare-migration.py'),state,db]));
  check(type+'_migration_payload_fidelity',()=>{assert.equal(comparison.integrity_check,'ok');assert.equal(comparison.families.length,2);assert.ok(comparison.families.every(f=>f.canonical_multisets_equal));return comparison;});
  fixtures.push({type,project,state,install,cli,report,scripted_elapsed_ms:performance.now()-start,human_usability:'not_tested'});
 }
 const primary=fixtures[0];
 check('installer_overwrite_refusal',()=>{const before=hash(fs.readFileSync(primary.cli));const r=run('overwrite-refused',path.join(pkg,'install.sh'),[],{env:{WORKFLOW_OS_INSTALL_DIR:primary.install},exit:1});assert.match(r.stderr,/refusing to replace/);assert.equal(hash(fs.readFileSync(primary.cli)),before);return {before,after:hash(fs.readFileSync(primary.cli))};});
 check('installer_force_explicit',()=>{run('force-install',path.join(pkg,'install.sh'),['--force'],{env:{WORKFLOW_OS_INSTALL_DIR:primary.install}});assert.equal(hash(fs.readFileSync(primary.cli)),binaryHash);return {binary_sha256:binaryHash};});
 const links=path.join(work,'symlink-bin');fs.mkdirSync(links);const sentinel=path.join(work,'sentinel');fs.writeFileSync(sentinel,'unchanged');fs.symlinkSync(sentinel,path.join(links,'workflow-os'));
 check('installer_symlink_refusal',()=>{const r=run('symlink-refused',path.join(pkg,'install.sh'),['--force'],{env:{WORKFLOW_OS_INSTALL_DIR:links},exit:1});assert.match(r.stderr,/refusing destination symlink/);assert.equal(fs.readFileSync(sentinel,'utf8'),'unchanged');assert.ok(fs.lstatSync(path.join(links,'workflow-os')).isSymbolicLink());return {sentinel_sha256:hash(fs.readFileSync(sentinel))};});
 const directory=path.join(work,'directory-bin');fs.mkdirSync(directory);fs.mkdirSync(path.join(directory,'workflow-os'));
 check('installer_directory_refusal',()=>{const r=run('directory-refused',path.join(pkg,'install.sh'),['--force'],{env:{WORKFLOW_OS_INSTALL_DIR:directory},exit:1});assert.match(r.stderr,/refusing non-regular destination/);assert.ok(fs.lstatSync(path.join(directory,'workflow-os')).isDirectory());});
 const cli=primary.cli;
 for(const mode of ['complete','deny-aggregate','deny-authored']){
  const project=path.join(work,'mock-'+mode),state=path.join(work,'mock-'+mode+'-state');fs.mkdirSync(project);
  const id='linux-reviewer-mock-'+mode;const w=(label,args,exit=0)=>cliCall('mock-'+mode+'-'+label,cli,project,state,args,exit);
  w('scaffold',['init-repo-governance','--agent','codex']);const start=['--mock-all-local-skills','run','local/first-run-governance','--run-id',id];let response=w('start',start).stdout;const seen=new Set();const decisions=[];
  for(const gateType of ['aggregate','authored']){const emitted=emittedMockApproval(response,id,seen);const deny=mode==='deny-'+gateType;const decision=w(deny?'deny-'+gateType:'approve-'+gateType,[...emitted.args,...(deny?['--deny']:[])]);assert.match(decision.stdout,deny?/^decision: denied$/m:/^decision: granted$/m);decisions.push({gate_type:gateType,approval_id:emitted.gate,emitted_args:emitted.args,outcome:deny?'denied':'granted'});response=decision.stdout;if(deny)break;}
  const j=parsed(w('inspect',['--json','inspect',id]));eventTrail(j,id);
  check('mock_'+mode+'_gates_and_outcome',()=>{const grants=j.events.filter(e=>e.kind==='ApprovalGranted'),denials=j.events.filter(e=>e.kind==='ApprovalDenied');assert.ok([...grants,...denials].every(e=>e.approval_proof_marker?.status==='present'));if(mode==='complete'){assert.equal(j.status,'Completed');assert.equal(grants.length,2);assert.equal(denials.length,0);assert.equal(j.events.at(-1).kind,'RunCompleted');assert.equal(j.events.filter(e=>e.kind==='SkillInvocationSucceeded').length,1);}else{assert.equal(j.status,'Failed');assert.equal(denials.length,1);assert.equal(grants.length,mode==='deny-aggregate'?0:1);assert.equal(j.events.at(-2).kind,'ApprovalDenied');assert.equal(j.events.at(-1).kind,'RunFailed');assert.ok(!j.events.some(e=>e.kind==='SkillInvocationStarted'));}return {decisions,status:j.status,events:j.events};});
  if(mode==='complete'){const before=snap(state);w('replay',start);const after=parsed(w('inspect-replay',['--json','inspect',id]));check('mock_completion_exact_replay',()=>{assert.deepEqual(snap(state),before);assert.deepEqual(after.events,j.events);return {before,after:snap(state),events_before:j.events,events_after:after.events};});}
  retainCanonical('mock-'+mode,state);
 }
 for(const fixture of fixtures){const before=snap(fixture.state);run(fixture.type+'-uninstall',path.join(pkg,'uninstall.sh'),[],{env:{WORKFLOW_OS_INSTALL_DIR:fixture.install}});run(fixture.type+'-uninstall-again',path.join(pkg,'uninstall.sh'),[],{env:{WORKFLOW_OS_INSTALL_DIR:fixture.install}});check(fixture.type+'_uninstall_preserves_state',()=>{assert.equal(fs.existsSync(fixture.cli),false);assert.deepEqual(snap(fixture.state),before);return {before,after:snap(fixture.state)};});}
 const result={...metadata,finished_at:new Date().toISOString(),trial_passed:true,commands:commands.length,checks:checks.length,fixtures,execution_separation:'separate reviewer-authored probe; shared maintainer account and GitHub provider',cold_human_usability:'not_tested',forced_crash_recovery:'not_tested',sqlite_runtime_replay:'not_tested',provider_access:'no inherited provider credentials; separate network namespace with loopback only',release_admission:false,publication_authorized:false};
 write('result.json',result);checkpoint();console.log(JSON.stringify({trial_passed:true,commands:commands.length,checks:checks.length,fixtures:fixtures.map(f=>({type:f.type,scripted_elapsed_ms:f.scripted_elapsed_ms}))}));
}
export async function entrypoint(operation,onFailure=()=>{}){try{await operation();return 0;}catch(error){onFailure(error);return 1;}}
if(process.argv[1]&&path.resolve(process.argv[1])===fileURLToPath(import.meta.url)){
 entrypoint(main,error=>{if(ownsOutput){write('failure.json',{failed_at:new Date().toISOString(),name:error.name,message:error.message,command_count:commands.length,passed_check_count:checks.length});checkpoint();}console.error('reviewer_linux_trial_failed_closed');}).then(code=>{process.exitCode=code;});
}
