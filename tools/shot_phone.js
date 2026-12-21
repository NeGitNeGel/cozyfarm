// Screenshots on an emulated iPhone 13. usage: node tools/shot_phone.js "name|seed=7&quiet=1&day=30&phase=40" ...
const { chromium, devices } = require('playwright');
(async () => {
  const b = await chromium.launch({ args: ['--use-gl=swiftshader', '--enable-unsafe-swiftshader'] });
  const shots = process.argv.slice(2);
  for (const s of shots) {
    const [name, q] = s.split('|');
    const ctx = await b.newContext({ ...devices['iPhone 13'] });
    const p = await ctx.newPage();
    const errs = [];
    p.on('pageerror', e => errs.push(e.message));
    await p.goto(`http://localhost:${process.env.PORT || 8781}/?${q}`);
    await p.waitForTimeout(9000);
    await p.screenshot({ path: `${process.env.SHOT_DIR || '.'}/${name}.png` });
    console.log(name, errs.length ? errs : 'ok');
    await ctx.close();
  }
  await b.close();
})();
