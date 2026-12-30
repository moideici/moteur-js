const r = []; const p = (x) => r.push(String(x));
p(eval('try { 1 } catch (e) { 2 }')); p(eval('try { throw 0 } catch (e) { 2 } finally { 9 }'));
p(eval('if (true) { 3 } else { 4 }')); p(eval('1; if (false) {}')); p(eval('for (let i = 0; i < 3; i++) { i * 2 }'));
p(eval('switch (1) { case 1: 5; break; default: 6 }')); p(eval('do { 7; } while (false)')); p(eval('{ 8; var x = 1; }')); p(eval('l: { 10; break l; }')); p(eval('var y = 2')); p(eval('function g() {}'));
function f(a, b) { let c = 3; const d = 4; return [eval('a + b + c + d'), eval('a = 10'), a, (() => eval('arguments.length + c'))()]; }
p(f(1, 2));
function h() { var v = 1; { let w = 2; eval('v = w + 1'); } try { throw 5 } catch (e) { v += eval('e') } return v; }
p(h());
function k() { const o = { m: 1 }; return eval('(function () { return o.m + 1; })()') + eval('(x) => x + o.m')(1); }
p(k());
function s() { 'use strict'; var z = 1; eval('var z = 2; var t = 3'); return [z, typeof t]; }
p(s());
function lax() { var z = 1; eval('var z = 2; var t9 = 3'); return [z, t9]; }
p(lax());
let G = 5; p(eval('G + 1')); p((() => { let q = 2; return eval('eval("q + 1")'); })());
for (let i = 0; i < 2; i++) { let j = i * 10; p((() => eval('i + j'))()); }
function m(x) { return function () { return eval('x'); }; } p(m('clos')());
class A { #p = 1; m(n) { let z = n; return eval('this.constructor.name + z'); } } p(new A().m(4));
p((function () { var e = eval; var loc = 1; return typeof e('typeof loc') })());
p((function () { var loc = 1; return (0, eval)('typeof loc') })());
function ty() { let only = 1; return eval('typeof only') + typeof eval('typeof nothing'); } p(ty());
const AF = Object.getPrototypeOf(async function () {}).constructor, GF = Object.getPrototypeOf(function* () {}).constructor, AGF = Object.getPrototypeOf(async function* () {}).constructor;
p(AF.name + GF.name + AGF.name); p([...new GF('a', 'yield a; yield a + 1')(1)]); p(Object.getPrototypeOf(async () => 1) === AF.prototype); p((async function(){}) instanceof Function); p(Object.prototype.toString.call(function*(){}));
p(Object.getPrototypeOf((function*(){})()) === Object.getPrototypeOf(GF('').prototype) || 'proto-gen'); p(Object.getPrototypeOf(AF) === Function);
new AF('x', 'return await x')(Promise.resolve('async-ok')).then((v) => { p(v); return new AGF('yield 1')().next(); }).then((v) => { p(JSON.stringify(v)); print(r.join(' | ')); });
