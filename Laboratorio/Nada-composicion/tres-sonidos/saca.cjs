/* Cada nota larga partida en tres: nacer (llegada), sostener (centro) y disolver (salida). node saca.cjs real | node saca.cjs nada <src> <semillas> <salida> */
const K=require('../juez/comun.cjs'),{fs,path}=K,O=[];
function fases(M){const{c,e,N}=M,F=[],Q=N.filter(q=>!q.k);
 Q.forEach((q,ix)=>{if(q.d<.35)return;const a=Math.round(q.t*100),b=Math.round((q.t+q.d)*100),cen=q.ce,p=Q[ix-1],s=Q[ix+1],hu=p?q.t-p.t-p.d:9,hs=s?s.t-q.t-q.d:9;
  let ini=a;while(ini>0&&e[ini-1]&&a-ini<30)ini--;let fin=b;while(fin<M.n&&e[fin]&&fin-b<30)fin++;
  const at=i=>i>=0&&i<M.n&&e[i]?c[i]-cen:NaN,nuevo=hu>.35,ult=hs>.35;
  // nacer
  const n0=at(ini+2),L=[];let asi=NaN;for(let i=a-15;i<a+35&&i<b;i++){const x=at(i);if(!isNaN(x)&&Math.abs(x)<25){let ok=1;for(let j=0;j<6;j++)if(!(Math.abs(at(i+j))<30))ok=0;if(ok){asi=(i-Math.max(ini,a-15))/100;break}}}
  let pasa=0;for(let i=a;i<a+25&&i<b;i++){const x=at(i)*Math.sign(-(n0||1));if(x>pasa)pasa=x}
  let vel=0;for(let i=a-15;i<a+10;i++){const v=Math.abs(at(i+2)-at(i-2))/.04;if(v>vel)vel=v}
  // sostener
  const w=[];for(let i=a+12;i<b-12;i++){const x=at(i);if(!isNaN(x))w.push(x)}if(w.length<10)return;const m=K.media(w),n=w.length;let sxy=0,sxx=0;w.forEach((x,i)=>{sxy+=(i-n/2)*(x-m);sxx+=(i-n/2)**2});const pen=sxy/sxx*100,r=w.map((x,i)=>x-m-pen/100*(i-n/2));let cr=0;for(let i=1;i<n;i++)if(r[i]*r[i-1]<0)cr++;
  const rk=[...r].sort((x,y)=>x-y),amp=rk[Math.floor(.95*n)]-rk[Math.floor(.05*n)],mit=n>>1,d1=K.desv(r.slice(0,mit)),d2=K.desv(r.slice(mit));
  // disolver
  const z=at(fin-3),sale=at(b-1),hb=at(b-10);let ve2=0;for(let i=b-12;i<b+12;i++){const v=Math.abs(at(i+2)-at(i-2))/.04;if(v>ve2)ve2=v}
  F.push({s:q.s,d:q.d,nuevo,ult,t:q.t,na:[n0,Math.abs(n0),asi,pasa,Math.log2(vel+20)],so:[Math.log2(q.d),pen,Math.log2(K.desv(r)+1),Math.log2(amp+2),cr/(n/100),Math.log2((d2+1)/(d1+1)),m],di:[ult?z:NaN,ult?Math.abs(z):NaN,hb,Math.log2(ve2+20),ult?1:0,ult?Math.min(hs,6):NaN]})});return F}
if(process.argv[2]==='real'){const A=JSON.parse(fs.readFileSync(path.join(K.RAIZ,'Nada - app/ui/autrim.json'))),C=JSON.parse(fs.readFileSync(path.join(K.LAB,'catalogo.json'))).videos;
 for(const v of C){const a=A[v.archivo];if(!a||a.duplicate||K.RESERVA.includes(a.artist))continue;const D=K.Notas.aplica(K.Notas.abre(JSON.parse(fs.readFileSync(path.join(K.LAB,'medidas-eje',v.resultado)))),[]);O.push({un:v.resultado.slice(0,3),gr:a.artist,raga:v.archivo.split('/')[0],dhr:a.artist==='Uday Bhawalkar',F:fases(K.mide(D.c,D.e))})}
 fs.writeFileSync('real.json',JSON.stringify(O))}
else if(process.argv[2]==='audio'){const[,,,dir,sal]=process.argv;for(const f of fs.readdirSync(dir).filter(f=>f.endsWith('.json'))){const D=K.Notas.aplica(K.Notas.abre(JSON.parse(fs.readFileSync(path.join(dir,f)))),[]),F=fases(K.mide(D.c,D.e)),r=f.slice(0,-5);for(const[k,a,b]of[['a',0,150],['b',150,300]])O.push({un:r+k,gr:r,raga:r,F:F.filter(q=>q.t>=a&&q.t<b)})}fs.writeFileSync(sal,JSON.stringify(O))}
else{const[,,,src,sem,sal]=process.argv,M=K.carga(path.resolve(src)),R=JSON.parse(fs.readFileSync(path.join(__dirname,'../juez/cache/ruido.json')));
 for(const r of['Bhairav','Deshkar','Todi','Bhimpalasi','Marwa','Yaman','Bhoopali','Kamod','Malkauns'])for(const s of sem.split(',')){const S=M.componer(M.nuevaSesion(r,'khayal',20,s,'voz')),I=M.interpretar(S,'voz'),q=K.curva(I,S.dur,'voz'),g=K.degrada(q.c,q.e,R,r+s),F=fases(K.mide(g.c,g.e));for(const[k,a,b]of[['a',0,400],['b',400,800],['c',800,1100]])O.push({un:r+s+k,gr:r,raga:r,F:F.filter(f=>f.t>=a&&f.t<b)})}
 fs.writeFileSync(sal,JSON.stringify(O))}
console.log(O.length,'unidades',O.reduce((x,o)=>x+o.F.length,0),'notas');
