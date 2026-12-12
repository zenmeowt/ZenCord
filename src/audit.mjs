import { readdir, readFile, lstat } from 'node:fs/promises';
import { join, relative, resolve } from 'node:path';

const equivalents = new Map(Object.entries({
  clearurls: 'clear-urls', noreplymention: 'no-reply-mention',
  biggerstreampreview: 'bigger-stream-preview', viewicons: 'view-icons',
  fixembeds: 'fix-embeds', messagelatency: 'message-latency', dearrow: 'dearrow'
}));
const rules = [
  ['webpack', /(?:@webpack\b|\bfindByProps(?:Lazy)?\s*\(|\bwebpackChunk\w*|\bpatches\s*:)/],
  ['react-ui', /(?:\bReact\b|\buseState\s*\(|\buseEffect\s*\(|@components\/|from\s*['"]react['"]|<[A-Z][\w.]*[\s/>])/],
  ['browser-dom', /(?:\b(?:document|window|localStorage|navigator)\s*\.|\.css['"]|\b(?:HTMLElement|MutationObserver)\b)/],
  ['native-electron', /(?:\b(?:VencordNative|DiscordNative|electron|ipcRenderer)\b|@main\/)/],
  ['vencord-api', /(?:@api\/|@utils\/|\bdefinePlugin(?:Settings)?\s*\()/],
  ['network-or-session', /(?:\b(?:fetch|XMLHttpRequest|WebSocket)\s*\(|\b(?:AuthenticationStore|getToken|Authorization)\b)/],
  ['dynamic-code', /(?:\beval\s*\(|\b(?:new\s+)?Function\s*\(|\bimport\s*\()/]
];
const hard = new Set(['webpack', 'react-ui', 'browser-dom', 'native-electron']);
const review = new Set(['network-or-session', 'dynamic-code']);
const excluded = new Set(['.git', 'node_modules', 'dist', 'build', 'coverage']);
const MAX_FILE = 1024 * 1024;
const MAX_FILES = 50000;

export function analyzeSource(source, filename = '') {
  const signals = rules.filter(([, pattern]) => pattern.test(source)).map(([name]) => name);
  if (/\.tsx$/i.test(filename) && !signals.includes('react-ui')) signals.push('tsx-review');
  return signals;
}
export function classify(name, signals, incomplete = false) {
  const equivalent = equivalents.get(name.toLowerCase().replace(/[^a-z0-9]/g, '')) ?? null;
  let status = 'manual-review';
  if (signals.some(s => review.has(s))) status = 'security-review-required';
  else if (incomplete) status = 'incomplete-scan';
  else if (signals.some(s => hard.has(s))) status = 'native-rewrite-required';
  else if (signals.includes('vencord-api')) status = 'adapter-candidate';
  return { status, upstreamAlternative: equivalent ? 'https://github.com/sunbird-tools/sunbird/tree/main/plugins/' + equivalent : null };
}
async function scanDirectory(root, directory, budget, warnings, depth = 0) {
  if (depth > 64) throw new Error('Directory depth limit exceeded');
  const results = [];
  const entries = await readdir(directory, { withFileTypes: true });
  for (const entry of entries.sort((a, b) => a.name.localeCompare(b.name, 'en'))) {
    const path = join(directory, entry.name);
    if (--budget.remaining < 0) throw new Error('Scan entry limit exceeded');
    if (entry.isSymbolicLink()) { warnings.push('Skipped symlink: ' + relative(root, path)); continue; }
    if (entry.isDirectory()) {
      if (!excluded.has(entry.name)) results.push(...await scanDirectory(root, path, budget, warnings, depth + 1));
      continue;
    }
    if (!entry.isFile() || !/\.(?:[cm]?[jt]sx?|css)$/i.test(entry.name)) continue;
    const info = await lstat(path);
    if (!info.isFile() || info.size > MAX_FILE) { warnings.push('Skipped non-regular or oversized file: ' + relative(root, path)); continue; }
    const source = await readFile(path, 'utf8');
    results.push({ path: relative(root, path).replaceAll('\\', '/'), signals: analyzeSource(source, path) });
  }
  return results;
}
export async function auditPlugins(path) {
  const root = resolve(path);
  if (!(await lstat(root)).isDirectory()) throw new Error('Expected a real directory, not a file or symlink');
  const entries = await readdir(root, { withFileTypes: true });
  const plugins = [], warnings = [], budget = { remaining: MAX_FILES };
  for (const entry of entries.sort((a,b) => a.name.localeCompare(b.name,'en'))) {
    if (entry.name.startsWith('.') || excluded.has(entry.name)) continue;
    const location = join(root, entry.name);
    if (entry.isSymbolicLink()) { warnings.push('Skipped symlink: ' + entry.name); continue; }
    const localWarnings = [];
    let files;
    if (entry.isDirectory()) files = await scanDirectory(root, location, budget, localWarnings);
    else if (entry.isFile() && /\.[cm]?[jt]sx?$/i.test(entry.name)) {
      const info = await lstat(location);
      if (!info.isFile() || info.size > MAX_FILE) { warnings.push('Skipped oversized or non-regular file: ' + entry.name); continue; }
      files = [{path: entry.name, signals: analyzeSource(await readFile(location, 'utf8'), entry.name)}];
    } else continue;
    if (--budget.remaining < 0) throw new Error('Scan entry limit exceeded');
    warnings.push(...localWarnings);
    if (!files.length) continue;
    const name = entry.isDirectory() ? entry.name : entry.name.replace(/\.[^.]+$/, '');
    const signals = [...new Set(files.flatMap(f => f.signals))].sort();
    plugins.push({ name, ...classify(name, signals, localWarnings.length > 0), signals, files });
  }
  return { schemaVersion: 1, heuristicOnly: true, pluginCount: plugins.length, plugins, warnings };
}
