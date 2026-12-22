// UI screenshots at any size, with taps, three pages at a time.
// usage: SHOT_DIR=/tmp node tools/shot_ui.js "name|390x844|seed=7&quiet=1&day=30&phase=40|tap 195,800;wait 500" ...
// Steps: `tap x,y`, `key K`, `wait ms`, `shot suffix`; a last picture is always saved as name.png.
// Sizes under 900 wide are touch phones. Fails on any page error.
const { chromium } = require('playwright');
(async () => {
  const b = await chromium.launch({ args: ['--use-gl=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist'] });
  const todo = process.argv.slice(2);
  const dir = process.env.SHOT_DIR || '.';
  const errors = [];
  const run = async (spec) => {
    const [name, size, q, steps] = spec.split('|');
    const [width, height] = size.split('x').map(Number);
    const phone = width < 900;
    const ctx = await b.newContext({ viewport: { width, height }, isMobile: phone, hasTouch: phone, deviceScaleFactor: Number(process.env.DPR || 1) });
    const p = await ctx.newPage();
    p.on('pageerror', e => errors.push(`${name}: ${e.message}`));
    await p.goto(`http://localhost:${process.env.PORT || 8781}/?${q}`);
    await p.waitForTimeout(Number(process.env.WAIT || 4500)); // the day banner fades out after 3 s
    for (const s of (steps || '').split(';').filter(Boolean)) {
      const [what, arg] = s.trim().split(' ');
      if (what === 'tap') {
        // held for a few frames: the game reads the pointer once a frame
        const [x, y] = arg.split(',').map(Number);
        await p.mouse.move(x, y); await p.mouse.down(); await p.waitForTimeout(120); await p.mouse.up(); await p.waitForTimeout(400);
      } else if (what === 'key') await p.keyboard.press(arg, { delay: 120 });
      else if (what === 'wait') await p.waitForTimeout(Number(arg));
      else if (what === 'shot') await p.screenshot({ path: `${dir}/${name}_${arg}.png` });
    }
    await p.screenshot({ path: `${dir}/${name}.png` });
    await ctx.close();
  };
  await Promise.all([0, 1, 2].map(async () => { while (todo.length) await run(todo.shift()); }));
  await b.close();
  if (errors.length) { console.error(errors.join('\n')); process.exit(1); }
  console.log('ok');
})();
