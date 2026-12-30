function S(x){return Object.is(x,-0)?'-0':''+x}
print([-0+0,-0-0,0*-1,-0*1,0/-5,-5%5,Math.round(-0.2),-(0),+"-0",~~-0,-0-1,-0+-0, 0-0, Math.floor(-0),Math.abs(-0),Math.max(-0,-0),-0/2,1/-Infinity].map(S).join());
var z=-0; print(S(z++)); z=-0; print(S(z--)); z=-0; z-=0; print(S(z)); z=-0; z+= -0; print(S(z)); print(S(-0||-0)); print(S(Number(-0))); print(S(-0%3)); print([5].map(x=>-0).map(S)[0]);
