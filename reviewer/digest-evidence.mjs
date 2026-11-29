import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
import assert from 'node:assert/strict';
const root=path.resolve('out/reviewer-reproduction');
const names=['transport.json','environment.json','commands.json','checks.json','node-canonical.json','python-canonical.json','mock-complete-canonical.json','mock-deny-aggregate-canonical.json','mock-deny-authored-canonical.json','result.json','failure.json'];
if(!fs.existsSync(root)){console.log('reviewer_evidence_not_created');process.exit(0);}
const files=[];let total=0;
for(const name of names){const p=path.join(root,name);if(!fs.existsSync(p))continue;const stat=fs.lstatSync(p);assert.ok(stat.isFile()&&stat.size<=4*1024*1024);const bytes=fs.readFileSync(p);JSON.parse(bytes);total+=bytes.length;assert.ok(total<=16*1024*1024);files.push({name,bytes:bytes.length,sha256:crypto.createHash('sha256').update(bytes).digest('hex')});}
fs.writeFileSync(path.join(root,'digests.json'),JSON.stringify({schema_version:'workflowos.review/linux-reproduction-evidence/v1',files},null,2),{flag:'wx'});
console.log('bounded_reviewer_evidence_hashed');
