/* node prueba_nuevos.cjs [semillas] [Raga,…] · los diez borradores por el compositor y el auditor originales, sin tocarlos.
   Además de auditar(): ¿caben los giros en la gramática? ¿se alcanzan las metas? ¿funcionan todos los instrumentos y duraciones? ¿siguen iguales los nueve ragas de antes? */
const fs=require('fs'),path=require('path'),src=path.join(__dirname,'../../../Nada - codigo/src/'),lee=f=>fs.readFileSync(src+f,'utf8');
const carga=x=>new Function([lee('ragas.js'),x,...['compositor.js','auditor.js','interprete.js'].map(lee)].join('\n')+'\nreturn{RAGAS,componer,auditar,nuevaSesion,FORMAS,interpretar,PISO,LT,nota,grado}')();
const Q=carga(fs.readFileSync(path.join(__dirname,process.env.EXTRA||'ragas_nuevos.js'),'utf8')+'\n;'),B=carga('');
const n=+process.argv[2]||6,viejos=Object.keys(B.RAGAS),sel=process.argv[3]?process.argv[3].split(','):Object.keys(Q.RAGAS).filter(r=>!viejos.includes(r));let mal=0,tot=0;
for(const r of sel){const R=Q.RAGAS[r],pe=[],P=(R.aud.prohibe||'').split(' ').filter(Boolean).map(x=>[Q.LT[x[0]],x[1]==='/'?1:-1,Q.LT[x[2]],x]);
 for(const c of['pak','cel','cierre','mukhda','antara','tihai'])for(const f of R[c]){if(f.n.some(q=>!R.grados.includes(Q.grado(q.s))))pe.push('ajena en '+f.k);for(let i=1;i<f.n.length;i++)for(const p of P)if(Q.grado(f.n[i-1].s)===p[0]&&Q.grado(f.n[i].s)===p[2]&&Math.sign(f.n[i].s-f.n[i-1].s)===p[1])pe.push(p[3]+' en '+f.k);if(c!=='cel'&&c!=='tihai'&&!R.nyasG.includes(Q.grado(f.z)))pe.push(c+' no reposa: '+f.k)}
 for(const m of[...R.metas,...R.vuelta])if(R.cel.filter(c=>c.z===m).length<3)pe.push('pocas llegadas a '+Q.nota(m));
 const k=R.cel.map(c=>c.k);if(new Set(k).size<k.length)pe.push('giros repetidos: '+k.filter((x,i)=>k.indexOf(x)<i));for(const c of R.cel)if(!R.cel.some(d=>d.a===c.z&&d!==c))pe.push('sin salida: '+c.k);
 const e={},av={},hu=[];let t0=0;
 for(const f in Q.FORMAS)for(const[mi,ins]of[[30],[45],[60],...(f==='khayal'?[[30,'voz'],[30,'sarangi']]:[])])for(let s=0;s<n;s++){tot++;t0++;const S=Q.componer(Q.nuevaSesion(r,f,mi,'n'+s,ins)),A=Q.auditar(S),I=Q.interpretar(S,S.ses.inst);let x=A.pruebas.filter(p=>!p.ok&&p.tipo==='error').map(p=>p.id+' '+p.detalle.slice(0,60));
  if(S.notas.some((q,i)=>!isFinite(q.t)||!(q.d>0)||i&&q.t<S.notas[i-1].t+S.notas[i-1].d-1e-6)||I.notas.some(q=>!isFinite(q.t+q.d)||q.p.some(z=>!isFinite(z[0]+z[1]))))x.push('tiempos rotos');if(S.notas.some(q=>q.s<Q.PISO[S.ses.inst]))x.push('fuera de registro');const u=S.notas[S.notas.length-1];if(u.t+u.d>S.dur-8)x.push('fin tarde');
  if(x.length)mal++;x.forEach(y=>e[f+': '+y]=(e[f+': '+y]||0)+1);A.pruebas.filter(p=>!p.ok&&p.tipo==='aviso').forEach(p=>av[p.id+' '+f]=(av[p.id+' '+f]||0)+1)}
 console.log(r,`${R.cel.length} giros;`,`${t0} piezas; errores`,JSON.stringify(e),'avisos',JSON.stringify(av),pe.length?'\n   LÉXICO '+pe.join('; '):'')}
let ig=0,ti=0;for(const r of viejos)for(const f in B.FORMAS){ti++;if(JSON.stringify(Q.componer(Q.nuevaSesion(r,f,30,'z')))===JSON.stringify(B.componer(B.nuevaSesion(r,f,30,'z'))))ig++}
console.log(`total ${tot} piezas, con error ${mal}; ragas de antes intactos ${ig}/${ti}`);
