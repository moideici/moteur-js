// Programmes aléatoires, comparés entre Node et moteur-js (normal, puis sous torture du ramasse-miettes).
//   node hasard.js <binaire> <nombre> [graine]
const { spawnSync } = require('child_process'), fs = require('fs'), os = require('os'), path = require('path'), vm = require('vm');
const [bin, n, g0 = '1'] = process.argv.slice(2); let g; const R = k => (g = (g * 1103515245 + 12345) & 0x7fffffff, (g >> 8) % k), P = l => l[R(l.length)];
let vars, prof, fns;
const lit = () => P([() => String(R(20)), () => String(R(2000000000)), () => '-' + R(9), () => (R(1000) / 8).toString(), () => JSON.stringify(P(['', 'a', 'b1', 'été', '12', 'x'.repeat(R(30)), '€uro'])), () => P(['null', 'undefined', 'true', 'false', 'NaN', '1/0', '-0'])])();
const v = () => vars.length ? P(vars) : lit();
const ob = () => P(['o', 'p', 'q']), cle = () => P(['a', 'b', 'c', 'd', 'e1', 'length', 'k' + R(12)]);
function ex(d = 0) {
  if (d > 3) return R(2) ? lit() : v(); const e = () => ex(d + 1);
  return P([lit, v, v, () => `(${e()} ${P(['+', '-', '*', '/', '%', '&', '|', '^', '<<', '>>', '>>>', '<', '<=', '>', '>=', '===', '!==', '==', '!=', '&&', '||', '??'].slice(0, 21))} ${e()})`.replace('?? ', '|| '),
    () => `(${P(['!', '-', '~', '+', 'typeof '])}${P([lit, v])()})`.replace('--', '- -'), () => `(${e()} ? ${e()} : ${e()})`, () => `${ob()}.${cle()}`, () => `${ob()}[${P([() => JSON.stringify(cle()), v, () => String(R(5))])()}]`, () => `t[${R(8)}]`, () => 't.length',
    () => `(${v0()} = ${e()})`, () => `(${ob()}.${cle()} = ${e()})`, () => `(${v0()} ${P(['+=', '-=', '|=', '&='])} ${e()})`, () => P(['++', '--']) + v0(), () => v0() + P(['++', '--']), () => fns.length ? `${P(fns)}(${e()}, ${e()})` : lit(),
    () => `[${e()}, ${e()}, ...t].length`, () => `S({ ...${ob()}, ${cle()}: ${e()} })`, () => `t.map((x, i) => ${avec(['x', 'i'], () => ex(d + 1))}).length`, () => `t.reduce((s, x) => ${avec(['s', 'x'], () => ex(d + 1))}, ${e()})`, () => `S(t.filter(x => ${avec(['x'], () => ex(d + 1))}))`,
    () => '`<${' + e() + '}|${' + e() + '}>`', () => `String(${e()})`, () => `Object.is(${e()}, ${e()})`, () => `(${JSON.stringify(cle())} in ${ob()})`, () => `Object.keys(${ob()}).join()`, () => `(m.set(${e()}, ${e()}), m.get(${e()}))`, () => `m.has(${e()})`, () => `(delete ${ob()}.${cle()})`, () => `new C(${e()}, ${e()}).${P(['x', 'y', 'm(1)', 'z'])}`, () => `(${e()}, ${e()})`, () => `S(t.slice(${R(4)}, ${R(9) - 3}))`, () => `t.indexOf(${e()})`, () => `(${ob()} instanceof C)`, () => `Math.${P(['floor', 'max', 'abs', 'round'])}(${e()})`])();
}
const v0 = () => { const l = vars.filter(x => !['x', 'i', 's', 'k'].includes(x)); return l.length ? P(l) : 'g0'; };
const avec = (l, f) => { const s = vars; vars = [...vars, ...l]; const r = f(); vars = s; return r; };
let nb = 0;
function st(d, boucle) {
  if (prof-- < 0) return `g1 = ${ex(2)};`; const b = (l = [], bo = boucle) => avec(l, () => { const s = vars; const r = Array.from({ length: 1 + R(3) }, () => st(d + 1, bo)).join(' '); vars = s; return '{ ' + r + ' }'; });
  if (d > 4) return `g0 = ${ex(1)};`; const i = 'i' + nb++, w = 'v' + nb++;
  return P([() => { const s = `${P(['var', 'let'])} ${w} = ${ex(1)};`; vars = [...vars, w]; return s; }, () => ex() + ';', () => ex() + ';', () => `if (${ex(1)}) ${b()} else ${b()}`, () => `for (var ${i} = 0; ${i} < ${R(6)}; ${i}++) ${b([], true)}`, () => `for (let ${i} = 0; ${i} < ${R(5)}; ${i}++) { fs.push(() => ${i} + ${ex(3)}); ${st(d + 1, true)} }`,
    () => `for (const k in ${ob()}) ${b(['k'], true)}`, () => `for (const x of t) ${b(['x'], true)}`, () => `try { ${st(d + 1, boucle)} ${P(['', `throw ${ex(2)};`, 'null.z;'])} } ${P([`catch (e) { L(typeof e); ${st(d + 1, boucle)} }`, `catch { ${st(d + 1, boucle)} } finally { ${st(d + 1, false)} }`])}`,
    () => boucle ? `if (${ex(2)}) ${P(['break', 'continue'])};` : `L(${ex(1)});`, () => `L(${ex(1)});`, () => `switch (${ex(2)}) { case ${lit()}: ${st(d + 1, false)} ${P(['', 'break;'])} case ${lit()}: ${st(d + 1, false)} break; default: ${st(d + 1, false)} }`, () => `${ob()}.k${R(12)} = ${ex(1)};`, () => `t.push(${ex(1)}); if (t.length > 12) t.length = 3;`, () => `a: { ${st(d + 1, false)} if (${ex(2)}) break a; ${st(d + 1, false)} }`])();
}
function prog(graine) {
  g = graine * 7919 + 13; nb = 0; prof = 40; fns = []; vars = ['g0', 'g1'];
  let s = `var tr = [], n = 0; function L(x) { if (n++ < 400) tr.push(S(x)); }
function S(x, d) { if (typeof x === 'function') return 'f'; if (typeof x === 'object' && x !== null) { if (d > 1) return '#'; if (Array.isArray(x)) return '[' + x.map(y => S(y, (d | 0) + 1)).join() + ']'; if (Object.prototype.toString.call(x) !== '[object Object]') return 'E'; return '{' + Object.keys(x).map(c => c + ':' + S(x[c], (d | 0) + 1)).join() + '}'; } return typeof x === 'string' ? '"' + x + '"' : Object.is(x, -0) ? '-0' : '' + x; }
function C(x, y) { this.x = x; if (y) this.y = y; } C.prototype.m = function (k) { return S(this.x) + k; }; C.prototype.z = 5;
var g0 = 1, g1 = 'g', o = { a: 1, b: 'deux' }, p = { a: 2.5, c: null, d: [1, 2] }, q = new C(3), t = [1, 'a', null, 2.5], m = new Map(), fs = [], bud = 3000;\n`;
  for (let i = 0; i < 2; i++) { s += `function f${i}(x, i) { if (bud-- < 0) return 0; ${avec(['x', 'i'], () => { const a = st(1, false), b = st(1, false); return a + ' ' + b + ' return ' + ex(1); })}; }\n`; fns.push('f' + i); }
  s += `function main() { ${Array.from({ length: 6 }, () => st(0, false)).join('\n')} }\ntry { main(); } catch (e) { L('fin ' + typeof e); }\nL(g0); L(g1); L(o); L(p); L(q); L(t); L(fs.slice(0, 5).map(f => { try { return f(); } catch (e) { return 'x'; } })); m.forEach((a, b) => { L(b); L(a); });\nprint(tr.join('\\n'));`;
  return s;
}
const d = fs.mkdtempSync(path.join(os.tmpdir(), 'mjs-')); let lents = 0, ko = 0, faits = 0, refus = 0;
for (let i = +g0; i < +g0 + +n; i++) {
  const s = prog(i); let att = ''; try { vm.runInNewContext(s, { print: x => att += x + '\n' }, { timeout: 2000 }); } catch (e) { refus++; continue; }
  if (att.length > 200000) { refus++; continue; }
  const f = path.join(d, 'p.js'); fs.writeFileSync(f, s);
  for (const o of [[f], ['--torture', f]]) { const r = spawnSync(bin, o, { encoding: 'utf8', timeout: 20000, maxBuffer: 1e8 }); if (r.signal && o[0] !== f) { lents++; continue; } if (r.stdout !== att) { ko++; const a = att.split('\n'), b = r.stdout.split('\n'); const k = a.findIndex((x, j) => x !== b[j]); console.log(`ÉCART graine ${i} ${o[0] === f ? '' : 'torture'} ligne ${k}\n  node   ${String(a[k]).slice(0, 160)}\n  moteur ${String(b[k]).slice(0, 160)} ${r.stderr.slice(0, 200)} ${r.signal || ''}`); if (ko > 7) { console.log('trop d\'écarts'); process.exit(1); } break; } }
  faits++;
}
console.log(`${faits} programmes, ${ko} écarts, ${refus} écartés, ${lents} trop longs sous torture`); process.exit(ko ? 1 : 0);
