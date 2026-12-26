// Screenshots of the web build at chosen moments, for reviewing visuals without watching for days.
// Usage:
//   cargo build --release --target wasm32-unknown-unknown
//   python3 tools/serve_web.py &            # serves web/ + the wasm on http://localhost:8765
//   node tools/shots.js [base-url] [out-dir] [seed]
// Needs Playwright (npm i playwright). Writes one PNG per moment: season x time of day x weather,
// plus a phone-sized frame, and fails if the page logs an error.
const { chromium } = require('playwright');

const base = process.argv[2] || 'http://localhost:8765/';
const out = process.argv[3] || 'logs/shots/review';
const seed = process.argv[4] || '7';
// day 14/42/70/98 = mid spring/summer/autumn/winter (28-day seasons); phase in % of the day (50 = noon, 75 = dusk, 92 = night)
const moments = [];
for (const [day, season] of [[14, 'spring'], [42, 'summer'], [70, 'autumn'], [98, 'winter'], [182, 'year2-autumn']]) {
  for (const [phase, when] of [[50, 'noon'], [75, 'dusk'], [92, 'night']]) {
    moments.push({ name: `${season}_${when}`, q: `day=${day}&phase=${phase}` });
  }
  moments.push({ name: `${season}_${day >= 85 && day <= 112 ? 'snow' : 'rain'}`, q: `day=${day}&phase=45&weather=${day >= 85 && day <= 112 ? 3 : 1}` });
}
moments.push({ name: 'storm', q: 'day=45&phase=40&weather=2' });

(async () => {
  require('fs').mkdirSync(out, { recursive: true });
  const browser = await chromium.launch({ args: ['--use-gl=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist'] });
  const errors = [];
  const shoot = async (viewport, name, q, extra = {}) => {
    const ctx = await browser.newContext({ viewport, ...extra });
    const page = await ctx.newPage();
    page.on('pageerror', e => errors.push(`${name}: ${e}`));
    page.on('console', m => { if (m.type() === 'error') errors.push(`${name}: ${m.text()}`); });
    await page.goto(`${base}?seed=${seed}&quiet=1&speed=0&light=2&${q}`);
    await page.waitForTimeout(3500); // the day banner fades out after 3 s
    await page.screenshot({ path: `${out}/${name}.png` });
    await ctx.close();
  };
  for (const m of moments) await shoot({ width: 1280, height: 800 }, m.name, m.q);
  await shoot({ width: 390, height: 844 }, 'telefon_dikey', 'day=45&phase=45', { isMobile: true, hasTouch: true });
  await shoot({ width: 844, height: 390 }, 'telefon_yatay', 'day=45&phase=45', { isMobile: true, hasTouch: true });
  await browser.close();
  console.log(`${moments.length + 2} screenshots in ${out}`);
  if (errors.length) { console.error(errors.join('\n')); process.exit(1); }
})();
