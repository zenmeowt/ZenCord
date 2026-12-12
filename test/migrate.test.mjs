import test from 'node:test';
import assert from 'node:assert/strict';
import { parseSettings, MAX_SETTINGS_BYTES } from '../src/migrate.mjs';
test('counts and maps enabled entries, discards arbitrary settings',()=>{
 const r=parseSettings(JSON.stringify({cloud:{token:'secret'},plugins:{CallTimer:{enabled:true,format:'stopwatch',secret:'never copy'},ImageZoom:{enabled:false},CommandsAPI:{enabled:true},DirectFileDownload:{enabled:true}}}));
 assert.equal(r.total,4);assert.equal(r.enabled,3);assert.equal(r.disabled,1);
 assert.equal(r.rows.find(x=>x.name==='CallTimer').target,'call-timer');
 assert.equal(r.rows.find(x=>x.name==='CommandsAPI').status,'infrastructure');
 assert.equal(r.rows.find(x=>x.name==='DirectFileDownload').status,'partial');
 assert.ok(!JSON.stringify(r).includes('secret'));
});
test('keeps suppressed typing off',()=>assert.match(parseSettings('{"plugins":{"SilentTyping":{"enabled":true,"isEnabled":false}}}').rows[0].note,/currently off/));
test('sensitive and unknown features remain unsupported',()=>{const rows=parseSettings('{"plugins":{"FakeNitro":{"enabled":true},"Unknown":{"enabled":true}}}').rows;assert.equal(rows[0].status,'review-required');assert.equal(rows[1].status,'unmapped');});
test('reject malformed and oversized input',()=>{for(const value of ['{','{}','{"plugins":[]}','{"plugins":{"A":{"enabled":"yes"}}}','x'.repeat(MAX_SETTINGS_BYTES+1)])assert.throws(()=>parseSettings(value));});
test('prototype names not used as object properties',()=>{const r=parseSettings('{"plugins":{"__proto__":{"enabled":true},"constructor":{"enabled":true}}}');assert.equal(r.total,2);assert.equal(r.rows[0].status,'unmapped');});
