// Partie du langage écrite en JavaScript : ce qui sert rarement, ou qui rappelle beaucoup de JavaScript.
(function (N, global) {
  'use strict';
  const { mettre, accesseur, iterateur, suivant } = N;
  const I = Symbol.iterator, A = Symbol.asyncIterator, T = Symbol.toStringTag;
  const PO = Object.prototype, PT = Array.prototype;
  const marque = (o, n) => Object.defineProperty(o, T, { value: n, configurable: true });
  const fonction = (f) => { if (typeof f !== 'function') throw new TypeError(`${String(f)} is not a function`); return f; };
  const objet = (o) => { if (o === null || typeof o !== 'object' && typeof o !== 'function') throw new TypeError(`${String(o)} is not an object`); return o; };
  const borne = (x, n, d) => { if (x === undefined) return d; x = Math.trunc(x) || 0; return x < 0 ? Math.max(n + x, 0) : Math.min(x, n); };
  const longueur = (o) => { const n = Math.trunc(o.length) || 0; return n > 0 ? Math.min(n, 9007199254740991) : 0; };

  // ---- itérateurs ----
  const PI = {};
  mettre(PI, { [I]() { return this; } });
  const parcours = (nom) => { const p = Object.create(PI); mettre(p, { next() { return suivant(this); } }); marque(p, nom); return p; };
  const pTab = parcours('Array Iterator'), pMap = parcours('Map Iterator'), pSet = parcours('Set Iterator'), pTxt = parcours('String Iterator'), pReg = parcours('RegExp String Iterator');
  mettre(PT, { values() { return iterateur(pTab, 0, this); }, keys() { return iterateur(pTab, 1, this); }, entries() { return iterateur(pTab, 2, this); } });
  mettre(PT, { [I]: PT.values });
  N.racine('tableau', PT.values);
  mettre(Map.prototype, { entries() { return iterateur(pMap, 3, this); }, keys() { return iterateur(pMap, 4, this); }, values() { return iterateur(pMap, 5, this); } });
  mettre(Map.prototype, { [I]: Map.prototype.entries });
  N.racine('map', Map.prototype.entries);
  mettre(Set.prototype, { entries() { return iterateur(pSet, 7, this); }, values() { return iterateur(pSet, 4, this); } });
  mettre(Set.prototype, { [I]: Set.prototype.values, keys: Set.prototype.values });
  N.racine('set', Set.prototype.values);
  mettre(String.prototype, { [I]() { return iterateur(pTxt, 6, this); } });
  marque(BigInt.prototype, 'BigInt');
  const unBig = BigInt.prototype.valueOf;
  mettre(BigInt.prototype, { toLocaleString() { return String(unBig.call(this)).replace(/\B(?=(\d{3})+$)/g, ' '); } });
  marque(Map.prototype, 'Map'); marque(Set.prototype, 'Set'); marque(Math, 'Math'); marque(JSON, 'JSON'); marque(Reflect, 'Reflect'); marque(Symbol.prototype, 'Symbol');
  const tous = String.prototype.matchAll;
  mettre(String.prototype, { matchAll(r) { return iterateur(pReg, 0, tous.call(this, r)); } });

  function Iterator() { if (!new.target || new.target === Iterator) throw new TypeError('Abstract class Iterator not directly constructable'); }
  Object.defineProperty(Iterator, 'prototype', { value: PI });
  mettre(PI, {
    constructor: Iterator,
    *map(f) { let i = 0; for (const v of this) yield f(v, i++); },
    *filter(f) { let i = 0; for (const v of this) if (f(v, i++)) yield v; },
    *take(n) { if (n > 0) for (const v of this) { yield v; if (--n <= 0) return; } },
    *drop(n) { for (const v of this) if (n > 0) n--; else yield v; },
    *flatMap(f) { let i = 0; for (const v of this) yield* f(v, i++); },
    reduce(f, ...r) { let i = 0, a = r[0], vu = r.length > 0; for (const v of this) { a = vu ? f(a, v, i) : v; vu = true; i++; } if (!vu) throw new TypeError('Reduce of empty iterator with no initial value'); return a; },
    toArray() { return [...this]; },
    forEach(f) { let i = 0; for (const v of this) f(v, i++); },
    some(f) { let i = 0; for (const v of this) if (f(v, i++)) return true; return false; },
    every(f) { let i = 0; for (const v of this) if (!f(v, i++)) return false; return true; },
    find(f) { let i = 0; for (const v of this) if (f(v, i++)) return v; },
  });
  mettre(Iterator, { from(o) { const f = o[I]; const it = f ? f.call(o) : o; return it instanceof Iterator ? it : (function* () { for (;;) { const r = it.next(); if (r.done) return r.value; yield r.value; } })(); } });
  const PG = N.racine('gen');
  Object.setPrototypeOf(PG, PI);
  marque(PG, 'Generator');

  // ---- tableaux ----
  const aplatir = (r, o, d) => { for (let i = 0, n = longueur(o); i < n; i++) if (i in o) { const v = o[i]; if (d > 0 && Array.isArray(v)) aplatir(r, v, d - 1); else r.push(v); } return r; };
  mettre(PT, {
    at(i) { i = Math.trunc(i) || 0; return this[i < 0 ? longueur(this) + i : i]; },
    flat(d) { return aplatir([], this, d === undefined ? 1 : Math.trunc(d) || 0); },
    flatMap(f, t) { const r = []; for (let i = 0, n = longueur(this); i < n; i++) if (i in this) { const v = f.call(t, this[i], i, this); if (Array.isArray(v)) aplatir(r, v, 0); else r.push(v); } return r; },
    reduceRight(f, ...r) { let i = longueur(this) - 1, a = r[0]; if (!r.length) { while (i >= 0 && !(i in this)) i--; if (i < 0) throw new TypeError('Reduce of empty array with no initial value'); a = this[i--]; } for (; i >= 0; i--) if (i in this) a = f(a, this[i], i, this); return a; },
    findLast(f, t) { for (let i = longueur(this) - 1; i >= 0; i--) { const v = this[i]; if (f.call(t, v, i, this)) return v; } },
    findLastIndex(f, t) { for (let i = longueur(this) - 1; i >= 0; i--) if (f.call(t, this[i], i, this)) return i; return -1; },
    copyWithin(c, d, f) { const n = longueur(this), l = PT.slice.call(this, borne(d, n, 0), borne(f, n, n)); c = borne(c, n, 0); for (let i = 0; i < l.length && c + i < n; i++) this[c + i] = l[i]; return this; },
    toSorted(f) { return Array.from(this).sort(f); },
    toReversed() { return Array.from(this).reverse(); },
    toSpliced(...a) { const l = Array.from(this); l.splice(...a); return l; },
    with(i, v) { const l = Array.from(this), n = l.length; i = Math.trunc(i) || 0; if (i < 0) i += n; if (i < 0 || i >= n) throw new RangeError('Invalid index : ' + i); l[i] = v; return l; },
    toString() { return typeof this.join === 'function' ? this.join() : PO.toString.call(this); },
    toLocaleString() { return PT.map.call(this, (v) => v == null ? '' : v.toLocaleString()).join(); },
  });
  mettre(Array, { of(...l) { return l; } });
  Object.defineProperty(Array, Symbol.species ??= undefined, { get() { return this; }, configurable: true });
  // Les mêmes méthodes pour ce qui ressemble à un tableau : listes de nœuds, proxys, `arguments`.
  N.racine('generiques', {
    push(...l) { let n = longueur(this); for (const v of l) this[n++] = v; return this.length = n; },
    pop() { const n = longueur(this); if (!n) { this.length = 0; return; } const v = this[n - 1]; delete this[n - 1]; this.length = n - 1; return v; },
    shift() { const n = longueur(this); if (!n) { this.length = 0; return; } const v = this[0]; for (let i = 1; i < n; i++) if (i in this) this[i - 1] = this[i]; else delete this[i - 1]; delete this[n - 1]; this.length = n - 1; return v; },
    unshift(...l) { const n = longueur(this), k = l.length; if (k) for (let i = n - 1; i >= 0; i--) if (i in this) this[i + k] = this[i]; else delete this[i + k]; for (let i = 0; i < k; i++) this[i] = l[i]; return this.length = n + k; },
    splice(d, c, ...l) { const n = longueur(this), a = arguments.length; d = borne(d, n, 0); c = a === 0 ? 0 : a === 1 ? n - d : Math.min(Math.max(Math.trunc(c) || 0, 0), n - d); const r = [], k = l.length; for (let i = 0; i < c; i++) if (d + i in this) r[i] = this[d + i]; r.length = c;
      if (k < c) { for (let i = d; i < n - c; i++) if (i + c in this) this[i + k] = this[i + c]; else delete this[i + k]; for (let i = n; i > n - c + k; i--) delete this[i - 1]; }
      else if (k > c) for (let i = n - c; i > d; i--) if (i + c - 1 in this) this[i + k - 1] = this[i + c - 1]; else delete this[i + k - 1];
      for (let i = 0; i < k; i++) this[d + i] = l[i]; this.length = n - c + k; return r; },
    slice(d, f) { const n = longueur(this), r = []; f = borne(f, n, n); d = borne(d, n, 0); for (let i = d; i < f; i++) if (i in this) r[i - d] = this[i]; r.length = Math.max(f - d, 0); return r; },
    concat(...l) { return (Array.isArray(this) ? Array.from(this) : [this]).concat(...l.map((x) => Array.isArray(x) ? Array.from(x) : [x])); },
    indexOf(v, d) { const n = longueur(this); for (let i = borne(d, n, 0); i < n; i++) if (i in this && this[i] === v) return i; return -1; },
    lastIndexOf(v) { for (let i = longueur(this) - 1; i >= 0; i--) if (i in this && this[i] === v) return i; return -1; },
    includes(v) { for (let i = 0, n = longueur(this); i < n; i++) { const x = this[i]; if (x === v || x !== x && v !== v) return true; } return false; },
    fill(v, d, f) { const n = longueur(this); f = borne(f, n, n); for (let i = borne(d, n, 0); i < f; i++) this[i] = v; return this; },
    sort(f) { const l = PT.slice.call(this).sort(f), n = longueur(this); for (let i = 0; i < n; i++) if (i in l) this[i] = l[i]; else delete this[i]; return this; },
    join(s) { let r = ''; s = s === undefined ? ',' : String(s); for (let i = 0, n = longueur(this); i < n; i++) { const v = this[i]; r += (i ? s : '') + (v == null ? '' : v); } return r; },
    reverse() { const l = PT.slice.call(this).reverse(); for (let i = 0; i < l.length; i++) if (i in l) this[i] = l[i]; else delete this[i]; return this; },
    map(f, t) { fonction(f); const n = longueur(this), r = []; r.length = n; for (let i = 0; i < n; i++) if (i in this) r[i] = f.call(t, this[i], i, this); return r; },
    filter(f, t) { fonction(f); const r = []; for (let i = 0, n = longueur(this); i < n; i++) if (i in this) { const v = this[i]; if (f.call(t, v, i, this)) r.push(v); } return r; },
    forEach(f, t) { fonction(f); for (let i = 0, n = longueur(this); i < n; i++) if (i in this) f.call(t, this[i], i, this); },
    reduce(f, ...r) { fonction(f); let i = 0, a = r[0]; const n = longueur(this); if (!r.length) { while (i < n && !(i in this)) i++; if (i >= n) throw new TypeError('Reduce of empty array with no initial value'); a = this[i++]; } for (; i < n; i++) if (i in this) a = f(a, this[i], i, this); return a; },
    some(f, t) { fonction(f); for (let i = 0, n = longueur(this); i < n; i++) if (i in this && f.call(t, this[i], i, this)) return true; return false; },
    every(f, t) { fonction(f); for (let i = 0, n = longueur(this); i < n; i++) if (i in this && !f.call(t, this[i], i, this)) return false; return true; },
    find(f, t) { fonction(f); for (let i = 0, n = longueur(this); i < n; i++) { const v = this[i]; if (f.call(t, v, i, this)) return v; } },
    findIndex(f, t) { fonction(f); for (let i = 0, n = longueur(this); i < n; i++) if (f.call(t, this[i], i, this)) return i; return -1; },
  });

  // ---- objets ----
  mettre(Object, {
    defineProperties(o, d) { for (const c of Reflect.ownKeys(d)) if (PO.propertyIsEnumerable.call(d, c)) Object.defineProperty(o, c, d[c]); return o; },
    getOwnPropertyDescriptors(o) { const r = {}; for (const c of Reflect.ownKeys(o)) r[c] = Object.getOwnPropertyDescriptor(o, c); return r; },
    fromEntries(l) { const r = {}; for (const [c, v] of l) r[c] = v; return r; },
    groupBy(l, f) { const r = Object.create(null); let i = 0; for (const v of l) { const c = f(v, i++); (r[c] ??= []).push(v); } return r; },
  });
  mettre(Map, { groupBy(l, f) { const r = new Map(); let i = 0; for (const v of l) { const c = f(v, i++), g = r.get(c); if (g) g.push(v); else r.set(c, [v]); } return r; } });
  accesseur(PO, '__proto__', function () { return Object.getPrototypeOf(this); }, function (p) { if (p === null || typeof p === 'object' || typeof p === 'function') Object.setPrototypeOf(this, p); });
  mettre(PO, {
    __defineGetter__(c, f) { Object.defineProperty(this, c, { get: f, enumerable: true, configurable: true }); },
    __defineSetter__(c, f) { Object.defineProperty(this, c, { set: f, enumerable: true, configurable: true }); },
    __lookupGetter__(c) { for (let o = this; o; o = Object.getPrototypeOf(o)) { const d = Object.getOwnPropertyDescriptor(o, c); if (d) return d.get; } },
    __lookupSetter__(c) { for (let o = this; o; o = Object.getPrototypeOf(o)) { const d = Object.getOwnPropertyDescriptor(o, c); if (d) return d.set; } },
  });
  mettre(Proxy, { revocable(c, g) { const proxy = new Proxy(c, g); return { proxy, revoke() { N.revoquer(proxy); } }; } });
  Object.defineProperty(Error, 'stackTraceLimit', { value: 10, writable: true, configurable: true });
  const Agrege = class AggregateError extends Error { constructor(l, m, o) { super(m, o); Object.defineProperty(this, 'errors', { value: [...l], writable: true, configurable: true }); } };
  mettre(Agrege.prototype, { name: 'AggregateError' });

  // ---- nombres, textes ----
  const E = 9007199254740991, entier = (x) => typeof x === 'number' && x - x === 0 && Math.trunc(x) === x;
  mettre(Number, { isInteger: (x) => entier(x), isSafeInteger: (x) => entier(x) && Math.abs(x) <= E, isFinite: (x) => typeof x === 'number' && x - x === 0, isNaN: (x) => typeof x === 'number' && x !== x, parseInt, parseFloat });
  const constantes = (o, c) => { for (const n in c) Object.defineProperty(o, n, { value: c[n] }); };
  constantes(Number, { MAX_SAFE_INTEGER: E, MIN_SAFE_INTEGER: -E, MAX_VALUE: 1.7976931348623157e308, MIN_VALUE: 5e-324, EPSILON: 2.220446049250313e-16, POSITIVE_INFINITY: Infinity, NEGATIVE_INFINITY: -Infinity, NaN });
  constantes(Math, { PI: 3.141592653589793, E: 2.718281828459045, LN2: 0.6931471805599453, LN10: 2.302585092994046, LOG2E: 1.4426950408889634, LOG10E: 0.4342944819032518, SQRT2: 1.4142135623730951, SQRT1_2: 0.7071067811865476 });
  mettre(String, { raw(t, ...l) { const s = t.raw; let r = ''; for (let i = 0; i < s.length; i++) r += s[i] + (i < s.length - 1 && i < l.length ? l[i] : ''); return r; } });
  mettre(String.prototype, { toWellFormed() { return String(this).replace(/[\ud800-\udbff](?![\udc00-\udfff])|(?<![\ud800-\udbff])[\udc00-\udfff]/g, '\ufffd'); }, isWellFormed() { return !/[\ud800-\udbff](?![\udc00-\udfff])|(?<![\ud800-\udbff])[\udc00-\udfff]/.test(this); }, anchor(n) { return `<a name="${n}">${this}</a>`; }, link(h) { return `<a href="${h}">${this}</a>`; } });
  for (const [n, d] of [['global', 'g'], ['ignoreCase', 'i'], ['multiline', 'm'], ['dotAll', 's'], ['unicode', 'u'], ['sticky', 'y'], ['hasIndices', 'd'], ['unicodeSets', 'v']]) accesseur(RegExp.prototype, n, function () { return this === RegExp.prototype ? undefined : this.flags.includes(d); });
  for (const n of ['match', 'matchAll', 'replace', 'search', 'split', 'species', 'isConcatSpreadable', 'unscopables']) if (!Symbol[n]) Object.defineProperty(Symbol, n, { value: N.sym('Symbol.' + n) });
  mettre(RegExp.prototype, { compile() { return this; }, [Symbol.replace](s, r) { return String(s).replace(this, r); }, [Symbol.match](s) { return String(s).match(this); }, [Symbol.matchAll](s) { return String(s).matchAll(this); }, [Symbol.search](s) { return String(s).search(this); }, [Symbol.split](s, n) { return String(s).split(this, n); } });

  // ---- dates ----
  const PD = Date.prototype;
  [['FullYear', 0], ['Month', 1], ['Date', 2], ['Day', 3], ['Hours', 4], ['Minutes', 5], ['Seconds', 6], ['Milliseconds', 7]].forEach(([n, i]) => {
    mettre(PD, { ['get' + n]() { return N.date(this, i, false); }, ['getUTC' + n]() { return N.date(this, i, true); } });
    if (i !== 3) mettre(PD, { ['set' + n](...l) { return N.dateMettre(this, i, false, l); }, ['setUTC' + n](...l) { return N.dateMettre(this, i, true, l); } });
  });
  const temps = function () { return N.date(this, -1, true); };
  mettre(PD, {
    getTime: temps, valueOf: temps, setTime(t) { return N.dateMettre(this, -1, true, [t]); }, getTimezoneOffset() { return N.date(this, 8, true); }, getYear() { return this.getFullYear() - 1900; },
    toString() { return N.dateTexte(this, 0); }, toDateString() { return N.dateTexte(this, 1); }, toTimeString() { return N.dateTexte(this, 2); }, toISOString() { return N.dateTexte(this, 3); },
    toUTCString() { return N.dateTexte(this, 4); }, toGMTString() { return N.dateTexte(this, 4); }, toJSON() { return isNaN(this) ? null : this.toISOString(); },
    toLocaleString() { return N.dateTexte(this, 5); }, toLocaleDateString() { return N.dateTexte(this, 6); }, toLocaleTimeString() { return N.dateTexte(this, 7); },
    [Symbol.toPrimitive](p) { const l = p === 'number' ? ['valueOf', 'toString'] : ['toString', 'valueOf']; for (const n of l) { const v = this[n](); if (v === null || typeof v !== 'object') return v; } throw new TypeError('Cannot convert object to primitive value'); },
  });

  // ---- tables faibles ----
  const ABS = {};
  const classe = (nom, C) => { marque(C.prototype, nom); return C; };
  const WeakMap = classe('WeakMap', class WeakMap {
    constructor(l) { N.faible(this); if (l != null) for (const [c, v] of l) this.set(c, v); }
    get(c) { return N.faibleLire(this, c); }
    has(c) { return N.faibleLire(this, c, ABS) !== ABS; }
    set(c, v) { N.faibleMettre(this, c, v); return this; }
    delete(c) { const a = this.has(c); if (a) N.faibleMettre(this, c); return a; }
  });
  const WeakSet = classe('WeakSet', class WeakSet {
    constructor(l) { N.faible(this); if (l != null) for (const c of l) this.add(c); }
    has(c) { return N.faibleLire(this, c, ABS) !== ABS; }
    add(c) { N.faibleMettre(this, c, true); return this; }
    delete(c) { const a = this.has(c); if (a) N.faibleMettre(this, c); return a; }
  });
  const WeakRef = classe('WeakRef', class WeakRef { #o; constructor(o) { this.#o = objet(o); } deref() { return this.#o; } });
  const FinalizationRegistry = classe('FinalizationRegistry', class FinalizationRegistry { register() {} unregister() { return false; } });
  mettre(Set.prototype, {
    union(b) { const r = new Set(this); for (const v of b.keys()) r.add(v); return r; },
    intersection(b) { const r = new Set(); for (const v of this) if (b.has(v)) r.add(v); return r; },
    difference(b) { const r = new Set(); for (const v of this) if (!b.has(v)) r.add(v); return r; },
    symmetricDifference(b) { const r = new Set(this); for (const v of b.keys()) if (this.has(v)) r.delete(v); else r.add(v); return r; },
    isSubsetOf(b) { for (const v of this) if (!b.has(v)) return false; return true; },
    isSupersetOf(b) { for (const v of b.keys()) if (!this.has(v)) return false; return true; },
    isDisjointFrom(b) { for (const v of this) if (b.has(v)) return false; return true; },
  });

  // ---- promesses ----
  const puis = N.racine('promesse').then;
  // Classe dérivée qui n'appelle pas `super` : `prototype` n'est lu qu'après le contrôle de l'argument.
  const Promise = class Promise extends class {} {
    constructor(f) {
      if (typeof f !== 'function') throw new TypeError(`Promise resolver ${String(f)} is not a function`);
      const [p, r, j] = N.promesse(new.target.prototype);
      try { f(r, j); } catch (e) { j(e); }
      return p;
    }
  };
  Object.setPrototypeOf(Promise, Function.prototype);
  const PP = Promise.prototype;
  Object.setPrototypeOf(PP, PO);
  Object.defineProperty(PP, 'then', { value: puis, writable: true, configurable: true });
  N.racine('promesse', PP);
  const capacite = (C) => { if (C === Promise) { const [promise, resolve, reject] = N.promesse(); return { promise, resolve, reject }; } const c = {}; c.promise = new C((a, b) => { c.resolve = a; c.reject = b; }); return c; };
  const adopter = (C, v) => { if (N.estPromesse(v) && v.constructor === C) return v; if (C === Promise && !N.estPromesse(v)) return N.de(v); const c = capacite(C); c.resolve(v); return c.promise; };
  const collectif = (chaque) => function (l) {
    const c = capacite(this), r = []; let reste = 1, i = 0;
    const fini = () => { if (--reste === 0) chaque.fin(c, r); };
    try { const res = fonction(this.resolve); for (const v of l) { const k = i++; let vu = false; reste++; r[k] = undefined; const une = (f) => (x) => { if (vu) return; vu = true; f(r, k, x); fini(); }; res.call(this, v).then(chaque.oui ? une(chaque.oui) : c.resolve, chaque.non ? une(chaque.non) : c.reject); } fini(); } catch (e) { c.reject(e); }
    return c.promise;
  };
  mettre(PP, {
    constructor: Promise,
    catch(f) { return this.then(undefined, f); },
    finally(f) { if (typeof f !== 'function') return this.then(f, f); const C = this.constructor || Promise; return this.then((v) => adopter(C, f()).then(() => v), (e) => adopter(C, f()).then(() => { throw e; })); },
  });
  marque(PP, 'Promise');
  mettre(Promise, {
    resolve(v) { return adopter(objet(this), v); },
    reject(e) { const c = capacite(this); c.reject(e); return c.promise; },
    withResolvers() { return capacite(this); },
    try(f, ...a) { return new this((r) => r(f(...a))); },
    all: collectif({ oui: (r, k, v) => { r[k] = v; }, fin: (c, r) => c.resolve(r) }),
    allSettled: collectif({ oui: (r, k, value) => { r[k] = { status: 'fulfilled', value }; }, non: (r, k, reason) => { r[k] = { status: 'rejected', reason }; }, fin: (c, r) => c.resolve(r) }),
    any: collectif({ non: (r, k, e) => { r[k] = e; }, fin: (c, r) => c.reject(new Agrege(r, 'All promises were rejected')) }),
    race(l) { const c = capacite(this); try { for (const v of l) this.resolve(v).then(c.resolve, c.reject); } catch (e) { c.reject(e); } return c.promise; },
  });

  // ---- générateurs asynchrones : un générateur ordinaire dont `await` cède { attendre } ----
  const PA = {}, ATT = '\u0001attendre', gen = PG.next, leve = PG.throw, rend = PG.return;
  mettre(PA, { [A]() { return this; } });
  const FA = Object.create(PA);
  marque(FA, 'AsyncGenerator');
  const etats = new WeakMap();
  const avancer = (e) => {
    const [f, v, c] = e.file[0];
    const pas = (f, v) => {
      let r;
      try { r = f.call(e.g, v); } catch (x) { return fin(() => c.reject(x)); }
      if (!r.done && r.value !== null && typeof r.value === 'object' && ATT in r.value) return N.de(r.value[ATT]).then((v) => pas(gen, v), (x) => pas(leve, x));
      if (r.done) return fin(() => c.resolve(r));
      // `yield p` attend p avant de le rendre.
      N.de(r.value).then((value) => fin(() => c.resolve({ value, done: false })), (x) => pas(leve, x));
    };
    const fin = (g) => { g(); e.file.shift(); if (e.file.length) avancer(e); };
    if (f === rend) N.de(v).then((v) => pas(rend, v), (x) => pas(leve, x)); else pas(f, v);
  };
  const demander = (f) => function (v) { const e = etats.get(this), c = capacite(Promise); if (!e) { c.reject(new TypeError('not an async generator')); return c.promise; } e.file.push([f, v, c]); if (e.file.length === 1) avancer(e); return c.promise; };
  mettre(FA, { next: demander(gen), throw: demander(leve), return: demander(rend) });
  N.racine('agen', (g) => { const o = Object.create(FA); etats.set(o, { g, file: [] }); return o; });

  // ---- constructeurs de fonctions asynchrones et génératrices ----
  const evaluer = eval;
  const sorte = (nom, mot, racine, propre) => {
    const F = { [nom]: function (...a) { const corps = a.length ? a.pop() : ''; return evaluer(`(${mot} anonymous(${a.join(',')}\n) {\n${corps}\n})`); } }[nom];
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
  const { tamponInit, tamponInfo, tamponTailler, tamponDetacher, tamponCeder, tamponCopier, vue, vueInfo, lireOct, ecrireOct, estConstructeur } = N;
  const creer = Object.create, definirProp = Object.defineProperty, construire = Reflect.construct, appliquer = Reflect.apply;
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
    constructor(length) { return poserTampon(new.target, PAB, length, arguments[1], 0); }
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
    constructor(length) { return poserTampon(new.target, PSAB, length, arguments[1], PARTAGE); }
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
  const protoDe = (nt, defaut) => { const p = nt.prototype; return estObjet(p) ? p : defaut; };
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
      const n = modifiable(this), g = vueInfo(this, 0), e = arguments[2];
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
    every(callbackfn) { const n = valide(this), t = arguments[1]; fonction(callbackfn); for (let i = 0; i < n; i++) if (!appliquer(callbackfn, t, [this[i], i, this])) return false; return true; },
    fill(value) {
      const n = modifiable(this), g = vueInfo(this, 0), s = arguments[1], e = arguments[2];
      const v = contenu(value, g);
      let k = relatif(s, n);
      let fin = e === undefined ? n : relatif(e, n);
      fin = plusPetit(fin, valide(this));
      for (; k < fin; k++) this[k] = v;
      return this;
    },
    filter(callbackfn) {
      const n = valide(this), t = arguments[1], garde = [];
      fonction(callbackfn);
      let c = 0;
      for (let i = 0; i < n; i++) { const v = this[i]; if (appliquer(callbackfn, t, [v, i, this])) definirProp(garde, c++, { value: v, writable: true, enumerable: true, configurable: true }); }
      const r = selonEspece(this, [c]);
      for (let i = 0; i < c; i++) r[i] = garde[i];
      return r;
    },
    find(predicate) { const n = valide(this), t = arguments[1]; fonction(predicate); for (let i = 0; i < n; i++) { const v = this[i]; if (appliquer(predicate, t, [v, i, this])) return v; } },
    findIndex(predicate) { const n = valide(this), t = arguments[1]; fonction(predicate); for (let i = 0; i < n; i++) if (appliquer(predicate, t, [this[i], i, this])) return i; return -1; },
    findLast(predicate) { const n = valide(this), t = arguments[1]; fonction(predicate); for (let i = n - 1; i >= 0; i--) { const v = this[i]; if (appliquer(predicate, t, [v, i, this])) return v; } },
    findLastIndex(predicate) { const n = valide(this), t = arguments[1]; fonction(predicate); for (let i = n - 1; i >= 0; i--) if (appliquer(predicate, t, [this[i], i, this])) return i; return -1; },
    forEach(callbackfn) { const n = valide(this), t = arguments[1]; fonction(callbackfn); for (let i = 0; i < n; i++) appliquer(callbackfn, t, [this[i], i, this]); },
    includes(searchElement) {
      const n = valide(this);
      if (n === 0) return false;
      let k = entierOuInfini(arguments[1]);
      if (k === Infinity) return false;
      if (k < 0) k = plusGrand(n + k, 0);
      for (; k < n; k++) { const x = this[k]; if (x === searchElement || x !== x && searchElement !== searchElement) return true; }
      return false;
    },
    indexOf(searchElement) {
      const n = valide(this);
      if (n === 0) return -1;
      let k = entierOuInfini(arguments[1]);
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
      let k = arguments.length > 1 ? entierOuInfini(arguments[1]) : n - 1;
      if (k === -Infinity) return -1;
      k = k >= 0 ? plusPetit(k, n - 1) : n + k;
      const actuelle = plusGrand(vueInfo(this, 4), 0);
      for (; k >= 0; k--) if (k < actuelle && this[k] === searchElement) return k;
      return -1;
    },
    map(callbackfn) {
      const n = valide(this), t = arguments[1];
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
      const debut = entierOuInfini(arguments[1]);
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
    some(callbackfn) { const n = valide(this), t = arguments[1]; fonction(callbackfn); for (let i = 0; i < n; i++) if (appliquer(callbackfn, t, [this[i], i, this])) return true; return false; },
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
      const C = this, mapfn = arguments[1], t = arguments[2];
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
    fromBase64(string) { chaine(string); const [al, mode] = reglages(arguments[1]); return enTampon(de64(string, al, mode, Infinity)); },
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
      const [al, mode] = reglages(arguments[1]);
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
      const debut = indexe(arguments[1]);
      attache(buffer);
      let total = taille(buffer);
      if (debut > total) throw new RangeError('Start offset is outside the bounds of the buffer');
      const l = arguments[2];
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
      ['get' + c](byteOffset) { return lire(this, byteOffset, un || arguments[1], g); },
      ['set' + c](byteOffset, value) { ecrire(this, byteOffset, value, un || arguments[2], g); },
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
  const modifier = (t, index, v, op) => {
    const [g, i] = entree(t, index, true), x = valeur(v, g);
    revalider(t, i);
    const avant = t[i];
    t[i] = op(avant, x);
    return avant;
  };
  // Attentes en cours dans ce seul agent : [tampon, octet, résoudre].
  let attentes = [];
  const peutAttendre = N.peutAttendre, dormir = N.dormir;
  const attendre = (t, index, value, timeout, asynchrone) => {
    const g = atomique(t, true), b = vueInfo(t, 1), partage = tamponInfo(b, 2) & PARTAGE;
    if (!partage) throw new TypeError('Atomics.wait requires a SharedArrayBuffer');
    const i = position(t, index), v = grand(g) ? enBig(64, value) : value | 0;
    let q = +timeout;
    q = q !== q ? Infinity : plusGrand(q, 0);
    if (!asynchrone && !peutAttendre()) throw new TypeError('Atomics.wait cannot be called in this context');
    const differe = t[i] !== v;
    if (!asynchrone) { if (differe) return 'not-equal'; dormir(q); return 'timed-out'; }
    if (differe) return { async: false, value: 'not-equal' };
    if (q === 0) return { async: false, value: 'timed-out' };
    const [p, resoudre] = N.promesse();
    const a = [b, vueInfo(t, 2) + i * OCTETS[g], resoudre];
    attentes[attentes.length] = a;
    if (q !== Infinity) enFile(() => { const k = appliquer(chercherListe, attentes, [a]); if (k >= 0) { dormir(q); appliquer(retirerListe, attentes, [k, 1]); resoudre('timed-out'); } });
    return { async: true, value: p };
  };
  mettre(Atomics, {
    add(typedArray, index, value) { return modifier(typedArray, index, value, (a, b) => a + b); },
    and(typedArray, index, value) { return modifier(typedArray, index, value, (a, b) => a & b); },
    compareExchange(typedArray, index, expectedValue, replacementValue) {
      const [g, i] = entree(typedArray, index, true), a = valeur(expectedValue, g), r = valeur(replacementValue, g);
      revalider(typedArray, i);
      const avant = typedArray[i];
      // Comparaison sur les octets : la valeur attendue est d'abord ramenée au type des éléments.
      const t = meme(typedArray, 1);
      t[0] = a;
      if (avant === t[0]) typedArray[i] = r;
      return avant;
    },
    exchange(typedArray, index, value) { return modifier(typedArray, index, value, (a, b) => b); },
    isLockFree(size) { const n = entierOuInfini(size); return n === 1 || n === 2 || n === 4 || n === 8; },
    load(typedArray, index) { const [, i] = entree(typedArray, index, false); revalider(typedArray, i); return typedArray[i]; },
    notify(typedArray, index, count) {
      atomique(typedArray, true);
      const i = position(typedArray, index);
      let c = count === undefined ? Infinity : plusGrand(entierOuInfini(count), 0);
      const b = vueInfo(typedArray, 1);
      if (!(tamponInfo(b, 2) & PARTAGE)) return 0;
      const o = vueInfo(typedArray, 2) + i * OCTETS[vueInfo(typedArray, 0)], reste = [];
      let n = 0;
      for (const a of attentes) if (n < c && a[0] === b && a[1] === o) { n++; a[2]('ok'); } else reste[reste.length] = a;
      attentes = reste;
      return n;
    },
    or(typedArray, index, value) { return modifier(typedArray, index, value, (a, b) => a | b); },
    pause() { const n = arguments[0]; if (n !== undefined) { if (typeof n !== 'number' || tronquer(n) !== n) throw new TypeError('iterationNumber must be an integer'); if (n < 0) throw new RangeError('iterationNumber must be positive'); } },
    store(typedArray, index, value) {
      const [g, i] = entree(typedArray, index, true), v = grand(g) ? enBig(64, value) : entierOuInfini(value);
      const rendu = grand(g) ? (typeof value === 'bigint' ? value : BigInt(value)) : v;
      revalider(typedArray, i);
      typedArray[i] = v;
      return rendu;
    },
    sub(typedArray, index, value) { return modifier(typedArray, index, value, (a, b) => a - b); },
    wait(typedArray, index, value, timeout) { return attendre(typedArray, index, value, timeout, false); },
    waitAsync(typedArray, index, value, timeout) { return attendre(typedArray, index, value, timeout, true); },
    xor(typedArray, index, value) { return modifier(typedArray, index, value, (a, b) => a ^ b); },
  });
  marque(Atomics, 'Atomics');

  mettre(global, { Iterator, AggregateError: Agrege, WeakMap, WeakSet, WeakRef, FinalizationRegistry, Promise, ArrayBuffer, SharedArrayBuffer, DataView, Atomics, ...types });

  // ---- `length` des fonctions de base, là où celle qui découle de leur écriture n'est pas la bonne ----
  for (const [n, liste] of [
    [0, 'Object.prototype.toString Object.prototype.valueOf Object.prototype.toLocaleString Array.prototype.pop Array.prototype.shift Array.prototype.reverse'],
    [0, 'Array.prototype.flat Number.prototype.valueOf Number.prototype.toLocaleString Boolean.prototype.toString Boolean.prototype.valueOf Symbol'],
    [0, 'Symbol.prototype.toString Symbol.prototype.valueOf Symbol.prototype.description:get String.prototype.toUpperCase String.prototype.toLowerCase'],
    [0, 'String.prototype.toLocaleUpperCase String.prototype.toLocaleLowerCase String.prototype.toString String.prototype.valueOf String.prototype.trim'],
    [0, 'String.prototype.trimStart String.prototype.trimEnd String.prototype.normalize Math.random Date.now RegExp.prototype.toString RegExp.prototype.source:get'],
    [0, 'RegExp.prototype.flags:get Error.prototype.toString Map Map.prototype.clear Map.prototype.size:get Set Set.prototype.clear Set.prototype.size:get WeakMap'],
    [0, 'WeakSet BigInt.prototype.toString BigInt.prototype.valueOf'],
    [1, 'Array.prototype.flatMap Array.prototype.findLast Array.prototype.findLastIndex Date.prototype.setDate Date.prototype.setUTCDate Date.prototype.setMilliseconds'],
    [1, 'Date.prototype.setUTCMilliseconds Date.prototype.toJSON FinalizationRegistry FinalizationRegistry.prototype.unregister'],
    [2, 'Object.is Object.assign Object.create Object.getOwnPropertyDescriptor Object.setPrototypeOf Object.hasOwn Array.prototype.slice Array.prototype.splice'],
    [2, 'Array.prototype.copyWithin Array.prototype.toSpliced Number.parseInt String.prototype.slice String.prototype.split String.prototype.substring'],
    [2, 'String.prototype.substr String.prototype.replace String.prototype.replaceAll Math.max Math.min Math.atan2 Math.pow Math.hypot Math.imul JSON.parse'],
    [2, 'Reflect.construct Reflect.has Reflect.get Reflect.deleteProperty Reflect.setPrototypeOf Reflect.getOwnPropertyDescriptor Date.prototype.setMonth'],
    [2, 'Date.prototype.setUTCMonth Date.prototype.setSeconds Date.prototype.setUTCSeconds RegExp RegExp.prototype.compile Error.captureStackTrace AggregateError'],
    [2, 'Map.prototype.set FinalizationRegistry.prototype.register Promise.prototype.then Proxy'],
    [2, 'BigInt.asIntN BigInt.asUintN'],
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
