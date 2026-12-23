// Synthetic usage for the browser preview (see CONTRIBUTING.md). Not real data.
// It builds the same shape that the Rust command `load_usage` returns, for the last 60 days.
window.TOKDATA = (() => {
  let seed = 7;
  const rnd = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
  const pad = n => String(n).padStart(2, '0');
  const ymd = d => `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
  const models = [
    ['claude:claude-opus-5-5', 30], ['claude:claude-sonnet-5-5', 4], ['claude:claude-haiku-5-5', .2],
    ['codex:gpt-6.2-sol', 6], ['codex:gpt-6-luna', .6], ['opencode:gemini-4-hydrogen', .5],
  ];
  const days = [], hours = [], now = new Date();
  for (let i = 59; i >= 0; i--) {
    const d = new Date(now.getFullYear(), now.getMonth(), now.getDate() - i, 12), date = ymd(d);
    const weekend = d.getDay() === 0 || d.getDay() === 6, busy = weekend ? .35 : 1, trend = 1 + (59 - i) / 60;
    if (rnd() < (weekend ? .4 : .08)) continue;
    const byModel = {};
    let cost = 0;
    for (const [k, base] of models) {
      if (rnd() < .3) continue;
      const v = +(base * busy * trend * (.4 + rnd() * 1.6)).toFixed(4);
      byModel[k] = v; cost += v;
    }
    // tokens in proportion to the cost
    const tokByModel = Object.fromEntries(Object.entries(byModel).map(([k, v]) => [k, Math.round(v * 2.9e6)])), tokensBy = {};
    for (const [k, v] of Object.entries(tokByModel)) { const c = k.split(':')[0]; tokensBy[c] = (tokensBy[c] || 0) + v; }
    const messages = Math.round(cost * (9 + rnd() * 4)), activeMs = Math.round((1 + rnd() * 5) * 3600e3 * busy);
    days.push({ date, cost: +cost.toFixed(4), tokens: Math.round(cost * 2.9e6), messages, activeMs, byModel, tokensBy, tokByModel });
    const start = 9 + Math.floor(rnd() * 3), len = 6 + Math.floor(rnd() * 8), lastHour = i === 0 ? now.getHours() : 23;
    const w = Array.from({ length: len }, () => .3 + rnd()), sum = w.reduce((a, b) => a + b, 0);
    w.forEach((x, k) => {
      const h = start + k; if (h > lastHour || h > 23) return;
      hours.push({ t: `${date} ${pad(h)}:00`, cost: +(cost * x / sum).toFixed(4), msgs: Math.round(messages * x / sum), tok: Math.round(cost * 2.9e6 * x / sum), clients: Object.keys(byModel).map(m => m.split(':')[0]).filter((c, j, a) => a.indexOf(c) === j) });
    });
  }
  return { generated: Date.now(), version: 'demo', range: { start: days[0].date, end: days.at(-1).date }, days, hours };
})();
