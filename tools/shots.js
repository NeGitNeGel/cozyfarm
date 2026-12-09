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
// day 3/10/17/24 = mid spring/summer/autumn/winter; phase in % of the day (50 = noon, 75 = dusk, 92 = night)
const moments = [];
for (const [day, season] of [[3, 'ilkbahar'], [10, 'yaz'], [17, 'sonbahar'], [24, 'kis'], [45, 'yil2-sonbahar']]) {
  for (const [phase, when] of [[50, 'oglen'], [75, 'aksam'], [92, 'gece']]) {
    moments.push({ name: `${season}_${when}`, q: `day=${day}&phase=${phase}` });
  }
  moments.push({ name: `${season}_${day >= 22 && day <= 28 ? 'kar' : 'yagmur'}`, q: `day=${day}&phase=45&weather=${day >= 22 && day <= 28 ? 3 : 1}` });
}
moments.push({ name: 'firtina', q: 'day=12&phase=40&weather=2' });

(async () => {
  require('fs').mkdirSync(out, { recursive: true });
  const browser = await chromium.launch({ args: ['--use-gl=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist'] });
  const errors = [];
  const shoot = async (viewport, name, q, extra = {}) => {
    const ctx = await browser.newContext({ viewport, ...extra });
    const page = await ctx.newPage();
    page.on('pageerror', e => errors.push(`${name}: ${e}`));
    page.on('console', m => { if (m.type() === 'error') errors.push(`${name}: ${m.text()}`); });
    await page.goto(`${base}?seed=${seed}&quiet=1&speed=0&${q}`);
    await page.waitForTimeout(3500); // the day banner fades out after 3 s
    await page.screenshot({ path: `${out}/${name}.png` });
    await ctx.close();
  };
  for (const m of moments) await shoot({ width: 1280, height: 800 }, m.name, m.q);
  await shoot({ width: 390, height: 844 }, 'telefon_dikey', 'day=12&phase=45', { isMobile: true, hasTouch: true });
  await shoot({ width: 844, height: 390 }, 'telefon_yatay', 'day=12&phase=45', { isMobile: true, hasTouch: true });
  await browser.close();
  console.log(`${moments.length + 2} screenshots in ${out}`);
  if (errors.length) { console.error(errors.join('\n')); process.exit(1); }
})();
