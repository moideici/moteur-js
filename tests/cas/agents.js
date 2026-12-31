// Agents : mémoire partagée entre fils, `Atomics`, `wait` et `notify`.
const i = new Int32Array(new SharedArrayBuffer(64));
for (let k = 0; k < 3; k++) $262.agent.start(`
  $262.agent.receiveBroadcast((sab) => {
    const i = new Int32Array(sab);
    for (let j = 0; j < 1000; j++) Atomics.add(i, 1, 1);
    Atomics.add(i, 2, 1);
    $262.agent.report(Atomics.wait(i, 0, 0, 10000));
  });
`);
$262.agent.broadcast(i.buffer);
while (Atomics.load(i, 2) !== 3);
$262.agent.sleep(50);
let n = 0;
while (n < 3) n += Atomics.notify(i, 0);
const r = [];
while (r.length < 3) { const x = $262.agent.getReport(); if (x !== null) r.push(x); }
print(r.join() + ' ' + Atomics.load(i, 1));
const w = Atomics.waitAsync(i, 4, 0, 20);
w.value.then((v) => print('asynchrone ' + v));
