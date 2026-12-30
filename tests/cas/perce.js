'use strict';
const r = []; const p = (x) => r.push(typeof x === 'string' ? x : JSON.stringify(x));
const a = [1, 2, 3, 4]; let n = 0, vu;
Object.defineProperty(a, 1, { get() { return 'g' + n++; }, set(v) { vu = v; }, enumerable: true, configurable: true });
p(a[1]); p(a.length); a[1] = 9; p(vu); p(a); p(a.map((x) => x)); p([...a]); p(a.join()); for (const x of a) p(x);
p(Object.keys(a)); p(Object.getOwnPropertyNames(a)); p(a.indexOf(3)); p(1 in a); p(a.hasOwnProperty(1)); p(a.filter(Boolean).length); p(a.reduce((s, x) => s + x, ''));
p(a.slice(0, 2)); p(Math.max.apply(null, [5, ...a.slice(2)]));
Object.defineProperty(a, 2, { writable: false }); try { a[2] = 7; p('ecrit'); } catch (e) { p(e.name); } p(a[2]);
Object.defineProperty(a, 0, { configurable: false }); try { delete a[0]; p('efface'); } catch (e) { p(e.name); }
try { a.length = 0; p('ok'); } catch (e) { p(e.name); } p(a.length);
const b = []; Object.defineProperty(b, 5, { get: () => 'cinq', enumerable: true, configurable: true }); p(b.length); p(b); p(b.pop && b.length); p(b.pop()); p(b.length);
const c = [1, 2]; Object.defineProperty(c, 0, { value: 10, enumerable: false }); p(c); p(Object.keys(c)); c.push(3); p(c); p(c.length); c[1] = 20; p(c);
const d = [3, 1, 2]; Object.defineProperty(d, 1, { get: () => 100, set() {}, enumerable: true, configurable: true }); d.sort((x, y) => x - y); p(d); p(d.concat([1]).length);
print(r.join(' | '))
