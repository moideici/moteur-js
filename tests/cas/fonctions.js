var r = [];
function f(a, b) {}
var d = Object.getOwnPropertyDescriptor(f, 'length'); r.push([d.value, d.writable, d.configurable].join());
f.length = 9; r.push(f.length); delete f.length; r.push(f.length, f.hasOwnProperty('length'));
r.push(f.name, delete f.name, f.name === '');
r.push(Object.getOwnPropertyNames(function g(x) {}).slice(0, 2).join());
r.push(Math.max.length, [].slice.length, Date.UTC.length, Uint8Array.length, JSON.stringify.length, f.bind(null, 1).length);
var cover, x; [cover = (function () {}), x = (0, function () {})] = []; r.push(cover.name, x.name === '');
var p = null; p ||= () => 1; r.push(p.name); (function (q = () => 1) { r.push(q.name); })();
function construit(c) { try { Reflect.construct(function () {}, [], c); return true; } catch (e) { return false; } }
r.push([Math.max, Array.prototype.map, Symbol, BigInt, f, () => 1, f.bind(), Map, class {}].map(construit).join());
print(r.join(' | '));
