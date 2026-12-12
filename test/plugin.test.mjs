import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { runInNewContext } from 'node:vm';
const reading=await readFile(new URL('../plugins/zencord-reading-time.js',import.meta.url),'utf8');
const attachment=await readFile(new URL('../plugins/zencord-attachment-actions.js',import.meta.url),'utf8');
function load(source,ui,settings={minimumWords:120,wordsPerMinute:220}){runInNewContext(source,{phoenix:{ui,settings:{define:()=>settings}}},{timeout:1000});}
test('reading accessory does not mutate content',()=>{let render;load(reading,{addMessageAccessory:o=>render=o.render});const m={content:'word '.repeat(440).trim(),author:{}};const old=m.content;assert.match(render({message:m}),/~2 min read$/);assert.equal(m.content,old);assert.equal(render({message:{content:'hello'}}),null);assert.equal(render({message:{content:old,author:{bot:true}}}),null);});
test('reading settings clamp',()=>{let render;load(reading,{addMessageAccessory:o=>render=o.render},{minimumWords:NaN,wordsPerMinute:0});assert.match(render({message:{content:'word '.repeat(120)}}),/~2 min read$/);});
test('attachment only opens on explicit action',()=>{let action;const opened=[];load(attachment,{addMessageAction:o=>action=o,openUrl:u=>opened.push(u)});const url='https://cdn.discordapp.com/attachments/123/456/file.png?ex=123&is=456';const ctx={message:{attachments:[{filename:'file.png',url}]}};assert.equal(action.visible(ctx),true);assert.equal(opened.length,0);action.onPress(ctx);assert.deepEqual(opened,[url]);});
test('rejects external, spoiler, multiple and ephemeral attachments',()=>{let action;let count=0;load(attachment,{addMessageAction:o=>action=o,openUrl:()=>count++});const good={filename:'a.txt',url:'https://cdn.discordapp.com/attachments/1/2/a.txt'};for(const attachments of [[{...good,url:'https://cdn.discordapp.com.evil.example/attachments/1/2/a.txt'}],[{...good,url:'https://cdn.discordapp.com@evil.example/attachments/1/2/a.txt'}],[{...good,filename:'SPOILER_a.txt'}],[{...good,ephemeral:true}],[{...good,is_spoiler:true}],[good,good],[]]){const ctx={message:{attachments}};assert.equal(action.visible(ctx),false);action.onPress(ctx);}assert.equal(count,0);});
test('missing native API fails closed',()=>{load(reading,{});load(attachment,{addMessageAction:()=>assert.fail('unexpected registration')});});
