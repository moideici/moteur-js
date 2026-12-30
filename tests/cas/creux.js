var r = [], P = function (x) { r.push(String(x)); };
var a = []; a[4294967294] = 'fin'; P(a.length); P(a[4294967294]); P(Object.keys(a)); a[1] = 2; P(Object.keys(a)); P(a.length);
var b = []; b[1e7] = 1; b[0] = 0; P(b.length); P(b[1e7] + b[0]); P(JSON.stringify(Object.keys(b))); b.length = 1; P(b.length); P(b[1e7]); P(JSON.stringify(b));
var c = new Array(1e7); c[9e6] = 3; P(c[9e6]); P(c.length);
P([].map.call(5, x => x).length); P(Array.prototype.filter.call(true, x => x).length); Boolean.prototype[0] = 'b'; Boolean.prototype.length = 1; P(Array.prototype.join.call(true)); delete Boolean.prototype.length;
P(Number.prototype.toString(2)); P(Number.prototype + 1); P(String.prototype.length); P(Boolean.prototype.valueOf()); P(Object.prototype.toString.call(Number.prototype));
print(r.join(' | '));
