import { mkdir, readFile, writeFile, rm, copyFile, readdir } from 'node:fs/promises';
import { createHash } from 'node:crypto';
import { fileURLToPath } from 'node:url';
import { join } from 'node:path';
import { Script } from 'node:vm';
const root = fileURLToPath(new URL('../', import.meta.url));
const out = join(root, 'dist');
await rm(out, {recursive:true,force:true});
await mkdir(out, {recursive:true});
const names = (await readdir(join(root,'plugins'))).filter(n => n.endsWith('.js')).sort();
for (const name of names) {
  const source = await readFile(join(root,'plugins',name),'utf8');
  new Script(source,{filename:name});
  await writeFile(join(out,name),source);
}
const module = await readFile(join(root,'src','migrate.mjs'),'utf8');
const template = await readFile(join(root,'src','manager.html'),'utf8');
if (!template.includes('/* MIGRATION_MODULE */') || /<\/script/i.test(module)) throw new Error('Unsafe manager template');
await writeFile(join(out,'manager.html'),template.replace('/* MIGRATION_MODULE */',()=>module));
await copyFile(join(root,'LICENSE'),join(out,'LICENSE'));
const assets = [...names,'manager.html','LICENSE'];
const sums = await Promise.all(assets.map(async name => createHash('sha256').update(await readFile(join(out,name))).digest('hex')+'  '+name));
await writeFile(join(out,'SHA256SUMS.txt'),sums.join('\n')+'\n');
console.log('Built '+assets.join(', ')+' and checksums.');
