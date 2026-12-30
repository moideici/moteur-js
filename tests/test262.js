// Conformité au langage : node tests/test262.js <moteur-js> <dossier test262> [un fichier sur n] [filtre]
// Laisse de côté ce que le moteur ne vise pas (Intl, Temporal, modules, mémoire partagée).
const fs = require('fs'), path = require('path'), { execFile } = require('child_process'), os = require('os');
const [moteur, D, pas = '1', filtre = ''] = process.argv.slice(2);
const HORS = /^(Intl|Temporal|SharedArrayBuffer|Atomics|tail-call-optimization|decorators|resizable-arraybuffer|ShadowRealm|import-|dynamic-import|json-modules|source-phase|arraybuffer-transfer|immutable-arraybuffer|explicit-resource-management|iterator-sequencing|joint-iteration|Array.fromAsync|uint8array-base64|legacy-regexp|IsHTMLDDA|cross-realm|top-level-await|Math.sumPrecise|regexp-modifiers|regexp-duplicate|Error.isError|RegExp.escape|upsert|Float16Array|promise-try|iterator-helpers|caller|nonextensible-applies|await-dictionary|canonical-tz|export-star|hashbang|deferred|error-stack|import)/;
const l = [];
(function lister(d) { for (const f of fs.readdirSync(d, { withFileTypes: true })) { const p = path.join(d, f.name); if (f.isDirectory()) lister(p); else if (p.endsWith('.js') && !p.includes('_FIXTURE')) l.push(p); } })(path.join(D, 'test'));
const choix = l.filter((p) => /test\/(language|built-ins)\//.test(p) && !/built-ins\/(Atomics|Temporal|SharedArrayBuffer|ShadowRealm)|module-code|\/import\/|\/export\/|dynamic-import|import\.meta/.test(p) && p.includes(filtre)).sort().filter((_, i) => i % +pas === 0);
const h = {}, inclus = (n) => h[n] ??= fs.readFileSync(path.join(D, 'harness', n), 'utf8');
const HOTE = 'var $262 = { global: globalThis, gc() {}, detachArrayBuffer: (b) => { b.transfer(); }, evalScript: (0, eval), agent: {} };\n';
const T = fs.mkdtempSync(path.join(os.tmpdir(), 't262-'));
const res = {}, rates = []; let i = 0, hors = 0;
function un(k) {
  if (i >= choix.length) return Promise.resolve();
  const p = choix[i++], s = fs.readFileSync(p, 'utf8'), m = (/\/\*---([\s\S]*?)---\*\//.exec(s) || [, ''])[1];
  const liste = (n) => { const x = new RegExp('^' + n + ':\\s*\\[(.*?)\\]', 'ms').exec(m); if (x) return x[1].split(',').map((x) => x.trim()).filter(Boolean); const y = new RegExp('^' + n + ':\\s*\\n((?:\\s+- .*\\n?)+)', 'm').exec(m); return y ? y[1].split('\n').map((x) => x.replace(/^\s+- /, '').trim()).filter(Boolean) : []; };
  const drapeaux = liste('flags');
  if (liste('features').some((f) => HORS.test(f)) || drapeaux.includes('module') || drapeaux.includes('CanBlockIsFalse')) { hors++; return un(k); }
  const neg = /negative:\s*\n\s+phase: (\w+)\s*\n\s+type: (\w+)/.exec(m) || /negative:/.exec(m) && [, 'x', (/type: (\w+)/.exec(m) || [])[1]];
  const asy = drapeaux.includes('async');
  let code = drapeaux.includes('raw') ? s : (drapeaux.includes('onlyStrict') ? '"use strict";\n' : '') + HOTE + ['assert.js', 'sta.js', ...(asy ? ['doneprintHandle.js'] : []), ...liste('includes')].map(inclus).join('\n') + '\n' + s;
  const f = path.join(T, k + '.js');
  fs.writeFileSync(f, code);
  return new Promise((ok) => execFile(moteur, [f], { timeout: 10000, maxBuffer: 1 << 24 }, (e, out, err) => {
    const erreur = /^ERR (.*)/m.exec(out);
    let bon = neg ? !!erreur && (erreur[1].includes(neg[2]) || /^non géré/.test(erreur[1])) : !e && (!asy || /Test262:AsyncTestComplete/.test(out));
    const d = path.relative(path.join(D, 'test'), p).split('/').slice(0, 3).join('/').replace(/\/[^/]*\.js$/, '');
    const r = res[d] ??= [0, 0]; r[1]++;
    if (bon) r[0]++; else rates.push(path.relative(path.join(D, 'test'), p) + '\t' + (e && e.killed ? 'TROP LONG' : /panicked|signal/.test(err) || e && e.signal ? 'PLANTAGE ' + err.split('\n').slice(1, 3).join(' ') : (erreur || [, neg ? 'pas d’erreur' : out.trim().split('\n').pop()])[1]).slice(0, 160));
    ok(un(k));
  }));
}
Promise.all(Array.from({ length: Math.max(1, os.cpus().length - 1) }, (_, k) => un(k))).then(() => {
  let a = 0, b = 0;
  for (const d of Object.keys(res).sort()) { a += res[d][0]; b += res[d][1]; if (process.env.DETAIL && res[d][0] < res[d][1]) console.log(d.padEnd(50), res[d].join('/')); }
  if (process.env.RATES) fs.writeFileSync(process.env.RATES, rates.sort().join('\n') + '\n');
  console.log(`${a}/${b} (${(a / b * 100).toFixed(1)} %), ${hors} hors sujet`);
  fs.rmSync(T, { recursive: true });
});
