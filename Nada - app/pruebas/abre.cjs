/* Abre las grabaciones de una COPIA de la biblioteca sin volver a medir. NADA_DATOS=copia PUERTO=n TABLA=tabla.json node abre.cjs [desde] [paso] */
const t=JSON.parse(require('fs').readFileSync(process.env.TABLA,'utf8'));
(async()=>{const{ev,log,esp}=await require('./cdp.cjs')();await esp(4000);let O=0,mal=0,c=0,n=0;for(const v of t.filter((_,i)=>i%(+process.argv[3]||1)===(+process.argv[2]||0))){O++;const id=v.autrim.slice(0,16);
 const r=await ev(`for(let k=0;k<80&&typeof carga!=='function';k++)await new Promise(r=>setTimeout(r,100));await carga(${JSON.stringify(id)});for(let k=0;k<100&&!(D&&el.readyState>0&&CA);k++)await new Promise(r=>setTimeout(r,50));
  const i=informeEstudio(),x=document.body.innerText;return{v:med.v,sa:D.sa,o:med.sa_origen,notas:NT.length,cor:(F.correcciones||[]).length,dur:Math.abs(D.n/100-el.duration)<.3,raro:/undefined|NaN/.test(x),frase:/encajar la curva de AUTRIM/.test(document.body.textContent),inf:JSON.stringify(i).length}`);
 const ok=r&&r.v===2&&r.o&&r.notas>50&&r.dur&&!r.raro&&r.inf>1000;if(!ok){mal++;console.log('MAL',v.archivo,JSON.stringify(r))}else{c+=r.cor;n+=r.frase}}
 console.log(O,'abiertas,',mal,'mal · dicen de dónde sale el Sa:',n,'· correcciones',c,'· errores',log.filter(x=>/error|exception/i.test(JSON.stringify(x))).length);process.exit(mal?1:0)})();
