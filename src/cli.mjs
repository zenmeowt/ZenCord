#!/usr/bin/env node
import { auditPlugins } from './audit.mjs';
const args = process.argv.slice(2);
const usage = 'Usage: node src/cli.mjs <Vencord src/plugins directory> [--json]';
if (args.length === 1 && ['--help', '-h'].includes(args[0])) console.log(usage);
else if (args.length < 1 || args.length > 2 || args[0].startsWith('-') || (args.length === 2 && args[1] !== '--json')) {
  console.error(usage); process.exitCode = 2;
} else {
  try {
    const report = await auditPlugins(args[0]);
    if (args.includes('--json')) console.log(JSON.stringify(report, null, 2));
    else {
      const printable = s => JSON.stringify(s).slice(1, -1).replace(/[\u007f-\u009f]/g, '?');
      for (const p of report.plugins) console.log(printable(p.name) + ': ' + p.status + (p.upstreamAlternative ? ' | ' + p.upstreamAlternative : ''));
      for (const w of report.warnings) console.error(printable(w));
      console.log(report.pluginCount + ' plugins scanned. Heuristic only; no compatibility or safety guarantee.');
    }
  } catch (error) { console.error('Audit failed: ' + JSON.stringify(error.message)); process.exitCode = 1; }
}
