// Partie du langage écrite en JavaScript : ce qui sert rarement, ou qui rappelle beaucoup de JavaScript.
(function (N, global) {
  'use strict';
  const { mettre, accesseur, iterateur, suivant } = N;
  const I = Symbol.iterator, A = Symbol.asyncIterator, T = Symbol.toStringTag;
  const PO = Object.prototype, PT = Array.prototype;
  // Symboles bien connus que le moteur ne crée pas lui-même.
  const bienConnus = ['match', 'matchAll', 'replace', 'search', 'split', 'species', 'isConcatSpreadable', 'unscopables', 'dispose', 'asyncDispose'];
  for (let i = 0; i < bienConnus.length; i++) if (!Symbol[bienConnus[i]]) Object.defineProperty(Symbol, bienConnus[i], { value: N.connu(i, 'Symbol.' + bienConnus[i]) });
  N.racine('unscopables', Symbol.unscopables);
  const marque = (o, n) => Object.defineProperty(o, T, { value: n, configurable: true });
  const fonction = (f) => { if (typeof f !== 'function') throw new TypeError(`${String(f)} is not a function`); return f; };
  const objet = (o) => { if (o === null || typeof o !== 'object' && typeof o !== 'function') throw new TypeError(`${String(o)} is not an object`); return o; };
  const borne = (x, n, d) => { if (x === undefined) return d; x = Math.trunc(x) || 0; return x < 0 ? Math.max(n + x, 0) : Math.min(x, n); };
  const longueur = (o) => { const n = Math.trunc(o.length) || 0; return n > 0 ? Math.min(n, 9007199254740991) : 0; };

  // ---- itérateurs ----
  const PI = {};
  const parcours = (nom) => { const p = Object.create(PI); mettre(p, { next() { return suivant(this); } }); marque(p, nom); return p; };
  const pTab = parcours('Array Iterator'), pMap = parcours('Map Iterator'), pSet = parcours('Set Iterator'), pTxt = parcours('String Iterator'), pReg = parcours('RegExp String Iterator');
  mettre(PT, { values() { return iterateur(pTab, 0, this); }, keys() { return iterateur(pTab, 1, this); }, entries() { return iterateur(pTab, 2, this); } });
  mettre(PT, { [I]: PT.values });
  N.racine('tableau', PT.values);
  mettre(Map.prototype, { entries() { return iterateur(pMap, 3, this); }, keys() { return iterateur(pMap, 4, this); }, values() { return iterateur(pMap, 5, this); } });
  mettre(Map.prototype, { [I]: Map.prototype.entries });
  N.racine('map', Map.prototype.entries);
  mettre(Set.prototype, { entries() { return iterateur(pSet, 7, this); }, values() { return iterateur(pSet, 8, this); } });
  mettre(Set.prototype, { [I]: Set.prototype.values, keys: Set.prototype.values });
  N.racine('set', Set.prototype.values);
  mettre(String.prototype, { [I]() { return iterateur(pTxt, 6, this); } });
  marque(BigInt.prototype, 'BigInt');
  const unBig = BigInt.prototype.valueOf;
  mettre(BigInt.prototype, { toLocaleString() { return String(unBig.call(this)).replace(/\B(?=(\d{3})+$)/g, ' '); } });
  marque(Map.prototype, 'Map'); marque(Set.prototype, 'Set'); marque(Math, 'Math'); marque(JSON, 'JSON'); marque(Reflect, 'Reflect'); marque(Symbol.prototype, 'Symbol');

  // ---- aides d'itérateurs ----
  const appliquer = Reflect.apply, creerPropriete = Reflect.defineProperty, estConstructeur = N.estConstructeur;
  const estObj = (o) => o !== null && (typeof o === 'object' || typeof o === 'function');
  // Une propriété dont l'écriture n'affecte pas le prototype qui la porte (`SetterThatIgnoresPrototypeProperties`).
  const reglable = (porteur, cle, lire) => {
    const d = Object.getOwnPropertyDescriptor({ get x() { return lire(); }, set x(v) {
      if (!estObj(this)) throw new TypeError('receiver is not an object');
      if (this === porteur) throw new TypeError('Cannot assign to read only property');
      if (Object.getOwnPropertyDescriptor(this, cle) === undefined) { if (!creerPropriete(this, cle, { __proto__: null, value: v, writable: true, enumerable: true, configurable: true })) throw new TypeError('Cannot add property'); }
      else this[cle] = v;
    } }, 'x');
    N.nommer(d.get, 'get ' + (typeof cle === 'symbol' ? '[' + cle.description + ']' : cle));
    N.nommer(d.set, 'set ' + (typeof cle === 'symbol' ? '[' + cle.description + ']' : cle));
    Object.defineProperty(porteur, cle, { get: d.get, set: d.set, enumerable: false, configurable: true });
  };
  function Iterator() {
    const nt = new.target;
    if (!nt || nt === Iterator) throw new TypeError('Abstract class Iterator not directly constructable');
    if (Object.getPrototypeOf(this) === N.pendant(nt, Object.prototype)) Object.setPrototypeOf(this, N.pendant(nt, Iterator).prototype);
  }
  Object.defineProperty(Iterator, 'prototype', { value: PI, writable: false });
  reglable(PI, 'constructor', () => Iterator);
  reglable(PI, T, () => 'Iterator');
  // Ferme sans masquer l'erreur en cours.
  const fermerSur = (it, erreur) => { try { const r = it.return; if (r !== undefined && r !== null) appliquer(r, it, []); } catch (e) {} throw erreur; };
  const fermer = (it) => { const r = it.return; if (r === undefined || r === null) return; const x = appliquer(r, it, []); if (!estObj(x)) throw new TypeError('return() did not return an object'); };
  const pas = (e) => { const r = appliquer(e.suite, e.it, []); if (!estObj(r)) throw new TypeError('Iterator result is not an object'); return r; };
  const direct = (it) => ({ it, suite: it.next });
  const FINI = { __proto__: null };
  // Objet rendu par les aides : `pas()` produit la valeur suivante ou `FINI` ; `clore()` ferme les sources.
  class Aide {
    #pas; #clore; #etat = 0;
    constructor(pas, clore) { this.#pas = pas; this.#clore = clore; }
    static suivre(o) {
      if (!estObj(o) || !(#pas in o)) throw new TypeError('not an iterator helper');
      if (o.#etat === 2) throw new TypeError('Generator is already running');
      if (o.#etat === 3) return { value: undefined, done: true };
      o.#etat = 2;
      let v;
      try { v = o.#pas(); } catch (e) { o.#etat = 3; throw e; }
      if (v === FINI) { o.#etat = 3; return { value: undefined, done: true }; }
      o.#etat = 1;
      return { value: v, done: false };
    }
    static arreter(o) {
      if (!estObj(o) || !(#pas in o)) throw new TypeError('not an iterator helper');
      if (o.#etat === 2) throw new TypeError('Generator is already running');
      if (o.#etat === 3) return { value: undefined, done: true };
      const commence = o.#etat === 1;
      o.#etat = commence ? 2 : 3;
      try { o.#clore(commence); } finally { o.#etat = 3; }
      return { value: undefined, done: true };
    }
  }
  const PAide = Aide.prototype;
  delete PAide.constructor;
  Object.setPrototypeOf(PAide, PI);
  mettre(PAide, { next() { return Aide.suivre(this); }, return() { return Aide.arreter(this); } });
  marque(PAide, 'Iterator Helper');
  const simple = (e, pasSuivant) => new Aide(pasSuivant, () => fermer(e.it));
  const ceci = (o) => { if (!estObj(o)) throw new TypeError('Iterator method called on a non-object'); return o; };
  const rappel = (o, f) => { if (typeof f !== 'function') fermerSur(o, new TypeError('argument is not a function')); return direct(o); };
  const limite = (o, n) => {
    let x;
    try { x = +n; } catch (e) { fermerSur(o, e); }
    if (x !== x) fermerSur(o, new RangeError('limit is NaN'));
    x = Math.trunc(x) + 0;
    if (x < 0 || x !== Infinity && x > 9007199254740991) fermerSur(o, new RangeError('limit is out of range'));
    return x;
  };
  const taille32 = (o, n) => {
    if (typeof n !== 'number') fermerSur(o, new TypeError('size is not a number'));
    if (n - n !== 0 || Math.trunc(n) !== n) fermerSur(o, new TypeError('size is not an integer'));
    if (n < 1 || n > 4294967295) fermerSur(o, new RangeError('size is out of range'));
  };
  // `GetIteratorFlattenable` : ce qui s'itère, ou un itérateur déjà.
  const aplatissable = (v, textes) => {
    if (!estObj(v) && !(textes && typeof v === 'string')) throw new TypeError('value is not an iterator or iterable');
    const m = v[I];
    let it = v;
    if (m !== undefined && m !== null) { it = appliquer(m, v, []); }
    if (!estObj(it)) throw new TypeError('iterator is not an object');
    return direct(it);
  };
  const valeurs = (e, chaque) => { let i = 0; for (;;) { const r = pas(e); if (r.done) return FINI; const v = r.value; let x; try { x = chaque(v, i++); } catch (err) { fermerSur(e.it, err); } if (x !== FINI) return x; } };
  mettre(PI, {
    [I]() { return this; },
    [Symbol.dispose]() { const r = this.return; if (r !== undefined && r !== null) appliquer(r, this, []); },
    map(mapper) {
      const e = rappel(ceci(this), mapper);
      let i = 0;
      return simple(e, () => { const r = pas(e); if (r.done) return FINI; const v = r.value; try { return mapper(v, i++); } catch (err) { fermerSur(e.it, err); } });
    },
    filter(predicate) {
      const e = rappel(ceci(this), predicate);
      let i = 0;
      return simple(e, () => { for (;;) { const r = pas(e); if (r.done) return FINI; const v = r.value; try { if (predicate(v, i++)) return v; } catch (err) { fermerSur(e.it, err); } } });
    },
    take(n) {
      const o = ceci(this);
      let reste = limite(o, n);
      const e = direct(o);
      return simple(e, () => { if (reste === 0) { fermer(e.it); return FINI; } if (reste !== Infinity) reste--; const r = pas(e); return r.done ? FINI : r.value; });
    },
    drop(n) {
      const o = ceci(this);
      let reste = limite(o, n);
      const e = direct(o);
      return simple(e, () => { while (reste > 0) { if (reste !== Infinity) reste--; if (pas(e).done) return FINI; } const r = pas(e); return r.done ? FINI : r.value; });
    },
    flatMap(mapper) {
      const e = rappel(ceci(this), mapper);
      let i = 0, dedans = null;
      return new Aide(() => {
        for (;;) {
          if (dedans === null) {
            const r = pas(e);
            if (r.done) return FINI;
            const v = r.value;
            try { dedans = aplatissable(mapper(v, i++), false); } catch (err) { fermerSur(e.it, err); }
          }
          let x, fini, valeur;
          try { x = pas(dedans); fini = x.done; if (!fini) valeur = x.value; } catch (err) { fermerSur(e.it, err); }
          if (!fini) return valeur;
          dedans = null;
        }
      }, () => { if (dedans !== null) { try { fermer(dedans.it); } catch (err) { fermerSur(e.it, err); } } fermer(e.it); });
    },
    reduce(reducer) {
      const e = rappel(ceci(this), reducer);
      let acc, i = 0;
      if (arguments.length > 1) acc = arguments[1];
      else { const r = pas(e); if (r.done) throw new TypeError('Reduce of empty iterator with no initial value'); acc = r.value; i = 1; }
      for (;;) { const r = pas(e); if (r.done) return acc; const v = r.value; try { acc = reducer(acc, v, i++); } catch (err) { fermerSur(e.it, err); } }
    },
    toArray() { const e = direct(ceci(this)), l = []; let k = 0; for (;;) { const r = pas(e); if (r.done) return l; creerPropriete(l, k++, { __proto__: null, value: r.value, writable: true, enumerable: true, configurable: true }); } },
    forEach(procedure) { const e = rappel(ceci(this), procedure); valeurs(e, (v, i) => { procedure(v, i); return FINI; }); },
    some(predicate) { const e = rappel(ceci(this), predicate); return valeurs(e, (v, i) => { if (!predicate(v, i)) return FINI; fermer(e.it); return true; }) === true; },
    every(predicate) { const e = rappel(ceci(this), predicate); return valeurs(e, (v, i) => { if (predicate(v, i)) return FINI; fermer(e.it); return false; }) !== false; },
    find(predicate) { const e = rappel(ceci(this), predicate); const x = valeurs(e, (v, i) => { if (!predicate(v, i)) return FINI; fermer(e.it); return v; }); return x === FINI ? undefined : x; },
    includes(searchElement) {
      const o = ceci(this), s = (arguments.length > 1 ? arguments[1] : undefined);
      let saut = 0;
      if (s !== undefined) {
        if (typeof s !== 'number' || (s !== s) || (s - s === 0 && Math.trunc(s) !== s)) fermerSur(o, new TypeError('skippedElements is not an integer'));
        saut = s;
      }
      if (saut < 0 || (saut !== Infinity && saut > 9007199254740991)) fermerSur(o, new RangeError('skippedElements is out of range'));
      const e = direct(o);
      for (;;) {
        const r = pas(e);
        if (r.done) return false;
        const v = r.value;
        if (saut > 0) { if (saut !== Infinity) saut--; }
        else if (v === searchElement || v !== v && searchElement !== searchElement) { fermer(e.it); return true; }
      }
    },
    join(separator) {
      const o = ceci(this), s = separator;
      let sep = ',';
      if (s !== undefined) { try { sep = `${s}`; } catch (err) { fermerSur(o, err); } }
      const e = direct(o);
      let texte = '', premier = true;
      for (;;) {
        const r = pas(e);
        if (r.done) return texte;
        const v = r.value;
        if (!premier) texte += sep;
        premier = false;
        if (v !== undefined && v !== null) { try { texte += `${v}`; } catch (err) { fermerSur(e.it, err); } }
      }
    },
    chunks(chunkSize) {
      const o = ceci(this);
      taille32(o, chunkSize);
      const e = direct(o);
      let fini = false;
      return simple(e, () => {
        if (fini) return FINI;
        const l = [];
        for (;;) {
          const r = pas(e);
          if (r.done) { fini = true; return l.length ? l : FINI; }
          creerPropriete(l, l.length, { __proto__: null, value: r.value, writable: true, enumerable: true, configurable: true });
          if (l.length === chunkSize) return l;
        }
      });
    },
    windows(windowSize) {
      const o = ceci(this);
      taille32(o, windowSize);
      let mode = (arguments.length > 1 ? arguments[1] : undefined);
      if (mode === undefined) mode = 'only-full';
      if (mode !== 'only-full' && mode !== 'allow-partial') fermerSur(o, new TypeError('invalid undersized option'));
      const e = direct(o);
      let tampon = [], fini = false, rendu = false;
      return simple(e, () => {
        if (fini) return FINI;
        for (;;) {
          const r = pas(e);
          if (r.done) { fini = true; return mode === 'allow-partial' && !rendu && tampon.length ? tampon : FINI; }
          if (tampon.length === windowSize) appliquer(oter, tampon, []);
          appliquer(ajouter, tampon, [r.value]);
          if (tampon.length === windowSize) { rendu = true; return appliquer(copie, tampon, []); }
        }
      });
    },
  });
  const ajouter = PT.push, oter = PT.shift, copie = PT.slice;

  class Enveloppe {
    #e;
    constructor(e) { this.#e = e; }
    static source(o) { if (!estObj(o) || !(#e in o)) throw new TypeError('not a wrapped iterator'); return o.#e; }
  }
  const PEnveloppe = Enveloppe.prototype;
  delete PEnveloppe.constructor;
  Object.setPrototypeOf(PEnveloppe, PI);
  mettre(PEnveloppe, {
    next() { const e = Enveloppe.source(this); return appliquer(e.suite, e.it, []); },
    return() { const e = Enveloppe.source(this), r = e.it.return; return r === undefined || r === null ? { value: undefined, done: true } : appliquer(r, e.it, []); },
  });
  // Ferme à rebours, la première erreur l'emportant.
  const fermerTout = (l, erreur, leve) => { for (let i = l.length - 1; i >= 0; i--) if (l[i] !== null) { try { fermer(l[i].it); } catch (e) { if (!leve) { leve = true; erreur = e; } } } if (leve) throw erreur; };
  const groupes = (sources, mode, bourrage, construire) => {
    const n = sources.length;
    let ouverts = n;
    return new Aide(() => {
      if (n === 0) return FINI;
      const res = [];
      for (let i = 0; i < n; i++) {
        const e = sources[i];
        if (e === null) { res[i] = bourrage[i]; continue; }
        let r, fini, v;
        try { r = pas(e); fini = r.done; if (!fini) v = r.value; } catch (err) { sources[i] = null; fermerTout(sources, err, true); }
        if (fini) {
          sources[i] = null; ouverts--;
          if (mode === 'shortest') { fermerTout(sources); return FINI; }
          if (mode === 'strict') {
            if (i !== 0) fermerTout(sources, new TypeError('iterators have different lengths'), true);
            for (let k = 1; k < n; k++) {
              let x, f;
              try { x = pas(sources[k]); f = x.done; } catch (err) { sources[k] = null; fermerTout(sources, err, true); }
              if (f) sources[k] = null; else fermerTout(sources, new TypeError('iterators have different lengths'), true);
            }
            return FINI;
          }
          if (ouverts === 0) return FINI;
          res[i] = bourrage[i];
          continue;
        }
        res[i] = v;
      }
      return construire(res);
    }, () => fermerTout(sources));
  };
  const reglagesZip = (o) => {
    if (o !== undefined && !estObj(o)) throw new TypeError('options must be an object');
    let mode = o === undefined ? undefined : o.mode;
    if (mode === undefined) mode = 'shortest';
    if (mode !== 'shortest' && mode !== 'longest' && mode !== 'strict') throw new TypeError('invalid mode');
    let bourrage = undefined;
    if (mode === 'longest' && o !== undefined) { bourrage = o.padding; if (bourrage !== undefined && !estObj(bourrage)) throw new TypeError('padding must be an object'); }
    return [mode, bourrage];
  };
  mettre(Iterator, {
    from(o) {
      const e = aplatissable(o, true);
      let p = e.it;
      while (p !== null && (p = Object.getPrototypeOf(p)) !== null) if (p === PI) return e.it;
      return new Enveloppe(e);
    },
    concat() {
      const l = [];
      for (let i = 0; i < arguments.length; i++) {
        const item = arguments[i];
        if (!estObj(item)) throw new TypeError('item is not an object');
        const m = item[I];
        if (typeof m !== 'function') throw new TypeError('item is not iterable');
        appliquer(ajouter, l, [[item, m]]);
      }
      let k = 0, dedans = null;
      return new Aide(() => {
        for (;;) {
          if (dedans === null) {
            if (k === l.length) return FINI;
            const [item, m] = l[k++];
            const it = appliquer(m, item, []);
            if (!estObj(it)) throw new TypeError('iterator is not an object');
            dedans = direct(it);
          }
          const r = pas(dedans);
          if (!r.done) return r.value;
          dedans = null;
        }
      }, () => { if (dedans !== null) fermer(dedans.it); });
    },
    zip(iterables) {
      if (!estObj(iterables)) throw new TypeError('iterables is not an object');
      const [mode, option] = reglagesZip((arguments.length > 1 ? arguments[1] : undefined));
      const sources = [], bourrage = [];
      const entree = aplatissable(iterables, false);
      for (;;) {
        let r, fini, v;
        try { r = pas(entree); fini = r.done; if (!fini) v = r.value; } catch (err) { fermerTout(sources, err, true); }
        if (fini) break;
        try { appliquer(ajouter, sources, [aplatissable(v, false)]); } catch (err) { fermerTout([entree, ...sources], err, true); }
      }
      const n = sources.length;
      if (mode === 'longest') {
        for (let i = 0; i < n; i++) bourrage[i] = undefined;
        if (option !== undefined) {
          let e, fini = false;
          try {
            if (typeof option[I] !== 'function') throw new TypeError('padding is not iterable');
            e = aplatissable(option, false);
            for (let i = 0; i < n; i++) {
              if (fini) break;
              const r = pas(e);
              if (r.done) fini = true; else bourrage[i] = r.value;
            }
            if (!fini) fermer(e.it);
          } catch (err) { fermerTout(sources, err, true); }
        }
      }
      return groupes(sources, mode, bourrage, (res) => res);
    },
    zipKeyed(iterables) {
      if (!estObj(iterables)) throw new TypeError('iterables is not an object');
      const [mode, option] = reglagesZip((arguments.length > 1 ? arguments[1] : undefined));
      const sources = [], cles = [], bourrage = [];
      try {
        for (const c of Reflect.ownKeys(iterables)) {
          const d = Reflect.getOwnPropertyDescriptor(iterables, c);
          if (d === undefined || !d.enumerable) continue;
          const v = iterables[c];
          if (v !== undefined) { const s = aplatissable(v, false); appliquer(ajouter, cles, [c]); appliquer(ajouter, sources, [s]); }
        }
        if (mode === 'longest') for (let i = 0; i < cles.length; i++) bourrage[i] = option === undefined ? undefined : option[cles[i]];
      } catch (err) { fermerTout(sources, err, true); }
      return groupes(sources, mode, bourrage, (res) => {
        const o = Object.create(null);
        for (let i = 0; i < cles.length; i++) creerPropriete(o, cles[i], { __proto__: null, value: res[i], writable: true, enumerable: true, configurable: true });
        return o;
      });
    },
  });
  const PG = N.racine('gen');
  Object.setPrototypeOf(PG, PI);
  marque(PG, 'Generator');

  // ---- tableaux ----
  // Les méthodes natives servent les tableaux ordinaires ; celles-ci, écrites d'après la norme, servent
  // tout le reste (listes de nœuds, proxys, `arguments`, sous-classes) et les méthodes plus rares.
  const construireAvec = Reflect.construct, estTableau = Array.isArray, objetDe = Object;
  const entierRelatif = (v) => { v = +v; return v !== v ? 0 : Math.trunc(v) + 0; };
  const enObjet = (o) => { if (o === null || o === undefined) throw new TypeError('Cannot convert undefined or null to object'); return objetDe(o); };
  const taille53 = (o) => { const n = Math.trunc(+o.length); return n > 0 ? (n < 9007199254740991 ? n : 9007199254740991) : 0; };
  const borneRelative = (v, n) => { const x = entierRelatif(v); return x < 0 ? (n + x > 0 ? n + x : 0) : x < n ? x : n; };
  const trop = () => { throw new TypeError('Array length exceeds 2**53 - 1'); };
  const definir = (A, k, v) => { if (!creerPropriete(A, k, { __proto__: null, value: v, writable: true, enumerable: true, configurable: true })) throw new TypeError('Cannot define property ' + k); };
  const retirer = (O, k) => { if (!delete O[k]) throw new TypeError('Cannot delete property ' + k); };
  const tableauDe = (n) => { if (n > 4294967295) throw new RangeError('Invalid array length'); return new Array(n); };
  // `ArraySpeciesCreate` : `undefined` pour un tableau ordinaire, que l'appelant crée lui-même.
  const especeTableau = (O) => {
    if (!estTableau(O)) return undefined;
    let C = O.constructor;
    if (C !== Array && estConstructeur(C) && N.autreRoyaume(C)) C = undefined;
    if (C !== null && (typeof C === 'object' || typeof C === 'function')) { C = C[Symbol.species]; if (C === null) C = undefined; }
    if (C === undefined || C === Array) return undefined;
    if (!estConstructeur(C)) throw new TypeError('Species is not a constructor');
    return C;
  };
  const comparerDefaut = (x, y) => { const a = `${x}`, b = `${y}`; return a < b ? -1 : a > b ? 1 : 0; };
  const aplatir = (cible, source, n, depart, profondeur, f, t) => {
    let vers = depart;
    for (let k = 0; k < n; k++) {
      if (!(k in source)) continue;
      let v = source[k];
      if (f !== undefined) v = appliquer(f, t, [v, k, source]);
      if (profondeur > 0 && estTableau(v)) vers = aplatir(cible, v, taille53(v), vers, profondeur - 1);
      else { if (vers >= 9007199254740991) trop(); definir(cible, vers, v); vers++; }
    }
    return vers;
  };
  const M = {
    at(index) { const O = enObjet(this), n = taille53(O); let k = entierRelatif(index); if (k < 0) k += n; return k < 0 || k >= n ? undefined : O[k]; },
    concat() {
      const O = enObjet(this), C = especeTableau(O), A = C === undefined ? [] : new C(0);
      let n = 0;
      for (let i = -1; i < arguments.length; i++) {
        const E = i < 0 ? O : arguments[i];
        let etale = false;
        if (E !== null && (typeof E === 'object' || typeof E === 'function')) { const s = E[Symbol.isConcatSpreadable]; etale = s !== undefined ? !!s : estTableau(E); }
        if (etale) {
          const l = taille53(E);
          if (n + l > 9007199254740991) trop();
          for (let k = 0; k < l; k++, n++) if (k in E) definir(A, n, E[k]);
        } else { if (n >= 9007199254740991) trop(); definir(A, n++, E); }
      }
      A.length = n;
      return A;
    },
    copyWithin(target, start) {
      const O = enObjet(this), n = taille53(O), fin = (arguments.length > 2 ? arguments[2] : undefined);
      let vers = borneRelative(target, n), de = borneRelative(start, n);
      const f = fin === undefined ? n : borneRelative(fin, n);
      let compte = Math.min(f - de, n - vers), pas = 1;
      if (de < vers && vers < de + compte) { pas = -1; de += compte - 1; vers += compte - 1; }
      for (; compte > 0; compte--, de += pas, vers += pas) if (de in O) O[vers] = O[de]; else retirer(O, vers);
      return O;
    },
    every(callbackfn) { const O = enObjet(this), n = taille53(O), t = (arguments.length > 1 ? arguments[1] : undefined); fonction(callbackfn); for (let k = 0; k < n; k++) if (k in O && !appliquer(callbackfn, t, [O[k], k, O])) return false; return true; },
    fill(value) {
      const O = enObjet(this), n = taille53(O), d = (arguments.length > 1 ? arguments[1] : undefined), f = (arguments.length > 2 ? arguments[2] : undefined);
      let k = borneRelative(d, n);
      const fin = f === undefined ? n : borneRelative(f, n);
      for (; k < fin; k++) O[k] = value;
      return O;
    },
    filter(callbackfn) {
      const O = enObjet(this), n = taille53(O), t = (arguments.length > 1 ? arguments[1] : undefined);
      fonction(callbackfn);
      const C = especeTableau(O), A = C === undefined ? [] : new C(0);
      let vers = 0;
      for (let k = 0; k < n; k++) if (k in O) { const v = O[k]; if (appliquer(callbackfn, t, [v, k, O])) definir(A, vers++, v); }
      return A;
    },
    find(predicate) { const O = enObjet(this), n = taille53(O), t = (arguments.length > 1 ? arguments[1] : undefined); fonction(predicate); for (let k = 0; k < n; k++) { const v = O[k]; if (appliquer(predicate, t, [v, k, O])) return v; } },
    findIndex(predicate) { const O = enObjet(this), n = taille53(O), t = (arguments.length > 1 ? arguments[1] : undefined); fonction(predicate); for (let k = 0; k < n; k++) if (appliquer(predicate, t, [O[k], k, O])) return k; return -1; },
    findLast(predicate) { const O = enObjet(this), n = taille53(O), t = (arguments.length > 1 ? arguments[1] : undefined); fonction(predicate); for (let k = n - 1; k >= 0; k--) { const v = O[k]; if (appliquer(predicate, t, [v, k, O])) return v; } },
    findLastIndex(predicate) { const O = enObjet(this), n = taille53(O), t = (arguments.length > 1 ? arguments[1] : undefined); fonction(predicate); for (let k = n - 1; k >= 0; k--) if (appliquer(predicate, t, [O[k], k, O])) return k; return -1; },
    flat() {
      const O = enObjet(this), n = taille53(O), d = arguments[0];
      let p = 1;
      if (d !== undefined) { p = entierRelatif(d); if (p < 0) p = 0; }
      const C = especeTableau(O), A = C === undefined ? [] : new C(0);
      aplatir(A, O, n, 0, p);
      return A;
    },
    flatMap(mapperFunction) {
      const O = enObjet(this), n = taille53(O), t = (arguments.length > 1 ? arguments[1] : undefined);
      fonction(mapperFunction);
      const C = especeTableau(O), A = C === undefined ? [] : new C(0);
      aplatir(A, O, n, 0, 1, mapperFunction, t);
      return A;
    },
    forEach(callbackfn) { const O = enObjet(this), n = taille53(O), t = (arguments.length > 1 ? arguments[1] : undefined); fonction(callbackfn); for (let k = 0; k < n; k++) if (k in O) appliquer(callbackfn, t, [O[k], k, O]); },
    includes(searchElement) {
      const O = enObjet(this), n = taille53(O);
      if (n === 0) return false;
      let k = entierRelatif((arguments.length > 1 ? arguments[1] : undefined));
      if (k === Infinity) return false;
      if (k < 0) { k = n + k; if (k < 0) k = 0; }
      for (; k < n; k++) { const x = O[k]; if (x === searchElement || x !== x && searchElement !== searchElement) return true; }
      return false;
    },
    indexOf(searchElement) {
      const O = enObjet(this), n = taille53(O);
      if (n === 0) return -1;
      let k = entierRelatif((arguments.length > 1 ? arguments[1] : undefined));
      if (k === Infinity) return -1;
      if (k < 0) { k = n + k; if (k < 0) k = 0; }
      for (; k < n; k++) if (k in O && O[k] === searchElement) return k;
      return -1;
    },
    join(separator) {
      const O = enObjet(this), n = taille53(O), s = separator === undefined ? ',' : `${separator}`;
      let r = '';
      for (let k = 0; k < n; k++) { if (k > 0) r += s; const v = O[k]; if (v !== undefined && v !== null) r += `${v}`; }
      return r;
    },
    lastIndexOf(searchElement) {
      const O = enObjet(this), n = taille53(O);
      if (n === 0) return -1;
      let k = arguments.length > 1 ? entierRelatif((arguments.length > 1 ? arguments[1] : undefined)) : n - 1;
      if (k === -Infinity) return -1;
      k = k >= 0 ? (k < n - 1 ? k : n - 1) : n + k;
      for (; k >= 0; k--) if (k in O && O[k] === searchElement) return k;
      return -1;
    },
    map(callbackfn) {
      const O = enObjet(this), n = taille53(O), t = (arguments.length > 1 ? arguments[1] : undefined);
      fonction(callbackfn);
      const C = especeTableau(O), A = C === undefined ? tableauDe(n) : new C(n);
      for (let k = 0; k < n; k++) if (k in O) definir(A, k, appliquer(callbackfn, t, [O[k], k, O]));
      return A;
    },
    pop() {
      const O = enObjet(this), n = taille53(O);
      if (n === 0) { O.length = 0; return undefined; }
      const v = O[n - 1];
      retirer(O, n - 1);
      O.length = n - 1;
      return v;
    },
    push(item) {
      const O = enObjet(this);
      let n = taille53(O);
      if (n + arguments.length > 9007199254740991) trop();
      for (let i = 0; i < arguments.length; i++) O[n++] = arguments[i];
      O.length = n;
      return n;
    },
    reduce(callbackfn) {
      const O = enObjet(this), n = taille53(O);
      fonction(callbackfn);
      let k = 0, acc;
      if (arguments.length > 1) acc = arguments[1];
      else { while (k < n && !(k in O)) k++; if (k >= n) throw new TypeError('Reduce of empty array with no initial value'); acc = O[k++]; }
      for (; k < n; k++) if (k in O) acc = callbackfn(acc, O[k], k, O);
      return acc;
    },
    reduceRight(callbackfn) {
      const O = enObjet(this), n = taille53(O);
      fonction(callbackfn);
      let k = n - 1, acc;
      if (arguments.length > 1) acc = arguments[1];
      else { while (k >= 0 && !(k in O)) k--; if (k < 0) throw new TypeError('Reduce of empty array with no initial value'); acc = O[k--]; }
      for (; k >= 0; k--) if (k in O) acc = callbackfn(acc, O[k], k, O);
      return acc;
    },
    reverse() {
      const O = enObjet(this), n = taille53(O), moitie = Math.floor(n / 2);
      for (let bas = 0; bas < moitie; bas++) {
        const haut = n - bas - 1;
        const aBas = bas in O, vBas = aBas ? O[bas] : undefined, aHaut = haut in O, vHaut = aHaut ? O[haut] : undefined;
        if (aHaut) O[bas] = vHaut; else if (aBas) retirer(O, bas);
        if (aBas) O[haut] = vBas; else if (aHaut) retirer(O, haut);
      }
      return O;
    },
    shift() {
      const O = enObjet(this), n = taille53(O);
      if (n === 0) { O.length = 0; return undefined; }
      const premier = O[0];
      for (let k = 1; k < n; k++) if (k in O) O[k - 1] = O[k]; else retirer(O, k - 1);
      retirer(O, n - 1);
      O.length = n - 1;
      return premier;
    },
    slice(start, end) {
      const O = enObjet(this), n = taille53(O);
      let k = borneRelative(start, n);
      const fin = end === undefined ? n : borneRelative(end, n), compte = fin > k ? fin - k : 0;
      const C = especeTableau(O), A = C === undefined ? tableauDe(compte) : new C(compte);
      let i = 0;
      for (; k < fin; k++, i++) if (k in O) definir(A, i, O[k]);
      A.length = i;
      return A;
    },
    some(callbackfn) { const O = enObjet(this), n = taille53(O), t = (arguments.length > 1 ? arguments[1] : undefined); fonction(callbackfn); for (let k = 0; k < n; k++) if (k in O && appliquer(callbackfn, t, [O[k], k, O])) return true; return false; },
    sort(comparefn) {
      if (comparefn !== undefined && typeof comparefn !== 'function') throw new TypeError('The comparison function must be either a function or undefined');
      const O = enObjet(this), n = taille53(O), l = [];
      let c = 0;
      for (let k = 0; k < n; k++) if (k in O) definir(l, c++, O[k]);
      appliquer(trierNatif, l, [comparefn]);
      let k = 0;
      for (; k < c; k++) O[k] = l[k];
      for (; k < n; k++) retirer(O, k);
      return O;
    },
    splice(start, deleteCount) {
      const O = enObjet(this), n = taille53(O), a = arguments.length, d = borneRelative(start, n);
      let c = 0, ajouts = 0;
      if (a === 1) c = n - d;
      else if (a > 1) { ajouts = a - 2; c = entierRelatif(deleteCount); c = c < 0 ? 0 : c > n - d ? n - d : c; }
      if (n + ajouts - c > 9007199254740991) trop();
      const C = especeTableau(O), A = C === undefined ? tableauDe(c) : new C(c);
      for (let k = 0; k < c; k++) if (d + k in O) definir(A, k, O[d + k]);
      A.length = c;
      if (ajouts < c) {
        for (let k = d; k < n - c; k++) if (k + c in O) O[k + ajouts] = O[k + c]; else retirer(O, k + ajouts);
        for (let k = n; k > n - c + ajouts; k--) retirer(O, k - 1);
      } else if (ajouts > c) {
        for (let k = n - c; k > d; k--) if (k + c - 1 in O) O[k + ajouts - 1] = O[k + c - 1]; else retirer(O, k + ajouts - 1);
      }
      for (let i = 0; i < ajouts; i++) O[d + i] = arguments[i + 2];
      O.length = n - c + ajouts;
      return A;
    },
    toLocaleString() {
      const O = enObjet(this), n = taille53(O);
      let r = '';
      for (let k = 0; k < n; k++) { if (k > 0) r += ','; const v = O[k]; if (v !== undefined && v !== null) r += `${v.toLocaleString()}`; }
      return r;
    },
    toReversed() { const O = enObjet(this), n = taille53(O), A = tableauDe(n); for (let k = 0; k < n; k++) definir(A, k, O[n - 1 - k]); return A; },
    toSorted(comparefn) {
      if (comparefn !== undefined && typeof comparefn !== 'function') throw new TypeError('The comparison function must be either a function or undefined');
      const O = enObjet(this), n = taille53(O), A = tableauDe(n);
      for (let k = 0; k < n; k++) definir(A, k, O[k]);
      appliquer(trierNatif, A, [comparefn]);
      return A;
    },
    toSpliced(start, skipCount) {
      const O = enObjet(this), n = taille53(O), a = arguments.length, d = borneRelative(start, n);
      let c = 0, ajouts = 0;
      if (a === 1) c = n - d;
      else if (a > 1) { ajouts = a - 2; c = entierRelatif(skipCount); c = c < 0 ? 0 : c > n - d ? n - d : c; }
      const l = n + ajouts - c;
      if (l > 9007199254740991) trop();
      const A = tableauDe(l);
      let i = 0;
      for (; i < d; i++) definir(A, i, O[i]);
      for (let k = 2; k < a; k++) definir(A, i++, arguments[k]);
      for (let r = d + c; i < l; i++, r++) definir(A, i, O[r]);
      return A;
    },
    toString() { const O = enObjet(this), j = O.join; return appliquer(typeof j === 'function' ? j : PO.toString, O, []); },
    unshift(item) {
      const O = enObjet(this), n = taille53(O), a = arguments.length;
      if (a > 0) {
        if (n + a > 9007199254740991) trop();
        for (let k = n; k > 0; k--) if (k - 1 in O) O[k + a - 1] = O[k - 1]; else retirer(O, k + a - 1);
        for (let i = 0; i < a; i++) O[i] = arguments[i];
      }
      O.length = n + a;
      return n + a;
    },
    with(index, value) {
      const O = enObjet(this), n = taille53(O), i = entierRelatif(index), k = i >= 0 ? i : n + i;
      if (k >= n || k < 0) throw new RangeError('Invalid index');
      const A = tableauDe(n);
      for (let j = 0; j < n; j++) definir(A, j, j === k ? value : O[j]);
      return A;
    },
  };
  const trierNatif = PT.sort;
  const generiques = {};
  for (const n of ['push', 'pop', 'shift', 'unshift', 'splice', 'slice', 'concat', 'indexOf', 'lastIndexOf', 'includes', 'fill', 'sort', 'join', 'reverse', 'map', 'filter', 'forEach', 'reduce', 'some', 'every', 'find', 'findIndex']) generiques[n] = M[n];
  N.racine('generiques', generiques);
  mettre(PT, { at: M.at, copyWithin: M.copyWithin, findLast: M.findLast, findLastIndex: M.findLastIndex, flat: M.flat, flatMap: M.flatMap, reduceRight: M.reduceRight, toLocaleString: M.toLocaleString, toReversed: M.toReversed, toSorted: M.toSorted, toSpliced: M.toSpliced, toString: M.toString, with: M.with });
  Object.defineProperty(Array, Symbol.species, { get: Object.getOwnPropertyDescriptor({ get [Symbol.species]() { return this; } }, Symbol.species).get, configurable: true });
  const inutilisables = Object.create(null);
  for (const n of ['at', 'copyWithin', 'entries', 'fill', 'find', 'findIndex', 'findLast', 'findLastIndex', 'flat', 'flatMap', 'includes', 'keys', 'toReversed', 'toSorted', 'toSpliced', 'values']) inutilisables[n] = true;
  Object.defineProperty(PT, Symbol.unscopables, { value: inutilisables, configurable: true });

  // `Array.from`, `Array.of`, `Array.fromAsync`.
  const nouveau = (C, args) => estConstructeur(C) ? construireAvec(C, args) : appliquer(Array, undefined, args);
  const methode = (o, c) => { const f = o[c]; if (f === undefined || f === null) return undefined; if (typeof f !== 'function') throw new TypeError('value is not iterable'); return f; };
  const comme = (it, f) => ({ [I]: () => appliquer(f, it, []) });
  mettre(Array, {
    from(items) {
      const C = this, mapfn = (arguments.length > 1 ? arguments[1] : undefined), t = (arguments.length > 2 ? arguments[2] : undefined);
      if (mapfn !== undefined) fonction(mapfn);
      if (items === null || items === undefined) throw new TypeError('Cannot convert undefined or null to object');
      const iter = methode(items, I);
      if (iter !== undefined) {
        const A = estConstructeur(C) ? construireAvec(C, []) : [];
        let k = 0;
        for (const v of comme(items, iter)) { definir(A, k, mapfn === undefined ? v : appliquer(mapfn, t, [v, k])); k++; }
        A.length = k;
        return A;
      }
      const o = objetDe(items), n = taille53(o), A = estConstructeur(C) ? construireAvec(C, [n]) : tableauDe(n);
      for (let k = 0; k < n; k++) { const v = o[k]; definir(A, k, mapfn === undefined ? v : appliquer(mapfn, t, [v, k])); }
      A.length = n;
      return A;
    },
    of() { const n = arguments.length, A = nouveau(this, [n]); for (let k = 0; k < n; k++) definir(A, k, arguments[k]); A.length = n; return A; },    async fromAsync(items) {
      const C = this, mapfn = (arguments.length > 1 ? arguments[1] : undefined), t = (arguments.length > 2 ? arguments[2] : undefined);
      if (mapfn !== undefined) fonction(mapfn);
      if (items === null || items === undefined) throw new TypeError('Cannot convert undefined or null to object');
      const asynchrone = methode(items, Symbol.asyncIterator), simple = asynchrone === undefined ? methode(items, I) : undefined;
      if (asynchrone !== undefined || simple !== undefined) {
        const R = estConstructeur(C) ? construireAvec(C, []) : [];
        let k = 0;
        for await (const v of asynchrone !== undefined ? { [Symbol.asyncIterator]: () => appliquer(asynchrone, items, []) } : comme(items, simple)) { definir(R, k, mapfn === undefined ? v : await appliquer(mapfn, t, [v, k])); k++; }
        R.length = k;
        return R;
      }
      const o = objetDe(items), n = taille53(o), R = estConstructeur(C) ? construireAvec(C, [n]) : tableauDe(n);
      for (let k = 0; k < n; k++) { let v = await o[k]; if (mapfn !== undefined) v = await appliquer(mapfn, t, [v, k]); definir(R, k, v); }
      R.length = n;
      return R;
    },
  });

  // ---- Math ----
  mettre(Math, {
    sumPrecise(items) {
      if (items === null || items === undefined) throw new TypeError('Math.sumPrecise: not iterable');
      const l = [];
      for (const v of items) { if (typeof v !== 'number') throw new TypeError('Math.sumPrecise: not a number'); l[l.length] = v; }
      return N.sommer(l);
    },
  });

  // ---- objets ----
  const Objet = Object, toutesCles = Reflect.ownKeys, descripteurDe = Object.getOwnPropertyDescriptor;
  mettre(Object, {
    // Tous les descripteurs sont lus avant que le premier ne soit posé.
    defineProperties(o, d) {
      if (o === null || typeof o !== 'object' && typeof o !== 'function') throw new TypeError('Object.defineProperties called on non-object');
      if (d === null || d === undefined) throw new TypeError('Cannot convert undefined or null to object');
      const p = Object(d), cles = Reflect.ownKeys(p), lus = [];
      for (let i = 0; i < cles.length; i++) {
        const x = Object.getOwnPropertyDescriptor(p, cles[i]);
        if (x !== undefined && x.enumerable) lus[lus.length] = [cles[i], N.normaliser(p[cles[i]])];
      }
      for (let i = 0; i < lus.length; i++) Object.defineProperty(o, lus[i][0], lus[i][1]);
      return o;
    },
    getOwnPropertyDescriptors(o) {
      if (o === null || o === undefined) throw new TypeError('Cannot convert undefined or null to object');
      const p = Objet(o), cles = toutesCles(p), r = {};
      for (let i = 0; i < cles.length; i++) {
        const d = descripteurDe(p, cles[i]);
        if (d !== undefined) creerPropriete(r, cles[i], { __proto__: null, value: d, writable: true, enumerable: true, configurable: true });
      }
      return r;
    },
    fromEntries(l) {
      if (l === null || l === undefined) throw new TypeError('Cannot convert undefined or null to object');
      const r = {};
      for (const e of l) {
        if (e === null || typeof e !== 'object' && typeof e !== 'function') throw new TypeError('Iterator value is not an entry object');
        const c = e[0], v = e[1];
        creerPropriete(r, c, { __proto__: null, value: v, writable: true, enumerable: true, configurable: true });
      }
      return r;
    },
    groupBy(items, callback) { if (items === null || items === undefined) throw new TypeError('Cannot convert undefined or null to object'); if (typeof callback !== 'function') throw new TypeError('callback is not a function'); const r = Object.create(null); let i = 0; for (const v of items) { const c = callback(v, i++); (r[c] ??= []).push(v); } return r; },
  });
  mettre(Map, { groupBy(items, callback) {
    if (items === null || items === undefined) throw new TypeError('Cannot convert undefined or null to object');
    if (typeof callback !== 'function') throw new TypeError('callback is not a function');
    const r = new Map(); let i = 0;
    for (const v of items) { const c = callback(v, i++), g = r.get(c); if (g) g.push(v); else r.set(c, [v]); }
    return r;
  } });
  {
    const versObjet = (t) => { if (t === null || t === undefined) throw new TypeError('Cannot convert undefined or null to object'); return Object(t); };
    const proto = Object.getOwnPropertyDescriptor({
      get __proto__() { return Object.getPrototypeOf(versObjet(this)); },
      set __proto__(p) {
        if (this === null || this === undefined) throw new TypeError('Cannot convert undefined or null to object');
        if ((p === null || typeof p === 'object' || typeof p === 'function') && (typeof this === 'object' || typeof this === 'function')) Object.setPrototypeOf(this, p);
      },
    }, '__proto__');
    accesseur(PO, '__proto__', proto.get, proto.set);
    const acces = (o, c, f, nom) => {
      o = versObjet(o);
      if (typeof f !== 'function') throw new TypeError('Accessor must be a function');
      Object.defineProperty(o, c, { __proto__: null, [nom]: f, enumerable: true, configurable: true });
    };
    const chercher_ = (o, c, nom) => {
      o = versObjet(o);
      const cle = N.cle(c);
      for (; o !== null; o = Object.getPrototypeOf(o)) { const d = Object.getOwnPropertyDescriptor(o, cle); if (d !== undefined) return d[nom]; }
    };
    mettre(PO, {
      __defineGetter__(c, f) { acces(this, c, f, 'get'); },
      __defineSetter__(c, f) { acces(this, c, f, 'set'); },
      __lookupGetter__(c) { return chercher_(this, c, 'get'); },
      __lookupSetter__(c) { return chercher_(this, c, 'set'); },
    });
  }
  // `revoke` est une fonction sans nom.
  const revocation = (p) => () => { N.revoquer(p); };
  mettre(Proxy, { revocable(c, g) { const proxy = new Proxy(c, g); return { proxy, revoke: revocation(proxy) }; } });
  Object.defineProperty(Error, 'stackTraceLimit', { value: 10, writable: true, configurable: true });
  const Agrege = function AggregateError(errors, message) {
    const o = Reflect.construct(Error, [], new.target === undefined ? Agrege : new.target);
    const poser = (nom, value) => creerPropriete(o, nom, { __proto__: null, value, writable: true, enumerable: false, configurable: true });
    if (message !== undefined) poser('message', `${message}`);
    const options = arguments[2];
    if (options !== null && (typeof options === 'object' || typeof options === 'function') && 'cause' in options) poser('cause', options.cause);
    const liste = [];
    for (const e of errors) liste[liste.length] = e;
    poser('errors', liste);
    // Un `new.target` sans prototype objet : celui d'ici, et non celui d'`Error`.
    if (new.target !== undefined && Object.getPrototypeOf(o) === N.pendant(new.target, Error.prototype)) Object.setPrototypeOf(o, N.pendant(new.target, Agrege.prototype));
    return o;
  };
  Object.setPrototypeOf(Agrege, Error);
  Object.defineProperty(Agrege, 'prototype', { value: Object.create(Error.prototype, { constructor: { value: Agrege, writable: true, configurable: true }, message: { value: '', writable: true, configurable: true } }), writable: false });
  mettre(Agrege.prototype, { name: 'AggregateError' });

  // ---- nombres, textes ----
  const E = 9007199254740991, entier = (x) => typeof x === 'number' && x - x === 0 && Math.trunc(x) === x;
  mettre(Number, { isInteger: (x) => entier(x), isSafeInteger: (x) => entier(x) && Math.abs(x) <= E, isFinite: (x) => typeof x === 'number' && x - x === 0, isNaN: (x) => typeof x === 'number' && x !== x, parseInt, parseFloat });
  const constantes = (o, c) => { for (const n in c) Object.defineProperty(o, n, { value: c[n] }); };
  constantes(Number, { MAX_SAFE_INTEGER: E, MIN_SAFE_INTEGER: -E, MAX_VALUE: 1.7976931348623157e308, MIN_VALUE: 5e-324, EPSILON: 2.220446049250313e-16, POSITIVE_INFINITY: Infinity, NEGATIVE_INFINITY: -Infinity, NaN });
  constantes(Math, { PI: 3.141592653589793, E: 2.718281828459045, LN2: 0.6931471805599453, LN10: 2.302585092994046, LOG2E: 1.4426950408889634, LOG10E: 0.4342944819032518, SQRT2: 1.4142135623730951, SQRT1_2: 0.7071067811865476 });
  mettre(String, { raw(t, ...l) {
    if (t === null || t === undefined) throw new TypeError('Cannot convert undefined or null to object');
    const gabarit = Object(t).raw;
    if (gabarit === null || gabarit === undefined) throw new TypeError('Cannot convert undefined or null to object');
    const s = Object(gabarit), n = longueur(s);
    let r = '';
    for (let i = 0; i < n; i++) { r += `${s[i]}`; if (i + 1 < n && i < l.length) r += `${l[i]}`; }
    return r;
  } });
  const ceTexte = (t) => { if (t === null || t === undefined) throw new TypeError('String.prototype method called on null or undefined'); return `${t}`; };
  mettre(String.prototype, { toWellFormed() { return ceTexte(this).replace(/[\ud800-\udbff](?![\udc00-\udfff])|(?<![\ud800-\udbff])[\udc00-\udfff]/g, '\ufffd'); }, isWellFormed() { return !/[\ud800-\udbff](?![\udc00-\udfff])|(?<![\ud800-\udbff])[\udc00-\udfff]/.test(ceTexte(this)); } });
  // Annexe B : les balises d'autrefois.
  {
    const html = (ceci, nom, balise, attribut, valeur) => {
      if (ceci === undefined || ceci === null) throw new TypeError(`String.prototype.${nom} called on null or undefined`);
      let r = '<' + balise;
      const s = `${ceci}`;
      if (attribut !== '') r += ' ' + attribut + '="' + `${valeur}`.replace(/"/g, '&quot;') + '"';
      return r + '>' + s + '</' + balise + '>';
    };
    mettre(String.prototype, {
      anchor(n) { return html(this, 'anchor', 'a', 'name', n); }, big() { return html(this, 'big', 'big', ''); }, blink() { return html(this, 'blink', 'blink', ''); },
      bold() { return html(this, 'bold', 'b', ''); }, fixed() { return html(this, 'fixed', 'tt', ''); }, fontcolor(c) { return html(this, 'fontcolor', 'font', 'color', c); },
      fontsize(n) { return html(this, 'fontsize', 'font', 'size', n); }, italics() { return html(this, 'italics', 'i', ''); }, link(u) { return html(this, 'link', 'a', 'href', u); },
      small() { return html(this, 'small', 'small', ''); }, strike() { return html(this, 'strike', 'strike', ''); }, sub() { return html(this, 'sub', 'sub', ''); },
      sup() { return html(this, 'sup', 'sup', ''); },
    });
    mettre(String.prototype, { trimLeft: String.prototype.trimStart, trimRight: String.prototype.trimEnd });
  }

  // ---- dates ----
  const PD = Date.prototype;
  [['FullYear', 0], ['Month', 1], ['Date', 2], ['Day', 3], ['Hours', 4], ['Minutes', 5], ['Seconds', 6], ['Milliseconds', 7]].forEach(([n, i]) => {
    mettre(PD, { ['get' + n]() { return N.date(this, i, false); }, ['getUTC' + n]() { return N.date(this, i, true); } });
    if (i !== 3) mettre(PD, { ['set' + n](...l) { return N.dateMettre(this, i, false, l); }, ['setUTC' + n](...l) { return N.dateMettre(this, i, true, l); } });
  });
  mettre(PD, {
    getTime() { return N.date(this, -1, true); }, valueOf() { return N.date(this, -1, true); }, setTime(t) { return N.dateMettre(this, -1, true, [t]); }, getTimezoneOffset() { return N.date(this, 8, true); }, getYear() { return this.getFullYear() - 1900; },
    setYear(annee) {
      const t = N.date(this, -1, true);
      let y = +annee;
      if (y !== y) return N.dateMettre(this, -1, true, [NaN]);
      y = Math.trunc(y) || 0;
      if (y >= 0 && y <= 99) y += 1900;
      if (t !== t) return this.setTime(new Date(y, 0, 1).getTime());
      return this.setFullYear(y);
    },
    toString() { return N.dateTexte(this, 0); }, toDateString() { return N.dateTexte(this, 1); }, toTimeString() { return N.dateTexte(this, 2); }, toISOString() { return N.dateTexte(this, 3); },
    toUTCString() { return N.dateTexte(this, 4); }, toJSON(cle) {
      if (this === null || this === undefined) throw new TypeError('Cannot convert undefined or null to object');
      const o = Object(this), v = primitif(o, 'number');
      return typeof v === 'number' && v - v !== 0 ? null : o.toISOString();
    },
    toLocaleString() { return N.dateTexte(this, 5); }, toLocaleDateString() { return N.dateTexte(this, 6); }, toLocaleTimeString() { return N.dateTexte(this, 7); },
  });
  const ordinaireEnPrimitif = (o, l) => {
    for (let i = 0; i < 2; i++) {
      const f = o[l[i]];
      if (typeof f === 'function') { const v = appliquer(f, o, []); if (v === null || typeof v !== 'object' && typeof v !== 'function') return v; }
    }
    throw new TypeError('Cannot convert object to primitive value');
  };
  const primitif = (o, conseil) => {
    if (typeof o !== 'object' && typeof o !== 'function') return o;
    const f = o[Symbol.toPrimitive];
    if (f === undefined || f === null) return ordinaireEnPrimitif(o, ['valueOf', 'toString']);
    const v = appliquer(f, o, [conseil]);
    if (v !== null && (typeof v === 'object' || typeof v === 'function')) throw new TypeError('Cannot convert object to primitive value');
    return v;
  };
  {
    const enPrimitif = Object.getOwnPropertyDescriptor({ [Symbol.toPrimitive](conseil) {
      if (this === null || typeof this !== 'object' && typeof this !== 'function') throw new TypeError('Date.prototype[Symbol.toPrimitive] requires that this be an Object');
      if (conseil === 'number') return ordinaireEnPrimitif(this, ['valueOf', 'toString']);
      if (conseil === 'string' || conseil === 'default') return ordinaireEnPrimitif(this, ['toString', 'valueOf']);
      throw new TypeError('Invalid hint');
    } }, Symbol.toPrimitive).value;
    Object.defineProperty(PD, Symbol.toPrimitive, { value: enPrimitif, configurable: true });
  }
  mettre(PD, { toGMTString: PD.toUTCString });

  for (const C of [Map, Set, RegExp]) Object.defineProperty(C, Symbol.species, { __proto__: null, get: Object.getOwnPropertyDescriptor({ get [Symbol.species]() { return this; } }, Symbol.species).get, enumerable: false, configurable: true });
  {
    const valeurDe = Symbol.prototype.valueOf;
    const enPrimitif = Object.getOwnPropertyDescriptor({ [Symbol.toPrimitive]() { return appliquer(valeurDe, this, []); } }, Symbol.toPrimitive).value;
    Object.defineProperty(enPrimitif, 'length', { value: 1 });
    Object.defineProperty(Symbol.prototype, Symbol.toPrimitive, { value: enPrimitif, configurable: true });
  }
  // ---- tables faibles ----
  // Une clé est un objet, ou un symbole non enregistré : ceux-là sont rangés à part.
  const cleDeSymbole = Symbol.keyFor;
  const retenable = (v) => estObj(v) || typeof v === 'symbol' && cleDeSymbole(v) === undefined;
  const faibleNeuve = N.faible, lireFaible = N.faibleLire, mettreFaible = N.faibleMettre;
  const mapLire = Map.prototype.get, mapMettre = Map.prototype.set, mapA = Map.prototype.has, mapOter = Map.prototype.delete;
  const ABS = {};
  const classe = (nom, C) => { marque(C.prototype, nom); return C; };
  // `new.target.prototype` n'est pas un objet : le repli est le prototype de la classe, pas `Object.prototype`.
  const repli = (o, C, cible) => {
    if (cible === C) return;
    const base = N.pendant(cible, Object.prototype);
    if (Object.getPrototypeOf(o) === base && cible.prototype !== base) Object.setPrototypeOf(o, N.pendant(cible, C.prototype));
  };
  const remplirCollection = (cible, source, ajout, paires) => {
    if (source === undefined || source === null) return;
    const f = cible[ajout];
    if (typeof f !== 'function') throw new TypeError(`${ajout} is not a function`);
    for (const v of source) {
      if (!paires) appliquer(f, cible, [v]);
      else { if (!estObj(v)) throw new TypeError('Iterator value is not an entry object'); appliquer(f, cible, [v[0], v[1]]); }
    }
  };
  let tableWeakMap;
  const WeakMap = classe('WeakMap', class WeakMap {
    #s = new Map();
    constructor() { repli(this, WeakMap, new.target); faibleNeuve(this); remplirCollection(this, arguments[0], 'set', true); }
    static { tableWeakMap = (o) => { if (!estObj(o) || !(#s in o)) throw new TypeError('Method WeakMap.prototype called on incompatible receiver'); return o.#s; }; }
    get(key) { const s = tableWeakMap(this); return typeof key === 'symbol' ? appliquer(mapLire, s, [key]) : lireFaible(this, key); }
    has(key) { const s = tableWeakMap(this); return typeof key === 'symbol' ? appliquer(mapA, s, [key]) : lireFaible(this, key, ABS) !== ABS; }
    set(key, value) { const s = tableWeakMap(this); if (!retenable(key)) throw new TypeError('Invalid value used as weak map key'); if (typeof key === 'symbol') appliquer(mapMettre, s, [key, value]); else mettreFaible(this, key, value); return this; }
    delete(key) { const s = tableWeakMap(this); if (typeof key === 'symbol') return appliquer(mapOter, s, [key]); const a = lireFaible(this, key, ABS) !== ABS; if (a) mettreFaible(this, key); return a; }
    getOrInsert(key, value) { tableWeakMap(this); if (!retenable(key)) throw new TypeError('Invalid value used as weak map key'); if (this.#a(key)) return this.#l(key); this.#m(key, value); return value; }
    getOrInsertComputed(key, callback) {
      tableWeakMap(this);
      if (!retenable(key)) throw new TypeError('Invalid value used as weak map key');
      if (typeof callback !== 'function') throw new TypeError('callback is not a function');
      if (this.#a(key)) return this.#l(key);
      const v = callback(key);
      this.#m(key, v);
      return v;
    }
    #a(k) { return typeof k === 'symbol' ? appliquer(mapA, this.#s, [k]) : lireFaible(this, k, ABS) !== ABS; }
    #l(k) { return typeof k === 'symbol' ? appliquer(mapLire, this.#s, [k]) : lireFaible(this, k); }
    #m(k, v) { if (typeof k === 'symbol') appliquer(mapMettre, this.#s, [k, v]); else mettreFaible(this, k, v); }
  });
  let tableWeakSet;
  const WeakSet = classe('WeakSet', class WeakSet {
    #s = new Map();
    constructor() { repli(this, WeakSet, new.target); faibleNeuve(this); remplirCollection(this, arguments[0], 'add', false); }
    static { tableWeakSet = (o) => { if (!estObj(o) || !(#s in o)) throw new TypeError('Method WeakSet.prototype called on incompatible receiver'); return o.#s; }; }
    has(value) { const s = tableWeakSet(this); return typeof value === 'symbol' ? appliquer(mapA, s, [value]) : lireFaible(this, value, ABS) !== ABS; }
    add(value) { const s = tableWeakSet(this); if (!retenable(value)) throw new TypeError('Invalid value used in weak set'); if (typeof value === 'symbol') appliquer(mapMettre, s, [value, true]); else mettreFaible(this, value, true); return this; }
    delete(value) { const s = tableWeakSet(this); if (typeof value === 'symbol') return appliquer(mapOter, s, [value]); const a = lireFaible(this, value, ABS) !== ABS; if (a) mettreFaible(this, value); return a; }
  });
  const WeakRef = classe('WeakRef', class WeakRef {
    #o;
    constructor(target) { repli(this, WeakRef, new.target); if (!retenable(target)) throw new TypeError('WeakRef: invalid target'); this.#o = target; }
    deref() { return this.#o; }
  });
  const FinalizationRegistry = classe('FinalizationRegistry', class FinalizationRegistry {
    #jetons = [];
    constructor(cleanupCallback) { repli(this, FinalizationRegistry, new.target); if (typeof cleanupCallback !== 'function') throw new TypeError('cleanup must be callable'); }
    register(target, heldValue) {
      const jeton = (arguments.length > 2 ? arguments[2] : undefined);
      this.#jetons;
      if (!retenable(target)) throw new TypeError('register: invalid target');
      if (Object.is(target, heldValue)) throw new TypeError('register: target and holdings must not be same');
      if (jeton !== undefined) { if (!retenable(jeton)) throw new TypeError('register: invalid unregister token'); appliquer(ajouter, this.#jetons, [jeton]); }
    }
    unregister(unregisterToken) {
      const l = this.#jetons;
      if (!retenable(unregisterToken)) throw new TypeError('unregister: invalid token');
      let oui = false;
      for (let i = l.length - 1; i >= 0; i--) if (l[i] === unregisterToken) { appliquer(retirerListe, l, [i, 1]); oui = true; }
      return oui;
    }
  });
  mettre(Map.prototype, {
    getOrInsert(key, value) { if (appliquer(mapA, this, [key])) return appliquer(mapLire, this, [key]); appliquer(mapMettre, this, [key, value]); return value; },
    getOrInsertComputed(key, callback) {
      const present = appliquer(mapA, this, [key]);
      if (typeof callback !== 'function') throw new TypeError('callback is not a function');
      if (present) return appliquer(mapLire, this, [key]);
      if (key === 0) key = 0;
      const v = callback(key);
      appliquer(mapMettre, this, [key, v]);
      return v;
    },
  });

  // ---- ensembles ----
  // La pile d'une erreur se lit par un accesseur de `Error.prototype` ; les erreurs seules en ont une.
  {
    const estObjet = (x) => x !== null && (typeof x === 'object' || typeof x === 'function');
    const home = Error.prototype, { defineProperty: definir, getOwnPropertyDescriptor: propre } = Object, TE = TypeError;
    const d = propre({
      get stack() { if (!estObjet(this)) throw new TE('Error.prototype.stack getter called on non-object'); return N.pile(this); },
      set stack(v) {
        if (!estObjet(this)) throw new TE('Error.prototype.stack setter called on non-object');
        if (typeof v !== 'string') throw new TE('Error stack must be a string');
        if (this === home) throw new TE('Cannot assign to Error.prototype.stack');
        if (propre(this, 'stack') === undefined) {
          definir(this, 'stack', { value: v, writable: true, enumerable: true, configurable: true });
        } else this.stack = v;
      },
    }, 'stack');
    definir(home, 'stack', { get: d.get, set: d.set, enumerable: false, configurable: true });
    const { isError } = { isError(v) { return N.pile(v) !== undefined; } };
    definir(Error, 'isError', { value: isError, writable: true, enumerable: false, configurable: true });
  }
  // `%ThrowTypeError%`, qui garde `caller`, `arguments` et le `callee` strict.
  {
    const lanceur = (0, () => { throw new TypeError("'caller', 'callee' and 'arguments' are restricted"); });
    Object.freeze(lanceur);
    N.racine('lanceur', lanceur);
    Object.defineProperty(Function.prototype, 'caller', { get: lanceur, set: lanceur, enumerable: false, configurable: true });
    Object.defineProperty(Function.prototype, 'arguments', { get: lanceur, set: lanceur, enumerable: false, configurable: true });
  }
  // `Temporal` : rien n'est évalué tant qu'aucune page n'y touche.
  // Un module chargé à la demande se construit avec l’itérateur de tableau d’origine, même remplacé depuis.
  const tableau = Array.prototype, iter = Symbol.iterator, origine = tableau[iter];
  const intact = f => { const actuel = tableau[iter]; if (actuel === origine) return f(); tableau[iter] = origine; try { return f(); } finally { tableau[iter] = actuel; } };
  {
    let charge;
    const charger = () => charge || (charge = intact(() => N.temporal()(N.fuseau, N.decalage)));
    const poser = (v) => Object.defineProperty(globalThis, 'Temporal', { value: v, writable: true, enumerable: false, configurable: true });
    Object.defineProperty(globalThis, 'Temporal', { configurable: true, enumerable: false,
      get() { const v = charger()[0]; poser(v); return v; }, set(v) { poser(v); } });
    const { toTemporalInstant } = { toTemporalInstant() { return charger()[1].call(this); } };
    Object.defineProperty(Date.prototype, 'toTemporalInstant', { value: toTemporalInstant, writable: true, enumerable: false, configurable: true });
  }
  // `Intl` et méthodes « locales » : code et données lus au premier besoin. Le pont du navigateur
  // les redéfinit avec la langue de la page.
  {
    let charge;
    const module = () => charge || (charge = intact(() => N.isoleJs()({ connu: N.connu, isole: N.isole, partage: N.partage, isoleCompiler: N.isoleCompiler })));
    class ShadowRealm {
      constructor() { module().creer(this); }
      evaluate(sourceText) { return module().evaluate(this, sourceText); }
      importValue(specifier, exportName) { return module().importValue(this, specifier, exportName); }
    }
    marque(ShadowRealm.prototype, 'ShadowRealm');
    Object.defineProperty(ShadowRealm, N.connu(15, 'isole'), { get: () => module().ici });
    Object.defineProperty(globalThis, 'ShadowRealm', { value: ShadowRealm, writable: true, enumerable: false, configurable: true });
  }
  {
    let charge;
    const charger = () => charge || (charge = intact(() => N.intl()({ pendant: N.pendant, tard: N.intlTard, fus: N.intlFus, fusici: N.intlIci }, { langue: () => 'en-US' }, undefined, globalThis)));
    const poser = (v) => Object.defineProperty(globalThis, 'Intl', { value: v, writable: true, enumerable: false, configurable: true });
    Object.defineProperty(globalThis, 'Intl', { configurable: true, enumerable: false, get() { const v = charger().Intl; poser(v); return v; }, set(v) { poser(v); } });
    const mettreLocale = (P, k, f) => Object.defineProperty(P, k, { value: f, writable: true, enumerable: false, configurable: true });
    const nombre = Number.prototype.valueOf, grand = BigInt.prototype.valueOf, instant = Date.prototype.getTime;
    mettreLocale(Number.prototype, 'toLocaleString', { toLocaleString() { const x = nombre.call(this); return charger().nombre(x, arguments[0], arguments[1]); } }.toLocaleString);
    mettreLocale(BigInt.prototype, 'toLocaleString', { toLocaleString() { const x = grand.call(this); return charger().nombre(x, arguments[0], arguments[1]); } }.toLocaleString);
    for (const [k, a, b] of [['toLocaleString', 'any', 'all'], ['toLocaleDateString', 'date', 'date'], ['toLocaleTimeString', 'time', 'time']]) mettreLocale(Date.prototype, k, { [k]() { return charger().date(instant.call(this), arguments[0], arguments[1], a, b); } }[k]);
    const texte = (x) => { if (x === null || x === undefined) throw new TypeError('String.prototype method called on null or undefined'); return `${x}`; };
    mettreLocale(String.prototype, 'localeCompare', { localeCompare(x) { const a = texte(this), b = `${x}`; return charger().comparer(a, b, arguments[1], arguments[2]); } }.localeCompare);
    for (const [k, haut, simple] of [['toLocaleUpperCase', true, String.prototype.toUpperCase], ['toLocaleLowerCase', false, String.prototype.toLowerCase]]) mettreLocale(String.prototype, k, { [k]() { return arguments[0] === undefined ? simple.call(texte(this)) : charger().casse(texte(this), arguments[0], haut); } }[k]);
  }
  for (const C of [Map, Set]) N.nommer(Object.getOwnPropertyDescriptor(C.prototype, 'size').get, 'get size');
  // ---- expressions régulières (les méthodes de `String` font ce travail elles-mêmes tant que rien n'est changé) ----
  {
    const { regexDrapeaux, regexIntacte, estConstructeur } = N;
    const RP = RegExp.prototype, execR = RP.exec, RE = RegExp;
    const { match: natifMatch, replace: natifReplace, search: natifSearch, split: natifSplit } = String.prototype;
    const { apply, getPrototypeOf } = Reflect, FCC = String.fromCharCode, TE = TypeError;
    for (const [n, d] of [['global', 'g'], ['ignoreCase', 'i'], ['multiline', 'm'], ['dotAll', 's'], ['unicode', 'u'], ['sticky', 'y'], ['hasIndices', 'd'], ['unicodeSets', 'v']]) {
      accesseur(RP, n, function () {
        const f = regexDrapeaux(this);
        if (f !== undefined) return f.includes(d);
        if (this === RP) return undefined;
        throw new TE(`RegExp.prototype.${n} getter called on non-RegExp object`);
      });
      N.nommer(Object.getOwnPropertyDescriptor(RP, n).get, 'get ' + n);
    }
    for (const n of ['source', 'flags']) N.nommer(Object.getOwnPropertyDescriptor(RP, n).get, 'get ' + n);
    const executer = (r, s) => {
      const e = r.exec;
      if (typeof e !== 'function') return apply(execR, r, [s]);
      const x = apply(e, r, [s]);
      if (x !== null && typeof x !== 'object' && typeof x !== 'function') throw new TE('RegExp exec method returned something other than an Object or null');
      return x;
    };
    // `AdvanceStringIndex`.
    const avance = (s, i, u) => {
      if (u && i + 1 < s.length) { const c = s.charCodeAt(i); if (c >= 0xd800 && c < 0xdc00) { const d = s.charCodeAt(i + 1); if (d >= 0xdc00 && d < 0xe000) return i + 2; } }
      return i + 1;
    };
    const versLongueur = (v) => { const n = Math.trunc(+v); return n > 0 ? Math.min(n, 9007199254740991) : 0; };
    const vide = (r, s, m, plein) => { if (`${m[0]}` === '') r.lastIndex = avance(s, versLongueur(r.lastIndex), plein); };
    const espece = (o) => {
      const c = o.constructor;
      if (c === undefined) return RE;
      objet(c);
      const s = c[Symbol.species];
      if (s === undefined || s === null) return RE;
      if (!estConstructeur(s)) throw new TE('object.constructor[Symbol.species] is not a constructor');
      return s;
    };
    // `GetSubstitution`.
    const substitution = (trouve, s, pos, captures, noms, modele) => {
      let r = '';
      const n = captures.length, l = modele.length;
      for (let i = 0; i < l;) {
        const c = modele[i];
        if (c !== '$' || i + 1 >= l) { r += c; i++; continue; }
        const d = modele[i + 1];
        if (d === '$') { r += '$'; i += 2; }
        else if (d === '&') { r += trouve; i += 2; }
        else if (d === '`') { r += s.slice(0, pos); i += 2; }
        else if (d === "'") { r += s.slice(Math.min(pos + trouve.length, s.length)); i += 2; }
        else if (d >= '0' && d <= '9') {
          let k = 1, x = +d;
          const e = modele[i + 2];
          if (e !== undefined && e >= '0' && e <= '9') { const y = x * 10 + +e; if (y > 0 && y <= n) { x = y; k = 2; } }
          if (x >= 1 && x <= n) { const g = captures[x - 1]; if (g !== undefined) r += g; }
          else r += modele.slice(i, i + 1 + k);
          i += 1 + k;
        } else if (d === '<') {
          const f = modele.indexOf('>', i + 2);
          if (f < 0 || noms === undefined) { r += '$<'; i += 2; continue; }
          const g = noms[modele.slice(i + 2, f)];
          if (g !== undefined) r += `${g}`;
          i = f + 1;
        } else { r += c; i++; }
      }
      return r;
    };
    mettre(RP, {
      compile(source, drapeaux) {
        if (regexDrapeaux(this) === undefined || getPrototypeOf(this) !== RP) throw new TE('RegExp.prototype.compile called on incompatible receiver');
        if (regexDrapeaux(source) !== undefined && drapeaux !== undefined) throw new TE('Cannot supply flags when constructing one RegExp from another');
        N.regexRefaire(this, source, drapeaux);
        this.lastIndex = 0;
        return this;
      },
      [Symbol.match](chaine) {
        const rx = objet(this), s = `${chaine}`;
        if (regexIntacte(rx)) return apply(natifMatch, s, [rx]);
        const f = `${rx.flags}`;
        if (!f.includes('g')) return executer(rx, s);
        const plein = f.includes('u') || f.includes('v');
        rx.lastIndex = 0;
        const l = [];
        for (;;) {
          const m = executer(rx, s);
          if (m === null) return l.length === 0 ? null : l;
          const t = `${m[0]}`;
          l.push(t);
          if (t === '') rx.lastIndex = avance(s, versLongueur(rx.lastIndex), plein);
        }
      },
      [Symbol.replace](chaine, remplacement) {
        const rx = objet(this), s = `${chaine}`, fonction = typeof remplacement === 'function';
        if (regexIntacte(rx)) return apply(natifReplace, s, [rx, remplacement]);
        if (!fonction) remplacement = `${remplacement}`;
        const f = `${rx.flags}`, global = f.includes('g'), plein = f.includes('u') || f.includes('v');
        if (global) rx.lastIndex = 0;
        const trouves = [];
        for (;;) {
          const m = executer(rx, s);
          if (m === null) break;
          trouves.push(m);
          if (!global) break;
          vide(rx, s, m, plein);
        }
        let r = '', suite = 0;
        for (const m of trouves) {
          const nb = Math.max(versLongueur(m.length) - 1, 0), trouve = `${m[0]}`;
          const pos = Math.max(Math.min(Math.trunc(+m.index) || 0, s.length), 0), captures = [];
          for (let i = 1; i <= nb; i++) { const c = m[i]; captures.push(c === undefined ? c : `${c}`); }
          let noms = m.groups, t;
          if (fonction) {
            const a = [trouve, ...captures, pos, s];
            if (noms !== undefined) a.push(noms);
            t = `${apply(remplacement, undefined, a)}`;
          } else {
            if (noms !== undefined) { if (noms === null) throw new TE('Cannot convert null to object'); noms = Object(noms); }
            t = substitution(trouve, s, pos, captures, noms, remplacement);
          }
          if (pos >= suite) { r += s.slice(suite, pos) + t; suite = pos + trouve.length; }
        }
        return suite >= s.length ? r : r + s.slice(suite);
      },
      [Symbol.search](chaine) {
        const rx = objet(this), s = `${chaine}`;
        if (regexIntacte(rx)) return apply(natifSearch, s, [rx]);
        const avant = rx.lastIndex;
        if (!Object.is(avant, 0)) rx.lastIndex = 0;
        const m = executer(rx, s);
        if (!Object.is(rx.lastIndex, avant)) rx.lastIndex = avant;
        return m === null ? -1 : m.index;
      },
      [Symbol.split](chaine, limite) {
        const rx = objet(this), s = `${chaine}`;
        // Une limite à convertir pourrait recompiler l'expression : le coupeur doit être bâti avant.
        if (regexIntacte(rx) && RE[Symbol.species] === RE && (limite === undefined || typeof limite === 'number')) return apply(natifSplit, s, [rx, limite]);
        const C = espece(rx), f = `${rx.flags}`, plein = f.includes('u') || f.includes('v');
        const coupeur = new C(rx, f.includes('y') ? f : f + 'y');
        const l = [], max = limite === undefined ? 4294967295 : limite >>> 0, n = s.length;
        if (max === 0) return l;
        if (n === 0) { if (executer(coupeur, s) === null) l.push(s); return l; }
        let p = 0, q = 0;
        while (q < n) {
          coupeur.lastIndex = q;
          const m = executer(coupeur, s);
          if (m === null) { q = avance(s, q, plein); continue; }
          const e = Math.min(versLongueur(coupeur.lastIndex), n);
          if (e === p) { q = avance(s, q, plein); continue; }
          l.push(s.slice(p, q));
          if (l.length === max) return l;
          p = e;
          const nb = Math.max(versLongueur(m.length) - 1, 0);
          for (let i = 1; i <= nb; i++) { l.push(m[i]); if (l.length === max) return l; }
          q = p;
        }
        l.push(s.slice(p));
        return l;
      },
      [Symbol.matchAll](chaine) {
        const rx = objet(this), s = `${chaine}`, C = espece(rx), f = `${rx.flags}`;
        const copie = new C(rx, f);
        copie.lastIndex = versLongueur(rx.lastIndex);
        const it = Object.create(pReg);
        etats.set(it, { r: copie, s, global: f.includes('g'), plein: f.includes('u') || f.includes('v'), fini: false });
        return it;
      },
    });
    const etats = new WeakMap(), { get } = WeakMap.prototype;
    Object.defineProperty(pReg, 'next', { value: { next() {
      const e = apply(get, etats, [this]);
      if (e === undefined) throw new TE('%RegExpStringIterator%.prototype.next called on incompatible receiver');
      if (e.fini) return { value: undefined, done: true };
      const m = executer(e.r, e.s);
      if (m === null) { e.fini = true; return { value: undefined, done: true }; }
      if (e.global) vide(e.r, e.s, m, e.plein); else e.fini = true;
      return { value: m, done: false };
    } }.next, writable: true, configurable: true });
    mettre(String.prototype, { matchAll(regexp) {
      if (this === undefined || this === null) throw new TE('String.prototype.matchAll called on null or undefined');
      if (regexp !== undefined && regexp !== null && (typeof regexp === 'object' || typeof regexp === 'function')) {
        const m = regexp[Symbol.match];
        if (m !== undefined ? m : regexDrapeaux(regexp) !== undefined) {
          const f = regexp.flags;
          if (f === undefined || f === null || !`${f}`.includes('g')) throw new TE('String.prototype.matchAll called with a non-global RegExp argument');
        }
        const a = regexp[Symbol.matchAll];
        if (a !== undefined && a !== null) return apply(a, regexp, [this]);
      }
      const s = `${this}`, rx = new RE(regexp, 'g');
      return rx[Symbol.matchAll](s);
    } });
    const hex = (c, n) => c.toString(16).padStart(n, '0');
    // Annexe B : ce que la dernière recherche réussie a laissé (`RegExp.$1`…).
    {
      const garde = function () { if (this !== RE) throw new TE('RegExp legacy static accessor called on incompatible receiver'); };
      const poser = (nom, alias, k) => {
        const g = function () { apply(garde, this, []); return N.regexDerniere(k); };
        const p = k === -5 ? function (v) { apply(garde, this, []); N.regexEntree(`${v}`); } : undefined;
        N.nommer(g, 'get ' + nom);
        if (p !== undefined) N.nommer(p, 'set ' + nom);
        Object.defineProperty(RE, nom, { get: g, set: p, configurable: true });
        if (alias !== '') Object.defineProperty(RE, alias, { get: g, set: p, configurable: true });
      };
      poser('input', '$_', -5);
      poser('lastMatch', '$&', 0);
      poser('lastParen', '$+', -2);
      poser('leftContext', '$`', -3);
      poser('rightContext', "$'", -4);
      for (let i = 1; i <= 9; i++) poser('$' + i, '', i);
    }
    mettre(RE, { escape(s) {
      if (typeof s !== 'string') throw new TE('RegExp.escape requires a string');
      let r = '';
      for (let i = 0; i < s.length; i++) {
        const x = s[i], c = s.charCodeAt(i);
        if (r === '' && /[0-9A-Za-z]/.test(x)) r += '\\x' + hex(c, 2);
        else if ('^$\\.*+?()[]{}|/'.includes(x)) r += '\\' + x;
        else if (c >= 9 && c <= 13) r += '\\' + 'tnvfr'[c - 9];
        else if (c >= 0xd800 && c < 0xdc00 && i + 1 < s.length && s.charCodeAt(i + 1) >= 0xdc00 && s.charCodeAt(i + 1) < 0xe000) r += x + s[++i];
        else if (",-=<>#&!%:;@~'`\"".includes(x) || /\s/.test(x) || c >= 0xd800 && c < 0xe000) r += c <= 0xff ? '\\x' + hex(c, 2) : '\\u' + hex(c, 4);
        else r += x;
      }
      return r;
    } });
    N.regexFiger();
  }
  const tailleEnsemble = Object.getOwnPropertyDescriptor(Set.prototype, 'size').get;
  const Ensemble = Set, ajouterE = Set.prototype.add, aE = Set.prototype.has, oterE = Set.prototype.delete, valeursE = Set.prototype.values, suiteE = pSet.next;
  const taillDe = (o) => appliquer(tailleEnsemble, o, []);
  const fiche = (other) => {
    if (!estObj(other)) throw new TypeError('argument is not an object');
    const brute = +other.size;
    if (brute !== brute) throw new TypeError('size is NaN');
    const taille = Math.trunc(brute) + 0;
    if (taille < 0) throw new RangeError('size is negative');
    const has = other.has;
    if (typeof has !== 'function') throw new TypeError('has is not a function');
    const keys = other.keys;
    if (typeof keys !== 'function') throw new TypeError('keys is not a function');
    return { o: other, taille, has, keys };
  };
  const contient = (f, v) => !!appliquer(f.has, f.o, [v]);
  // Parcourt les clés de l'autre ; `chaque` rend vrai pour arrêter (l'itérateur est alors fermé).
  const cles = (f, chaque) => {
    const it = appliquer(f.keys, f.o, []);
    if (!estObj(it)) throw new TypeError('keys() did not return an object');
    const suite = it.next;
    if (typeof suite !== 'function') throw new TypeError('next is not a function');
    for (;;) {
      const r = appliquer(suite, it, []);
      if (!estObj(r)) throw new TypeError('Iterator result is not an object');
      if (r.done) return true;
      if (chaque(r.value)) { fermer(it); return false; }
    }
  };
  // Parcourt soi-même, ajouts en cours de route compris.
  const miens = (o, chaque) => { const it = appliquer(valeursE, o, []); for (;;) { const r = appliquer(suiteE, it, []); if (r.done) return true; if (chaque(r.value)) return false; } };
  const copieE = (o) => { const r = new Ensemble(); miens(o, (v) => { appliquer(ajouterE, r, [v]); }); return r; };
  mettre(Set.prototype, {
    union(other) { taillDe(this); const f = fiche(other); const it = appliquer(f.keys, f.o, []); if (!estObj(it)) throw new TypeError('keys() did not return an object'); const suite = it.next; const r = copieE(this); for (;;) { const x = appliquer(suite, it, []); if (!estObj(x)) throw new TypeError('not an object'); if (x.done) return r; appliquer(ajouterE, r, [x.value]); } },
    intersection(other) {
      const n = taillDe(this), f = fiche(other), r = new Ensemble();
      if (n <= f.taille) miens(this, (v) => { if (contient(f, v) && appliquer(aE, this, [v])) appliquer(ajouterE, r, [v]); });
      else cles(f, (v) => { if (appliquer(aE, this, [v])) appliquer(ajouterE, r, [v]); });
      return r;
    },
    difference(other) {
      const n = taillDe(this), f = fiche(other);
      const it = n <= f.taille ? null : appliquer(f.keys, f.o, []);
      if (it !== null && !estObj(it)) throw new TypeError('keys() did not return an object');
      const suite = it === null ? null : it.next;
      const r = copieE(this);
      if (it === null) miens(r, (v) => { if (contient(f, v)) appliquer(oterE, r, [v]); });
      else for (;;) { const x = appliquer(suite, it, []); if (!estObj(x)) throw new TypeError('not an object'); if (x.done) break; appliquer(oterE, r, [x.value]); }
      return r;
    },
    symmetricDifference(other) {
      taillDe(this);
      const f = fiche(other), it = appliquer(f.keys, f.o, []);
      if (!estObj(it)) throw new TypeError('keys() did not return an object');
      const suite = it.next, r = copieE(this);
      for (;;) {
        const x = appliquer(suite, it, []);
        if (!estObj(x)) throw new TypeError('not an object');
        if (x.done) return r;
        const v = x.value;
        if (appliquer(aE, this, [v])) appliquer(oterE, r, [v]); else appliquer(ajouterE, r, [v]);
      }
    },
    isSubsetOf(other) { const n = taillDe(this), f = fiche(other); if (n > f.taille) return false; return miens(this, (v) => !contient(f, v)); },
    isSupersetOf(other) { const n = taillDe(this), f = fiche(other); if (n < f.taille) return false; return cles(f, (v) => !appliquer(aE, this, [v])); },
    isDisjointFrom(other) {
      const n = taillDe(this), f = fiche(other);
      return n <= f.taille ? miens(this, (v) => contient(f, v)) : cles(f, (v) => appliquer(aE, this, [v]));
    },
  });

  // ---- ressources jetables ----
  const SuppressedError = function SuppressedError(error, suppressed, message) {
    if (new.target === undefined) return new SuppressedError(error, suppressed, message);
    const o = construireErreur(Error, message === undefined ? [] : [`${message}`], new.target);
    creerPropriete(o, 'error', { __proto__: null, value: error, writable: true, enumerable: false, configurable: true });
    creerPropriete(o, 'suppressed', { __proto__: null, value: suppressed, writable: true, enumerable: false, configurable: true });
    if (new.target !== undefined && Object.getPrototypeOf(o) === N.pendant(new.target, Error.prototype)) Object.setPrototypeOf(o, N.pendant(new.target, SuppressedError.prototype));
    return o;
  };
  const construireErreur = Reflect.construct;
  Object.setPrototypeOf(SuppressedError, Error);
  SuppressedError.prototype = Object.create(Error.prototype, { constructor: { value: SuppressedError, writable: true, configurable: true }, name: { value: 'SuppressedError', writable: true, configurable: true }, message: { value: '', writable: true, configurable: true } });
  Object.defineProperty(SuppressedError, 'prototype', { writable: false });
  const methodeJetable = (v, asynchrone) => {
    if (v === null || v === undefined) return undefined;
    if (!estObj(v)) throw new TypeError('resource is not an object');
    let m = asynchrone ? v[Symbol.asyncDispose] : undefined, attendu = false;
    if (m === undefined || m === null) { m = v[Symbol.dispose]; attendu = asynchrone; }
    if (typeof m !== 'function') throw new TypeError('resource is not disposable');
    // Une libération synchrone employée en asynchrone : son résultat n'est pas attendu.
    if (attendu) { const f = m; return async function () { appliquer(f, this, []); }; }
    return m;
  };
  const supprimer = (erreur, avant) => avant === ABS ? erreur : new SuppressedError(erreur, avant);
  // `using` : `l` empile [valeur, méthode, attend] ; `etape` rend ce qu'il faut attendre, ou l'état à la fin.
  const noterErreur = (e, x) => { e.erreur = supprimer(x, e.erreur); };
  N.racine('ressources', {
    neuf: () => ({ __proto__: null, l: [], erreur: ABS, besoin: false, fait: false }),
    ajouter(e, v, attend) {
      if (v === null || v === undefined) { if (attend) appliquer(ajouter, e.l, [[undefined, undefined, true]]); }
      else appliquer(ajouter, e.l, [[v, methodeJetable(v, attend), attend]]);
      return v;
    },
    // Le `return()` d'un générateur n'est pas une erreur.
    noter(e, x) { if (!N.estRetour(x)) noterErreur(e, x); },
    finir(e) {
      const l = e.l;
      for (let i = l.length - 1; i >= 0; i--) { try { appliquer(l[i][1], l[i][0], []); } catch (x) { noterErreur(e, x); } }
      if (e.erreur !== ABS) throw e.erreur;
    },
    etape(e) {
      const l = e.l;
      while (l.length) {
        const r = l[l.length - 1], v = r[0], m = r[1], attend = r[2];
        if (!attend && e.besoin && !e.fait) { e.besoin = false; return undefined; }
        l.length--;
        if (m === undefined) { e.besoin = true; continue; }
        try {
          const r = appliquer(m, v, []);
          if (attend) { e.fait = true; return r; }
        } catch (x) { noterErreur(e, x); }
      }
      if (e.besoin && !e.fait) { e.besoin = false; return undefined; }
      return e;
    },
    conclure(e) { if (e.erreur !== ABS) throw e.erreur; },
  });
  const pile = (nom, asynchrone) => {
    const C = class {
      #l = []; #finie = false; #genre = nom;
      constructor() { repli(this, C, new.target); }
      static etat(o) { if (!estObj(o) || !(#l in o) || o.#genre !== nom) throw new TypeError(`not a ${nom}`); return o; }
      static ouverte(o) { etat(o); if (o.#finie) throw new ReferenceError(`${nom} is already disposed`); return o; }
      static finie(o) { return etat(o).#finie; }
      static empiler(o, v, m) { appliquer(ajouter, o.#l, [[v, m]]); }
      static vider(o) { etat(o).#finie = true; const l = o.#l; o.#l = []; return l; }
    };
    const { etat, ouverte, finie, empiler, vider } = C;
    delete C.etat; delete C.ouverte; delete C.finie; delete C.empiler; delete C.vider;
    Object.defineProperty(C, 'name', { value: nom });
    mettre(C.prototype, {
      use(value) {
        ouverte(this);
        if (value !== null && value !== undefined) empiler(this, value, methodeJetable(value, asynchrone));
        else if (asynchrone) empiler(this, undefined, undefined);
        return value;
      },
      adopt(value, onDispose) { ouverte(this); if (typeof onDispose !== 'function') throw new TypeError('onDispose is not a function'); empiler(this, undefined, () => appliquer(onDispose, undefined, [value])); return value; },
      defer(onDispose) { ouverte(this); if (typeof onDispose !== 'function') throw new TypeError('onDispose is not a function'); empiler(this, undefined, onDispose); },
      move() { ouverte(this); const n = new C(); for (const [v, m] of vider(this)) empiler(n, v, m); return n; },
    });
    accesseur(C.prototype, 'disposed', Object.getOwnPropertyDescriptor({ get disposed() { return finie(this); } }, 'disposed').get);
    marque(C.prototype, nom);
    return [C, vider, finie];
  };
  const [DisposableStack, viderD, finieD] = pile('DisposableStack', false);
  mettre(DisposableStack.prototype, {
    dispose() {
      if (finieD(this)) return;
      const l = viderD(this);
      let erreur = ABS;
      for (let i = l.length - 1; i >= 0; i--) { const [v, m] = l[i]; try { if (m !== undefined) appliquer(m, v, []); } catch (e) { erreur = supprimer(e, erreur); } }
      if (erreur !== ABS) throw erreur;
    },
  });
  Object.defineProperty(DisposableStack.prototype, Symbol.dispose, { value: DisposableStack.prototype.dispose, writable: true, configurable: true });
  const [AsyncDisposableStack, viderA, finieA] = pile('AsyncDisposableStack', true);
  mettre(AsyncDisposableStack.prototype, {
    async disposeAsync() {
      if (finieA(this)) return;
      const l = viderA(this);
      let erreur = ABS, aAttendu = false, aVide = false;
      for (let i = l.length - 1; i >= 0; i--) {
        const [v, m] = l[i];
        if (m === undefined) { aVide = true; continue; }
        try { const r = appliquer(m, v, []); aAttendu = true; await r; } catch (e) { erreur = supprimer(e, erreur); }
      }
      if (aVide && !aAttendu) await undefined;
      if (erreur !== ABS) throw erreur;
    },
  });
  Object.defineProperty(AsyncDisposableStack.prototype, Symbol.asyncDispose, { value: AsyncDisposableStack.prototype.disposeAsync, writable: true, configurable: true });

  // ---- promesses ----
  const puis = N.racine('promesse').then;
  // Classe dérivée qui n'appelle pas `super` : `prototype` n'est lu qu'après le contrôle de l'argument.
  const Promise = class Promise extends class {} {
    constructor(f) {
      if (typeof f !== 'function') throw new TypeError(`Promise resolver ${String(f)} is not a function`);
      const voulu = new.target.prototype, t = N.promesse(estObj(voulu) ? voulu : N.pendant(new.target, PP)), p = t[0], r = t[1], j = t[2];
      try { f(r, j); } catch (e) { j(e); }
      return p;
    }
  };
  Object.setPrototypeOf(Promise, Function.prototype);
  const PP = Promise.prototype;
  Object.setPrototypeOf(PP, PO);
  Object.defineProperty(PP, 'then', { value: puis, writable: true, configurable: true });
  N.racine('promesse', PP);
  const capacite = (C) => { if (C === Promise) { const [promise, resolve, reject] = N.promesse(); return { promise, resolve, reject }; } let resolve, reject;
    const promise = new C((a, b) => { if (resolve !== undefined || reject !== undefined) throw new TypeError('Promise executor has already been invoked'); resolve = a; reject = b; });
    if (typeof resolve !== 'function' || typeof reject !== 'function') throw new TypeError('Promise resolve or reject function is not callable');
    return { promise, resolve, reject };
  };
  const adopter = (C, v) => { if (N.estPromesse(v) && v.constructor === C) return v; if (C === Promise && !N.estPromesse(v)) return N.de(v); const c = capacite(C); appliquer(c.resolve, undefined, [v]); return c.promise; };
  // Des méthodes, et non des fonctions : ni constructibles, ni anonymes.
  const collectif = (nom, chaque) => ({ [nom](l) {
    const c = capacite(this), r = []; let reste = 1, i = 0;
    const fini = () => { if (--reste === 0) chaque.fin(c, r); };
    try { const res = fonction(this.resolve); for (const v of l) { const k = i++; let vu = false; reste++; r[k] = undefined; const une = (f) => (x) => { if (vu) return; vu = true; f(r, k, x); fini(); }; res.call(this, v).then(chaque.oui ? une(chaque.oui) : c.resolve, chaque.non ? une(chaque.non) : c.reject); } fini(); } catch (e) { c.reject(e); }
    return c.promise;
  } })[nom];
  // `Promise.allKeyed` : comme `all`, sur les propriétés énumérables d'un objet.
  const parCle = (nom, chaque) => {
    const m = ({ [nom](o) {
      const c = capacite(this), noms = [], r = []; let reste = 1;
      const fini = () => {
        if (--reste !== 0) return;
        const res = Object.create(null);
        for (let i = 0; i < noms.length; i++) Object.defineProperty(res, noms[i], { value: r[i], writable: true, enumerable: true, configurable: true });
        chaque.fin(c, res);
      };
      try {
        const res = fonction(this.resolve);
        if (o === null || (typeof o !== 'object' && typeof o !== 'function')) throw new TypeError('Promise.allKeyed: not an object');
        for (const k of Reflect.ownKeys(o)) {
          const d = Reflect.getOwnPropertyDescriptor(o, k);
          if (d === undefined || !d.enumerable) continue;
          const i = noms.length; let vu = false;
          noms.push(k); r.push(undefined);
          const v = o[k];
          reste++;
          const une = (f) => (x) => { if (vu) return; vu = true; r[i] = f(x); fini(); };
          res.call(this, v).then(une(chaque.oui), chaque.non ? une(chaque.non) : c.reject);
        }
        fini();
      } catch (e) { c.reject(e); }
      return c.promise;
    } })[nom];
    return m;
  };
  const especeDePromesse = (C) => {
    if (C === undefined) return Promise;
    if (C === null || typeof C !== 'object' && typeof C !== 'function') throw new TypeError('constructor is not an object');
    const S = C[Symbol.species];
    if (S === undefined || S === null) return Promise;
    if (!estConstructeur(S)) throw new TypeError('species is not a constructor');
    return S;
  };
  N.racine('Promise', Promise);
  N.racine('puisEspece', (p, oui, non, constructeur) => {
    const C = especeDePromesse(constructeur);
    if (C === Promise) return N.puisNu(p, oui, non);
    const c = capacite(C);
    const suite = (f, defaut) => (v) => {
      let r;
      if (typeof f !== 'function') return defaut(v);
      try { r = f(v); } catch (e) { return appliquer(c.reject, undefined, [e]); }
      appliquer(c.resolve, undefined, [r]);
    };
    N.puisNu(p, suite(oui, (v) => appliquer(c.resolve, undefined, [v])), suite(non, (e) => appliquer(c.reject, undefined, [e])));
    return c.promise;
  });
  mettre(PP, {
    constructor: Promise,
    catch(f) { return this.then(undefined, f); },
    finally(f) { objet(this); const C = especeDePromesse(this.constructor); if (typeof f !== 'function') return this.then(f, f); return this.then((v) => adopter(C, f()).then(() => v), (e) => adopter(C, f()).then(() => { throw e; })); },
  });
  marque(PP, 'Promise');
  mettre(Promise, {
    resolve(v) { return adopter(objet(this), v); },
    reject(e) { const c = capacite(this); appliquer(c.reject, undefined, [e]); return c.promise; },
    withResolvers() { return capacite(this); },
    try(f, ...a) {
      objet(this);
      let v;
      try { v = f(...a); } catch (e) { const c = capacite(this); appliquer(c.reject, undefined, [e]); return c.promise; }
      return adopter(this, v);
    },
    all: collectif('all', { oui: (r, k, v) => { r[k] = v; }, fin: (c, r) => c.resolve(r) }),
    allSettled: collectif('allSettled', { oui: (r, k, value) => { r[k] = { status: 'fulfilled', value }; }, non: (r, k, reason) => { r[k] = { status: 'rejected', reason }; }, fin: (c, r) => c.resolve(r) }),
    any: collectif('any', { non: (r, k, e) => { r[k] = e; }, fin: (c, r) => c.reject(new Agrege(r, 'All promises were rejected')) }),
    allKeyed: parCle('allKeyed', { oui: (v) => v, fin: (c, r) => c.resolve(r) }),
    allSettledKeyed: parCle('allSettledKeyed', { oui: (value) => ({ status: 'fulfilled', value }), non: (reason) => ({ status: 'rejected', reason }), fin: (c, r) => c.resolve(r) }),
    race(l) { const c = capacite(this); try { const res = fonction(this.resolve); for (const v of l) appliquer(res, this, [v]).then(c.resolve, c.reject); } catch (e) { c.reject(e); } return c.promise; },
  });

  Object.defineProperty(Promise, Symbol.species, { get: Object.getOwnPropertyDescriptor({ get [Symbol.species]() { return this; } }, Symbol.species).get, configurable: true });

  // ---- générateurs asynchrones : un générateur ordinaire dont `await` cède { attendre } ----
  const PA = {}, ATT = '\u0001attendre', gen = PG.next, leve = PG.throw, rend = PG.return;
  mettre(PA, { [A]() { return this; } });
  mettre(PA, { async [Symbol.asyncDispose]() { const r = this.return; if (r !== undefined && r !== null) await Reflect.apply(r, this, []); } });
  const FA = Object.create(PA);
  marque(FA, 'AsyncGenerator');
  const etats = new WeakMap();
  const avancer = (e) => {
    const x = e.file[0], f = x[0], v = x[1], c = x[2];
    const pas = (f, v) => {
      let r;
      try { r = f.call(e.g, v); } catch (x) { return fin(() => c.reject(x)); }
      if (!r.done && r.value !== null && typeof r.value === 'object' && ATT in r.value) return N.de(r.value[ATT]).then((v) => pas(gen, v), (x) => pas(leve, x));
      if (r.done) return fin(() => c.resolve(r));
      // `yield p` attend p avant de le rendre.
      N.de(r.value).then((value) => fin(() => c.resolve({ value, done: false })), (x) => pas(leve, x));
    };
    const fin = (g) => { g(); e.file.shift(); if (e.file.length) avancer(e); };
    // La promesse d'une valeur rendue peut échouer dès sa mise en place (`constructor` qui lève).
    if (f !== rend) return pas(f, v);
    let attendu;
    try { attendu = adopter(Promise, v); } catch (x) { return pas(leve, x); }
    attendu.then((v) => pas(rend, v), (x) => pas(leve, x));
  };
  const demander = (f) => function (v) { const e = etats.get(this), c = capacite(Promise); if (!e) { c.reject(new TypeError('not an async generator')); return c.promise; } e.file.push([f, v, c]); if (e.file.length === 1) avancer(e); return c.promise; };
  {
    const n = demander(gen), t = demander(leve), r = demander(rend);
    mettre(FA, { next(v) { return appliquer(n, this, [v]); }, throw(v) { return appliquer(t, this, [v]); }, return(v) { return appliquer(r, this, [v]); } });
  }
  N.racine('agenproto', FA);
  // L'objet rendu a le prototype que la fonction avait à l'appel.
  N.racine('agen', (g) => { const o = Object.create(Object.getPrototypeOf(g)); etats.set(o, { g, file: [] }); return o; });

  // ---- constructeurs de fonctions asynchrones et génératrices ----
  const evaluer = eval;
  const sorte = (nom, mot, racine, propre) => {
    const F = { [nom]: function (...a) {
      const corps = a.length ? a.pop() : '', f = evaluer(`(${mot} anonymous(${a.join(',')}\n) {\n${corps}\n})`), nt = new.target;
      // Sous-classe, ou `Reflect.construct` avec un autre `new.target`.
      if (nt !== undefined && nt !== F) { const p = nt.prototype; Object.setPrototypeOf(f, estObj(p) ? p : N.pendant(nt, P)); }
      return f;
    } }[nom];
    const P = Object.create(Function.prototype);
    Object.defineProperty(F, 'prototype', { value: P, writable: false });
    Object.defineProperty(F, 'length', { value: 1, configurable: true });
    Object.defineProperty(P, 'constructor', { value: F, configurable: true });
    if (propre) { Object.defineProperty(P, 'prototype', { value: propre, configurable: true }); Object.defineProperty(propre, 'constructor', { value: P, configurable: true }); }
    marque(P, nom);
    Object.setPrototypeOf(F, Function);
    N.racine(racine, P);
  };
  sorte('GeneratorFunction', 'function*', 'genfn', PG);
  sorte('AsyncFunction', 'async function', 'asyncfn');
  sorte('AsyncGeneratorFunction', 'async function*', 'agenfn', FA);

  // ---- tampons, tableaux typés, DataView ----
  // Les octets et l'accès aux éléments sont natifs ; ici, les vérifications et l'ordre qu'impose la norme.
  const { tamponInit, tamponInfo, tamponTailler, tamponDetacher, tamponCeder, tamponCopier, vue, vueInfo, lireOct, ecrireOct } = N;
  const creer = Object.create, definirProp = Object.defineProperty, construire = Reflect.construct;
  const tronquer = Math.trunc, plusPetit = Math.min, plusGrand = Math.max, arrondirBas = Math.floor;
  const enBig = BigInt.asIntN, texte = String, estObjet = (o) => o !== null && (typeof o === 'object' || typeof o === 'function');
  const trierListe = PT.sort, joindre = PT.join, inverser = PT.reverse;
  const DETACHE = 1, PARTAGE = 2, IMMUABLE = 4;
  const chercherListe = PT.indexOf, retirerListe = PT.splice, enFile = global.queueMicrotask;
  const entierOuInfini = (v) => { v = +v; return v !== v ? 0 : tronquer(v) + 0; };
  const indexe = (v) => { if (v === undefined) return 0; const n = entierOuInfini(v); if (n < 0 || n > 9007199254740991) throw new RangeError('Invalid index'); return n; };
  const relatif = (v, len) => { const n = entierOuInfini(v); return n < 0 ? plusGrand(len + n, 0) : plusPetit(n, len); };
  const especeDe = (o, defaut) => {
    const C = o.constructor;
    if (C === undefined) return defaut;
    if (!estObjet(C)) throw new TypeError('constructor is not an object');
    const S = C[Symbol.species];
    if (S === undefined || S === null) return defaut;
    if (estConstructeur(S)) return S;
    throw new TypeError('Species is not a constructor');
  };
  const getters = (cible, source) => { for (const c of Reflect.ownKeys(source)) { const d = Object.getOwnPropertyDescriptor(source, c); d.enumerable = false; definirProp(cible, c, d); } };
  const espece = (C) => getters(C, { get [Symbol.species]() { return this; } });
  // Un constructeur qui ne crée son objet qu'au moment voulu par la norme (donc sans lire `prototype`
  // d'avance) : c'est une classe dérivée qui n'appelle pas `super`.
  const detacherDeBase = (C) => { Object.setPrototypeOf(C, Function.prototype); Object.setPrototypeOf(C.prototype, PO); return C; };
  class Base {}

  // -- ArrayBuffer et SharedArrayBuffer --
  // Genre du tampon (partagé ou non) exigé par chaque méthode.
  const tampon = (o, partage) => { const d = tamponInfo(o, 2); if (d === undefined || !(d & PARTAGE) !== !partage) throw new TypeError(`Receiver is not ${partage ? 'a Shared' : 'an '}ArrayBuffer`); return d; };
  const attache = (o) => { if (tamponInfo(o, 2) & DETACHE) throw new TypeError('ArrayBuffer is detached'); };
  const taille = (o) => tamponInfo(o, 0);
  const maximum = (options) => { if (!estObjet(options)) return -1; const m = options.maxByteLength; return m === undefined ? -1 : indexe(m); };
  const poserTampon = (nt, defaut, longueur, options, drapeaux) => {
    const n = indexe(longueur), max = maximum(options);
    if (max >= 0 && n > max) throw new RangeError('byteLength exceeds maxByteLength');
    return tamponInit(creer(protoDe(nt, defaut)), n, max, drapeaux);
  };
  class ArrayBuffer extends Base {
    constructor(length) { return poserTampon(new.target, PAB, length, (arguments.length > 1 ? arguments[1] : undefined), 0); }
  }
  detacherDeBase(ArrayBuffer);
  const PAB = ArrayBuffer.prototype;
  mettre(ArrayBuffer, { isView(o) { return vueInfo(o, 0) !== undefined; } });
  espece(ArrayBuffer);
  const neufTampon = (n, max, drapeaux) => { const o = creer(PAB); tamponInit(o, n, max, drapeaux); return o; };
  const copierVers = (source, C, n, debut, fin, immuable) => {
    const cible = new C(n);
    tampon(cible, false);
    if (cible === source) throw new TypeError('species returned the same buffer');
    attache(cible);
    if (tamponInfo(cible, 2) & IMMUABLE) throw new TypeError('ArrayBuffer is immutable');
    if (taille(cible) < n) throw new TypeError('species returned a buffer that is too small');
    attache(source);
    const actuelle = taille(source);
    if (debut < actuelle) tamponCopier(cible, 0, source, debut, plusPetit(fin - debut, actuelle - debut));
    return cible;
  };
  const ceder = (o, longueur, garderMax, immuable) => {
    const d = tampon(o, false);
    const n = longueur === undefined ? taille(o) : indexe(longueur);
    attache(o);
    if (d & IMMUABLE) throw new TypeError('ArrayBuffer is immutable');
    const max = garderMax ? tamponInfo(o, 1) : -1;
    if (max >= 0 && n > max) throw new RangeError('length exceeds maxByteLength');
    return tamponCeder(o, creer(PAB), n, max, immuable ? IMMUABLE : 0);
  };
  getters(PAB, {
    get byteLength() { tampon(this, false); return taille(this); },
    get maxByteLength() { tampon(this, false); const m = tamponInfo(this, 1); return m < 0 || tamponInfo(this, 2) & DETACHE ? taille(this) : m; },
    get resizable() { tampon(this, false); return tamponInfo(this, 1) >= 0; },
    get detached() { return (tampon(this, false) & DETACHE) !== 0; },
    get immutable() { return (tampon(this, false) & IMMUABLE) !== 0; },
  });
  mettre(PAB, {
    resize(n) {
      tampon(this, false);
      if (tamponInfo(this, 1) < 0) throw new TypeError('ArrayBuffer is not resizable');
      n = indexe(n);
      attache(this);
      if (n > tamponInfo(this, 1)) throw new RangeError('length exceeds maxByteLength');
      tamponTailler(this, n);
    },
    slice(start, end) {
      const d = tampon(this, false);
      attache(this);
      const len = taille(this), debut = relatif(start, len), fin = end === undefined ? len : relatif(end, len), n = plusGrand(fin - debut, 0);
      return copierVers(this, especeDe(this, ArrayBuffer), n, debut, fin);
    },
    sliceToImmutable(start, end) {
      tampon(this, false);
      attache(this);
      const len = taille(this), debut = relatif(start, len), fin = end === undefined ? len : relatif(end, len), n = plusGrand(fin - debut, 0);
      attache(this);
      if (taille(this) < fin) throw new RangeError('buffer shrank');
      const o = neufTampon(n, -1, 0);
      tamponCopier(o, 0, this, debut, n);
      return tamponCeder(o, creer(PAB), n, -1, IMMUABLE);
    },
    transfer() { return ceder(this, arguments[0], true); },
    transferToFixedLength() { return ceder(this, arguments[0], false); },
    transferToImmutable() { return ceder(this, arguments[0], false, true); },
  });
  marque(PAB, 'ArrayBuffer');
  class SharedArrayBuffer extends Base {
    constructor(length) { return poserTampon(new.target, PSAB, length, (arguments.length > 1 ? arguments[1] : undefined), PARTAGE); }
  }
  detacherDeBase(SharedArrayBuffer);
  const PSAB = SharedArrayBuffer.prototype;
  espece(SharedArrayBuffer);
  getters(PSAB, {
    get byteLength() { tampon(this, true); return taille(this); },
    get maxByteLength() { tampon(this, true); const m = tamponInfo(this, 1); return m < 0 ? taille(this) : m; },
    get growable() { tampon(this, true); return tamponInfo(this, 1) >= 0; },
  });
  mettre(PSAB, {
    grow(n) {
      tampon(this, true);
      if (tamponInfo(this, 1) < 0) throw new TypeError('SharedArrayBuffer is not growable');
      n = indexe(n);
      if (n > tamponInfo(this, 1) || n < taille(this)) throw new RangeError('Invalid length');
      tamponTailler(this, n);
    },
    slice(start, end) {
      tampon(this, true);
      const len = taille(this), debut = relatif(start, len), fin = end === undefined ? len : relatif(end, len), n = plusGrand(fin - debut, 0);
      const cible = new (especeDe(this, SharedArrayBuffer))(n);
      tampon(cible, true);
      if (cible === this) throw new TypeError('species returned the same buffer');
      if (taille(cible) < n) throw new TypeError('species returned a buffer that is too small');
      tamponCopier(cible, 0, this, debut, n);
      return cible;
    },
  });
  marque(PSAB, 'SharedArrayBuffer');

  // -- tableaux typés --
  const NOMS = ['Int8Array', 'Uint8Array', 'Uint8ClampedArray', 'Int16Array', 'Uint16Array', 'Int32Array', 'Uint32Array', 'Float16Array', 'Float32Array', 'Float64Array', 'BigInt64Array', 'BigUint64Array'];
  const OCTETS = [1, 1, 1, 2, 2, 4, 4, 2, 4, 8, 8, 8];
  const grand = (g) => g >= 10;
  // Longueur d'un tableau typé utilisable : ni détaché, ni hors des limites.
  const valide = (o) => { const g = vueInfo(o, 0); if (g === undefined || g === 12) throw new TypeError('this is not a typed array'); const n = vueInfo(o, 4); if (n < 0) throw new TypeError('TypedArray is detached or out of bounds'); return n; };
  const modifiable = (o) => { const n = valide(o); if (tamponInfo(vueInfo(o, 1), 2) & IMMUABLE) throw new TypeError('buffer is immutable'); return n; };
  const protoDe = (nt, defaut) => { const p = nt.prototype; return estObjet(p) ? p : N.pendant(nt, defaut); };
  const allouer = (proto, g, n) => vue(proto, neufTampon(n * OCTETS[g], -1, 0), 0, n, g);
  const contenu = (v, g) => grand(g) ? enBig(64, v) : +v;
  function TypedArray() { throw new TypeError('Abstract class TypedArray not directly constructable'); }
  const PTA = TypedArray.prototype;
  definirProp(TypedArray, 'prototype', { value: PTA, writable: false });
  const fabriquer = (g, nt, defaut, args) => {
    const [a, b, c] = args, o = OCTETS[g];
    if (!estObjet(a)) {
      const n = indexe(a);
      return allouer(protoDe(nt, defaut), g, n);
    }
    const proto = protoDe(nt, defaut);
    const gs = vueInfo(a, 0);
    if (gs !== undefined && gs !== 12) {
      const n = vueInfo(a, 4);
      if (n < 0) throw new TypeError('TypedArray is out of bounds');
      const t = allouer(proto, g, n);
      if (grand(g) !== grand(gs)) throw new TypeError('Cannot mix BigInt and other types');
      if (g === gs) tamponCopier(vueInfo(t, 1), 0, vueInfo(a, 1), vueInfo(a, 2), n * o);
      else for (let i = 0; i < n; i++) t[i] = a[i];
      return t;
    }
    if (tamponInfo(a, 0) !== undefined) {
      const debut = indexe(b);
      if (debut % o) throw new RangeError(`start offset of ${NOMS[g]} should be a multiple of ${o}`);
      let n = c === undefined ? undefined : indexe(c);
      attache(a);
      const total = taille(a);
      if (n === undefined && tamponInfo(a, 1) >= 0) {
        if (debut > total) throw new RangeError('start offset is outside the bounds of the buffer');
      } else {
        if (n === undefined) {
          if (total % o) throw new RangeError(`byte length of ${NOMS[g]} should be a multiple of ${o}`);
          if (total < debut) throw new RangeError('start offset is outside the bounds of the buffer');
          n = (total - debut) / o;
        } else if (debut + n * o > total) throw new RangeError('Invalid typed array length: ' + n);
      }
      return vue(proto, a, debut, n, g);
    }
    const iter = a[I];
    let l;
    if (iter !== undefined && iter !== null) {
      if (typeof iter !== 'function') throw new TypeError('@@iterator is not callable');
      l = enListe(a, iter);
    } else l = a;
    const n = longueur(l);
    const t = allouer(proto, g, n);
    for (let i = 0; i < n; i++) t[i] = l[i];
    return t;
  };
  const enListe = (a, iter) => {
    const it = appliquer(iter, a, []);
    if (!estObjet(it)) throw new TypeError('iterator is not an object');
    const suite = it.next, l = [];
    for (let k = 0; ; k++) {
      const r = appliquer(suite, it, []);
      if (!estObjet(r)) throw new TypeError('iterator result is not an object');
      if (r.done) return l;
      definirProp(l, k, { value: r.value, writable: true, enumerable: true, configurable: true });
    }
  };
  const types = {}, protos = [];
  NOMS.forEach((nom, g) => {
    const C = { [nom]: class extends TypedArray { constructor() { if (new.target === undefined) throw 0; return fabriquer(g, new.target, protos[g], arguments); } } }[nom];
    protos[g] = C.prototype;
    definirProp(C, 'BYTES_PER_ELEMENT', { value: OCTETS[g] });
    definirProp(C.prototype, 'BYTES_PER_ELEMENT', { value: OCTETS[g] });
    definirProp(C, 'length', { value: 3 });
    types[nom] = C;
  });
  // Nouveau tableau par le constructeur demandé, vérifié.
  const creerTA = (C, args, ecrit) => {
    const t = construire(C, args);
    const n = ecrit === false ? valide(t) : modifiable(t);
    if (args.length === 1 && typeof args[0] === 'number' && n < args[0]) throw new TypeError('TypedArray is too small');
    return t;
  };
  const selonEspece = (o, args, ecrit) => {
    const g = vueInfo(o, 0);
    const t = creerTA(especeDe(o, types[NOMS[g]]), args, ecrit);
    if (grand(vueInfo(t, 0)) !== grand(g)) throw new TypeError('content type mismatch');
    return t;
  };
  const meme = (o, n) => allouer(protos[vueInfo(o, 0)], vueInfo(o, 0), n);
  getters(PTA, {
    get buffer() { const g = vueInfo(this, 0); if (g === undefined || g === 12) throw new TypeError('this is not a typed array'); return vueInfo(this, 1); },
    get byteLength() { const g = vueInfo(this, 0); if (g === undefined || g === 12) throw new TypeError('this is not a typed array'); const n = vueInfo(this, 4); return n < 0 ? 0 : n * OCTETS[g]; },
    get byteOffset() { const g = vueInfo(this, 0); if (g === undefined || g === 12) throw new TypeError('this is not a typed array'); return vueInfo(this, 4) < 0 ? 0 : vueInfo(this, 2); },
    get length() { const g = vueInfo(this, 0); if (g === undefined || g === 12) throw new TypeError('this is not a typed array'); return plusGrand(vueInfo(this, 4), 0); },
    get [T]() { const g = vueInfo(this, 0); return g === undefined || g === 12 ? undefined : NOMS[g]; },
  });
  const trier = (o, n, f) => {
    const l = [];
    for (let i = 0; i < n; i++) l[i] = o[i];
    return appliquer(trierListe, l, [f === undefined ? (a, b) => a < b ? -1 : a > b ? 1 : a !== a ? (b !== b ? 0 : 1) : b !== b ? -1 : a === 0 && b === 0 ? (1 / a < 1 / b ? -1 : 1 / a > 1 / b ? 1 : 0) : 0 : (a, b) => { const v = +f(a, b); return v !== v ? 0 : v; }]);
  };
  const comparateur = (f) => { if (f !== undefined && typeof f !== 'function') throw new TypeError('The comparison function must be either a function or undefined'); };
  mettre(PTA, {
    at(index) { const n = valide(this); let k = entierOuInfini(index); if (k < 0) k += n; return k < 0 || k >= n ? undefined : this[k]; },
    copyWithin(target, start) {
      const n = modifiable(this), g = vueInfo(this, 0), e = (arguments.length > 2 ? arguments[2] : undefined);
      let vers = relatif(target, n), de = relatif(start, n);
      let compte = plusPetit((e === undefined ? n : relatif(e, n)) - de, n - vers);
      if (compte > 0) {
        const actuelle = valide(this);
        compte = plusPetit(compte, actuelle - de, actuelle - vers);
        if (compte > 0) { const b = vueInfo(this, 1), d = vueInfo(this, 2), o = OCTETS[g]; tamponCopier(b, d + vers * o, b, d + de * o, compte * o); }
      }
      return this;
    },
    entries() { valide(this); return iterateur(pTab, 2, this); },
    every(callbackfn) { const n = valide(this), t = (arguments.length > 1 ? arguments[1] : undefined); fonction(callbackfn); for (let i = 0; i < n; i++) if (!appliquer(callbackfn, t, [this[i], i, this])) return false; return true; },
    fill(value) {
      const n = modifiable(this), g = vueInfo(this, 0), s = (arguments.length > 1 ? arguments[1] : undefined), e = (arguments.length > 2 ? arguments[2] : undefined);
      const v = contenu(value, g);
      let k = relatif(s, n);
      let fin = e === undefined ? n : relatif(e, n);
      fin = plusPetit(fin, valide(this));
      for (; k < fin; k++) this[k] = v;
      return this;
    },
    filter(callbackfn) {
      const n = valide(this), t = (arguments.length > 1 ? arguments[1] : undefined), garde = [];
      fonction(callbackfn);
      let c = 0;
      for (let i = 0; i < n; i++) { const v = this[i]; if (appliquer(callbackfn, t, [v, i, this])) definirProp(garde, c++, { value: v, writable: true, enumerable: true, configurable: true }); }
      const r = selonEspece(this, [c]);
      for (let i = 0; i < c; i++) r[i] = garde[i];
      return r;
    },
    find(predicate) { const n = valide(this), t = (arguments.length > 1 ? arguments[1] : undefined); fonction(predicate); for (let i = 0; i < n; i++) { const v = this[i]; if (appliquer(predicate, t, [v, i, this])) return v; } },
    findIndex(predicate) { const n = valide(this), t = (arguments.length > 1 ? arguments[1] : undefined); fonction(predicate); for (let i = 0; i < n; i++) if (appliquer(predicate, t, [this[i], i, this])) return i; return -1; },
    findLast(predicate) { const n = valide(this), t = (arguments.length > 1 ? arguments[1] : undefined); fonction(predicate); for (let i = n - 1; i >= 0; i--) { const v = this[i]; if (appliquer(predicate, t, [v, i, this])) return v; } },
    findLastIndex(predicate) { const n = valide(this), t = (arguments.length > 1 ? arguments[1] : undefined); fonction(predicate); for (let i = n - 1; i >= 0; i--) if (appliquer(predicate, t, [this[i], i, this])) return i; return -1; },
    forEach(callbackfn) { const n = valide(this), t = (arguments.length > 1 ? arguments[1] : undefined); fonction(callbackfn); for (let i = 0; i < n; i++) appliquer(callbackfn, t, [this[i], i, this]); },
    includes(searchElement) {
      const n = valide(this);
      if (n === 0) return false;
      let k = entierOuInfini((arguments.length > 1 ? arguments[1] : undefined));
      if (k === Infinity) return false;
      if (k < 0) k = plusGrand(n + k, 0);
      for (; k < n; k++) { const x = this[k]; if (x === searchElement || x !== x && searchElement !== searchElement) return true; }
      return false;
    },
    indexOf(searchElement) {
      const n = valide(this);
      if (n === 0) return -1;
      let k = entierOuInfini((arguments.length > 1 ? arguments[1] : undefined));
      if (k === Infinity) return -1;
      if (k < 0) k = plusGrand(n + k, 0);
      const actuelle = plusGrand(vueInfo(this, 4), 0);
      for (; k < n && k < actuelle; k++) if (this[k] === searchElement) return k;
      return -1;
    },
    join(separator) {
      const n = valide(this), s = separator === undefined ? ',' : `${separator}`;
      let r = '';
      for (let i = 0; i < n; i++) { if (i) r += s; const v = this[i]; if (v !== undefined) r += v; }
      return r;
    },
    keys() { valide(this); return iterateur(pTab, 1, this); },
    lastIndexOf(searchElement) {
      const n = valide(this);
      if (n === 0) return -1;
      let k = arguments.length > 1 ? entierOuInfini((arguments.length > 1 ? arguments[1] : undefined)) : n - 1;
      if (k === -Infinity) return -1;
      k = k >= 0 ? plusPetit(k, n - 1) : n + k;
      const actuelle = plusGrand(vueInfo(this, 4), 0);
      for (; k >= 0; k--) if (k < actuelle && this[k] === searchElement) return k;
      return -1;
    },
    map(callbackfn) {
      const n = valide(this), t = (arguments.length > 1 ? arguments[1] : undefined);
      fonction(callbackfn);
      const r = selonEspece(this, [n]);
      for (let i = 0; i < n; i++) r[i] = appliquer(callbackfn, t, [this[i], i, this]);
      return r;
    },
    reduce(callbackfn) {
      const n = valide(this);
      fonction(callbackfn);
      let k = 0, acc;
      if (arguments.length > 1) acc = arguments[1];
      else { if (n === 0) throw new TypeError('Reduce of empty array with no initial value'); acc = this[0]; k = 1; }
      for (; k < n; k++) acc = callbackfn(acc, this[k], k, this);
      return acc;
    },
    reduceRight(callbackfn) {
      const n = valide(this);
      fonction(callbackfn);
      let k = n - 1, acc;
      if (arguments.length > 1) acc = arguments[1];
      else { if (n === 0) throw new TypeError('Reduce of empty array with no initial value'); acc = this[k--]; }
      for (; k >= 0; k--) acc = callbackfn(acc, this[k], k, this);
      return acc;
    },
    reverse() {
      const n = modifiable(this);
      for (let i = 0, j = n - 1; i < j; i++, j--) { const x = this[i]; this[i] = this[j]; this[j] = x; }
      return this;
    },
    set(source) {
      const g = vueInfo(this, 0);
      if (g === undefined || g === 12) throw new TypeError('this is not a typed array');
      if (tamponInfo(vueInfo(this, 1), 2) & IMMUABLE) throw new TypeError('buffer is immutable');
      const debut = entierOuInfini((arguments.length > 1 ? arguments[1] : undefined));
      if (debut < 0) throw new RangeError('offset is out of bounds');
      const gs = vueInfo(source, 0);
      if (gs !== undefined && gs !== 12) {
        const n = valide(this), ns = vueInfo(source, 4);
        if (ns < 0) throw new TypeError('source is out of bounds');
        if (ns + debut > n) throw new RangeError('offset is out of bounds');
        if (grand(g) !== grand(gs)) throw new TypeError('Cannot mix BigInt and other types');
        const b = vueInfo(this, 1), bs = vueInfo(source, 1), o = OCTETS[g], d = vueInfo(this, 2) + debut * o, ds = vueInfo(source, 2);
        if (g === gs) tamponCopier(b, d, bs, ds, ns * o);
        else if (b === bs) { const l = []; for (let i = 0; i < ns; i++) l[i] = source[i]; for (let i = 0; i < ns; i++) this[debut + i] = l[i]; }
        else for (let i = 0; i < ns; i++) this[debut + i] = source[i];
        return;
      }
      const n = valide(this);
      if (source === undefined || source === null) throw new TypeError('Cannot convert undefined or null to object');
      const l = typeof source === 'string' ? source : Object(source), ns = longueur(l);
      if (ns + debut > n) throw new RangeError('offset is out of bounds');
      for (let i = 0; i < ns; i++) { const v = contenu(l[i], g); this[debut + i] = v; }
    },
    slice(start, end) {
      const n = valide(this), g = vueInfo(this, 0);
      let k = relatif(start, n), fin = end === undefined ? n : relatif(end, n);
      let compte = plusGrand(fin - k, 0);
      const r = selonEspece(this, [compte]);
      if (compte > 0) {
        fin = plusPetit(fin, valide(this));
        compte = plusGrand(fin - k, 0);
        const gr = vueInfo(r, 0);
        if (gr === g && vueInfo(r, 1) !== vueInfo(this, 1)) {
          const o = OCTETS[g];
          tamponCopier(vueInfo(r, 1), vueInfo(r, 2), vueInfo(this, 1), vueInfo(this, 2) + k * o, plusPetit(compte, vueInfo(r, 4)) * o);
        } else if (gr === g) {
          // Même tampon : la norme copie octet par octet, dans l'ordre, et les plages peuvent se chevaucher.
          const o = OCTETS[g], b = vueInfo(this, 1), de = vueInfo(this, 2) + k * o, vers = vueInfo(r, 2), m = plusPetit(compte, vueInfo(r, 4)) * o;
          for (let i = 0; i < m; i++) ecrireOct(b, vers + i, 1, true, lireOct(b, de + i, 1, true));
        } else for (let i = 0; i < compte; i++, k++) r[i] = this[k];
      }
      return r;
    },
    some(callbackfn) { const n = valide(this), t = (arguments.length > 1 ? arguments[1] : undefined); fonction(callbackfn); for (let i = 0; i < n; i++) if (appliquer(callbackfn, t, [this[i], i, this])) return true; return false; },
    sort(comparefn) {
      comparateur(comparefn);
      const n = modifiable(this), l = trier(this, n, comparefn);
      for (let i = 0; i < n; i++) this[i] = l[i];
      return this;
    },
    subarray(start, end) {
      const g = vueInfo(this, 0);
      if (g === undefined || g === 12) throw new TypeError('this is not a typed array');
      const n = plusGrand(vueInfo(this, 4), 0);
      const k = relatif(start, n);
      const fin = end === undefined ? undefined : relatif(end, n);
      const b = vueInfo(this, 1), debut = vueInfo(this, 2) + k * OCTETS[g];
      const args = vueInfo(this, 3) < 0 && end === undefined ? [b, debut] : [b, debut, plusGrand((fin === undefined ? n : fin) - k, 0)];
      const C = especeDe(this, types[NOMS[g]]);
      const r = construire(C, args);
      valide(r);
      if (grand(vueInfo(r, 0)) !== grand(g)) throw new TypeError('content type mismatch');
      return r;
    },
    toLocaleString() {
      const n = valide(this);
      let r = '';
      for (let i = 0; i < n; i++) { if (i) r += ','; const v = this[i]; if (v !== undefined) r += `${v.toLocaleString()}`; }
      return r;
    },
    toReversed() { const n = valide(this), r = meme(this, n); for (let i = 0; i < n; i++) r[i] = this[n - 1 - i]; return r; },
    toSorted(comparefn) {
      comparateur(comparefn);
      const n = valide(this), r = meme(this, n), l = trier(this, n, comparefn);
      for (let i = 0; i < n; i++) r[i] = l[i];
      return r;
    },
    values() { valide(this); return iterateur(pTab, 0, this); },
    with(index, value) {
      const n = valide(this), g = vueInfo(this, 0);
      let k = entierOuInfini(index);
      if (k < 0) k += n;
      const v = contenu(value, g);
      if (k < 0 || k >= vueInfo(this, 4)) throw new RangeError('Invalid typed array index');
      const r = meme(this, n);
      for (let i = 0; i < n; i++) r[i] = i === k ? v : this[i];
      return r;
    },
  });
  definirProp(PTA, I, { value: PTA.values, writable: true, configurable: true });
  definirProp(PTA, 'toString', { value: PT.toString, writable: true, configurable: true });
  espece(TypedArray);
  mettre(TypedArray, {
    from(source) {
      const C = this, mapfn = (arguments.length > 1 ? arguments[1] : undefined), t = (arguments.length > 2 ? arguments[2] : undefined);
      if (!estConstructeur(C)) throw new TypeError('this is not a constructor');
      if (mapfn !== undefined) fonction(mapfn);
      const iter = source[I];
      let l;
      if (iter !== undefined && iter !== null) {
        if (typeof iter !== 'function') throw new TypeError('@@iterator is not callable');
        l = enListe(source, iter);
      } else {
        if (source === undefined || source === null) throw new TypeError('Cannot convert undefined or null to object');
        l = Object(source);
      }
      const n = longueur(l), r = creerTA(C, [n]);
      for (let k = 0; k < n; k++) r[k] = mapfn === undefined ? l[k] : appliquer(mapfn, t, [l[k], k]);
      return r;
    },
    of() {
      const C = this, n = arguments.length;
      if (!estConstructeur(C)) throw new TypeError('this is not a constructor');
      const r = creerTA(C, [n]);
      for (let k = 0; k < n; k++) r[k] = arguments[k];
      return r;
    },
  });

  // -- Uint8Array en base64 et en hexadécimal --
  const A64 = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/', A64U = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_';
  const indexTexte = String.prototype.indexOf, caractere = String.prototype.charAt;
  const u8 = (o) => { if (vueInfo(o, 0) !== 1) throw new TypeError('this is not a Uint8Array'); };
  const u8Valide = (o) => { u8(o); const n = vueInfo(o, 4); if (n < 0) throw new TypeError('Uint8Array is out of bounds'); return n; };
  const options = (o) => { if (o === undefined) return {}; if (!estObjet(o)) throw new TypeError('options must be an object'); return o; };
  const unDe = (v, liste) => { if (v === undefined) return liste[0]; for (const x of liste) if (v === x) return x; throw new TypeError('invalid option value'); };
  const chaine = (s) => { if (typeof s !== 'string') throw new TypeError('expected a string'); return s; };
  const reglages = (o) => { o = options(o); const alphabet = unDe(o.alphabet, ['base64', 'base64url']); return [alphabet === 'base64' ? A64 : A64U, unDe(o.lastChunkHandling, ['loose', 'strict', 'stop-before-partial'])]; };
  const espaceSaut = (s, i) => { while (i < s.length) { const c = s[i]; if (c !== ' ' && c !== '\t' && c !== '\n' && c !== '\f' && c !== '\r') break; i++; } return i; };
  const octetsDe = (groupe, n, l) => { l[l.length] = groupe >> 16 & 255; if (n > 1) l[l.length] = groupe >> 8 & 255; if (n > 2) l[l.length] = groupe & 255; };
  // Rend [caractères lus, octets, erreur].
  const de64 = (s, alphabet, mode, max) => {
    const l = [];
    let lu = 0, groupe = 0, k = 0, i = 0;
    if (max === 0) return [0, l];
    for (;;) {
      i = espaceSaut(s, i);
      if (i === s.length) {
        if (k > 0) {
          if (mode === 'stop-before-partial') return [lu, l];
          if (mode === 'strict' || k === 1) return [lu, l, 'unterminated base64'];
          octetsDe(groupe << 6 * (4 - k), k - 1, l);
        }
        return [s.length, l];
      }
      let c = s[i++];
      if (c === '=') {
        if (k < 2) return [lu, l, 'unexpected padding'];
        i = espaceSaut(s, i);
        if (k === 2) {
          if (i === s.length) return mode === 'stop-before-partial' ? [lu, l] : [lu, l, 'malformed padding'];
          if (s[i] === '=') i = espaceSaut(s, i + 1);
          else return [lu, l, 'malformed padding'];
        }
        if (i < s.length) return [lu, l, 'unexpected data after padding'];
        if (mode === 'strict' && groupe & (k === 2 ? 15 : 3)) return [lu, l, 'non-zero padding bits'];
        octetsDe(groupe << 6 * (4 - k), k - 1, l);
        return [s.length, l];
      }
      const v = appliquer(indexTexte, alphabet, [c]);
      if (v < 0) return [lu, l, 'invalid character'];
      const reste = max - l.length;
      if (reste === 1 && k === 2 || reste === 2 && k === 3) return [lu, l];
      groupe = groupe * 64 + v;
      if (++k === 4) {
        octetsDe(groupe, 3, l);
        groupe = 0; k = 0; lu = i;
        if (l.length === max) return [lu, l];
      }
    }
  };
  const HEXA = '0123456789abcdef', chiffre = (c) => { const v = appliquer(indexTexte, '0123456789abcdefABCDEF', [c]); return v > 15 ? v - 6 : v; };
  const deHexa = (s, max) => {
    const l = [];
    if (s.length % 2) return [0, l, 'odd length'];
    let lu = 0;
    while (lu < s.length && l.length < max) {
      const a = chiffre(s[lu]), b = chiffre(s[lu + 1]);
      if (a < 0 || b < 0) return [lu, l, 'invalid hex digit'];
      l[l.length] = a * 16 + b; lu += 2;
    }
    return [lu, l];
  };
  const remplir = (t, [lu, l, erreur]) => {
    for (let i = 0; i < l.length; i++) t[i] = l[i];
    if (erreur) throw new SyntaxError(erreur);
    return { read: lu, written: l.length };
  };
  const enTampon = ([, l, erreur]) => { if (erreur) throw new SyntaxError(erreur); const t = allouer(protos[1], 1, l.length); for (let i = 0; i < l.length; i++) t[i] = l[i]; return t; };
  const U8 = types.Uint8Array;
  mettre(U8, {
    fromBase64(string) { chaine(string); const [al, mode] = reglages((arguments.length > 1 ? arguments[1] : undefined)); return enTampon(de64(string, al, mode, Infinity)); },
    fromHex(string) { chaine(string); return enTampon(deHexa(string, Infinity)); },
  });
  mettre(U8.prototype, {
    toBase64() {
      u8(this);
      const o = options(arguments[0]), alphabet = unDe(o.alphabet, ['base64', 'base64url']) === 'base64' ? A64 : A64U, sansBourre = !!o.omitPadding;
      const n = u8Valide(this);
      let r = '';
      for (let i = 0; i < n; i += 3) {
        const v = this[i] << 16 | this[i + 1] << 8 | this[i + 2], reste = n - i;
        r += alphabet[v >> 18] + alphabet[v >> 12 & 63] + (reste > 1 ? alphabet[v >> 6 & 63] : sansBourre ? '' : '=') + (reste > 2 ? alphabet[v & 63] : sansBourre ? '' : '=');
      }
      return r;
    },
    toHex() { u8(this); const n = u8Valide(this); let r = ''; for (let i = 0; i < n; i++) { const v = this[i]; r += HEXA[v >> 4] + HEXA[v & 15]; } return r; },
    setFromBase64(string) {
      u8(this);
      if (tamponInfo(vueInfo(this, 1), 2) & IMMUABLE) throw new TypeError('buffer is immutable');
      chaine(string);
      const [al, mode] = reglages((arguments.length > 1 ? arguments[1] : undefined));
      const n = u8Valide(this);
      return remplir(this, de64(string, al, mode, n));
    },
    setFromHex(string) {
      u8(this);
      if (tamponInfo(vueInfo(this, 1), 2) & IMMUABLE) throw new TypeError('buffer is immutable');
      chaine(string);
      const n = u8Valide(this);
      return remplir(this, deHexa(string, n));
    },
  });

  // -- DataView --
  const estVue = (o) => { if (vueInfo(o, 0) !== 12) throw new TypeError('Receiver is not a DataView'); };
  const bornes = (o) => { estVue(o); const n = vueInfo(o, 4); if (n < 0) throw new TypeError('DataView is detached or out of bounds'); return n; };
  class DataView extends Base {
    constructor(buffer) {
      if (tamponInfo(buffer, 0) === undefined) throw new TypeError('First argument to DataView constructor must be an ArrayBuffer');
      const debut = indexe((arguments.length > 1 ? arguments[1] : undefined));
      attache(buffer);
      let total = taille(buffer);
      if (debut > total) throw new RangeError('Start offset is outside the bounds of the buffer');
      const l = (arguments.length > 2 ? arguments[2] : undefined);
      let n;
      if (l === undefined) n = tamponInfo(buffer, 1) >= 0 ? undefined : total - debut;
      else { n = indexe(l); if (debut + n > total) throw new RangeError('Invalid DataView length'); }
      const proto = protoDe(new.target, DataView.prototype);
      attache(buffer);
      total = taille(buffer);
      if (debut > total || n !== undefined && debut + n > total) throw new RangeError('Invalid DataView length');
      return vue(proto, buffer, debut, n, 12);
    }
  }
  detacherDeBase(DataView);
  const PDV = DataView.prototype;
  getters(PDV, {
    get buffer() { estVue(this); return vueInfo(this, 1); },
    get byteLength() { estVue(this); return plusGrand(vueInfo(this, 4), 0); },
    get byteOffset() { estVue(this); return vueInfo(this, 4) < 0 ? 0 : vueInfo(this, 2); },
  });
  marque(PDV, 'DataView');
  const lire = (o, index, petit, g) => {
    estVue(o);
    const i = indexe(index), le = !!petit, n = bornes(o);
    if (i + OCTETS[g] > n) throw new RangeError('Offset is outside the bounds of the DataView');
    return lireOct(vueInfo(o, 1), vueInfo(o, 2) + i, g, le);
  };
  const ecrire = (o, index, valeur, petit, g) => {
    estVue(o);
    if (tamponInfo(vueInfo(o, 1), 2) & IMMUABLE) throw new TypeError('buffer is immutable');
    const i = indexe(index), v = contenu(valeur, g), le = !!petit, n = bornes(o);
    if (i + OCTETS[g] > n) throw new RangeError('Offset is outside the bounds of the DataView');
    ecrireOct(vueInfo(o, 1), vueInfo(o, 2) + i, g, le, v);
  };
  NOMS.forEach((nom, g) => {
    if (g === 2) return;
    const c = appliquer(String.prototype.slice, nom, [0, -5]), un = OCTETS[g] === 1;
    const l = {
      ['get' + c](byteOffset) { return lire(this, byteOffset, un || (arguments.length > 1 ? arguments[1] : undefined), g); },
      ['set' + c](byteOffset, value) { ecrire(this, byteOffset, value, un || (arguments.length > 2 ? arguments[2] : undefined), g); },
    };
    mettre(PDV, l);
  });

  // -- Atomics --
  const Atomics = {};
  const atomique = (t, attente) => {
    const g = vueInfo(t, 0);
    if (g === undefined || g === 12) throw new TypeError('not a typed array');
    if (vueInfo(t, 4) < 0) throw new TypeError('TypedArray is out of bounds');
    if (attente ? g !== 5 && g !== 10 : g === 2 || g >= 7 && g <= 9) throw new TypeError('invalid typed array for Atomics');
    return g;
  };
  const position = (t, index) => { const n = vueInfo(t, 4), i = indexe(index); if (i >= n) throw new RangeError('Invalid atomic access index'); return i; };
  const entree = (t, index, ecrit) => {
    const g = atomique(t);
    if (ecrit && tamponInfo(vueInfo(t, 1), 2) & IMMUABLE) throw new TypeError('buffer is immutable');
    return [g, position(t, index)];
  };
  const valeur = (v, g) => grand(g) ? enBig(64, v) : entierOuInfini(v);
  const revalider = (t, i) => { const n = vueInfo(t, 4); if (n < 0) throw new TypeError('TypedArray is out of bounds'); if (i >= n) throw new RangeError('out of bounds'); };
  const modifier = (t, index, v, code, op) => {
    const [g, i] = entree(t, index, true), x = valeur(v, g);
    revalider(t, i);
    if (externe(t)) return N.atomique(code, t, i, x);
    const avant = t[i];
    t[i] = op(avant, x);
    return avant;
  };
  // Un tampon confié à d'autres fils : les accès doivent être atomiques (voir `partage.rs`).
  const EXTERNE = 8, externe = (t) => (tamponInfo(vueInfo(t, 1), 2) & EXTERNE) !== 0;
  const asynchrones = new Map();
  // `k` : numéro d'une attente, négatif si elle a expiré.
  const resoudreAttente = (k) => {
    const n = k < 0 ? -k : k, r = appliquer(mapLire, asynchrones, [n]);
    appliquer(mapOter, asynchrones, [n]);
    if (r !== undefined) r(k < 0 ? 'timed-out' : 'ok');
  };
  N.racine('attentes', resoudreAttente);
  const peutAttendre = N.peutAttendre, dormir = N.dormir;
  const attendre = (t, index, value, timeout, asynchrone) => {
    const g = atomique(t, true), b = vueInfo(t, 1), partage = tamponInfo(b, 2) & PARTAGE;
    if (!partage) throw new TypeError('Atomics.wait requires a SharedArrayBuffer');
    const i = position(t, index), v = grand(g) ? enBig(64, value) : value | 0;
    let q = +timeout;
    q = q !== q ? Infinity : plusGrand(q, 0);
    if (!asynchrone && !peutAttendre()) throw new TypeError('Atomics.wait cannot be called in this context');
    // Une attente asynchrone doit pouvoir être réveillée par un fil qui ne recevra le tampon qu'ensuite.
    if (asynchrone) N.externaliser(b);
    if (externe(t)) {
      const r = N.attendreBloc(t, i, v, q, asynchrone);
      if (!asynchrone) return r;
      if (typeof r === 'string') return { async: false, value: r };
      const [p, resoudre] = N.promesse();
      appliquer(mapMettre, asynchrones, [r, resoudre]);
      return { async: true, value: p };
    }
    // Un tampon que nul autre fil ne voit : personne ne réveillera.
    if (t[i] !== v) return 'not-equal';
    dormir(q);
    return 'timed-out';
  };
  mettre(Atomics, {
    add(typedArray, index, value) { return modifier(typedArray, index, value, 0, (a, b) => a + b); },
    and(typedArray, index, value) { return modifier(typedArray, index, value, 1, (a, b) => a & b); },
    compareExchange(typedArray, index, expectedValue, replacementValue) {
      const [g, i] = entree(typedArray, index, true), a = valeur(expectedValue, g), r = valeur(replacementValue, g);
      revalider(typedArray, i);
      if (externe(typedArray)) return N.atomique(2, typedArray, i, a, r);
      const avant = typedArray[i];
      // Comparaison sur les octets : la valeur attendue est d'abord ramenée au type des éléments.
      const t = meme(typedArray, 1);
      t[0] = a;
      if (avant === t[0]) typedArray[i] = r;
      return avant;
    },
    exchange(typedArray, index, value) { return modifier(typedArray, index, value, 3, (a, b) => b); },
    isLockFree(size) { const n = entierOuInfini(size); return n === 1 || n === 2 || n === 4 || n === 8; },
    load(typedArray, index) { const [, i] = entree(typedArray, index, false); revalider(typedArray, i); return externe(typedArray) ? N.atomique(4, typedArray, i) : typedArray[i]; },
    notify(typedArray, index, count) {
      atomique(typedArray, true);
      const i = position(typedArray, index), c = count === undefined ? Infinity : plusGrand(entierOuInfini(count), 0);
      if (!externe(typedArray)) return 0;
      const n = N.notifier(typedArray, i, c);
      for (let k = N.attenteReveillee(); k !== 0; k = N.attenteReveillee()) resoudreAttente(k);
      return n;
    },
    or(typedArray, index, value) { return modifier(typedArray, index, value, 5, (a, b) => a | b); },
    pause() { const n = arguments[0]; if (n !== undefined) { if (typeof n !== 'number' || tronquer(n) !== n) throw new TypeError('iterationNumber must be an integer'); if (n < 0) throw new RangeError('iterationNumber must be positive'); } },
    store(typedArray, index, value) {
      const [g, i] = entree(typedArray, index, true), v = grand(g) ? enBig(64, value) : entierOuInfini(value);
      const rendu = grand(g) ? (typeof value === 'bigint' ? value : BigInt(value)) : v;
      revalider(typedArray, i);
      if (externe(typedArray)) N.atomique(6, typedArray, i, v);
      else typedArray[i] = v;
      return rendu;
    },
    sub(typedArray, index, value) { return modifier(typedArray, index, value, 7, (a, b) => a - b); },
    wait(typedArray, index, value, timeout) { return attendre(typedArray, index, value, timeout, false); },
    waitAsync(typedArray, index, value, timeout) { return attendre(typedArray, index, value, timeout, true); },
    xor(typedArray, index, value) { return modifier(typedArray, index, value, 8, (a, b) => a ^ b); },
  });
  marque(Atomics, 'Atomics');

  mettre(global, { SuppressedError, DisposableStack, AsyncDisposableStack, Iterator, AggregateError: Agrege, WeakMap, WeakSet, WeakRef, FinalizationRegistry, Promise, ArrayBuffer, SharedArrayBuffer, DataView, Atomics, ...types });

  // ---- JSON ----
  {
    const { parse, stringify } = JSON, bruts = new WeakSet(), ajouterBrut = bruts.add, estBrut = bruts.has;
    const cles = Object.keys, estTableau = Array.isArray, memes = Object.is, retirer = Reflect.deleteProperty, creer_ = Reflect.defineProperty;
    const tranche = String.prototype.slice, Table = Map, lireT = Map.prototype.get, mettreT = Map.prototype.set, figer = Object.freeze, sansProto = Object.create;
    // Relit un texte déjà reconnu valide, en gardant la source de chaque valeur.
    const relire = (s) => {
      let i = 0;
      const blancs = () => { while (i < s.length && (s[i] === ' ' || s[i] === '\t' || s[i] === '\n' || s[i] === '\r')) i++; };
      const mot = () => {
        const d = i;
        if (s[i] === '"') { for (i++; s[i] !== '"'; i++) if (s[i] === '\\') i++; i++; }
        else while (i < s.length && s[i] !== ',' && s[i] !== ']' && s[i] !== '}' && s[i] !== ' ' && s[i] !== '\t' && s[i] !== '\n' && s[i] !== '\r') i++;
        return appliquer(tranche, s, [d, i]);
      };
      const valeur = () => {
        blancs();
        if (s[i] === '[') {
          i++;
          const v = [], e = [];
          for (blancs(); s[i] !== ']'; blancs()) { const r = valeur(); creer_(v, v.length, donnee(r.v)); creer_(e, e.length, donnee(r)); blancs(); if (s[i] === ',') i++; }
          i++;
          return { v, e };
        }
        if (s[i] === '{') {
          i++;
          const v = {}, e = new Table();
          for (blancs(); s[i] !== '}'; blancs()) { const c = parse(mot()); blancs(); i++; const r = valeur(); creer_(v, c, donnee(r.v)); appliquer(mettreT, e, [c, r]); blancs(); if (s[i] === ',') i++; }
          i++;
          return { v, e };
        }
        const source = mot();
        return { v: parse(source), source };
      };
      return valeur();
    };
    const donnee = (value) => ({ __proto__: null, value, writable: true, enumerable: true, configurable: true });
    N.racine('revivre', (texte, reviver) => {
      const revoir = (tenant, cle, r) => {
        const v = tenant[cle], contexte = {};
        let dedans;
        // Modifiée depuis l'analyse, une valeur n'a plus de source.
        if (r !== undefined && memes(r.v, v)) {
          if (r.e !== undefined) dedans = r.e;
          else creer_(contexte, 'source', donnee(r.source));
        }
        if (v !== null && typeof v === 'object') {
          const tab = estTableau(v), noms = tab ? undefined : cles(v), n = tab ? longueur(v) : noms.length;
          for (let i = 0; i < n; i++) {
            const c = tab ? '' + i : noms[i];
            const x = revoir(v, c, dedans === undefined ? undefined : tab ? (estTableau(dedans) ? dedans[i] : undefined) : (estTableau(dedans) ? undefined : appliquer(lireT, dedans, [c])));
            if (x === undefined) retirer(v, c);
            else creer_(v, c, donnee(x));
          }
        }
        return appliquer(reviver, tenant, [cle, v, contexte]);
      };
      const r = relire(texte), racine = {};
      creer_(racine, '', donnee(r.v));
      return revoir(racine, '', r);
    });
    mettre(JSON, {
      rawJSON(text) {
        const s = `${text}`, blanc = (c) => c === '\t' || c === '\n' || c === '\r' || c === ' ';
        if (s === '' || blanc(s[0]) || blanc(s[s.length - 1]) || s[0] === '{' || s[0] === '[') throw new SyntaxError('JSON.rawJSON: invalid value');
        parse(s);
        const o = sansProto(null);
        creer_(o, 'rawJSON', donnee(s));
        N.coller(o, s);
        appliquer(ajouterBrut, bruts, [o]);
        return figer(o);
      },
      isRawJSON(v) { return appliquer(estBrut, bruts, [v]); },
    });
  }

  // ---- `length` des fonctions de base, là où celle qui découle de leur écriture n'est pas la bonne ----
  for (const [n, liste] of [
    [0, 'Object.prototype.toString Object.prototype.valueOf Object.prototype.toLocaleString Array.prototype.pop Array.prototype.shift Array.prototype.reverse'],
    [0, 'Array.prototype.flat Number.prototype.valueOf Number.prototype.toLocaleString Boolean.prototype.toString Boolean.prototype.valueOf Symbol'],
    [0, 'Symbol.prototype.toString Symbol.prototype.valueOf Symbol.prototype.description:get String.prototype.toUpperCase String.prototype.toLowerCase'],
    [0, 'String.prototype.toLocaleUpperCase String.prototype.toLocaleLowerCase String.prototype.toString String.prototype.valueOf String.prototype.trim'],
    [0, 'String.prototype.trimStart String.prototype.trimEnd String.prototype.normalize Math.random Date.now RegExp.prototype.toString RegExp.prototype.source:get'],
    [0, 'RegExp.prototype.flags:get Error.prototype.toString Map Map.prototype.clear Map.prototype.size:get Set Set.prototype.clear Set.prototype.size:get WeakMap'],
    [0, 'WeakSet BigInt.prototype.toString BigInt.prototype.valueOf Function.prototype.toString'],
    [1, 'Array.prototype.flatMap Array.prototype.findLast Array.prototype.findLastIndex Date.prototype.setDate Date.prototype.setUTCDate Date.prototype.setMilliseconds'],
    [1, 'Date.prototype.setUTCMilliseconds Date.prototype.toJSON FinalizationRegistry FinalizationRegistry.prototype.unregister'],
    [2, 'Object.is Object.assign Object.create Object.getOwnPropertyDescriptor Object.setPrototypeOf Object.hasOwn Array.prototype.slice Array.prototype.splice'],
    [2, 'Array.prototype.copyWithin Array.prototype.toSpliced Number.parseInt String.prototype.slice String.prototype.split String.prototype.substring'],
    [2, 'String.prototype.substr String.prototype.replace String.prototype.replaceAll Math.max Math.min Math.atan2 Math.pow Math.hypot Math.imul JSON.parse'],
    [2, 'Reflect.construct Reflect.has Reflect.get Reflect.deleteProperty Reflect.setPrototypeOf Reflect.getOwnPropertyDescriptor Date.prototype.setMonth'],
    [2, 'Date.prototype.setUTCMonth Date.prototype.setSeconds Date.prototype.setUTCSeconds RegExp RegExp.prototype.compile Error.captureStackTrace AggregateError'],
    [2, 'Map.prototype.set FinalizationRegistry.prototype.register Promise.prototype.then Proxy'],
    [2, 'BigInt.asIntN BigInt.asUintN Function.prototype.apply'],
    [3, 'Object.defineProperty JSON.stringify Reflect.apply Reflect.set Reflect.defineProperty Date.prototype.setFullYear Date.prototype.setUTCFullYear'],
    [3, 'Date.prototype.setMinutes Date.prototype.setUTCMinutes'],
    [4, 'Date.prototype.setHours Date.prototype.setUTCHours'],
    [7, 'Date Date.UTC'],
  ]) for (const chemin of liste.split(' ')) {
    const [c, acces] = chemin.split(':'), pas = c.split('.'), dernier = pas.pop();
    let o = global;
    for (const p of pas) o = p === '__proto__' ? Object.getPrototypeOf(o) : o[p];
    const f = acces ? Object.getOwnPropertyDescriptor(o, dernier)[acces] : o[dernier];
    Object.defineProperty(f, 'length', { value: n });
  }
})(__interne, globalThis);
