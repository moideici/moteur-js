print("a"+1+2.5); var o={a:1,b:{c:[1,2,3]}}; print(o.b.c.map(x=>x*2).join("-")); function F(x){this.x=x} F.prototype.g=function(){return this.x+1}; print(new F(4).g());
var s=0; for(var i=0;i<10;i++){ if(i===3) continue; if(i>7) break; s+=i } print(s);
var fs=[]; for(let j=0;j<3;j++) fs.push(()=>j); print(fs.map(f=>f()).join());
var m=new Map(); m.set("a",1).set(o,2); print(m.get("a")+m.get(o)+(m.has("z")?1:0)); try{ null.x }catch(e){ print(e.message) } try { undef } catch(e){print(e.message)}
print([1,2,3,4].reduce((a,b)=>a+b)+" "+[1,2,3].filter(x=>x>1).length+" "+typeof null+typeof F+typeof 1.5); var k=[]; for(var p in {x:1,y:2,3:4}) k.push(p); print(k.join()); print(`t${1+1}é${null}`);
print(Object.keys({...o,z:1}).join()+" "+(0.1+0.2)+" "+(1<<30)+" "+(-1>>>0)+" "+(5%-3)+" "+(-5%3)); function A(){return arguments.length+arguments[1]} print(A(1,2,3)); print(((a,...r)=>r.length)(1,2,3)); (function f(n){return n?f(n-1):print("fin "+n)})(1000);
