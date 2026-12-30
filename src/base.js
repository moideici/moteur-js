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
  const PP = N.racine('promesse'), puis = PP.then;
  function Promise(f) {
    if (!new.target) throw new TypeError("Promise constructor cannot be invoked without 'new'");
    if (typeof f !== 'function') throw new TypeError(`Promise resolver ${String(f)} is not a function`);
    const [p, r, j] = N.promesse(new.target.prototype);
    try { f(r, j); } catch (e) { j(e); }
    return p;
  }
  Object.defineProperty(Promise, 'prototype', { value: PP, writable: false });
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

  // ---- tableaux d'octets : valeurs rangées dans un vrai tableau, derrière un proxy ----
  const TAMPON = new WeakMap(), VUE = new WeakMap();
  const ArrayBuffer = classe('ArrayBuffer', class ArrayBuffer {
    constructor(n) { if (n < 0) throw new RangeError('Invalid array buffer length'); TAMPON.set(this, new Array(Math.trunc(n) || 0).fill(0)); }
    get byteLength() { return TAMPON.get(this).length; } get detached() { return TAMPON.get(this).vide === true; }
    // Les vues gardent le tableau d'origine : vidé, elles ne lisent plus rien.
    transfer(n) { const o = TAMPON.get(this); if (o.vide) throw new TypeError('Cannot perform ArrayBuffer.prototype.transfer on a detached ArrayBuffer'); const l = o.slice(), r = new ArrayBuffer(0); if (n !== undefined) { n = Math.max(0, Math.trunc(n) || 0); const a = l.length; l.length = n; if (n > a) l.fill(0, a); } TAMPON.set(r, l); o.length = 0; o.vide = true; return r; } transferToFixedLength(n) { return this.transfer(n); }
    slice(d, f) { const l = TAMPON.get(this).slice(d, f), r = new ArrayBuffer(0); TAMPON.set(r, l); return r; }
    static isView(o) { return VUE.has(o) || o instanceof DataView; }
  });
  const reel = (o, d, e, m) => { // IEEE 754 → octets, petit bout en premier
    const max = (1 << e) - 1, biais = max >> 1, s = d < 0 || Object.is(d, -0) ? 1 : 0; let x = Math.abs(d), E, M;
    if (x !== x) { E = max; M = 2 ** (m - 1); } else if (x === Infinity) { E = max; M = 0; } else if (x === 0) { E = 0; M = 0; } else {
      E = Math.floor(Math.log2(x)); if (x / 2 ** E < 1) E--; if (x / 2 ** E >= 2) E++;
      E = Math.max(E, 1 - biais); M = x / 2 ** E * 2 ** m; const f = Math.floor(M), r = M - f; M = r > 0.5 || r === 0.5 && f % 2 ? f + 1 : f;
      if (M >= 2 ** (m + 1)) { M /= 2; E++; } if (M < 2 ** m) E = 0; else { M -= 2 ** m; E += biais; } if (E >= max) { E = max; M = 0; }
    }
    let bas = M % 2 ** (m - m % 8), haut = (M - bas) / 2 ** (m - m % 8) + E * 2 ** (m % 8) + s * 2 ** (m % 8 + e);
    for (let i = 0; i < (m - m % 8) / 8; i++) { o.push(bas % 256); bas = Math.floor(bas / 256); } while (o.length < (1 + e + m) / 8) { o.push(haut % 256); haut = Math.floor(haut / 256); }
    return o;
  };
  const lireReel = (o, e, m) => { let v = 0; const n = o.length, k = m - m % 8; for (let i = k / 8 - 1; i >= 0; i--) v = v * 256 + o[i]; let h = 0; for (let i = n - 1; i >= k / 8; i--) h = h * 256 + o[i]; const M = h % 2 ** (m % 8) * 2 ** k + v; h = Math.floor(h / 2 ** (m % 8)); const max = (1 << e) - 1, E = h % (max + 1), s = h > max ? -1 : 1; if (E === max) return M ? NaN : s * Infinity; return s * (E ? (1 + M / 2 ** m) * 2 ** (E - (max >> 1)) : M / 2 ** m * 2 ** (1 - (max >> 1))); };
  const entiers = (n, signe) => [(v) => { const o = []; v = Math.trunc(+v); if (v - v !== 0) v = 0; v %= 2 ** (8 * n); if (v < 0) v += 2 ** (8 * n); for (let i = 0; i < n; i++) { o.push(v % 256); v = Math.floor(v / 256); } return o; }, (o) => { let v = 0; for (let i = n - 1; i >= 0; i--) v = v * 256 + o[i]; return signe && v >= 2 ** (8 * n - 1) ? v - 2 ** (8 * n) : v; }];
  const huit = (signe) => [(v) => { let x = BigInt.asUintN(64, v); const o = []; for (let i = 0; i < 8; i++) { o.push(Number(x & 255n)); x >>= 8n; } return o; }, (o) => { let v = 0n; for (let i = 7; i >= 0; i--) v = v << 8n | BigInt(o[i]); return signe ? BigInt.asIntN(64, v) : v; }];
  const GENRES = { BigInt64: [8, ...huit(true)], BigUint64: [8, ...huit(false)], Int8: [1, ...entiers(1, true)], Uint8: [1, ...entiers(1)], Uint8Clamped: [1, (v) => { v = Math.min(255, Math.max(0, +v || 0)); const f = Math.floor(v), r = v - f; return [r > 0.5 || r === 0.5 && f % 2 ? f + 1 : f]; }, (o) => o[0]], Int16: [2, ...entiers(2, true)], Uint16: [2, ...entiers(2)], Int32: [4, ...entiers(4, true)], Uint32: [4, ...entiers(4)], Float32: [4, (v) => reel([], +v, 8, 23), (o) => lireReel(o, 8, 23)], Float64: [8, (v) => reel([], +v, 11, 52), (o) => lireReel(o, 11, 52)] };
  const rang = (c) => { if (typeof c !== 'string') return -1; const c0 = c.charCodeAt(0); if (!(c0 >= 48 && c0 <= 57)) return -1; const i = +c; return i >= 0 && String(i) === c ? i : -1; };
  const PIEGES = {
    get(o, c, r) { const i = rang(c); if (i < 0) return Reflect.get(o, c, r); const v = o.vue; if (i < v.n && !v.o.vide) return v.lire(v.o.slice(v.d + i * v.t, v.d + i * v.t + v.t)); },
    set(o, c, x, r) { const i = rang(c); if (i < 0) return Reflect.set(o, c, x, o); const v = o.vue; if (i < v.n && !v.o.vide) { const l = v.ecrire(x); for (let j = 0; j < v.t; j++) v.o[v.d + i * v.t + j] = l[j]; } return true; },
    has(o, c) { const i = rang(c); return i < 0 ? c in o : i < o.vue.n; },
    ownKeys(o) { const l = []; for (let i = 0; i < o.vue.n; i++) l.push(String(i)); return l; },
    getOwnPropertyDescriptor(o, c) { const i = rang(c); if (i < 0) return Object.getOwnPropertyDescriptor(o, c); if (i < o.vue.n) return { value: PIEGES.get(o, c), writable: true, enumerable: true, configurable: true }; },
  };
  class TypedArray {
    constructor(a, d, n) {
      const [t, ecrire, lire] = GENRES[new.target.genre]; let b, l;
      if (a instanceof ArrayBuffer) { b = a; d = Math.trunc(d) || 0; if (d % t) throw new RangeError('start offset of typed array should be a multiple of ' + t); n = n === undefined ? Math.floor((b.byteLength - d) / t) : Math.trunc(n); if (d + n * t > b.byteLength || n < 0) throw new RangeError('Invalid typed array length: ' + n); }
      else { if (a !== null && typeof a === 'object') { l = Array.from(a); n = l.length; } else n = Math.trunc(a) || 0; if (n < 0) throw new RangeError('Invalid typed array length: ' + n); d = 0; b = new ArrayBuffer(n * t); }
      Object.defineProperty(this, 'vue', { value: { b, o: TAMPON.get(b), d, n, t, ecrire, lire } });
      const p = new Proxy(this, PIEGES); VUE.set(p, this.vue);
      if (l) for (let i = 0; i < n; i++) p[i] = l[i];
      return p;
    }
    get length() { const v = this.vue; return v.o.vide ? 0 : v.n; } get buffer() { return this.vue.b; } get byteOffset() { const v = this.vue; return v.o.vide ? 0 : v.d; } get byteLength() { const v = this.vue; return v.o.vide ? 0 : v.n * v.t; } get BYTES_PER_ELEMENT() { return this.vue.t; }
    get [T]() { return this.constructor.name; }
    set(l, d = 0) { l = Array.from(l); if (l.length + d > this.length) throw new RangeError('offset is out of bounds'); for (let i = 0; i < l.length; i++) this[d + i] = l[i]; }
    subarray(d, f) { const n = this.length; d = borne(d, n, 0); f = Math.max(borne(f, n, n), d); return new this.constructor(this.buffer, this.byteOffset + d * this.vue.t, f - d); }
    slice(d, f) { return new this.constructor(PT.slice.call(this, d, f)); }
    map(f, t) { return new this.constructor(PT.map.call(this, f, t)); }
    filter(f, t) { return new this.constructor(PT.filter.call(this, f, t)); }
    toString() { return this.join(); }
    static from(l, f, t) { return new this(Array.from(l, f, t)); }
    static of(...l) { return new this(l); }
  }
  const emprunts = {};
  for (const n of ['at', 'copyWithin', 'every', 'fill', 'find', 'findIndex', 'findLast', 'findLastIndex', 'forEach', 'includes', 'indexOf', 'join', 'lastIndexOf', 'reduce', 'reduceRight', 'reverse', 'some', 'values', 'keys', 'entries']) emprunts[n] = PT[n];
  emprunts.sort = function (f) { return PT.sort.call(this, f || ((a, b) => a < b ? -1 : a > b ? 1 : a - b || 0)); };
  emprunts[I] = PT.values;
  mettre(TypedArray.prototype, emprunts);
  const types = {};
  for (const g in GENRES) { const n = g.replace('Clamped', '') + (g === 'Uint8Clamped' ? 'ClampedArray' : 'Array'); const C = { [n]: class extends TypedArray {} }[n]; Object.defineProperty(C, 'genre', { value: g }); Object.defineProperty(C, 'BYTES_PER_ELEMENT', { value: GENRES[g][0] }); types[n] = C; }
  const DataView = classe('DataView', class DataView { constructor(b, d = 0, n = b.byteLength - d) { this.buffer = b; this.byteOffset = d; this.byteLength = n; } });
  for (const g in GENRES) if (g !== 'Uint8Clamped') { const [t, ecrire, lire] = GENRES[g]; mettre(DataView.prototype, { ['get' + g](i, le) { if (i < 0 || i + t > this.byteLength) throw new RangeError('Offset is outside the bounds of the DataView'); const l = TAMPON.get(this.buffer).slice(this.byteOffset + i, this.byteOffset + i + t); return lire(le ? l : l.reverse()); }, ['set' + g](i, v, le) { if (i < 0 || i + t > this.byteLength) throw new RangeError('Offset is outside the bounds of the DataView'); const l = ecrire(v), o = TAMPON.get(this.buffer); if (!le) l.reverse(); for (let j = 0; j < t; j++) o[this.byteOffset + i + j] = l[j]; } }); }

  mettre(global, { Iterator, AggregateError: Agrege, WeakMap, WeakSet, WeakRef, FinalizationRegistry, Promise, ArrayBuffer, DataView, ...types });

  // ---- `length` des fonctions de base, là où celle qui découle de leur écriture n'est pas la bonne ----
  for (const [n, liste] of [
    [0, 'Object.prototype.toString Object.prototype.valueOf Object.prototype.toLocaleString Array.prototype.pop Array.prototype.shift Array.prototype.reverse'],
    [0, 'Array.prototype.flat Number.prototype.valueOf Number.prototype.toLocaleString Boolean.prototype.toString Boolean.prototype.valueOf Symbol'],
    [0, 'Symbol.prototype.toString Symbol.prototype.valueOf Symbol.prototype.description:get String.prototype.toUpperCase String.prototype.toLowerCase'],
    [0, 'String.prototype.toLocaleUpperCase String.prototype.toLocaleLowerCase String.prototype.toString String.prototype.valueOf String.prototype.trim'],
    [0, 'String.prototype.trimStart String.prototype.trimEnd String.prototype.normalize Math.random Date.now RegExp.prototype.toString RegExp.prototype.source:get'],
    [0, 'RegExp.prototype.flags:get Error.prototype.toString Map Map.prototype.clear Map.prototype.size:get Set Set.prototype.clear Set.prototype.size:get WeakMap'],
    [0, 'WeakSet ArrayBuffer.prototype.transfer ArrayBuffer.prototype.transferToFixedLength BigInt.prototype.toString BigInt.prototype.valueOf Int8Array.__proto__'],
    [1, 'Array.prototype.flatMap Array.prototype.findLast Array.prototype.findLastIndex Date.prototype.setDate Date.prototype.setUTCDate Date.prototype.setMilliseconds'],
    [1, 'Date.prototype.setUTCMilliseconds Date.prototype.toJSON FinalizationRegistry FinalizationRegistry.prototype.unregister DataView.prototype.getBigInt64'],
    [1, 'DataView.prototype.getBigUint64 DataView.prototype.getInt8 DataView.prototype.getUint8 DataView.prototype.getInt16 DataView.prototype.getUint16'],
    [1, 'DataView.prototype.getInt32 DataView.prototype.getUint32 DataView.prototype.getFloat32 DataView.prototype.getFloat64 Int8Array.__proto__.prototype.map'],
    [1, 'Int8Array.__proto__.prototype.filter Int8Array.__proto__.from'],
    [2, 'Object.is Object.assign Object.create Object.getOwnPropertyDescriptor Object.setPrototypeOf Object.hasOwn Array.prototype.slice Array.prototype.splice'],
    [2, 'Array.prototype.copyWithin Array.prototype.toSpliced Number.parseInt String.prototype.slice String.prototype.split String.prototype.substring'],
    [2, 'String.prototype.substr String.prototype.replace String.prototype.replaceAll Math.max Math.min Math.atan2 Math.pow Math.hypot Math.imul JSON.parse'],
    [2, 'Reflect.construct Reflect.has Reflect.get Reflect.deleteProperty Reflect.setPrototypeOf Reflect.getOwnPropertyDescriptor Date.prototype.setMonth'],
    [2, 'Date.prototype.setUTCMonth Date.prototype.setSeconds Date.prototype.setUTCSeconds RegExp RegExp.prototype.compile Error.captureStackTrace AggregateError'],
    [2, 'Map.prototype.set FinalizationRegistry.prototype.register Promise.prototype.then Proxy DataView.prototype.setBigInt64 DataView.prototype.setBigUint64'],
    [2, 'DataView.prototype.setInt8 DataView.prototype.setUint8 DataView.prototype.setInt16 DataView.prototype.setUint16 DataView.prototype.setInt32'],
    [2, 'DataView.prototype.setUint32 DataView.prototype.setFloat32 DataView.prototype.setFloat64 BigInt.asIntN BigInt.asUintN'],
    [3, 'Object.defineProperty JSON.stringify Reflect.apply Reflect.set Reflect.defineProperty Date.prototype.setFullYear Date.prototype.setUTCFullYear'],
    [3, 'Date.prototype.setMinutes Date.prototype.setUTCMinutes Int8Array Uint8Array Uint8ClampedArray Int16Array Uint16Array Int32Array Uint32Array Float32Array'],
    [3, 'Float64Array BigInt64Array BigUint64Array'],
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
