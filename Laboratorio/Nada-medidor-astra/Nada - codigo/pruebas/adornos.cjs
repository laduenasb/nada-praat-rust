// node pruebas/adornos.cjs: qué notas vecinas roza el intérprete en cada raga, y si alguna es ajena, alpa o forma un giro vetado
const M=require('./cargar.cjs')(['ragas.js','compositor.js','auditor.js','interprete.js']);let mal=0;const N=g=>M.nota(((g%12)+12)%12),L1='SrRgGMmPdDnN';
for(const r in M.RAGAS){const R=M.RAGAS[r],v=M.vecinas(R),q=(a,b)=>L1[M.grado(a)]+(b>a?'/':'\\')+L1[M.grado(b)],escrito=new Set(R.cel.flatMap(c=>c.n.flatMap(x=>(x.kan||[]).map(k=>q(k,x.s))))),veto=new Set((R.aud.prohibe||'').split(/\s+/).filter(x=>x&&!escrito.has(x))),err=new Set(),entra=new Set();
 const ver=(g,d,quien)=>{const k=g+d;if(!R.grados.includes(M.grado(k)))err.add('ajena '+N(k));if(R.alpaG.includes(M.grado(k))&&r!=='Marwa')err.add('alpa '+N(k)+' sobre '+N(g));for(const x of[q(k,g),quien==='vu'||quien==='sube'||v.va(g,k)?q(g,k):''])if(veto.has(x))err.add('giro vetado '+x)};
 for(const k of['baja','sube','vu','entra'])for(const g in v[k])for(const d of v[k][g])ver(+g,d,k);
 // el roce entra desde la nota anterior: anterior -> vecina de arriba -> nota
 for(const f of[...R.cel,...R.pak])f.n.forEach((n,i)=>{const p=f.n[i-1];if(!p||n.kan||n.an||n.gl||p.s>=n.s)return;for(const d of(v.baja[M.grado(n.s)]||[]).filter(d=>v.va(p.s,n.s+d))){entra.add(N(p.s)+'→'+N(n.s+d)+'→'+N(n.s));const x=q(p.s,n.s+d);if(veto.has(x))err.add('entrada vetada '+x+'\\'+L1[M.grado(n.s)])}});
 const T=k=>Object.entries(v[k]).map(([g,a])=>a.map(d=>N(+g+d)+'→'+N(+g)).join(' ')).join(' ');
 console.log(r.padEnd(11),'cae:',T('baja'),'| sube:',T('sube'),'| vuelta:',T('vu'),'\n    entra:',[...entra].join(' '),'\n   ',err.size?'MAL '+[...err].join('; '):'sin contradicciones');mal+=err.size}
process.exit(mal?1:0);
