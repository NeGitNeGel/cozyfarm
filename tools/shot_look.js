// The pictures a look review needs: the farm in four seasons and five hours, the named places, weather, phone sizes.
// usage: node tools/shot_look.js <out-dir> [only]    (`only`: take the pictures whose name matches this pattern, like "pond|farm_summer")
// The web build has to be served first, see .claude/skills/playtest.
const { execFileSync } = require('child_process');
const [out = 'logs/shots/look', only = ''] = process.argv.slice(2);
const base = 'seed=7&quiet=1&light=2&speed=1';
const seasons = { spring: 20, summer: 42, autumn: 70, winter: 98 };
const hours = { dawn: 23, morning: 33, noon: 50, dusk: 76, night: 92 };
const list = [];
const add = (name, size, q) => list.push(`${name}|${size}|${base}&${q}`);
for (const [s, day] of Object.entries(seasons)) {
  for (const [h, phase] of Object.entries(hours)) add(`farm_${s}_${h}`, '1200x750', `day=${day}&phase=${phase}&look=0`);
  add(`village_${s}_noon`, '1200x750', `day=${day}&phase=45&look=5`);
  add(`phone_${s}`, '390x844', `day=${day}&phase=45`);
}
const places = { pond: 1, forest: 2, falls: 3, bridge: 4, tobias: 6, stillwater: 7, twopenny: 8, whistler: 9, northshore: 10, oldwell: 11 };
for (const [p, look] of Object.entries(places)) add(`place_${p}`, '1200x750', `day=42&phase=40&look=${look}`);
add('village_autumn_night', '1200x750', 'day=70&phase=92&look=5');
add('farm_rain', '1200x750', 'day=70&phase=45&weather=1&look=0');
add('farm_storm', '1200x750', 'day=42&phase=45&weather=2&look=0');
add('phone_dusk', '390x844', 'day=70&phase=77');
add('phone_wide', '844x390', 'day=42&phase=45');
require('fs').mkdirSync(out, { recursive: true });
const picked = list.filter(l => new RegExp(only).test(l.split('|')[0]));
execFileSync('node', [`${__dirname}/shot_ui.js`, ...picked], { stdio: 'inherit', env: { WAIT: '6500', ...process.env, SHOT_DIR: out } });
console.log(`${picked.length} pictures in ${out}`);
