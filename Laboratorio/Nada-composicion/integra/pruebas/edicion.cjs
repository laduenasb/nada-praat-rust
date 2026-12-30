// node pruebas/edicion.cjs [parte 1..4] [carpeta src de referencia]
// Receta antigua idéntica · regenerar deja intacto el resto · deshacer · guardar y abrir · reglas sin errores · todas las duraciones
const A=require('assert'),C=require('./cargar.cjs'),path=require('path'),M=C.todo(),J=JSON.stringify,cual=process.argv[2]||'1234';
// 1. Con el código sin tocar, las recetas antiguas (con y sin gestos) dan lo mismo: partitura e interpretación
if(cual.includes('1')){const V=C(['ragas.js','compositor.js','auditor.js','interprete.js'],process.argv[3]||path.join(__dirname,'../../../../Nada - codigo/src'));let n=0;
 for(const f in M.FORMAS)for(const g in V.RAGAS)for(const s of['a1','b2']){const min=n%3===0?45:30,ses={app:'nada',v:6,raga:g,forma:f,inst:['bansuri','sitar','veena','sarangi','voz'][n%5],min,semilla:s,gestos:n%2?[{t:300,tipo:'fuego'},{t:640,tipo:'silencio'},{t:900,tipo:'quedate'}]:[]};
  const a=V.componer(ses),ia=V.interpretar(a,ses.inst),b=M.obra(ses),ib=b.I;delete b.I;delete b.fallos;A(J(a)===J(b),'partitura');A(J(ia)===J(ib),'interpretación');n++}
 console.log('ok  recetas antiguas idénticas:',n)}
// como la app: de varias semillas, la primera sin errores del auditor
const sana=(g,f,m,s)=>{for(let i=0;i<8;i++){const q=M.nuevaSesion(g,f,m,s+(i||''));if(!M.auditar(M.componer(q)).pruebas.some(z=>!z.ok&&z.tipo==='error'))return q}throw Error('sin semilla sana '+g+' '+f+' '+m)};
// 2 y 3. Regenerar partes y frases
const r=M.azar('prueba'),sem=()=>'s'+Math.floor(r()*1e9).toString(36),en=(t,a,b)=>t>=a-1e-6&&t<b-1e-6;
const resto=(S,a,b)=>{const F={};S.notas.forEach(q=>F[q.f]??=q.t);const q=new Set(Object.entries(F).filter(([f,t])=>en(t,a,b)).map(([f])=>+f)),no=x=>!q.has(x.f);return J([S.notas.filter(no),S.perc.filter(e=>!en(e.t,a,b)),S.tan,S.partes,S.sams.filter(t=>!en(t,a,b)),S.pulsos.filter(p=>!en(p.t,a,b)),S.tihais.filter(h=>!en(h.rep[0],a,b)),S.I.notas.filter(no),S.I.sombra.filter(no),S.I.perc.filter(e=>!en(e.o??e.t,a,b)).map(({o,...e})=>e),S.I.aire.filter(e=>!en(e.t+e.d+.031,a,b)),S.I.tan])};
if(cual.includes('2')){let ed=0,nohay=0;
 for(const f in M.FORMAS)for(const g of (process.argv[4]||Object.keys(M.RAGAS).join()).split(','))for(const min of[10,30]){if(min===30&&(ed%3))continue;let ses=sana(g,f,min,'e3'),S=M.obra(ses);const hist=[J(ses)],fir=[J([S.notas,S.I.notas])];
  for(let k=0;k<4;k++){const p=['otra','calma','viva','grave','aguda'][(ed+k)%5];let q;if(k%2===0)q={op:'parte',i:r.de(S.partes.map((x,i)=>i).filter(i=>!['tanpura','silencio'].includes(S.partes[i].id)))};else q={op:'frase',t:r.de(M.trozos(S).filter(u=>!u.fijo)).a};
   const x=M.busca(S,q,p,sem);if(!x){nohay++;continue}const Sx=S.I.perc.some(e=>e.o!=null)?S:{...S,I:M.interpretar({...S,perc:S.perc.map(e=>({...e,o:e.t}))},ses.inst)};A(J(Sx.I.perc.map(({o,...e})=>e))===J(S.I.perc.map(({o,...e})=>e)));const antes=resto(Sx,x.a,x.b);A(M.cumple(p,x.antes,x.despues),p);
   const U=M.obra({...ses,cambios:[...(ses.cambios||[]),x.c]});A.equal(U.fallos,0);A(resto(U,x.a,x.b)===antes,`${g} ${f} ${min} ${J(x.c)}: el resto ha cambiado`);A(J(U.notas)!==J(S.notas));
   const au=M.auditar(U).pruebas.filter(z=>!z.ok&&z.tipo==='error');A.equal(au.length,0,J(au));for(let i=1;i<U.notas.length;i++)A(U.notas[i].t>=U.notas[i-1].t-1e-9);
   ses=M.conCambio(ses,S,x.c);S=M.obra(ses);A.equal(S.fallos,0);A(ses.cambios.every(M.validaCambio));const Z=M.obra(JSON.parse(J(ses)));A(J([Z.notas,Z.I])===J([S.notas,S.I]),'guardar y abrir');hist.push(J(ses));fir.push(J([S.notas,S.I.notas]));ed++;A(M.midi(M.sinPisar(S)).length>100)}
  while(hist.length>1){hist.pop();fir.pop();const Z=M.obra(JSON.parse(hist[hist.length-1]));A(J([Z.notas,Z.I.notas])===fir[fir.length-1],'deshacer')}}
 console.log(`ok  ${ed} cambios aplicados: resto idéntico en partitura e interpretación, 0 errores del auditor, deshacer y guardar/abrir exactos; ${nohay} peticiones sin solución`)}
// 4. Todas las duraciones
if(cual.includes('3')){let d=0,av={};for(const min of[5,10,20,30,45,60])for(const f in M.FORMAS)for(const g in M.RAGAS){const S=M.obra(sana(g,f,min,'d'+min)),P=M.auditar(S).pruebas.filter(z=>!z.ok),e=P.filter(z=>z.tipo==='error');A.equal(e.length,0,`${g} ${f} ${min} ${J(e)}`);P.forEach(z=>av[min+' '+z.id]=(av[min+' '+z.id]||0)+1);d++;for(let t=0;t<S.dur;t+=7.3)A(!/undefined|NaN/.test(M.cuenta(S,t)))}
 console.log('ok ',d,'piezas de 5 a 60 min sin errores; avisos',J(av))}
// 5. Lo que ya no encaja se salta y se cuenta
if(cual.includes('4')){const S=M.obra({...M.nuevaSesion('Yaman','khayal',10,'x'),cambios:[{op:'frase',t:1e4,sem:'a',j:3},{op:'parte',i:15,sem:'b'}]});A.equal(S.fallos,2);for(const c of[null,{op:'x',sem:'a'},{op:'parte',i:-1,sem:'a'},{op:'parte',i:1,sem:'<b>'},{op:'frase',t:NaN,j:1,sem:'a'},{op:'parte',i:1,sem:'a',ges:9}])A(!M.validaCambio(c));console.log('ok  los cambios que no encajan se saltan; los mal formados se rechazan')}
