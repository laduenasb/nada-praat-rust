/* node corre.cjs reales | nada [compositor.js] [salida] [semillas] [prefijo] */
const c=require('./carga.cjs'),m=require('./medir.cjs'),fs=require('fs'),[,,que,src,sal,ns,pre]=process.argv,out=[];
const guarda=(o)=>out.push({id:o.id,raga:o.raga,artista:o.artista,forma:o.forma,tal:o.tal,fam:o.fam,n:o.n,...m.medir(o)});
if(que==='reales'){for(const v of c.lista())guarda(c.real(v,src==='firme'));fs.writeFileSync(sal||'reales.json',JSON.stringify(out))}
else{const M=c.M0(src&&src!=='-'?src:null);for(const r in M.RAGAS)for(let s=0;s<(+ns||2);s++){for(const o of c.nada(M,M.nuevaSesion(r,'khayal',30,(pre||'a')+s),['bada','madhya','drut']))guarda(o);for(const o of c.nada(M,M.nuevaSesion(r,'dhrupad',30,(pre||'a')+s),['chautal']))guarda(o)}fs.writeFileSync(sal||'nada0.json',JSON.stringify(out))}
console.log(out.length);
