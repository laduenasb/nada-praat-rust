// el auditor debe suspender piezas rotas a propósito
const M=require('./cargar.cjs')(['ragas.js','compositor.js','auditor.js']);let mal=0;
const prueba=(n,raga,forma,id,romper)=>{const S=M.componer(M.nuevaSesion(raga,forma,30,'neg')),a=M.auditar(S);if(!a.ok){console.log('BASE MAL',n,a.pruebas.filter(p=>!p.ok).map(p=>p.id));mal++;return}romper(S);const p=M.auditar(S).pruebas.find(p=>p.id===id);if(p.ok)mal++;console.log(p.ok?'NO DETECTA':'detecta',n,'·',p.detalle)};
const fin=(S)=>S.notas.filter(n=>n.z&&!n.r);
prueba('nota ajena','Malkauns','khayal','grados',S=>S.notas[50].s=7);
prueba('Pa→Dha entre frases ligadas','Bhimpalasi','khayal','enlaces',S=>{const i=S.notas.findIndex((n,i)=>i>9&&n.z);S.notas[i].s=7;S.notas[i+1].s=9;S.notas[i+1].t=S.notas[i].t+S.notas[i].d});
prueba('Ma tivra sin Pa','Kamod','khayal','enlaces',S=>{const n=S.notas.find((n,i)=>i&&M.grado(n.s)===4);n.s=6});
prueba('reposo en Dha','Yaman','contemplativa','nyas',S=>fin(S)[5].s=9);
prueba('Pa descendente en Bhoopali','Bhoopali','contemplativa','nyas',S=>{const z=fin(S)[5],i=S.notas.indexOf(z);z.s=7;S.notas[i-1].s=9});
prueba('melodía tarde al sam','Marwa','khayal','sam',S=>S.notas.find(n=>n.r==='sam').t+=.002);
prueba('tihai con una nota distinta','Yaman','instrumental','tihai',S=>S.notas.find(n=>n.r==='tihai').s+=12);
prueba('bombo en khali de ektaal','Bhairav','khayal','tala',S=>S.perc.push({t:S.pulsos.find(p=>p.n===12&&p.m===2).t,b:'kick',v:1}));
prueba('matra perdida','Bhairav','instrumental','tala',S=>S.pulsos.splice(20,1));
prueba('sin giros firma 5 min','Marwa','contemplativa','firma',S=>S.notas.forEach(n=>{if(n.t>300&&n.t<620)n.f=Math.random()}));
prueba('pieza corta','Yaman','khayal','dura',S=>S.dur=1500);
prueba('un solo bucle','Deshkar','contemplativa','repite',S=>{const b=S.notas.slice(0,6);S.notas.forEach((n,i)=>{n.s=b[i%6].s;n.f=Math.floor(i/6)})});
process.exit(mal?1:0);
