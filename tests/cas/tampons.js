// Tampons et vues, avec assez d'allocations pour que le ramasse-miettes les déplace.
const garde = [];
for (let i = 0; i < 60; i++) {
  const b = new ArrayBuffer(8 + (i % 5) * 16, { maxByteLength: 1 << 20 });
  const v = new Uint8Array(b);
  for (let j = 0; j < v.length; j++) v[j] = i + j;
  v.nom = 'vue' + i;
  garde.push([b, v, new DataView(b), { x: 'texte' + i }]);
}
garde[3][0].resize(70000);
const long = new Float64Array(9000).map((_, i) => i / 2);
let s = 0;
for (const [b, v, d, o] of garde) s += v[1] + v.length + d.getUint8(0) + o.x.length + v.nom.length + b.byteLength;
print([s, long[8999], garde[3][1].length, garde[3][1][69999], Object.keys(garde[0][1]).join()].join(' '));
const u = Uint8Array.from([1, 2, 3, 255]);
print([u.toBase64(), u.toHex(), Uint8Array.fromBase64(u.toBase64()).join(), new Int16Array(u.buffer)[1], u.with(0, 9).toSorted((a, b) => b - a).join()].join(' '));
const big = new BigInt64Array([-5n, 7n]), f16 = new Float16Array([1.337, -2]);
print([big[0] + big[1], f16[0], f16[1], Atomics.add(new Int32Array(4), 1, 5), u.buffer.transfer(2).byteLength, u.length].join(' '));
