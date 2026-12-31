// Modules (ECMA-262 §16.2 et `import()`), sur les liaisons du moteur. Évalué au premier module.
(function (N) {
  'use strict';
  const { compiler, case: caseDe, cellule, liens, lire, ecrire, puis } = N;
  const T = Symbol.toStringTag;
  // Ce que la page peut remplacer est pris maintenant.
  const { defineProperty, getOwnPropertyDescriptor, preventExtensions, keys, create, is } = Object;
  const R = Reflect, P = Proxy, M = Map, S = Set, TE = TypeError, SE = SyntaxError, JP = JSON.parse, U8 = Uint8Array;
  const promesse = () => { const r = N.promesse(); return { p: r[0], ok: r[1], ko: r[2] }; };

  // L'hôte : `resoudre(spécificateur, référent)` rend une adresse ; `charger(adresse)` le texte, ou une promesse
  // du texte (ou de {adresse, texte} après une redirection) ; `meta` complète `import.meta`.
  let hote = {
    resoudre(s, r) { const u = N.disque(r, s); if (u === undefined) throw new TE(`Failed to resolve module specifier '${s}'`); return u; },
    charger(u, sorte) { const t = N.fichier(u, sorte === 'bytes'); if (t === undefined) throw new TE(`Cannot find module '${u}'`); return t; },
    meta() {},
  };

  // Un octet par caractère → Uint8Array sur un tampon immuable.
  const octets = (t) => { const o = new U8(t.length); for (let i = 0; i < t.length; i++) o[i] = t.charCodeAt(i); return new U8(o.buffer.transferToImmutable()); };
  // Adresse et type d'attribut → module, ou promesse du module, ou son échec, toujours le même.
  const registre = new M();
  const nouveau = (u, sorte, texte) => {
    const m = { u, statut: 0, deps: null, corps: null, fn: null, requetes: [], imports: [], locaux: new M(), indirects: new M(), etoiles: [], attend: false, cases: new M(), ns: null, caseNs: null, nsD: null, caseD: null, err: null, cap: null, asynchrone: false, parents: [], restants: 0, dfs: 0, anc: 0, racine: null };
    if (sorte === 'json' || sorte === 'text' || sorte === 'bytes') {
      m.statut = 2; m.cases.set(1, cellule(sorte === 'json' ? JP(texte) : sorte === 'text' ? texte : octets(texte))); m.locaux.set('default', 1);
      return m;
    }
    if (sorte !== '') throw new TE(`Invalid module type: ${sorte}`);
    const r = compiler(u, texte);
    m.fn = r[0]; m.requetes = r[1]; m.imports = r[2]; m.etoiles = r[5]; m.attend = r[6];
    for (let i = 0; i < r[3].length; i++) m.locaux.set(r[3][i][0], r[3][i][1]);
    for (let i = 0; i < r[4].length; i++) m.indirects.set(r[4][i][0], r[4][i]);
    return m;
  };
  // Rend le module, ou une promesse de lui si l'hôte doit attendre.
  const charger = (u, sorte) => {
    const cle = sorte + ' ' + u;
    let e = registre.get(cle);
    if (e === undefined) {
      const echec = (x) => { registre.set(cle, { echec: x }); return x; };
      const fait = (t) => { try { const m = typeof t === 'string' ? nouveau(u, sorte, t) : nouveau(t.adresse, sorte, t.texte); registre.set(cle, { m }); return m; } catch (x) { throw echec(x); } };
      let t;
      try { t = hote.charger(u, sorte); } catch (x) { throw echec(x); }
      if (typeof t === 'string') return fait(t);
      const c = promesse();
      registre.set(cle, { attente: c.p });
      puis(t, (t) => { try { c.ok(fait(t)); } catch (x) { c.ko(x); } }, (x) => c.ko(echec(x)));
      return c.p;
    }
    if (e.echec !== undefined) throw e.echec;
    return e.m || e.attente;
  };
  const demander = (ref, s, sorte) => charger(hote.resoudre(s, ref), sorte);

  // Charge tout le graphe ; `undefined` si rien n'a dû attendre, sinon une promesse.
  const chargerGraphe = (racine) => {
    const vus = new S(), attentes = [];
    let echec = null;
    const voir = (m) => {
      if (vus.has(m) || m.statut >= 1) return;
      vus.add(m);
      if (m.deps === null) m.deps = [];
      for (let i = 0; i < m.requetes.length; i++) {
        const q = m.requetes[i];
        const d = demander(m.u, q[0], q[1]);
        if (d.statut !== undefined) { m.deps[i] = d; voir(d); } else attentes.push([d, m, i]);
      }
    };
    voir(racine);
    if (attentes.length === 0) return undefined;
    const c = promesse();
    let restent = 0;
    const suivre = () => {
      while (attentes.length > 0) {
        const a = attentes.shift(), p = a[0], m = a[1], i = a[2];
        restent++;
        puis(p, (d) => {
          restent--;
          if (echec !== null) return;
          try { m.deps[i] = d; voir(d); suivre(); } catch (x) { echec = { x }; c.ko(x); return; }
          if (restent === 0) c.ok();
        }, (x) => { if (echec === null) { echec = { x }; c.ko(x); } });
      }
    };
    suivre();
    return c.p;
  };

  const AMBIGU = {};
  // La liaison qu'exporte `m` sous ce nom : null s'il n'y en a pas, AMBIGU si plusieurs.
  const resoudreExport = (m, nom, vus) => {
    for (let i = 0; i < vus.length; i += 2) if (vus[i] === m && vus[i + 1] === nom) return null;
    vus.push(m, nom);
    const r = m.locaux.get(nom);
    if (r !== undefined) {
      let c = m.cases.get(r);
      if (c === undefined) m.cases.set(r, c = caseDe(m.corps, r));
      return c;
    }
    const x = m.indirects.get(nom);
    if (x !== undefined) return x[2] === null ? (m.requetes[x[1]][2] === 2 ? caseDifferee : caseEspace)(m.deps[x[1]]) : resoudreExport(m.deps[x[1]], x[2], vus);
    if (nom === 'default') return null;
    let etoile = null;
    for (let i = 0; i < m.etoiles.length; i++) {
      const c = resoudreExport(m.deps[m.etoiles[i]], nom, vus);
      if (c === AMBIGU) return c;
      if (c === null) continue;
      if (etoile === null) etoile = c; else if (etoile !== c) return AMBIGU;
    }
    return etoile;
  };
  const nomsExportes = (m, vus) => {
    if (vus.has(m)) return [];
    vus.add(m);
    const s = new S();
    for (const k of m.locaux.keys()) s.add(k);
    for (const k of m.indirects.keys()) s.add(k);
    for (let i = 0; i < m.etoiles.length; i++) for (const k of nomsExportes(m.deps[m.etoiles[i]], vus)) if (k !== 'default') s.add(k);
    return [...s];
  };
  const exiger = (m, nom, ref) => {
    const c = resoudreExport(m, nom, []);
    if (c === null) throw new SE(`The requested module '${ref}' does not provide an export named '${nom}'`);
    if (c === AMBIGU) throw new SE(`The requested module '${ref}' contains conflicting star exports for name '${nom}'`);
    return c;
  };

  // `differe` : l'espace de `import defer`, qui évalue le module au premier accès à un nom.
  const espace = (m, differe) => {
    const garde = differe === true ? 'nsD' : 'ns';
    if (m[garde] !== null) return m[garde];
    const liaisons = new M(), cible = create(null), presents = [];
    const propre = (k) => { const c = liaisons.get(k); return c === undefined ? undefined : { value: lire(c), writable: true, enumerable: true, configurable: false }; };
    const pieges = {
      __proto__: null,
      getPrototypeOf: () => null,
      setPrototypeOf: (t, p) => p === null,
      isExtensible: () => false,
      preventExtensions: () => true,
      getOwnPropertyDescriptor: (t, k) => typeof k === 'symbol' ? R.getOwnPropertyDescriptor(t, k) : propre(k),
      defineProperty(t, k, d) {
        if (typeof k === 'symbol') return R.defineProperty(t, k, d);
        const a = propre(k);
        if (a === undefined || d.configurable === true || d.enumerable === false || 'get' in d || 'set' in d || d.writable === false) return false;
        return !('value' in d) || is(d.value, a.value);
      },
      has: (t, k) => typeof k === 'symbol' ? R.has(t, k) : liaisons.has(k),
      get: (t, k) => { if (typeof k === 'symbol') return t[k]; const c = liaisons.get(k); return c === undefined ? undefined : lire(c); },
      set: () => false,
      deleteProperty: (t, k) => typeof k === 'symbol' ? R.deleteProperty(t, k) : !liaisons.has(k),
      ownKeys: () => [...presents, T],
    };
    if (differe === true) {
      // Les symboles et `then` se lisent sans rien évaluer.
      for (const nom of ['getOwnPropertyDescriptor', 'defineProperty', 'has', 'get', 'deleteProperty']) {
        const f = pieges[nom];
        pieges[nom] = (t, k, d) => {
          if (typeof k === 'symbol' || k === 'then') return R[nom](t, k, d === m[garde] ? t : d);
          executerMaintenant(m);
          return f(t, k, d);
        };
      }
      const f = pieges.ownKeys;
      pieges.ownKeys = () => { executerMaintenant(m); return f(); };
    }
    m[garde] = new P(cible, pieges);
    const noms = nomsExportes(m, new S()).sort();
    for (let i = 0; i < noms.length; i++) {
      if (differe === true && noms[i] === 'then') continue;
      const c = resoudreExport(m, noms[i], []);
      if (c === null || c === AMBIGU) continue;
      presents.push(noms[i]);
      liaisons.set(noms[i], c);
      defineProperty(cible, noms[i], { __proto__: null, value: undefined, writable: true, enumerable: true, configurable: false });
    }
    defineProperty(cible, T, { __proto__: null, value: differe === true ? 'Deferred Module' : 'Module' });
    preventExtensions(cible);
    return m[garde];
  };
  const caseEspace = (m) => m.caseNs || (m.caseNs = cellule(espace(m)));
  const caseDifferee = (m) => m.caseD || (m.caseD = cellule(espace(m, true)));

  // Instancie tout le graphe, puis relie les imports.
  const lier = (racine) => {
    const graphe = [], vus = new S();
    const voir = (m) => { if (vus.has(m) || m.statut >= 1) return; vus.add(m); for (let i = 0; i < m.deps.length; i++) voir(m.deps[i]); graphe.push(m); };
    voir(racine);
    for (const m of graphe) if (m.corps === null) {
      m.corps = (0, m.fn)();
      const meta = create(null);
      hote.meta(meta, m.u);
      ecrire(m.corps, 2, meta);
    }
    for (const m of graphe) {
      for (const x of m.indirects.values()) if (x[2] !== null) exiger(m.deps[x[1]], x[2], m.requetes[x[1]][0]);
      const l = [];
      for (let i = 0; i < m.imports.length; i++) {
        const [q, nom] = m.imports[i], phase = m.requetes[q][2];
        // Un module de texte JavaScript n'a pas de forme « source ».
        if (phase === 1) throw new SE(`Source phase import is not available for module '${m.requetes[q][0]}'`);
        l.push(phase === 2 && nom === null ? caseDifferee(m.deps[q]) : nom === null ? caseEspace(m.deps[q]) : exiger(m.deps[q], nom, m.requetes[q][0]));
      }
      liens(m.corps, l);
    }
    for (const m of graphe) m.statut = 2;
  };

  // Les modules à `await` au premier niveau qu'atteint `m` et qui ne sont pas encore évalués.
  const attendus = (m, vus, l) => {
    if (vus.has(m)) return;
    vus.add(m);
    if (m.statut === 3 || m.statut === 5) return;
    if (m.attend) { if (l.indexOf(m) < 0) l.push(m); return; }
    for (const d of m.deps || []) attendus(d, vus, l);
  };
  // Le module peut-il être évalué tout de suite, sans rien attendre ?
  const pret = (m, vus) => {
    if (vus.has(m)) return true;
    vus.add(m);
    if (m.statut === 5) return true;
    if (m.statut === 3 || m.statut === 4 || m.attend) return false;
    for (const d of m.deps || []) if (!pret(d, vus)) return false;
    return true;
  };
  const executerMaintenant = (m) => {
    if (m.statut !== 5) {
      if (!pret(m, new S())) throw new TE('Deferred module is not ready for synchronous evaluation');
      puis(evaluer(m), () => {}, () => {});
    }
    const err = m.err || (m.racine || m).err;
    if (err !== null) throw err.e;
  };

  // Évaluation : parcours de Tarjan ; statut 3 en cours, 4 en attente asynchrone, 5 évalué.
  let ordre = 0;
  const lancer = (m) => { if (m.corps !== null) m.corps(); };
  const interne = (m, pile, index) => {
    if (m.statut >= 4) { if (m.err === null) return index; throw m.err.e; }
    if (m.statut === 3) return index;
    m.statut = 3; m.dfs = index; m.anc = index; m.restants = 0; index++;
    pile.push(m);
    // D'un module différé, seul ce qui attend (`await` au premier niveau) est évalué tout de suite.
    const deps = [];
    for (let i = 0; m.deps !== null && i < m.deps.length; i++) {
      if (m.requetes[i][2] === 2) attendus(m.deps[i], new S(), deps);
      else if (m.requetes[i][2] === 0 && deps.indexOf(m.deps[i]) < 0) deps.push(m.deps[i]);
    }
    for (let d of deps) {
      index = interne(d, pile, index);
      if (d.statut === 3) { if (d.anc < m.anc) m.anc = d.anc; } else { d = d.racine || d; if (d.err !== null) throw d.err.e; }
      if (d.asynchrone !== false && d.asynchrone !== true) { m.restants++; d.parents.push(m); }
    }
    if (m.restants > 0 || m.attend) {
      m.asynchrone = ++ordre;
      if (m.restants === 0) lancerAsync(m);
    } else lancer(m);
    if (m.anc === m.dfs) {
      for (;;) {
        const x = pile.pop();
        x.statut = x.asynchrone === false ? 5 : 4;
        x.racine = m;
        if (x === m) break;
      }
    }
    return index;
  };
  // `asynchrone` : false jamais, un rang tant que l'évaluation est attendue, true une fois finie.
  const lancerAsync = (m) => { puis(m.corps(), () => reussi(m), (e) => echoue(m, e)); };
  const ancetres = (m, l) => {
    for (const p of m.parents) {
      if (l.indexOf(p) >= 0 || (p.racine || p).err !== null) continue;
      if (--p.restants === 0) { l.push(p); if (!p.attend) ancetres(p, l); }
    }
  };
  const reussi = (m) => {
    if (m.statut === 5) return;
    m.asynchrone = true; m.statut = 5;
    if (m.cap !== null) m.cap.ok(undefined);
    const l = [];
    ancetres(m, l);
    l.sort((a, b) => a.asynchrone - b.asynchrone);
    for (const x of l) {
      if (x.statut === 5) continue;
      if (x.attend) { lancerAsync(x); continue; }
      try { lancer(x); } catch (e) { echoue(x, e); continue; }
      x.asynchrone = true; x.statut = 5;
      if (x.cap !== null) x.cap.ok(undefined);
    }
  };
  const echoue = (m, e) => {
    if (m.statut === 5) return;
    m.err = { e }; m.statut = 5; m.asynchrone = true;
    if (m.cap !== null) m.cap.ko(e);
    for (const p of m.parents) echoue(p, e);
  };
  const evaluer = (m) => {
    if (m.statut >= 4) m = m.racine || m;
    if (m.cap !== null) return m.cap.p;
    const pile = [], c = m.cap = promesse();
    try {
      interne(m, pile, 0);
      if (m.asynchrone === false || m.asynchrone === true) c.ok(undefined);
    } catch (e) {
      for (const x of pile) { x.statut = 5; x.err = { e }; x.racine = x; }
      m.err = { e };
      c.ko(e);
    }
    return c.p;
  };

  // Lie et évalue ; rend la promesse de `suite(m)`.
  const mener = (obtenir, suite, apres, charge, lance, differe) => {
    const c = promesse();
    const relier = (m) => {
      try {
        const finir = () => { try {
          lier(m);
          if (differe === true) {
            const l = [];
            attendus(m, new S(), l);
            let reste = l.length + 1;
            const un = () => { if (--reste === 0) c.ok(suite(m)); };
            for (const x of l) puis(evaluer(x), un, c.ko);
            un();
            return;
          }
          if (charge !== undefined) charge(); const p = evaluer(m); if (lance !== undefined) lance(); puis(p, () => c.ok(suite(m)), c.ko);
        } catch (x) { c.ko(x); } };
        const g = chargerGraphe(m);
        if (g !== undefined) puis(g, finir, c.ko); else if (apres) puis(undefined, finir, c.ko); else finir();
      } catch (x) { c.ko(x); }
    };
    try {
      const m = obtenir();
      if (m.statut !== undefined) relier(m); else puis(m, relier, c.ko);
    } catch (x) { c.ko(x); }
    return c.p;
  };
  const sorteDe = (o) => {
    if (o === undefined) return '';
    const objet = (x) => x !== null && (typeof x === 'object' || typeof x === 'function');
    if (!objet(o)) throw new TE('The second argument to import() must be an object');
    const w = o.with;
    if (w === undefined) return '';
    if (!objet(w)) throw new TE("The 'with' option must be an object");
    const l = keys(w).map((k) => [k, w[k]]);
    let sorte = '';
    for (const [k, v] of l) {
      if (typeof v !== 'string') throw new TE('Import attribute values must be strings');
      if (k !== 'type') throw new TE(`Unsupported import attribute '${k}'`);
      sorte = v;
    }
    return sorte;
  };
  return {
    importer(ref, specificateur, options, phase) {
      let s, sorte;
      try { s = `${specificateur}`; sorte = sorteDe(options); } catch (x) { const c = promesse(); c.ko(x); return c.p; }
      // L'espace de noms qui a un `then` est attendu comme tel, d'après la norme.
      if (phase === 1) {
        const c = promesse();
        const refuser = () => c.ko(new SE(`Source phase import is not available for module '${s}'`));
        try { const m = demander(ref, s, sorte); if (m.statut !== undefined) puis(undefined, refuser, c.ko); else puis(m, refuser, c.ko); } catch (x) { c.ko(x); }
        return c.p;
      }
      return mener(() => demander(ref, s, sorte), (m) => espace(m, phase === 2), true, undefined, undefined, phase === 2);
    },
    // `charge` : appelée dès que le graphe est là et relié, avant de l'évaluer ; `lance` : dès que c'est commencé.
    executer(adresse, charge, lance) { return mener(() => charger(adresse, ''), () => undefined, false, charge, lance); },
    // Module écrit dans la page : chacun est distinct, et son adresse est celle du document.
    enLigne(adresse, texte, charge) { return mener(() => nouveau(adresse, '', texte), () => undefined, false, charge); },
    hote(h) { hote = h; },
  };
})
