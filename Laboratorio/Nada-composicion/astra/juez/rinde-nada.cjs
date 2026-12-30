/* node rinde-nada.cjs salida.json '{"src":"...","semillas":["j1","j2"],"formas":["khayal",...],"ragas":[...],"ins":"voz","min":30,"var":0,"copia":1}' */
const K=require('./comun.cjs'),D=require('./copia.cjs'),{fs,path}=K,o=JSON.parse(process.argv[3]);
const N=K.carga(o.src,o.orden),R=JSON.parse(fs.readFileSync(path.join(__dirname,'cache/ruido.json'))),TR={alap:'alap',bada:'lento',vilambit:'lento',madhya:'vivo',drut:'vivo'},TD={alap:'dhr-alap',jor:'dhr-alap',jhala:'dhr-alap',chautal:'dhr-tala'};
let real=null,W=null;if(o.copia){real=JSON.parse(fs.readFileSync(path.join(__dirname,'cache/real.json')));W=D.pesos(real.map(v=>v.notas));real=real.map(v=>D.ficha(v.notas))}
const O=[];for(const forma of o.formas)for(const raga of o.ragas||Object.keys(N.RAGAS))for(const sem of(forma==='khayal'?o.semillas:o.semillas.slice(0,o.otras||1))){
 const ins=o.ins==='propio'?N.FORMAS[forma].inst:o.ins||'voz',S=N.componer(N.nuevaSesion(raga,forma,o.min||30,sem,ins)),I=N.interpretar(S,ins),esc=N.RAGAS[raga].grados,q=K.curva(I,S.dur,ins),T=forma==='dhrupad'?TD:TR,tr=[];
 S.partes.forEach((p,i)=>{const f=(S.partes[i+1]||{t:S.dur}).t,es=T[p.id];if(!es)return;const u=tr[tr.length-1];if(u&&u[2]===es&&Math.abs(u[1]-p.t)<1)u[1]=f;else tr.push([p.t,f,es])});
 const d=K.degrada(q.c,q.e,R,raga+forma+sem),M=K.mide(d.c,d.e),notas=K.cort(M.N),x={raga,forma,semilla:sem,ins,esc,vent:K.ventanas(M,tr,esc,d.c,d.e),tramos:tr};
 if(o.var){const M0=K.mide(q.c,q.e);x.cruda=K.ventanas(M0,tr,esc,q.c,q.e);const d2=K.degrada(q.c,q.e,R,raga+forma+sem,2,4),M2=K.mide(d2.c,d2.e);x.doble=K.ventanas(M2,tr,esc,d2.c,d2.e)}
 // extractos: hasta 10 min seguidos de un mismo estrato, del tamano de un video
 x.ext=tr.map(([a,b,es])=>{const f=Math.min(b,a+600);return{es,a,b:f,notas:notas.filter(n=>n[0]>=a&&n[0]<f)}}).filter(e=>e.b-e.a>=120);
 if(o.copia)x.ext.forEach(e=>{const F=D.ficha(e.notas);let m={bits:0,notas:0};for(const r of real){const y=D.alinea(F,r,W);if(y.bits>m.bits)m=y}e.copia={bits:m.bits,notas:m.notas}});
 if(N.auditar)try{x.audita=!!N.auditar(S).ok}catch(e){x.audita=null}
 O.push(x)}
fs.writeFileSync(process.argv[2],JSON.stringify(O));
