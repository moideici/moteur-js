// Chaque instruction du chemin rapide, un million de fois : un saut qui serait resté un appel
// remplirait la pile (16 octets au moins par tour).
const N = 1000000;
const o = { a: 1, b: 2.5, get g() { return 3; }, set g(v) { this.a = 1; } }, t = [1, 2, 3], p = new Proxy({}, { get: () => 1, has: () => true, set: () => true });
class A { constructor(x) { this.x = x; } m() { return this.x; } static s = 4; }
const inst = new A(1), formes = [{ x: 1 }, { y: 0, x: 1 }, { z: 0, x: 1 }, { w: 0, x: 1 }];
let cap = 0, s = 0;
const f = (x) => x, r = (...l) => l.length, v = () => { cap++; }, h = function () { return arguments.length; };
const l = {
  entiers(i) { return ((i + 1) * 2 - 3) % 7 + (i & 5 | 2 ^ 1) + (i << 1 >> 1) + (i >>> 1) + (~i) + (-i); },
  reels(i) { const x = i * 0.5 + 0.25; return x * x - x / 3 + (x | 0) + (x >>> 1) + x % 2; },
  compare(i) { let n = 0; if (i < 5) n++; if (i <= 5.5) n++; if (i > 5) n++; if (i >= 5.5) n++; if (!(i < 5)) n++; return n + (i < 3) + (i > 3) + (i <= 3) + (i >= 3); },
  egal(i) { let n = 0; if (i === 5) n++; if (i !== 5) n++; if (i == 5) n++; if (i != '5') n++; if (i === 0.5) n++; return n + ('ab' + i === 'ab1') + (i === o) + (o == null) + (i != 3) + (-0 === i); },
  sauts(i) { let n = null, u, z = 0; if (n === null) z++; if (n !== null) z++; if (u === undefined) z++; if (u !== undefined) z++; if (n == null) z++; if (u ?? 1) z++; if (typeof i === 'number') z++; if (typeof i !== 'string') z++; return z + (!i) + (typeof u).length; },
  objet(i) { const q = { a: i, b: 2 }; q.a = 5; q.c = 1; q['d'] = 2; return q.a + q.c + o.g + inst.m() + A.s; },
  accesseur(i) { o.g = i; return o.g + p.z + ('z' in p ? 1 : 0) + ('a' in o ? 1 : 0); },
  proxy(i) { p.q = i; return p.q; },
  tableau(i) { const q = [i, 2]; q.push(3); q[3] = 4; return q[0] + q[3] + q.length + t[i & 3 ^ 3 ? 1 : 0] + [...q, 1].length; },
  polymorphe(i) { const q = formes[i & 3]; q.x = 1; return q.x + q[i & 1 ? 'x' : 'y'] | 0; },
  appels(i) { v(); return f(i) + r(1, 2, i) + h(i, 2) + f.call(null, 1) + new A(1).x; },
  capture(i) { let k = i; const g = () => k++; g(); return k; },
  essai(i) { try { if (i & 1) return 1; } finally { cap = i; } return 2; },
  cles(i) { let n = 0; for (const c in o) n += c.length; for (const x of t) n += x; return n; },
  aiguillage(i) {
    let n = 0, x = [i & 7, i & 4 ? null : undefined, 'k' + (i & 3), i / 2, -0, true][i % 6];
    for (const y of [x, i & 15, 'kz']) switch (y) { case 1: n++; case 2: n += 2; break; case null: n += 5; break; case 'k1': n += 7; break; case 'k3': n += 9; case 0: n += 11; break; case undefined: n += 13; break; default: n += 17; case true: n += 19; break; case 'kz': n += 23; case 1: n += 29; }
    return n;
  },
  chaine(i) { const c = 'a' + i; return c.length + `${i}-${c}`.length + c.charCodeAt(0) + (+'3') + c[0].length; },
  rappels(i) { return i & 7 ? 0 : t.map((x) => x + 1).reduce((a, b) => a + b, 0); },
};
for (const n in l) { const g = l[n]; s = 0; for (let i = 0; i < N; i++) s = s + g(i) & 0xffffff; print(n + ' ' + s); }
// Rappels d'une traite, sans rien qui rende la main à la boucle ordinaire.
const long = []; for (let i = 0; i < N; i++) long.push(i & 3);
s = 0; long.forEach((x) => { s += x; });
print('longs ' + s + ' ' + long.map((x) => x + 1).filter((x) => x & 1).reduce((a, b) => a + b, 0) + ' ' + long.some((x) => x > 3) + ' ' + long.every((x) => x < 4) + ' ' + long.findIndex((x) => x > 3));
