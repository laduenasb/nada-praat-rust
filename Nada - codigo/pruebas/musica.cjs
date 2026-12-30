// node pruebas/musica.cjs [semillas]
const {RAGAS,componer,auditar,nuevaSesion,FORMAS,interpretar,PISO}=require('./cargar.cjs')(['ragas.js','compositor.js','auditor.js','interprete.js']);
const n=+process.argv[2]||6,sel=(process.argv[3]||Object.keys(RAGAS).join()).split(',');let mal=0,av={},tot=0,ms=0;const fallos={};
for(const r of sel)for(const f in FORMAS)for(const m of[30,45,60])for(let s=0;s<n;s++){
 const x=Date.now(),S=componer(nuevaSesion(r,f,m,'p'+s));ms=Math.max(ms,Date.now()-x);tot++;const A=auditar(S);
 let solapa=0;for(let i=1;i<S.notas.length;i++)if(S.notas[i].t<S.notas[i-1].t+S.notas[i-1].d-1e-6)solapa++;
 const I=interpretar(S,S.ses.inst),mono=v=>v.some((z,i)=>!isFinite(z[0]+z[1])||i&&z[0]<v[i-1][0]),nan=S.notas.some(q=>!isFinite(q.t)||!(q.d>0))||I.notas.some((q,i)=>!isFinite(q.t)||!(q.d>0)||mono(q.p)||mono(q.a)||i&&q.t<I.notas[i-1].t+I.notas[i-1].d-.03)||I.perc.some(q=>!isFinite(q.t)),bajo=S.notas.some(q=>q.s<PISO[S.ses.inst]);
 const ult=S.notas[S.notas.length-1],lateral=ult.t+ult.d>S.dur-8;
 if(!A.ok||solapa||nan||lateral||bajo){mal++;const k=[r,f,A.pruebas.filter(p=>!p.ok&&p.tipo==='error').map(p=>p.id+':'+p.detalle).join(';'),solapa&&'solapa '+solapa,nan&&'curva rota',bajo&&'fuera de registro',lateral&&'fin tarde'].filter(Boolean).join(' ');fallos[k]=(fallos[k]||0)+1}
 A.pruebas.filter(p=>!p.ok&&p.tipo==='aviso').forEach(p=>{const k=p.id+' '+f;av[k]=(av[k]||0)+1})}
console.log({piezas:tot,conError:mal,msMax:ms,avisos:av});Object.entries(fallos).slice(0,25).forEach(x=>console.log(x));
// prueba cruzada
let c=0,ct=0;for(const f in FORMAS)for(let s=0;s<n;s++)for(const[a,b]of[['Bhoopali','Deshkar'],['Deshkar','Bhoopali']]){ct++;const S=componer(nuevaSesion(a,f,30,'x'+s));if(auditar(S,a).ok&&!auditar(S,b).ok)c++}
console.log(`cruzada Bhoopali/Deshkar: ${c}/${ct} distinguidas`);
// gestos: lo ya oído no cambia
let pf=0,pt=0,cam=0;for(const r of sel)for(const f in FORMAS)for(const g of['calma','fuego','quedate','abre','silencio'])for(const t of[200,700,1300]){pt++;const s=nuevaSesion(r,f,30,'g'),A=componer(s),B=componer({...s,gestos:[{t,tipo:g}]});
 const k=(S,h)=>JSON.stringify([S.notas.filter(n=>n.t<h),S.perc.filter(n=>n.t<h),S.cama.filter(n=>n.t<h)]);const oye=S=>JSON.stringify(interpretar(S,S.ses.inst).notas.filter(n=>n.t<t).map(n=>[n.t,n.v,n.p.filter(q=>n.t+q[0]<t),n.pl.filter(q=>n.t+q[0]<t)]));if(k(A,t+1.1)===k(B,t+1.1)&&oye(A)===oye(B))pf++;if(JSON.stringify(A.notas)!==JSON.stringify(B.notas))cam++;if(!auditar(B).ok)console.log('gesto rompe',r,f,g,t,auditar(B).pruebas.filter(p=>!p.ok&&p.tipo=='error').map(p=>p.id+':'+p.detalle).join())}
console.log(`gestos: pasado intacto ${pf}/${pt}; con efecto ${cam}/${pt}`);
const j=nuevaSesion('Yaman','khayal',30,'q');console.log('reproducible',JSON.stringify(componer(j))===JSON.stringify(componer(JSON.parse(JSON.stringify(j)))));
