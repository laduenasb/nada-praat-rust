/* node transcribe_nada.cjs <salida.json> [semillas] [ragas_nuevos.js] [Raga,Raga]
   Compone con Nāda, pronuncia, dibuja la curva a 10 ms y la pasa por el MISMO notas.js que las grabaciones: así las dos partes pierden las mismas notas rápidas. */
const fs=require('fs'),path=require('path'),R=path.join(__dirname,'../../..'),src=path.join(R,'Nada - codigo/src/');
const Notas=require(path.join(R,'Nada - app/ui/notas.js')),lee=f=>fs.readFileSync(src+f,'utf8');
const [,,sal,ns=3,nuevo,sel]=process.argv;
const codigo=[lee('ragas.js'),nuevo?fs.readFileSync(nuevo,'utf8'):'',...['compositor.js','auditor.js','interprete.js'].map(lee)].join('\n');
const Q=new Function(codigo+'\nreturn{RAGAS,componer,nuevaSesion,FORMAS,interpretar}')();
const REAL={Todi:'Miyan ki todi',Marwa:'Marva',Bhoopali:'Bhupali'},SW='SrRgGmMPdDnN',out=[];
const corta=n=>n.map(q=>[q.t,q.d,q.s,q.ce,q.k,q.du]),sil=(e,n)=>{const o=[];for(let i=0;i<n;i++)if(!e[i]){const a=i;while(i<n&&!e[i])i++;if(i-a>=20)o.push([a/100,i/100])}return o};
for(const r of sel?sel.split(','):Object.keys(Q.RAGAS))for(const f in Q.FORMAS)for(let k=0;k<ns;k++){
 const S=Q.componer(Q.nuevaSesion(r,f,30,'gr'+k)),I=Q.interpretar(S,S.ses.inst),n=Math.ceil(S.dur*100)+1,D={n,c:new Float32Array(n),e:new Uint8Array(n),f:new Uint8Array(n).fill(128),o:null};
 for(const q of I.notas){let j=0;const a=Math.ceil(q.t*100),b=Math.min(n,Math.floor((q.t+Math.min(q.d,q.p[q.p.length-1][0]+.02))*100));for(let i=Math.max(0,a);i<b;i++){const x=i/100-q.t;while(j<q.p.length-2&&q.p[j+1][0]<x)j++;const u=q.p[j],v=q.p[j+1]||u;D.c[i]=v[0]>u[0]?u[1]+(v[1]-u[1])*Math.max(0,Math.min(1,(x-u[0])/(v[0]-u[0]))):u[1];D.e[i]=1}}
 out.push({id:r+f+k,raga:REAL[r]||Q.RAGAS[r].real||r,nada:r,forma:f,artista:'Nāda',escala:Q.RAGAS[r].grados.map(g=>SW[g]).join(''),N:corta(Notas.saca(D)),silN:sil(D.e,n),
  P:S.notas.map((x,i)=>[x.t,x.d,x.s,x.s*100,0,0]),silP:S.notas.slice(1).map((x,i)=>[S.notas[i].t+S.notas[i].d,x.t]).filter(([a,b],i)=>S.notas[i].f!==S.notas[i+1].f||b-a>.35).map(([a,b])=>[a,Math.max(b,a+.5)])})}
fs.writeFileSync(sal,JSON.stringify(out));console.log(out.length,'piezas')
