// finally, sorties anticipées, for…in modifié en route, variables lues trop tôt.
function f(n) { try { if (n === 1) return 'r'; if (n === 2) throw 'x'; return 'fin'; } catch (e) { return 'c' + e; } finally { print('f' + n); } } print([f(0), f(1), f(2)].join());
function g() { for (var i = 0; i < 3; i++) { try { if (i === 1) continue; if (i === 2) break; print('t' + i); } finally { print('z' + i); } } return i; } print(g());
var o = { a: 1, b: 2, c: 3 }, v = []; for (var k in o) { v.push(k); delete o.b; } print(v.join());
try { print(h()); let y = 1; function h() { return y; } } catch (e) { print('trop tot'); }
var l = []; for (let i = 0; i < 3; i++) { let j = i * 2; l.push(() => i + j); } print(l.map(f => f()).join());
var d = {}; for (var i = 0; i < 500; i++) d['k' + i] = i; delete d.k7; print(Object.keys(d).length + ' ' + d.k499 + ' ' + d.k7);
var m = new Map(), c = []; for (var i = 0; i < 200; i++) { c.push({ i: i }); m.set(c[i], i); } for (var i = 0; i < 200; i += 2) m.delete(c[i]); var s = 0; m.forEach((v, k) => { s += v + k.i; }); print(s + ' ' + m.get(c[199]) + ' ' + m.has(c[0]));
