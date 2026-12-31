// Appels terminaux demandés par la directive : la pile ne grandit pas.
"use tail calls";
"use strict";
const somme = (n, a) => n ? somme(n - 1, a + 1) : a;
print(somme(100000, 0));
function pair(n) { return n === 0 || impair(n - 1); }
function impair(n) { return n !== 0 && pair(n - 1); }
print(pair(100001));
function reste(n, ...r) { return n ? reste(n - 1, n, { s: 'x' + n }) : r[1].s; }
print(reste(20000));
class A { static f(n) { if (!n) return new.target; return A.f(n - 1); } }
print(A.f(50000));
function C() { this.x = 1; return Object(2); }
print(typeof new C());
