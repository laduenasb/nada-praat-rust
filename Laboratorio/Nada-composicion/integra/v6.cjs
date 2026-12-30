// Las recetas antiguas (v:6) suenan igual con el motor congelado: partitura, interpretación y ajustes. node v6.cjs
const fs=require('fs'),p=require('path'),I=p.join(__dirname,'src/'),V=p.join(__dirname,'../../../Versiones anteriores/Antes de componer con el corpus 2026-12-25/Nada - codigo/src/');
const c=(d,L,x)=>new Function(L.map(f=>fs.readFileSync(d+f,'utf8')).join('\n')+'\nreturn{'+x+'}')();
const A=c(V,['ragas.js','compositor.js','auditor.js','interprete.js','ajustes.js'],'RAGAS,FORMAS,componer,interpretar,ajustes'),B=c(I,['ragas.js','compositor.js','auditor.js','interprete.js','ajustes.js','v6.js','motor.js','edicion.js'],'obra,ajustes,VERSION');
let n=0,mal=0;for(const r in A.RAGAS)for(const f in A.FORMAS){const s={app:'nada',v:6,raga:r,forma:f,inst:A.FORMAS[f].inst,min:30,semilla:'z'+n,gestos:n%2?[{t:300,tipo:'calma'}]:[]},x=A.componer(s);x.I=A.interpretar(x,s.inst);const y=B.obra(s);n++;
 const k=S=>JSON.stringify([S.notas,S.perc,S.tan,S.partes,S.sams,S.I]);if(k(x)!==k(y)||JSON.stringify(A.ajustes(r,s.inst))!==JSON.stringify(B.ajustes(r,s.inst,6))){mal++;console.log('distinta',r,f)}}
console.log(`recetas v6 idénticas: ${n-mal}/${n}; versión nueva ${B.VERSION}`);process.exit(mal?1:0);
