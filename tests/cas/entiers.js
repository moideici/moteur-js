// Un entier n'a qu'une représentation, quel que soit le chemin qui le produit : `===`, `Set` et
// `indexOf` en dépendent.
for (const n of [0, 1, 999999999, 1000000000, 1000000001, 1073741823, 1073741824, 2147483647, 2147483648, 4294967296]) {
  for (const s of [1, -1]) {
    const attendu = s * n;
    const vus = [
      eval(String(n)) * s, eval((s < 0 ? '-' : '') + n), attendu | 0, JSON.parse(String(attendu)),
      parseInt(String(attendu), 10), Number(String(attendu)), parseFloat(attendu), +('' + attendu), attendu + 0.5 - 0.5, Math.trunc(attendu + 0.25 * s),
    ];
    const x = eval((s < 0 ? '-' : '') + n);
    const ecarts = vus.filter((y, i) => i !== 2 && !(x === y && new Set([x, y]).size === 1 && [x].indexOf(y) === 0));
    print([attendu, ecarts.length, (attendu | 0) === attendu ? x === (x | 0) : '-'].join(' '));
  }
}
var a = 1000000000, b = a | 0;
print([a === b, new Set([a, b]).size, [a].indexOf(b), new Map([[a, 'oui']]).get(b)].join(' '));
var c = -1073741824, d = c | 0;
print([c === d, new Set([c, d]).size, [c].indexOf(d), c === -1073741824].join(' '));
switch (b) { case 1000000000: print('switch'); break; default: print('raté'); }
