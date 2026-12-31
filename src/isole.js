// `ShadowRealm` : lu au premier accès, une fois par royaume. `AIDE` est le symbole par lequel un royaume
// demande à un autre d'envelopper une fonction : la fonction enveloppe appartient à celui qui la reçoit.
const AIDE = N.connu(15, 'isole'), SYNTAXE = SyntaxError, TYPE = TypeError, PROMESSE = Promise;
const appliquer = Reflect.apply, aMoi = Object.prototype.hasOwnProperty, poser = Object.defineProperty, entier = Math.trunc;
const estObjet = (v) => v !== null && (typeof v === 'object' || typeof v === 'function');
// Une valeur qui passe la frontière vers `vers`, venue de `de` : primitive, ou fonction enveloppée.
const passer = (v, vers, de) => {
  if (!estObjet(v)) return v;
  if (typeof v !== 'function') throw new TYPE('ShadowRealm: only primitives and callables can cross the boundary');
  return vers.envelopper(v, de);
};
const ici = {
  envelopper(cible, sienne) {
    const w = {
      f(...args) {
        let r;
        try {
          for (let i = 0; i < args.length; i++) args[i] = passer(args[i], sienne, ici);
          r = appliquer(cible, passer(this, sienne, ici), args);
        } catch { throw new TYPE('wrapped function threw'); }
        return passer(r, ici, sienne);
      },
    }.f;
    let longueur = 0, nom;
    try {
      if (appliquer(aMoi, cible, ['length'])) {
        const l = cible.length;
        if (typeof l === 'number' && l > 0) longueur = l === Infinity ? l : entier(l);
      }
      nom = cible.name;
    } catch { throw new TYPE('cannot wrap this function'); }
    poser(w, 'length', { value: longueur, configurable: true });
    poser(w, 'name', { value: typeof nom === 'string' ? nom : '', configurable: true });
    return w;
  },
};
// Ce que garde une instance, et le travail de ses méthodes. La table des états est commune aux royaumes :
// une méthode d'un royaume sert les instances d'un autre.
const table = new WeakMap();
const etats = N.partage(13, { get: WeakMap.prototype.get.bind(table), set: WeakMap.prototype.set.bind(table) });
const etat = (o) => { const e = etats.get(o); if (e === undefined) throw new TYPE('not a ShadowRealm'); return e; };
return {
  ici,
  creer(o) {
    const global = N.isole();
    etats.set(o, { global, la: global.ShadowRealm[AIDE], importer: null });
  },
  evaluate(o, sourceText) {
    const e = etat(o);
    if (typeof sourceText !== 'string') throw new TYPE('ShadowRealm.prototype.evaluate: not a string');
    let f, v;
    try { f = N.isoleCompiler(e.global, sourceText); } catch (x) { throw new SYNTAXE(x.message); }
    try { v = appliquer(f, e.global, []); } catch { throw new TYPE('ShadowRealm evaluation threw'); }
    return passer(v, ici, e.la);
  },
  importValue(o, specifier, exportName) {
    const e = etat(o);
    const chemin = `${specifier}`;
    if (typeof exportName !== 'string') throw new TYPE('ShadowRealm.prototype.importValue: export name is not a string');
    const importer = e.importer || (e.importer = appliquer(N.isoleCompiler(e.global, '(s) => import(s)'), e.global, []));
    return new PROMESSE((tenir, rompre) => {
      importer(chemin).then((espace) => {
        try {
          if (!appliquer(aMoi, espace, [exportName])) throw new TYPE('no such export');
          tenir(passer(espace[exportName], ici, e.la));
        } catch { rompre(new TYPE('cannot import this value')); }
      }, () => rompre(new TYPE('import failed')));
    });
  },
};
