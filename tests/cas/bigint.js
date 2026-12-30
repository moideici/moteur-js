const p = (...a) => print(a.map(String).join(' '));
p(1n + 2n, 10n ** 30n, -7n / 2n, -7n % 2n, 1n << 100n, -(1n << 100n) >> 98n, ~5n, -5n & 3n, 5n | 9n, 5n ^ 9n);
p(typeof 1n, typeof Object(1n), 1n == 1, 1n === 1, 1n === 1n, 2n < 3, "10" > 9n, 10n == "10", 0n ? 'a' : 'b', !1n);
let x = 9007199254740993n; p(x++, x, ++x, x--, --x, x - 1n, -x);
let o = { a: 1n }; p(o.a++, o.a, o['a']--, o.a);
let f = 1.5; p(f++, f, ++f);
for (const g of [() => 1n + 1, () => +1n, () => 1n - 1, () => 1n * 1.5, () => 1n / 0n, () => 1n >>> 1n, () => JSON.stringify({a: 1n}), () => BigInt(1.5), () => BigInt("x"), () => new BigInt(1), () => Math.abs(1n)]) { try { p(g()); } catch (e) { p(e.name); } }
p(BigInt(2 ** 70), BigInt("0x1f"), BigInt(" -42 "), Number(10n ** 20n), String(123n), 255n.toString(16), `${5n}`, "a" + 7n);
p(BigInt.asIntN(8, 255n), BigInt.asUintN(8, -1n), BigInt.asIntN(64, 2n ** 63n), BigInt.asUintN(64, -2n));
const m = new Map([[5n, 'cinq'], [10n**25n, 'g']]); p(m.get(5n), m.get(10n**25n), new Set([1n, 1n, 2n]).size, [1n, 2n].includes(2n), [3n,1n,2n].sort(), Object.is(1n, 1n));
p(Object.prototype.toString.call(1n), Object(3n) + 1n, BigInt.prototype.constructor === BigInt, (4n).constructor.name);
const a = new BigInt64Array([1n, -2n]), u = new BigUint64Array(a.buffer); p(a, u, a.length, a.byteLength, BigInt64Array.BYTES_PER_ELEMENT, new BigInt64Array([3n, -1n, 2n]).sort());
const dv = new DataView(new ArrayBuffer(16)); dv.setBigInt64(0, -5n); dv.setBigUint64(8, 7n, true); p(dv.getBigInt64(0), dv.getBigUint64(0), dv.getBigUint64(8, true));
BigInt.prototype.toJSON = function () { return this.toString(); }; p(JSON.stringify([1n, {b: 2n}]));
switch (2n) { case 1n: p('non'); break; case 2n: p('oui'); break; default: p('defaut'); }
let s = 0n; for (let i = 0n; i < 100000n; i++) s += i; p(s);
