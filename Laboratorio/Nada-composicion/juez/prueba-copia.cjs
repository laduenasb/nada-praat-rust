/* Prueba positiva del juez D: mete un trozo real en una pieza de Nada (en notas y en curva) y mira si salta. node prueba-copia.cjs */
const K=require('./comun.cjs'),D=require('./copia.cjs'),{fs,path}=K,V=JSON.parse(fs.readFileSync(path.join(__dirname,'cache/real.json'))),W=D.pesos(V.map(v=>v.notas)),F=V.map(v=>D.ficha(v.notas)),B=JSON.parse(fs.readFileSync(path.join(__dirname,'cache/copia.json')));
const U={aviso:36,copia:42},N=K.carga(process.argv[2]||path.join(K.RAIZ,'Nada - codigo/src')),R=JSON.parse(fs.readFileSync(path.join(__dirname,'cache/ruido.json'))),rnd=K.azar(5),dev=V.map((v,i)=>i).filter(i=>!V[i].reserva&&V[i].es!=='dhrupad');
const P=['Yaman','Bhairav','Malkauns'].map(r=>{const S=N.componer(N.nuevaSesion(r,'khayal',30,'pc','voz'));const q=K.curva(N.interpretar(S,'voz'),S.dur,'voz');return q});
const nn=P.map((q,i)=>{const d=K.degrada(q.c,q.e,R,'pc'+i);return K.cort(K.mide(d.c,d.e).N).filter(n=>n[0]>200&&n[0]<600)});
const out={notas:{},curva:{}};
for(const L of[6,8,10,12,15,20]){let h=[0,0],n=60,s=[];for(let k=0;k<n;k++){const i=dev[Math.floor(rnd()*dev.length)],a=V[i].notas,j=Math.floor(rnd()*(a.length-L-1)),te=.8+.45*rnd(),tr=rnd()<.5?0:5;let t=0;const base=nn[k%3],p=Math.floor(base.length/2),z=[];let t0=base[p][0];
  for(let m=j;m<j+L;m++){const io=Math.min(3,a[m+1][0]-a[m][0])*te*Math.exp(.12*rnd.g());if(rnd()>.05)z.push([t0+t,Math.min(io,a[m][1]*te),a[m][2]+tr,0]);t+=io}
  const x=[...base.slice(0,p),...z,...base.slice(p).map(q=>[q[0]+t,q[1],q[2],q[3]])],y=D.alinea(D.ficha(x),F[i],W);s.push(y.bits);h[0]+=y.bits>U.aviso;h[1]+=y.bits>U.copia}out.notas[L]={aviso:h[0]/n,copia:h[1]/n,mediana_bits:K.med(s)}}
const C=JSON.parse(fs.readFileSync(path.join(K.LAB,'catalogo.json'))).videos;
for(const L of[4,8,12,20]){let h=[0,0],n=24,s=[],nt=[];for(let k=0;k<n;k++){const i=dev[Math.floor(rnd()*dev.length)],m=JSON.parse(fs.readFileSync(path.join(K.LAB,'medidas-eje',V[i].id+'.json'))),G=K.Notas.aplica(K.Notas.abre(m),[]),a=Math.floor((V[i].dur*.3+rnd()*V[i].dur*.5)*100),q=P[k%3],c=q.c.slice(20000,60000),e=q.e.slice(20000,60000);
  c.set(G.c.subarray(a,a+L*100),20000);e.set(G.e.subarray(a,a+L*100).map(x=>x?1:0),20000);const d=K.degrada(c,e,R,'z'+k),M=K.cort(K.mide(d.c,d.e).N),y=D.alinea(D.ficha(M),F[i],W);s.push(y.bits);nt.push(V[i].notas.filter(z=>z[0]*100>=a&&z[0]*100<a+L*100).length);h[0]+=y.bits>U.aviso;h[1]+=y.bits>U.copia}out.curva[L+' s']={aviso:h[0]/n,copia:h[1]/n,mediana_bits:K.med(s),notas:K.med(nt)}}
console.log(JSON.stringify(out,null,1));
