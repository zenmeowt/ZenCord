import { readFile, stat } from 'node:fs/promises';
import { parseSettings, MAX_SETTINGS_BYTES } from './migrate.mjs';
try {
  const [file, ...rest] = process.argv.slice(2);
  if (!file || rest.length) throw new Error('Usage: npm run migrate -- /path/to/settings.json');
  const info = await stat(file);
  if (!info.isFile() || info.size > MAX_SETTINGS_BYTES) throw new Error('Invalid settings file size or type');
  const report = parseSettings(await readFile(file, 'utf8'));
  console.log(JSON.stringify(report, null, 2));
} catch (error) { console.error(JSON.stringify(error.message)); process.exitCode = 1; }
