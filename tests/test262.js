// Conformité au langage : node tests/test262.js <moteur-js> <dossier test262> [un fichier sur n] [filtre]
// Rien n'est exclu : language, built-ins, annexB, intl402 et staging, scripts et modules. Chaque test est
// lancé dans tous les modes qu'il demande (strict et non strict) et ne compte que s'ils réussissent tous.
// RATES=<fichier> : liste des échecs ; DETAIL=1 : score par dossier.
// TERMINAUX=1 : avec l'option des appels terminaux (éteinte par défaut).
const fs = require('fs'), path = require('path'), { execFile } = require('child_process'), os = require('os');
const [moteur, D, pas = '1', filtre = ''] = process.argv.slice(2);
const DOSSIERS = ['language', 'built-ins', 'annexB', 'intl402', 'staging'];
const l = [];
(function lister(d) { for (const f of fs.readdirSync(d, { withFileTypes: true })) { const p = path.join(d, f.name); if (f.isDirectory()) lister(p); else if (p.endsWith('.js') && !p.includes('_FIXTURE')) l.push(p); } })(path.join(D, 'test'));
const rel = (p) => path.relative(path.join(D, 'test'), p);
const choix = l.filter((p) => DOSSIERS.includes(rel(p).split(path.sep)[0]) && p.includes(filtre)).sort().filter((_, i) => i % +pas === 0);
const T = fs.mkdtempSync(path.join(os.tmpdir(), 't262-'));
const prets = new Map();
// Fichiers du banc (assert.js…), un par liste d'inclusions.
function banc(noms) {
  const cle = noms.join(' ');
  let f = prets.get(cle);
  if (!f) {
    f = path.join(T, `h${prets.size}.js`);
    fs.writeFileSync(f, noms.map((n) => fs.readFileSync(path.join(D, 'harness', n), 'utf8')).join('\n'));
    prets.set(cle, f);
  }
  return f;
}
const res = {}, rates = [];
let i = 0;
const DELAI = +(process.env.DELAI || 10000);
function lancer(args) {
  // Si la mémoire manque, que le noyau tue le test qui s'emballe et non le lanceur.
  return new Promise((ok) => execFile('choom', ['-n', '1000', '--', moteur, ...args], { timeout: DELAI, maxBuffer: 1 << 24 }, (e, out, err) => ok([e, out, err])));
}
async function un(k) {
  while (i < choix.length) {
    const p = choix[i++], s = fs.readFileSync(p, 'utf8'), m = (/\/\*---([\s\S]*?)---\*\//.exec(s) || [, ''])[1];
    const liste = (n) => { const x = new RegExp('^\\s*' + n + ':\\s*\\[([^\\]]*)\\]', 'm').exec(m); if (x) return x[1].split(',').map((x) => x.trim()).filter(Boolean); const y = new RegExp('^' + n + ':\\s*\\r?\\n((?:\\s+- .*\\r?\\n?)+)', 'm').exec(m); return y ? y[1].split('\n').map((x) => x.replace(/^\s+- /, '').trim()).filter(Boolean) : []; };
    const drapeaux = liste('flags');
    const neg = /negative:\s*\n\s+phase:\s*(\w+)\s*\n\s+type:\s*(\w+)/.exec(m) || /negative:/.exec(m) && [, 'x', (/type:\s*(\w+)/.exec(m) || [])[1]];
    const asy = drapeaux.includes('async'), raw = drapeaux.includes('raw'), module = drapeaux.includes('module');
    const modes = raw ? ['brut'] : module ? ['module'] : drapeaux.includes('onlyStrict') ? ['strict'] : drapeaux.includes('noStrict') ? ['laxe'] : ['laxe', 'strict'];
    let faute = null;
    for (const mode of modes) {
      const args = ['--test262'];
      if (process.env.TERMINAUX) args.push('--appels-terminaux');
      if (drapeaux.includes('CanBlockIsFalse')) args.push('--sans-attente');
      if (!raw) args.push(banc(['assert.js', 'sta.js', ...(asy ? ['doneprintHandle.js'] : []), ...liste('includes')]));
      if (mode === 'strict') args.push('--strict');
      if (mode === 'module') args.push('--module');
      args.push(p);
      const [e, out, err] = await lancer(args);
      const erreur = /^ERR (.*)/m.exec(out);
      const bon = neg ? !!erreur && erreur[1].includes(neg[2]) : !e && (!asy || /Test262:AsyncTestComplete/.test(out));
      if (!bon) {
        faute = `[${mode}] ` + (e && e.killed ? 'TROP LONG' : /panicked|signal|overflow/.test(err) || e && e.signal ? 'PLANTAGE ' + err.split('\n').slice(1, 3).join(' ') : (erreur || [, neg ? 'pas d’erreur' : out.trim().split('\n').pop()])[1]).slice(0, 200);
        break;
      }
    }
    const d = rel(p).split('/').slice(0, 3).join('/').replace(/\/[^/]*\.js$/, '');
    const r = res[d] ??= [0, 0]; r[1]++;
    if (!faute) r[0]++; else rates.push(rel(p) + '\t' + faute);
  }
}
Promise.all(Array.from({ length: Math.max(1, os.cpus().length - 1) }, (_, k) => un(k))).then(() => {
  let a = 0, b = 0;
  const parts = {};
  for (const d of Object.keys(res).sort()) {
    a += res[d][0]; b += res[d][1];
    const g = parts[d.split('/')[0]] ??= [0, 0]; g[0] += res[d][0]; g[1] += res[d][1];
    if (process.env.DETAIL && res[d][0] < res[d][1]) console.log(d.padEnd(50), res[d].join('/'));
  }
  if (process.env.RATES) fs.writeFileSync(process.env.RATES, rates.sort().join('\n') + '\n');
  console.log(Object.entries(parts).map(([n, [x, y]]) => `${n} ${x}/${y}`).join(', '));
  console.log(`${a}/${b} (${(a / b * 100).toFixed(2)} %), ${b - a} échecs, rien d’exclu`);
  fs.rmSync(T, { recursive: true });
});
