// Réduit un programme divergent : node reduire.js <binaire> <graine>. Retire des morceaux tant que l'écart demeure.
const { spawnSync } = require('child_process'), fs = require('fs'), vm = require('vm'), path = require('path'), os = require('os'); const [bin, gr] = process.argv.slice(2);
const src = fs.readFileSync(path.join(__dirname, 'hasard.js'), 'utf8'); const prog = new Function('require', 'process', src.slice(0, src.indexOf("const d = fs.mkdtempSync")) + ';return prog;')(require, { argv: [0, 0, bin, '1'] });
const f = path.join(os.tmpdir(), 'reduire' + gr + '.js');
const ecart = s => { let a = ''; try { vm.runInNewContext(s, { print: x => a += x + '\n' }, { timeout: 500 }); } catch { return false; } fs.writeFileSync(f, s); const r = spawnSync(bin, [f], { encoding: 'utf8', timeout: 3000 }); return r.stdout !== a && !/non géré|SyntaxError|ERR/.test(r.stdout + r.stderr) && r.status === 0 && /\n/.test(a) && a.length > 1 && !a.includes('native code') && !/Math/.test(a) && /-0/.test(a); };
let s = prog(+gr); const i0 = s.indexOf('function f0'); const tete = s.slice(0, i0); let t = s.slice(i0).match(/\w+|\s+|[^\w\s]/g), fin = Date.now() + 25000;
const equil = l => { let p = 0; for (const x of l) { if ('({['.includes(x)) p++; if (')}]'.includes(x) && --p < 0) return false; } return p === 0; };
for (let k = Math.min(400, t.length >> 1); k >= 1 && Date.now() < fin; k = k > 8 ? k * 0.6 | 0 : k - 1) for (let i = 0; i + k <= t.length && Date.now() < fin;) { const c = t.slice(i, i + k); if (equil(c) && c.join('').trim() && ecart(tete + t.slice(0, i).concat(t.slice(i + k)).join(''))) t.splice(i, k); else i++; }
console.log('--- ' + gr + '\n' + t.join('').replace(/\s+/g, ' '));
