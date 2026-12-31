// `using`, `await using` et les piles de ressources : libération à chaque sortie, de la dernière à la première.
const dire = (...a) => print(a.join(" "));
const journal = [];
const r = (n, echec) => ({ n, [Symbol.dispose]() { journal.push('-' + n); if (echec) throw new Error('libérer ' + n); } });
function sorties(mode) {
  journal.length = 0;
  for (let i = 0; i < 2; i++) {
    using a = r('a' + i), rien = null;
    using b = r('b' + i);
    if (mode === 'break') break;
    if (mode === 'continue') continue;
    if (mode === 'return') return journal;
    if (mode === 'throw') throw new Error('corps');
  }
  return journal;
}
for (const m of ['', 'break', 'continue', 'return']) dire(m, sorties(m).join(' '));
try { sorties('throw'); } catch (e) { dire(e.message, journal.join(' ')); }
try {
  using a = r('a', true), b = r('b', true);
  throw new Error('corps');
} catch (e) {
  dire(e.name, e.error.message, "|", e.suppressed.error.message, "|", e.suppressed.suppressed.message);
}
function* gen() { using a = r('gen'); yield 1; yield 2; }
journal.length = 0;
for (const x of gen()) { journal.push(x); break; }
dire(journal.join(' '));
journal.length = 0;
for (using x of [r('o1'), r('o2')]) journal.push('corps ' + x.n);
for (using x = r('for'); journal.length < 5;) journal.push('tour');
dire(journal.join(' '));
const pile = new DisposableStack();
journal.length = 0;
pile.use(r('p1')); pile.defer(() => journal.push('différé')); pile.adopt(3, (v) => journal.push('adopté ' + v));
pile.dispose(); pile.dispose();
dire(journal.join(' '), pile.disposed);
(async () => {
  journal.length = 0;
  {
    await using a = { async [Symbol.asyncDispose]() { await null; journal.push('-async'); } };
    using b = r('sync');
    await using c = null;
    journal.push('corps');
  }
  journal.push('après');
  dire(journal.join(' '));
})();
