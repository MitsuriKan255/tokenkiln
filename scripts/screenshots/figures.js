// Prints the demo figures the website quotes (ledger, total, usage history), worked out from demo-data.js
// the same way the app does for "Last 30 days". usage: node scripts/screenshots/figures.js [--json]
'use strict';
const fs = require('fs');
const path = require('path');
global.window = global;
for (const f of ['clock.js', 'demo-data.js']) eval(fs.readFileSync(path.join(__dirname, f), 'utf8'));
const D = window.TOKDATA;
const pad = n => String(n).padStart(2, '0');
const ymd = d => `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
const now = new Date();
const day = i => ymd(new Date(now.getFullYear(), now.getMonth(), now.getDate() - i, 12));
const span = from => new Set(Array.from({ length: 30 }, (_, i) => day(i + from)));
const cur = span(0), prev = span(30);
const byAgent = set => {
  const a = {};
  for (const d of D.days) if (set.has(d.date)) for (const [k, v] of Object.entries(d.byModel)) { const c = k.split(':')[0]; a[c] = (a[c] || 0) + v; }
  return a;
};
const c = byAgent(cur), p = byAgent(prev);
const series = Array.from({ length: 30 }, (_, i) => { const dt = day(29 - i); const r = D.days.find(d => d.date === dt); return [dt, r ? +r.cost.toFixed(2) : 0]; });
const total = series.reduce((s, [, v]) => s + v, 0);
const top = series.reduce((m, x) => (x[1] > m[1] ? x : m));
const out = {
  period: { from: series[0][0], to: series[29][0] },
  agents: Object.fromEntries(Object.keys(c).map(k => [k, { cost: +c[k].toFixed(2), changePct: +((c[k] / p[k] - 1) * 100).toFixed(1) }])),
  total: +total.toFixed(2),
  dailyAverage: +(total / 30).toFixed(2),
  topDay: { date: top[0], cost: top[1] },
  activeDays: series.filter(([, v]) => v > 0).length,
  series,
};
if (process.argv.includes('--json')) { console.log(JSON.stringify(out)); process.exit(0); }
console.log(`Demo period ${out.period.from} to ${out.period.to}`);
for (const [k, v] of Object.entries(out.agents)) console.log(`  ${k.padEnd(9)} $${v.cost.toFixed(2).padStart(8)}  ${v.changePct > 0 ? 'up' : 'down'} ${Math.abs(v.changePct)}%`);
console.log(`  total     $${out.total.toFixed(2).padStart(8)}`);
console.log(`Daily average $${out.dailyAverage.toFixed(2)} · most expensive day $${out.topDay.cost.toFixed(2)} on ${out.topDay.date} · ${out.activeDays} of 30 active days`);
