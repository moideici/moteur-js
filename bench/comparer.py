"""Compare moteur-js à QuickJS, V8, JavaScriptCore et SpiderMonkey, tous sans JIT, sur react-noyau.js.
Chemins par variables : NOTRE, QJS (lit des fichiers .js), JSC (idem), SM (shell js) ; node pour V8. Un moteur absent est ignoré."""
import subprocess,re,os,time,statistics as st
B=os.path.dirname(os.path.abspath(__file__))+'/';T='/tmp/'
NE="const fs=require('fs'),vm=require('vm');for(const f of process.argv.slice(1))vm.runInThisContext(fs.readFileSync(f,'utf8'),f)"
F=[B+'pre.js',B+'react-noyau.js',B+'lancer.js'];open(T+'mjs-att.js','w').write("print('PRET');{const f=__now()+900;while(__now()<f);}")
W=T+'mjs-att.js'
E={'notre':[os.environ.get('NOTRE'),*F[1:],'--memoire'],'QuickJS':[os.environ.get('QJS'),*F,W],'V8':['node','--jitless','-e',NE,*F,W],'JSC':[os.environ.get('JSC'),*F,W],'SM':[os.environ.get('SM'),'--no-ion','--no-baseline','-f',F[0],'-f',F[1],'-f',F[2],'-f',W]}
E={k:c for k,c in E.items() if c[0]}
R={k:[] for k in E};ref=set()
for t in range(7):
  for k,c in E.items():
    env={**os.environ,'JSC_useJIT':'0'}
    if k=='SM': env['LD_LIBRARY_PATH']=os.path.dirname(c[0])
    p=subprocess.Popen(c,stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,text=True,env=env);v=[];sig=[]
    for l in p.stdout:
      if 'PRET' in l:
        time.sleep(.35);m=int(re.search(r'Pss:\s+(\d+)',open(f'/proc/{p.pid}/smaps_rollup').read())[1])/1024;p.kill();break
      if 'empreinte' in l: v.append(float(l.split()[1]));sig.append(l.split('total')[1])
    p.wait();R[k].append(v+[m]);ref.add(''.join(sig))
print('résultats distincts entre moteurs :',len(ref));print('           montage    tout     un  inverse   tout2   RAM Mo')
for k,v in R.items(): print(k.ljust(9),*[f'{st.median(x):8.2f}' for x in zip(*v)],'| min tout',min(x[1] for x in v))
