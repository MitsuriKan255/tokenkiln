// Invented usage for the README and website screenshots. Not real data, and different from dev/demo.js.
// make.sh serves it to the real app UI as dev/demo.js; clock.js fixes "now", so every run draws the same month.
window.TOKDATA = (() => {
  let seed = 271828;
  const rnd = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
  const pad = n => String(n).padStart(2, '0');
  const ymd = d => `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
  const models = [
    ['claude:claude-sonnet-5-5', 8], ['claude:claude-opus-5-5', 10], ['claude:claude-haiku-5-5', .5],
    ['codex:gpt-6.2-sol', 7], ['codex:gpt-6-luna', 1.2], ['opencode:gemini-4-hydrogen', 1.8],
  ];
  const days = [], hours = [], now = new Date();
  for (let i = 59; i >= 0; i--) {
    const d = new Date(now.getFullYear(), now.getMonth(), now.getDate() - i, 12), date = ymd(d);
    const weekend = d.getDay() === 0 || d.getDay() === 6, busy = weekend ? .5 : 1, trend = 1 + (59 - i) / 140;
    if (rnd() < (weekend ? .45 : .1)) continue;
    const byModel = {};
    let cost = 0;
    for (const [k, base] of models) {
      if (rnd() < .25) continue;
      const v = +(base * busy * trend * (.3 + rnd() * 1.5)).toFixed(4);
      byModel[k] = v; cost += v;
    }
    // tokens in proportion to the cost
    const tokByModel = Object.fromEntries(Object.entries(byModel).map(([k, v]) => [k, Math.round(v * 3.3e6)])), tokensBy = {};
    for (const [k, v] of Object.entries(tokByModel)) { const c = k.split(':')[0]; tokensBy[c] = (tokensBy[c] || 0) + v; }
    const messages = Math.round(cost * (7 + rnd() * 4)), activeMs = Math.round((1.5 + rnd() * 4) * 3600e3 * busy);
    days.push({ date, cost: +cost.toFixed(4), tokens: Math.round(cost * 3.3e6), messages, activeMs, byModel, tokensBy, tokByModel });
    const start = 8 + Math.floor(rnd() * 4), len = 5 + Math.floor(rnd() * 9), lastHour = i === 0 ? now.getHours() : 23;
    const w = Array.from({ length: len }, () => .25 + rnd()), sum = w.reduce((a, b) => a + b, 0);
    w.forEach((x, k) => {
      const h = start + k; if (h > lastHour || h > 23) return;
      hours.push({ t: `${date} ${pad(h)}:00`, cost: +(cost * x / sum).toFixed(4), msgs: Math.round(messages * x / sum), tok: Math.round(cost * 3.3e6 * x / sum), clients: Object.keys(byModel).map(m => m.split(':')[0]).filter((c, j, a) => a.indexOf(c) === j) });
    });
  }
  return { generated: Date.now(), version: 'demo', range: { start: days[0].date, end: days.at(-1).date }, days, hours };
})();
