/* Nāda · compositor. Función pura: sesión -> partitura.
   sesión = {raga,forma,inst,min,semilla,gestos:[{t,tipo}]}. Aquí solo hay gramática y forma; la pronunciación está en interprete.js. Los gestos solo cambian decisiones posteriores a su instante,
   así que recomponer entera la pieza deja intacto lo ya oído. */
const VERSION=7;
/* Forma medida en 88 extractos de canto (Laboratorio/Nada-composicion/forma). Cada interruptor es un cambio que se puede quitar:
   tempo: la matra se acorta despacio y nunca retrocede · aire: silencios cortos y frecuentes, notas sostenidas también con tala ligero ·
   ciclo: en el tempo lento se calla tras el sam y la densidad crece hacia el siguiente · dhrupad: sin taan, más lento y sostenido · registro: el esbozo inicial ya abre el registro; el drut expone abajo antes de subir ·
   finales: no toda frase acaba en la nota del capítulo; muchas bajan a otro reposo del raga */
const PF={tempo:1,aire:1,ciclo:1,dhrupad:1,registro:1,finales:1,alankar:0}; // experimental: no mejoró E vivo
const LENTA={bada:.009,madhya:.012,drut:.015,chautal:.02}; // cuánto se acorta la matra por minuto: mediana medida 1,0, 0,6, 0,7 y 2,3 %; dentro del reparto entre cantantes
const MARGEN=1.1; // segundos que un gesto tarda en actuar: la entrada de la frase (0,42) y la toma de aire (0,65) ya pueden estar sonando
function azar(seed){let a=2166136261;for(const c of String(seed)){a^=c.charCodeAt(0);a=Math.imul(a,16777619)}
 const f=()=>{a=a+0x6D2B79F5|0;let t=Math.imul(a^a>>>15,1|a);t=t+Math.imul(t^t>>>7,61|t)^t;return((t^t>>>14)>>>0)/4294967296};
 f.r=(x,y)=>x+(y-x)*f();f.de=v=>v[Math.floor(f()*v.length)];return f}
const mez=(a,b,x)=>a+(b-a)*x,lim=(x,a,b)=>Math.min(b,Math.max(a,x));
const FORMAS={
 contemplativa:{nombre:'Contemplativa',desc:'Alap extenso, sin percusión. Todo ocurre alrededor del silencio.',inst:'bansuri',
  plan:[['tanpura',.022],['alap',.69],['pulso',.12],['regreso',.14],['silencio',.028]]},
 instrumental:{nombre:'Instrumental',desc:'Alap, jor y jhala; después la tabla, hasta el tihai final.',inst:'sitar',
  plan:[['tanpura',.012],['alap',.29],['jor',.13],['jhala',.06],['vilambit',.2],['madhya',.13],['drut',.09],['regreso',.065],['silencio',.023]]},
 dhrupad:{nombre:'Dhrupad',desc:'Alap, jor y jhala a solas; después el pakhawaj y una composición en chautal: la forma de la rudra veena.',inst:'veena',
  plan:[['tanpura',.012],['alap',.42],['jor',.18],['jhala',.07],['chautal',.215],['regreso',.08],['silencio',.023]]},
 khayal:{nombre:'Khayal',desc:'Una composición lenta que vuelve siempre al sam, y otra rápida con taans.',inst:'bansuri',
  plan:[['tanpura',.012],['alap',.09],['bada',.47],['madhya',.16],['drut',.17],['regreso',.075],['silencio',.023]]}};
const PARTES={
 tanpura:['Tanpura','Solo el bordón. El oído encuentra Sa.'],alap:['Alap','Sin pulso. Las notas del raga se presentan de una en una.'],
 pulso:['Pulso insinuado','Aparece un latido suave, todavía sin tala.'],jor:['Jor','El alap encuentra un pulso y empieza a caminar.'],
 jhala:['Jhala','Cada nota queda envuelta en el repique agudo de Sa.'],vilambit:['Gat lento','Entra la tabla. La frase principal siempre cae en el sam.'],
 bada:['Bada khayal','Composición lenta: improvisar, y volver juntos al sam.'],madhya:['Laya media','El mismo raga camina más ligero y juega con el ritmo.'],
 chautal:['Dhrupad en chautal','Entra el pakhawaj, con doce tiempos.'],
 drut:['Drut','Composición rápida. Aparecen los taans, carreras de notas.'],regreso:['Regreso','La música desciende hacia Sa y se va vaciando.'],
 silencio:['Hacia el silencio','Queda la tanpura. Después, lo que haya cuando cesa.']};

/* registro que cada instrumento alcanza, contado en semitonos desde su Sa medio */
const PISO={bansuri:-8,sitar:-12,veena:-14,sarangi:-10,voz:-9};
function componer(ses,R=RAGAS[ses.raga]){
 const F=FORMAS[ses.forma],piso=PISO[ses.inst]||-12,rnd=azar(VERSION+ses.raga+ses.forma+ses.min+'·'+ses.semilla),total=ses.min*60;
 const S={v:VERSION,ses,dur:total,notas:[],perc:[],tan:[],cama:[],partes:[],caps:[],pulsos:[],sams:[],tihais:[]};
 const gest=(ses.gestos||[]).slice().sort((a,b)=>a.t-b.t);let gi=0;
 let t=0,ult=0,bias=0,pedir=null,callar=false,eco=false,fid=0,parte='';
 const recientes=[],corridos=[],usados={};let uf=0;
 function escuchar(en=t){while(gi<gest.length&&gest[gi].t+MARGEN<=en){const g=gest[gi++].tipo;
  if(g==='calma')bias=lim(bias-.16,-.48,.48);else if(g==='fuego')bias=lim(bias+.16,-.48,.48);else if(g==='silencio')callar=true;else if(g==='eco')eco=true;else if(g==='ecofin')eco=false;else pedir=g}}
 const E=e=>lim(e+bias,.02,1);
 const lar=ses.inst==='veena'?1.12:1; // la cuerda grave del dhrupad se deja sonar más

 const degOk=(q)=>{const z=q[q.length-1];let i=q.length-2;while(i>=0&&q[i].s===z.s)i--;const p=q[i];if(!R.nyasG.includes(grado(z.s)))return false;const f=R.finG[grado(z.s)];return!f||!p||(f==='baja'?p.s>=z.s:p.s<=z.s)};
 const unir=L=>{let o=[];for(const f of L){const n=f.n.map(x=>({...x}));if(o.length&&o[o.length-1].s===n[0].s){const a=o[o.length-1],b=n.shift();a.sl=b.sl;a.br=a.br||b.br;a.an=a.an||b.an;a.kan=a.kan||b.kan}o.push(...n)}return o};
 /* en la cuerda pulsada, que no gasta aire, la cima de la frase llega tarde. En las voces no hace falta pedir nada: el arco sale solo */
 const cuerda=ses.inst==='veena'||ses.inst==='sitar',CIMA=2.6;
 const arcoDe=q=>{if(!cuerda||q.length<3)return 0;const v=q.map(x=>x.s),m=v.reduce((a,x)=>a+x,0)/v.length,hi=Math.max(...v);return hi-Math.min(...v)<2?0:CIMA*v.lastIndexOf(hi)/(v.length-1)+.3*lim(v[v.length-1]-m,-2,2)};
 /* cadena: une giros que comparten nota y termina en la meta */
 function cadena(meta,{min=2,max=4,lo=-9,hi=24,idea=null,desde=ult,libre=false}={}){
  const C=R.cel.filter(c=>c.lo>=lo&&c.hi<=hi);let mejor=null,mp=-1e9;
  for(let k=0;k<70;k++){
   const ini=C.filter(c=>Math.abs(c.a-desde)<=(k<45?2:7));if(!ini.length)continue;
   const L=[(idea&&rnd()<.35&&Math.abs(idea.a-desde)<=7&&idea.lo>=lo&&idea.hi<=hi)?idea:rnd.de(ini)];const n=min+Math.floor(rnd()*(max-min+1));
   for(let i=1;i<max+3;i++){const z=L[L.length-1].z;if(L.length>=n&&z===meta)break;
    const sig=C.filter(c=>c.a===z&&!L.includes(c));if(!sig.length)break;
    const cerca=L.length>=n-1?sig.filter(c=>c.z===meta):[];L.push(cerca.length?rnd.de(cerca):rnd.de(sig))}
   const q=unir(L);if(q.length<2||!degOk(q))continue;
   const key=L.map(c=>c.k).join('+'),z=L[L.length-1].z;
   const p=(z===meta?5:libre?1:0)+(idea&&L.includes(idea)?1.3:0)-(recientes.includes(key)?6:0)-L.reduce((a,c)=>a+(usados[c.k]||0),0)/L.length*.6-Math.abs(L.length-n)*.3+arcoDe(q)+1.8*q.filter(x=>x.s===meta).length/q.length+rnd()*1.6;
   if(p>mp){mp=p;mejor={k:key,n:q,L}}}
  if(!mejor){const p=rnd.de(R.pak);mejor={k:p.k,n:p.n.map(x=>({...x})),L:[]}}
  anotar(mejor);return mejor}
 /* crecer: repetir la frase anterior y llevarla un giro más allá, como hacen los cantantes al desarrollar una idea */
 function crece(p,lo,hi){if(!p.L||!p.L.length||p.n.length>8)return null;const z=p.n[p.n.length-1].s,C=R.cel.filter(c=>c.a===z&&c.lo>=lo&&c.hi<=hi&&!p.L.includes(c)&&degOk(unir([...p.L,c])));if(!C.length)return null;
  const c=rnd.de(C),L=[...p.L,c],f={k:L.map(x=>x.k).join('+'),n:unir(L),L};if(recientes.includes(f.k))return null;anotar(f);return f}
 function anotar(f){recientes.push(f.k);if(recientes.length>40)recientes.shift();for(const k in usados)usados[k]*=.93;(f.L||[]).forEach(c=>usados[c.k]=(usados[c.k]||0)+1)}
 function firma(lo,hi){let P=R.pak.filter(p=>p.lo>=lo&&p.hi<=hi);if(!P.length)P=[R.pak[0]];
  const nue=P.filter(p=>!recientes.slice(-9).includes(p.k));const p=rnd.de(nue.length?nue:P),f={k:p.k,n:p.n.map(x=>({...x})),L:[]};anotar(f);uf=t;return f}
 /* duraciones libres: se alarga lo que reposa, lo débil pasa */
 function libre(q,e,fin=1,foco=null){return q.map((x,i)=>{const z=i===q.length-1,g=grado(x.s);
   let d=z?mez(4.6,2.1,e)*fin:(x.br||x.sl||x.an)?mez(2.3,1.1,e):mez(.42,.24,e)*(rnd()<.2?2.9:1); // las notas de paso son breves; de vez en cuando una se demora
   if(!z&&foco!=null)d*=x.s===foco?(PF.finales&&(ses.forma==='khayal'||ses.forma==='dhrupad')?1.2:1.6):.85;
   if(!i&&!z&&R.nyasG.includes(g)&&rnd()<.55)d*=2.4; // a menudo la frase se posa ya en su primera nota
   if(R.alpaG.includes(g)&&!z)d*=.6;else if(R.vadiG.includes(g)&&!z)d*=1.25;else if(!R.nyasG.includes(g))d*=.7;
   // las duraciones reales de los reposos tienen cola larga: mediana 1,5 s, media 2,5 s, máximo 16,7 s (Gulati et al., ICMC 2014)
   const az=Math.exp((z?.5:.62)*(rnd()+rnd()+rnd()-1.5));if(z&&e<.34&&R.vadiG.includes(g)&&rnd()<.22)d*=1.9;return Math.max(.16,d*az*(z&&ses.inst==='veena'?.75:lar))})}
 let PU=0; // en el dhrupad la nota larga se vuelve a pulsar: la mano derecha no se detiene
 function emitir(q,D,o={}){const id=++fid;q.forEach((x,i)=>{const z=i===q.length-1;if(z&&o.cae!=null)t=o.cae;const paso=D[i],d=z?paso-Math.min(.12,paso*.2):paso;
   S.notas.push({t,d,s:x.s,v:Math.min(1.08,(x.ac?1.18:1)*(o.v||.8)*(z?.95:rnd.r(.86,1))*(o.oleada?.84+.3*Math.sin(Math.PI*Math.min(1,(i+1)/q.length*1.15)):1)),f:id,z,r:z&&o.cae!=null&&o.rol==='mukhda'?'sam':o.rol||'',rap:!!o.rap,gk:o.gk?(typeof o.gk==='number'?o.gk:o.gk[i]||0):0,kan:x.kan,an:x.an,gl:x.gl,br:x.br||x.sl,pul:!!o.pul,pu:o.pu||(o.rap?0:PU)});ult=x.s;t+=paso})}
 const pausa=d=>{t+=d};
 /* carrera: un taan sigue los giros del léxico, sube hacia una cima y cae hasta una nota de reposo. El centro viaja; no gira en el sitio */
 function carrera(n,lo,hi,pico,idea,fuerza=.4,desde=ult){const C=R.cel.filter(c=>c.lo>=lo&&c.hi<=hi);const doble=n>7&&rnd()<.5;let mejor=null,mp=-1e9; // en muchos taans cada nota se dice dos veces
  for(let k=0;k<60;k++){const ini=C.filter(c=>Math.abs(c.a-desde)<=(k<40&&fuerza<.6?3:9));if(!ini.length)continue;const olas=n>22?2+Math.floor(rnd()*2):n>11?1+Math.floor(rnd()*2):1,giro=rnd.r(.4,.68),L=[idea&&rnd()<(k<40?fuerza:.3)&&ini.includes(idea)?idea:rnd.de(ini)];let len=L[0].n.length;
   while(len<n+3){const z=L[L.length-1].z,fz=len/n*olas,ol=Math.floor(fz),sube=fz-ol<giro&&z<pico-1-(ol<olas-1?2:0),sig=C.filter(c=>c.a===z&&c!==L[L.length-1]&&!(L.length>1&&c===L[L.length-2]));if(!sig.length)break;
    const bue=sig.filter(c=>sube?c.z>z||c.hi>=z+3:c.z<z||c.lo<=z-3),c=rnd.de(bue.length&&rnd()<.82?bue:sig);L.push(c);len+=c.n.length-1}
   let q=unir(L);if(doble)q=q.flatMap((x,i)=>i&&rnd()<.5&&!R.alpaG.includes(((x.s%12)+12)%12)&&(R.nombre!=='Marwa'||R.vadiG.includes(((x.s%12)+12)%12))?[x,{...x}]:[x]);q=q.slice(0,n);while(q.length>n*.6&&q.length>3&&!degOk(q))q.pop();if(q.length<Math.min(4,n)||!degOk(q))continue;
   const top=Math.max(...q.map(x=>x.s)),salto=q.reduce((a,x,i)=>a+(i?Math.max(0,Math.abs(x.s-q[i-1].s)-3):0),0),key='t'+q.map(x=>x.s).join(' ');if(corridos.includes(key))continue; // el parentesco es el arranque, no la copia: ningún taan repite entero a uno de los últimos
  
   const p=-Math.abs(top-pico)*.5-salto*.35/q.length*6-(n-q.length)*.25-(recientes.includes(key)?5:0)-(L.length-new Set(L).size)*.8+q.filter(x=>R.vadiG.includes(((x.s%12)+12)%12)).length/q.length*(R.nombre==='Marwa'?6:2)+rnd()*2; // también corriendo, la vadi y la samvadi mandan
   if(p>mp){mp=p;mejor={k:key,n:q.map(x=>({...x,an:false,br:false,sl:false,gl:false,kan:null})),L}}}
  if(mejor){anotar(mejor);corridos.push(mejor.k);if(corridos.length>5)corridos.shift()}return mejor}
 /* un quiebro dura 0,16 s en las voces medidas y 0,22 en las veenas; se busca la división del pulso más cercana */
 const RAPIDO={veena:.205,sitar:.145}[ses.inst]||.148;
 const paso=(T,x)=>{const o=RAPIDO*mez(1.14,.88,x)*rnd.r(.93,1.07);let b=T,m=9;for(const k of[1,2,3,4,6,8,12,16,20,24,32]){const v=Math.abs(Math.log(T/k/o));if(v<m){m=v;b=T/k}}return b};
 /* cómo se pronuncia un taan: con gamak en parte o en todo, o recto. Marwa pide movimiento directo (Parrikar) */
 const aire=(n,x)=>{const m=R.nombre==='Marwa'?.35:1,u=rnd(),a=u<.7?1:u<.9?.55:0,g=[],c=rnd.r(.2,.8);for(let i=0;i<n;i++)g.push(a===0?(rnd()<.12?.6:0):rnd()<(a===1?.93:Math.abs(i/n-c)<.35?.9:.15)*m?rnd.r(.75,1.05)*(.85+.25*Math.sin(Math.PI*i/n)):0);return g};
 /* AUTRIM (NCPA), Melodic Concepts y Elements of Performance: alankar por grados, katav independiente del pulso. */
 let red;
 function enlaces(){const pasos=new Set(),clave=(a,b)=>grado(a)+'>'+(b-a),A=R.aud,J=A.junto?.map(c=>LT[c]);
  for(const f of [...R.cel,...R.pak])f.n.forEach((x,i)=>{let a=f.n[i-1]?.s;for(const b of [...x.kan||[],x.s]){if(a!=null)pasos.add(clave(a,b));a=b}});
  const veto=(A.prohibe||'').split(' ').filter(Boolean),va=(a,b)=>a!==b&&pasos.has(clave(a,b))&&!veto.some(p=>grado(a)===LT[p[0]]&&grado(b)===LT[p[2]]&&(b>a)===(p[1]==='/'));
  const G=[];for(let s=piso;s<=24;s++)if(R.grados.includes(grado(s)))G.push(s);
  const sig=G.map(a=>G.filter(b=>va(a,b))),pares=[];
  function mueve(v){const i=G.indexOf(v.at(-1));
   if(v.length>=3)for(const k of [-3,-2,-1,1,2,3]){const w=v.map(s=>G[G.indexOf(s)+k]);
    if(w.every((s,j)=>s!=null&&va(j?w[j-1]:v.at(-1),s)))pares.push([...v,...w])}
   if(v.length<5)for(const s of sig[i])if(!v.includes(s))mueve([...v,s])}
  G.forEach(s=>mueve([s]));
  return{pares,sigue:s=>sig[G.indexOf(s)],junto:v=>!J||v.every((s,i)=>grado(s)!==J[0]||grado(v[i-1])===J[1]||grado(v[i+1])===J[1])}}
 function alankar(n,lo,hi,meta,fm){const {pares,sigue,junto}=red||=enlaces(),C=pares.filter(v=>v.length<=n&&v.every(s=>s>=lo&&s<=hi));if(!C.length)return;
  const recto=rnd()<.55,extiende=rnd()<.8; // contorno de la cola y construcción: extender el tema o variar tras el par
  let mejor,mp=-Infinity;
  for(let j=0;j<48;j++){const base=fm.motivo&&j<36&&C.includes(fm.motivo)?fm.motivo:rnd.de(C),v=base===fm.motivo&&extiende?fm.tema.slice(0,Math.max(base.length,n-2)):base.slice();
   while(v.some(s=>s<lo||s>hi))v.pop();
   for(;;){const q=v.map(s=>({s})),k='t'+v.join(' ');
    if(v.length>=n*.72&&degOk(q)&&junto(v)&&!corridos.includes(k)){
     const p=rnd()*2-(n-v.length)*.45-Math.abs(v[0]-ult)*.18-Math.abs(v.at(-1)-meta)*.2-v.filter((s,i)=>s===v[i-2]).length*2+(base===fm.motivo?12:0);
     if(p>mp){mp=p;mejor={n:q,k,L:[],base}}}
    if(v.length>=n)break;const a=v.at(-1),b=v.at(-2),L=sigue(a).filter(s=>s>=lo&&s<=hi&&!v.some((y,i)=>i>=3&&y===s&&v[i-1]===a&&v[i-2]===b&&v[i-3]===v.at(-3))),B=L.filter(s=>s!==b&&((s-a)*(a-b)>0)===recto),D=L.filter(s=>s!==b);
    if(!L.length)break;v.push(rnd.de(B.length&&rnd()<.8?B:D.length?D:L))}}
  if(mejor){if(fm.motivo!==mejor.base||fm.tema.length<mejor.n.length){fm.motivo=mejor.base;fm.tema=mejor.n.slice(0,14).map(x=>x.s)}anotar(mejor);corridos.push(mejor.k);if(corridos.length>5)corridos.shift()}return mejor}
 function katav(q){const g=rnd.de([[3,3,2],[4,3],[5,3],[2,3,4]]);for(let i=0,j=0;i<q.length-1;i+=g[j++%g.length])q[i].ac=true}
 /* serie de taans emparentados: cada uno más largo y más alto que el anterior. Devuelve si hubo sitio */
 function serie(T,tope,x,meta,idea,o={}){let hecho=false;const av=tope-t,vivo=PF.alankar&&(parte==='madhya'||parte==='drut'),d=paso(T,x),r=vivo&&parte==='madhya'?(av>6?2:1):T<1?(av>5.4?3:av>3.2?2:1):av>9?3:av>4.5?2:1,fm=o.fam,peso=[[1],[.38,.62],[.24,.32,.44]][r-1],[lo,hi]=zona(meta,Math.max(piso,suelo(meta)-3),Math.min(24,techo(meta)+(o.alto??3))),t0=t;
  for(let i=0;i<r;i++){const fin=i===r-1?tope:t0+Math.round((peso.slice(0,i+1).reduce((a,b)=>a+b,0)*av)/T)*T,cab=fin-t,reposo=Math.max(d*2,Math.min(cab*.35,Math.max(.42,T*(T<1?1:.35)))),n=Math.min(38,Math.floor((cab-reposo)/d));if(n<5)continue;
   const f=vivo&&n>=7&&alankar(n,lo,hi,meta,fm)||carrera(n,lo,hi,Math.min(hi,meta+mez(2.5,7,(i+1)/r*(.5+.5*x))+(fm?Math.min(3,fm.k):0)),fm?fm.idea:idea,fm||i?.85:.4);if(!f)continue;const q=f.n,k=q.length-1,D=q.map((_,j)=>j===k?Math.min(Math.max(reposo,cab-k*d-(i<r-1?T*.25:.02)),T<1?T*2.5:2.2):d);
   if(D.reduce((a,b)=>a+b,0)>cab+1e-6)continue;const sam=f.base&&fin===o.sam?fin:null;if(f.base)katav(q);if(sam!=null){t=fin-k*d;S.sams.push(sam)}emitir(q,D,{cae:sam,v:mez(.86,1.04,x)*(.92+.08*(i+1)/r),rap:true,gk:(()=>{const g=f.base&&rnd()<.75?q.map(()=>0):aire(q.length,x);g[k]=D[k]>.55&&rnd()<.65*(R.nombre==='Marwa'?.4:1)?rnd.r(.8,1.05):0;return g})(),oleada:true});hecho=true;if(fm&&!fm.idea&&f.L.length)fm.idea=f.L[0];if(i<r-1&&t<fin)t=fin}
  return hecho}
 const parteNueva=(id,x)=>{parte=id;S.partes.push({t,id,nombre:PARTES[id][0],texto:PARTES[id][1],...x})};
 const cap=(meta,idea)=>S.caps.push({t,meta,idea:idea?idea.k.replace(/~/g,''):'',parte});
 /* forma grande (badhat): el territorio se conquista nota a nota. Una frase asoma como mucho dos grados por encima de lo ya presentado,
    y el agudo, una vez ganado, queda disponible. Es lo que miden Widdess (2011) y Ganguli y Rao (2018), y lo que medimos en cinco grabaciones. */
 let cima=0;const sobre=(m,k)=>{for(let s=m+1;;s++)if(R.grados.includes(grado(s))&&!(--k))return s};
 const techo=m=>{if(m>cima)cima=m;return Math.min(21,Math.max(5,sobre(cima,2),m>=12?19:0))},suelo=m=>Math.max(piso,m<0?-14:m<5?(cima<5?-9:-5):m<12?-3:4);
 /* zona: conquistado el agudo, no todo suena a la vez. En las cinco grabaciones largas el registro se mueve por bloques de minutos: la mayoría de las frases
    y carreras viven cerca de la meta; algunas recorren todo lo ganado */
 let ligera=false;const OTRO=.5,ZONA=.8,SURTIDO=16,bajo=(m,k)=>{for(let s=m-1;s>-20;s--)if(R.grados.includes(grado(s))&&!(--k))return s};
 const zona=(meta,lo,hi)=>{if(rnd()>=(PF.registro&&ligera?.94:ZONA))return[lo,hi];for(let k=3;k<6;k++){const a=Math.max(lo,bajo(meta,k)),b=Math.min(hi,sobre(meta,k));const C=R.cel.filter(c=>c.lo>=a&&c.hi<=b);if(C.length>=SURTIDO&&C.some(c=>c.z===meta)&&C.some(c=>Math.abs(c.a-ult)<=4))return[a,b]}return[lo,hi]}; // si caben pocos giros, o no se llega a ellos desde la última nota, se abre
 const frase=(meta,o)=>{const[lo,hi]=zona(meta,o.lo,o.hi);let z=meta;if(PF.finales&&(ses.forma==='khayal'||ses.forma==='dhrupad')&&rnd()<OTRO){const B=[];for(let s=meta-1;s>=Math.max(lo,meta-9);s--)if(R.nyasG.includes(grado(s))&&(R.finG[grado(s)]||'baja')==='baja'&&R.cel.some(c=>c.z===s&&c.lo>=lo&&c.hi<=hi))B.push(s);if(B.length)z=B[Math.floor(rnd()**1.6*B.length)]}return{...cadena(z,{...o,lo,hi}),foco:z===meta||rnd()<.5?meta:null}}; // foco: la nota que se alarga dentro de la frase
 /* antes de subir se trabaja el registro grave: las notas de reposo por debajo de Sa que el léxico del raga alcanza */
 const graves=(()=>{const v=[];for(let s=-1;s>=Math.max(piso,-12);s--){const f=R.finG[grado(s)];if(R.nyasG.includes(grado(s))&&s!==-12&&R.cel.some(c=>c.z===s&&c.a>s)&&(!f||f==='baja'))v.push(s)}return v.slice(0,2)})();
 const camino=M=>{let i=1;while(i<M.length&&M[i]<=0)i++;return[M[0],...graves,...(graves.length?[0]:[]),...M.slice(i)].filter((x,k,v)=>!k||x!==v[k-1])};
 /* el Sa agudo, una vez conquistado, se habita: en las cuatro voces medidas manda entre 3 y 7 minutos seguidos */
 const peso=m=>m<0?(ses.inst==='veena'?1.7:1.1):m===12||m===13?(ses.forma==='khayal'?2.4:1.6):1;
 /* con tala ligero caben pocas moradas: la laya media rehace el camino y el drut va de lo más alto a lo grave y otra vez arriba, como en las dos grabaciones largas */
 const moradas=(M,alto)=>{const c=Math.max(...M.filter(m=>m<=13)),a=M.filter(m=>m>3&&m<c&&R.nyasG.includes(grado(m))),d=Math.max(...M);return(alto?[d,a.length?a[0]:M[0],c]:[a.length>1?a[0]:M[0],a.length?a[a.length-1]:c,c]).filter((x,i,v)=>!i||x!==v[i-1])};
 /* esbozo: el alap breve del khayal ya recorre el raga: Sa, el grave, sube hasta la nota de reposo más alta bajo el Sa agudo y vuelve (51 extractos) */
 const esbozo=M=>{const a=M.filter(m=>m>3&&m<12&&R.nyasG.includes(grado(m))),z=a.length?Math.max(...a):5,b=a.filter(m=>m<z)[0];return[M[0],...graves.slice(0,1),...(b!=null?[b]:[]),z,M[0]].filter((x,k,v)=>!k||x!==v[k-1])};
 const cama=(v,d)=>S.cama.push({t,d,v:R.nombre==='Marwa'?v*.55:v});
 const ideas=[];
 const nuevaIdea=meta=>{const C=R.cel.filter(c=>c.z===meta&&c.n.length>2&&!ideas.includes(c)),D=C.length?C:R.cel.filter(c=>c.z===meta||c.a===meta);const c=D.length?rnd.de(D):rnd.de(R.cel);ideas.push(c);return c};
 const ARCOS=[['enuncia','sostiene','rodea','enuncia','silencio','sube','firma'],['firma','enuncia','rodea','sostiene','sube','enuncia'],['sostiene','silencio','enuncia','eco','sube','rodea','firma'],['enuncia','eco','sube','silencio','firma','sostiene','rodea'],['rodea','sostiene','firma','enuncia','sube','silencio']];
 let arcoPrev=-1;
 /* desarrollo sin pulso, por capítulos con una nota-meta y una idea propia */
 function alap(fin,metas,e0,e1,o={}){const t0=t;
  for(let m=0;m<metas.length&&t<fin-9;m++){
   const meta=metas[m];let hasta=t+(fin-t)*peso(meta)/metas.slice(m).reduce((a,x)=>a+peso(x),0);
   const idea=o.memoria&&ideas.length>m?ideas[m]:nuevaIdea(meta);cap(meta,idea);cama(.5,rnd.r(14,24));
   let ai;do ai=Math.floor(rnd()*ARCOS.length);while(ai===arcoPrev);arcoPrev=ai;const arco=ARCOS[ai];let previa=null,lon=0;
   const ola=rnd.r(-.09,.09),c0=t;
   if(!o.memoria&&m&&meta>=12&&cima<12&&hasta-t>55&&t+50<fin&&rnd()<.85)llamada(meta,idea);
   for(let i=0;t<Math.min(hasta,fin)-5;i++){escuchar();
    if(pedir==='quedate'){hasta=Math.min(fin,Math.max(hasta,t)+55);pedir=null}
    if(pedir==='abre'){pedir=null;if(m<metas.length-1)break}
    if(callar){callar=false;pausa(rnd.r(9,12));continue}
    const e=E(mez(e0,e1,(t-t0)/Math.max(1,fin-t0))+ola+(o.memoria?0:.24*Math.sin(Math.PI*lim((t-c0)/Math.max(30,hasta-c0),0,1)**1.4)-.07)),paso=t-uf>95?'firma':arco[i%arco.length],lo=suelo(meta),hi=techo(meta),mas=n=>Math.round(n*lim(e*1.9-.15,0,1));let f,k=1; // al principio, muy pocas notas por frase; la melodía se puebla poco a poco
    if(paso==='silencio'&&S.notas.length){if(meta<12&&t-promesa>150&&rnd()<.6&&Math.min(hasta,fin)-t>24&&prometer(lo,hi,e))continue;pausa(mez(6.5,3,e));continue}
    if(!(PF.dhrupad&&ses.forma==='dhrupad')&&e>.27&&S.notas.length&&t-arranque>38&&Math.min(hasta,fin)-t>9&&rnd()<(e-.2)*1.6){const n=5+Math.floor(rnd()*mez(4,10,e)),q=carrera(n,lo,hi,Math.min(hi,meta+4),idea);if(q){arranque=t;const d=RAPIDO*rnd.r(1,1.25),k=q.n.length-1,D=q.n.map((_,j)=>j===k?rnd.r(1.6,3.2):d*(j<2?1.3:1));emitir(q.n,D,{v:mez(.7,.95,e),rap:true,gk:aire(q.n.length,.3)});pausa(rnd.r(1.2,2.6));continue}}
    if(!S.notas.length){const p=R.pak[0];f={k:p.k,n:p.n.map(x=>({...x})),L:[]};anotar(f);uf=t} // quien escucha reconoce el raga desde la primera frase
    else if(paso==='eco'&&previa&&lon<9)f=previa;
    else if(paso==='rodea'&&previa&&rnd()<.6&&(f=crece(previa,lo,hi))){}
    else if(paso==='firma')f=firma(lo,hi);
    else if(paso==='sostiene'){f=frase(meta,{min:1,max:1+mas(1),lo,hi,idea});k=1.7}
    else if(paso==='sube')f=frase(meta,{min:2+mas(1),max:3+mas(3),lo,hi,idea});
    else if(paso==='rodea')f=frase(meta,{min:1+mas(1),max:2+mas(2),lo,hi,idea,desde:meta});
    else f=frase(meta,{min:1,max:2+mas(2),lo,hi,idea});
    let D=libre(f.n,e,k,f.foco),s=D.reduce((a,b)=>a+b,0);const cab=fin-t-.5;if(s>cab){if(cab<4)break;D=D.map(x=>x*cab/s)}
    lon=f.n.length;emitir(f.n,D,{v:mez(.6,.92,e),gk:o.memoria?0:f.n.map((q,i)=>D[i]<.62&&i<f.n.length-1&&rnd()<mez(.25,.6,e*1.6)*(R.nombre==='Marwa'?.5:1)?rnd.r(.75,1.05):0)});previa=paso==='eco'?null:f;
    const pa=mez(2.6,1,e)*rnd.r(.45,1.75)/(ses.inst==='veena'?3:1);pausa(eco?Math.max(pa,1.2+.95*(t-S.notas[S.notas.length-f.n.length].t)):pa)}}
  }
 /* llamada (pukar): el agudo se pide antes de alcanzarlo. Una nota de debajo insiste, cada vez con más fuerza; al fin se llega y se sostiene */
 function llamada(meta,idea,tope=1e9){const corta=tope<1e9;if(corta&&tope-t<13)return false;const cerca=R.cel.filter(c=>c.z===meta&&c.hi<=meta&&c.lo>=2&&c.n.length<=5),antes=R.cel.filter(c=>c.z<meta&&c.z>=meta-5&&c.lo>=2&&c.hi<meta&&c.n.length<=4&&degOk(c.n));if(!cerca.length||!antes.length)return false;
  const a=rnd.de(antes),veces=corta||rnd()<.6?1:2;for(let i=0;i<veces;i++){const q=a.n.map(x=>({...x})),k=q.length-1;emitir(q,q.map((_,j)=>j===k?1.5+.9*i+rnd()*.6:rnd.r(.3,.7)),{v:.74+.1*i});pausa(rnd.r(.7,1.5))}
  const S1=cerca.filter(c=>c.a===a.z),f=(S1.length?rnd.de(S1):rnd.de(cerca)).n.map(x=>({...x})),k=f.length-1;emitir(f,f.map((_,j)=>j===k?(corta?Math.min(5.5,tope-t-4.5):rnd.r(6.2,8.5)):rnd.r(.35,.9)),{v:1.02,rol:'llamada'});techo(meta);if(corta){pausa(Math.max(0,Math.min(1.6,tope-t-.3)));return true}pausa(rnd.r(1.6,3));
  const b=cadena(R.nyasG.includes(7)?7:5,{min:2,max:3,lo:3,hi:16});emitir(b.n,libre(b.n,.22),{v:.72});pausa(rnd.r(4.5,8));return true}
 /* promesa: la seña de la pieza se interrumpe en una nota de reposo; tras el silencio vuelve y se completa */
 let promesa=0,arranque=0;const senas=R.cel.filter(c=>c.n.length>3&&degOk(c.n)&&c.lo>=-5&&c.hi<=12&&[1,2,3].some(k=>k<c.n.length-1&&degOk(c.n.slice(0,k+1)))),sena=senas.length?rnd.de(senas):null;
 function prometer(lo,hi,e){if(!sena||sena.lo<lo||sena.hi>hi)return false;const n=sena.n.map(x=>({...x}));let c=0;for(let k=1;k<n.length-1;k++)if(degOk(n.slice(0,k+1)))c=k+1;const p=n.slice(0,c).map(x=>({...x,sl:false}));promesa=t;
  emitir(p,libre(p,e).map((d,i)=>i===p.length-1?rnd.r(1.1,1.8):Math.min(d,1.8)),{v:mez(.62,.85,e),rol:'sena'});pausa(rnd.r(2.6,4.6));emitir(n,libre(n,e,1.5),{v:mez(.68,.95,e),rol:'sena'});pausa(rnd.r(2.5,4.5));return true}
 const golpe=(tt,b,v,k)=>S.perc.push(k==null?{t:tt,b,v}:{t:tt,b,v,k});
 /* mohra: figura rítmica sobre Sa que cierra cada tramo del alap instrumental y avisa al oyente */
 function mohra(T){const Sa={s:0,kan:null},pat=[1,1,2,1,1,2,3];let u=t;pausa(.0);const n=pat.map(()=>({...Sa}));emitir(n,pat.map(x=>x*T),{v:.8,rol:'mohra',pul:true});pat.forEach(p=>{for(let k=1;k<p;k++)golpe(u+k*T,'chik',.4+.12*(k===1));u+=p*T});pausa(1.6)}
 /* jor y jhala: pulso sin tala */
 function conPulso(fin,metas,T0,T1,modo){const t0=t;let base=t;
  for(let m=0;m<metas.length&&t<fin-6;m++){const meta=metas[m],hasta=t+(fin-t)/(metas.length-m),idea=nuevaIdea(meta);cap(meta,idea);let j=0;
   while(t<Math.min(hasta,fin)-4){escuchar();if(pedir==='abre'){pedir=null;break}pedir=null;
    const x=(t-t0)/(fin-t0),T=mez(T0,T1,x)*(1-bias*.35),jh=modo==='jhala',u=jh?T:T/2;
    if(callar){callar=false;pausa(8);continue}
    if(modo!=='pulso'&&!(PF.dhrupad&&ses.forma==='dhrupad')&&x>.12&&(j%3===1||jh)&&rnd()<mez(.35,.8,x)&&Math.min(hasta,fin)-t>7){j++; // carreras del jor y del jhala, sobre el mismo pulso
     const p=jh?u*4:T,t1=t,q=t+Math.ceil(rnd.r(3,mez(5,9,x))/p)*p;if(q<fin-3&&serie(p,q,x,meta,idea,{alto:3})){if(t<q)t=q;for(let i=0;i*p<t-t1-1e-6;i++)golpe(t1+i*p,i%2?'chik':'latido',.3);if(jh)for(let i=0;t1+i*u*2<t-1e-6;i++)if(i%4!==2)golpe(t1+i*u*2,'chik',.55+.3*x);if(!jh)pausa(p*rnd.de([1,2]));continue}}
    const f=(++j%5===0)?firma(suelo(meta),techo(meta)):frase(meta,{min:2,max:jh?4:5,lo:suelo(meta),hi:techo(meta),idea});
    const D=f.n.map((q,i)=>{const z=i===f.n.length-1;return u*(jh?(z?16:(q.br||q.an||q.sl)?8:4):(z?rnd.de(modo==='jor'&&x>.3?(x>.65?[2,3,4]:[3,4,5]):[4,6]):(q.br||q.sl||q.an)?rnd.de([2,3]):R.alpaG.includes(grado(q.s))?1:rnd.de([1,1,2])))});
    const gs=f.n.map((q,i)=>modo!=='pulso'&&D[i]>(jh?.9:.55)&&!q.an&&rnd()<(jh?mez(.15,.62,x):mez(.4,.85,x))*(i===f.n.length-1?.75:1)?rnd.r(.85,1.05):0);const ini=t,s=D.reduce((a,b)=>a+b,0);emitir(f.n,D,{v:mez(.78,1,x),gk:gs,pu:modo==='pulso'?0:jh?u*(rnd()<.6?1:2):T>.72?(rnd()<.55?T/2:rnd()<.6?T/3:T/4):rnd()<.55?T/4:rnd()<.6?T/3:T/2});
    if(jh){for(let i=0;i*u<s-1e-6;i++)if(i%4)golpe(ini+i*u,'chik',(.62+.25*(i%4===1)+.35*x)*rnd.r(.85,1.1))}
    else if(modo==='pulso')for(let i=0;i*T<s-1e-6;i++)golpe(ini+i*T,'latido',.4*mez(.6,1,x));
    else for(let i=0;i*T/2<s-1e-6;i++){if(i%2)golpe(ini+i*T/2,'chik',mez(.55,1.25,x)*rnd.r(.8,1.1));else golpe(ini+i*T/2,'latido',.36*mez(.6,1,x));if(x>.55&&rnd()<(x-.4)*.8)golpe(ini+(i+.5)*T/2,'chik',mez(.4,.9,x)*rnd.r(.7,1))} // cuerdas de chikari entre las notas
    if(!jh){for(let i=0;i<2;i++)golpe(t+i*T,modo==='pulso'?'latido':'chik',.22);pausa(modo==='jor'&&x>.5?T:T*2)}}}}
 /* laya de la frase en el dhrupad: sencilla, doblada, a tres y a cuatro por tiempo */
 const LAYA=[[[1,.5,.5],[.5,.5,1],[1]],[[.5],[.5,.25,.25],[.75,.25]],[[1/3],[.5,.25,.25],[.25,.25,.5]],[[.25],[1/3],[.25,.25,.5],[.5,.25,.25]]];
 /* tala: improvisar y volver al sam */
 function tala(id,fin,T0,T1,modo,metas,o={}){
  ligera=modo!=='lento'&&ses.forma==='khayal';const tch=m=>PF.registro&&ses.forma==='khayal'&&modo!=='lento'&&mi===0&&!bias?Math.min(techo(m),11):techo(m);const K=TALAS[id],t0=t,lento=modo==='lento';const dhr=modo==='dhrupad',av2T=!lento&&(dhr?PF.dhrupad:PF.aire&&ses.forma==='khayal');let T=T0,mk=rnd.de(R.mukhda),mi=0;const an=dhr?rnd.de(R.antara):null,vuelta=()=>(meta>=12||mi>=metas.length*.62)&&rnd()<.5?an||rnd.de(R.antara):mk;
  const ritmo=()=>mez(T0,T1,lim((t-t0)/(fin-t0),0,1))*(1-bias*.4);T=ritmo();const sigue=()=>PF.tempo?Math.min(T,ritmo()):ritmo();
  S.partes[S.partes.length-1].tala=K.nombre;
  const MK=lento&&PF.ciclo&&ses.forma==='khayal'?4.3/T:PF.ciclo&&modo==='medio'&&ses.forma==='khayal'?Math.round(3/T*2)/2:K.mk; /* la mukhda lenta dura unos segundos, no unas matras: 4,5 s medidos */const caer=(f,sam,ancho)=>{ // la última nota de f empieza exactamente en sam
   const n=f.n,b=n.slice(0,-1),w=b.map(q=>(q.an||q.sl||q.br)?2:1),W=w.reduce((a,x)=>a+x,0),ini=sam-ancho;if(t<ini)pausa(ini-t);
   const D=w.map(x=>x*(sam-t)/W);const hold=lento&&PF.ciclo?rnd.r(1.2,2.8):Math.min(lento?4.2:2.4,T*(lento?1.4:2));
   emitir(n,[...D,hold],{v:.93,rol:'mukhda',cae:sam,gk:[...D.map(y=>y<.62&&rnd()<(lento?.5:.8)*(R.nombre==='Marwa'?.4:1)?rnd.r(.8,1.05):0),!lento&&rnd()<(av2T?.25:.6)&&R.nombre!=='Marwa'?.95:0]});S.sams.push(sam)};
  const fase=rnd()*6.28;let fam={idea:null,k:0,m:1},pt3=4+Math.floor(rnd()*4),rem=2+Math.floor(rnd()*3); // los taans de ciclos seguidos nacen del mismo giro y crecen
  let sam=t+MK*T+.4;caer(mk,sam,MK*T);
  /* la mukhda es la entrada al sam, no el cuerpo de la pieza. En el bada khayal vuelve cada ciclo, pero cabe en sus últimos tiempos;
     con tala ligero se improvisa durante varios ciclos antes de volver */
  const lejos=()=>lento||dhr&&c<2?1:rnd.de(modo==='rapido'?[1,2,2,3,4]:[1,1,2,2,3]);let c=0,vuelve=lejos();
  let hastaMeta=t0,idea=null,meta=metas[0];const pz=m=>PF.registro&&!lento&&!dhr?Math.min(1.3,peso(m)):peso(m),pesos=metas.reduce((a,m)=>a+pz(m),0),dm=()=>(fin-t0)*pz(meta)/pesos;
  /* dejar sitio: la melodía calla unos tiempos y la tabla llena el hueco. Las voces medidas suenan entre el 50 y el 75 % del tiempo, menos hacia el final */
  const descanso=(tope,x)=>{const lib=tope-t;const av2=PF.aire&&(ses.forma==='khayal'||dhr&&PF.dhrupad),raro=rnd()<.1;if(lib<(lento?7:6*T)||rnd()>(av2?(dhr?.07:lento?.2:(modo==='rapido'?.36:.3)*(modo==='rapido'?1:mez(1.7,.4,lim((t-sam)/(K.n*T),0,1)))):mez(.45,.85,x)))return;const d=av2&&!raro?(lento?rnd.r(1,2.3):T*Math.max(1,Math.min(Math.floor(lib/T*.5),Math.round(rnd.r(.5,2.3)/T)))):lento?Math.min(lib*.65,rnd.r(3.5,PF.aire?6:8.5)):T*Math.min(Math.floor(lib/T*.6),3+Math.floor(rnd()*mez(5,9,x))),h=t+d,q=lento?T/8:T/4;
   if(d<=0)return;if(dhr){relevo(h,sam,T);t=h;return}let u=sam+Math.ceil((t+q-sam)/q-1e-6)*q;const L=dhr?['Dhu','Ma','Ki','Tt','Ta','Ka','Ga','Di']:['na','ti','ra','ti','tin','ti','ra','ki'];for(let i=0;u<h-.05;u+=q,i++)if(rnd()<.62)golpe(u,L[i%8],(.2+.14*(i%4===0))*rnd.r(.8,1.15));t=h};
  for(;;c++){
   escuchar(sam);const x=lim((sam-t0)/(fin-t0),0,1),e=E(mez(o.e0,o.e1,x)+.17*Math.sin((sam-t0)/(lento?230:42)*Math.PI));T=sigue();PU=dhr?T/2:0;const L=K.n*T,sig=sam+L,ultimo=sig+L*.6>fin;
   if(pedir==='quedate'){hastaMeta+=Math.min(60,L*2);pedir=null}
   if(!idea||sam>=hastaMeta||pedir==='abre'){if(idea&&mi<metas.length-1)mi++;pedir=null;meta=metas[mi];idea=nuevaIdea(meta);hastaMeta=Math.max(hastaMeta,sam)+dm();S.caps.push({t:sam,meta,idea:idea.k.replace(/~/g,''),parte})}
   const re=c>=rem;if(re)rem=c+3+Math.floor(rnd()*4);(dhr?pakhawaj:percusion)(K,sam,T,e,lento,re,c,x);
   const cae=ultimo||--vuelve<=0;let tope=cae?sig-MK*T:sig,tih=null;const u=dhr?T/4:T/Math.max(1,Math.round(T/(lento?.3:.24)));
   if(ultimo||(!lento&&cae&&c>=pt3)){pt3=c+4+Math.floor(rnd()*6);const C=R.tihai.filter(q=>degOk(q.n)),f0=rnd.de(C);for(const f of[f0,...C.filter(q=>q!==f0)]){const k=f.n.length-1;for(const[g,v]of[[3,1],[2,1],[3,2],[2,2],[1,2],[2,3],[1,4]]){const w=u/v,ini=sig-(3*k+2*g)*w;if(!tih&&w>.1&&ini>t+.1){tih={f,k,g,u:w};tope=ini}}}}
   let taan=0;if(!lento&&!ultimo&&c&&rnd()<mez(.4,.65,x))descanso(tope,Math.max(x,.5)); // tras caer juntos en el sam, a menudo habla la tabla
   if(lento&&PF.ciclo&&!callar)t=Math.min(tope,t+rnd.r(.8,3));
   while(t<tope-1){escuchar();const fc=lim((t-sam)/L,0,1);
    if(callar){callar=false;const d=Math.min(9,tope-t);pausa(d);continue}
    if(lento&&meta>=12&&cima<12&&llamada(meta,idea,tope))continue;
    let av=tope-t;if(!lento){const gr=T/2,al=sam+Math.ceil((t-sam)/gr-1e-6)*gr;if(al>t)t=al;av=tope-t}
    if(av<(lento?4:av2T?2*T:cae?4*T:2*T))break;
    let f,D,rap=false;
    // layakari: la melodía fija se dice al doble, al triple y al cuádruple sin que el pulso se mueva
    if(dhr&&c>1&&rnd()<(PF.dhrupad?mez(.1,.3,x):mez(.18,.42,x))){const b=vuelta().n,k=b.length-1,L=x<.35?[2]:x<.7?[2,3]:[2,3,4],D0=L.map(l=>b.map((q,i)=>i===k?Math.ceil((k/l+.45)*2)/2*T-k*T/l:T/l));let s=0,m=0;while(m<L.length&&s+D0[m].reduce((a,y)=>a+y,0)<av-.05)s+=D0[m++].reduce((a,y)=>a+y,0);if(m){for(let j=0;j<m;j++)emitir(b,D0[j],{v:mez(.8,1,(j+1)/L.length),rol:'laya',gk:b.map((_,i)=>D0[j][i]>.3&&i<k&&rnd()<.4?rnd.r(.7,.95):0)});descanso(tope,x);continue}}
    // la intensidad crece, pero en oleadas: sube, se retira y vuelve más lejos, como en las seis grabaciones
    const ole=.5+.5*Math.sin((sam-t0)/(lento?95:27)+fase),pt=lento?(x>.22?mez(.16,.85,(x-.22)/.78)*mez(.45,1.15,ole)*(PF.ciclo?mez(.2,1.6,fc):1):0):(PF.aire&&ses.forma==='khayal'?(modo==='rapido'?.38:PF.alankar?.63:.45):1)*mez(.62,1.05,modo==='rapido'?.4+.6*x:x*.7)*mez(.66,1.1,ole)*(dhr?(c<3?0:.3):1);
    if(!(dhr&&PF.dhrupad)&&rnd()<pt*(av2T?mez(.4,1.6,fc):1)*(1+bias*.8)&&taan<(lento?2+Math.round(x):4)&&av>(lento?3.2:3*T+.6)){taan++; // la carrera puede ocupar el hueco entero hasta la frase principal, o solo una parte
     const q=lento?t+Math.min(av-.05,rnd.r(3.2,mez(7,15,x))):rnd()<mez(.35,.75,x)?tope:Math.min(tope,t+T*rnd.de([4,6,8]));if(serie(T,q,x,meta,idea,{alto:lento?mez(2,5,x):4,fam,sam:!cae?sig:null})){if(++fam.k>3+fam.m)fam={idea:null,k:0,m:Math.floor(rnd()*3)};if(t<tope-(lento?3:3*T))pausa(lento?rnd.r(.5,1.8):T*rnd.de([.5,1,2]));if(lento||rnd()<.4)descanso(tope,x);continue}}
    if(lento){const corta=PF.aire&&rnd()<.33;f=rnd()<.18||t-uf>95?firma(suelo(meta),tch(meta)):frase(meta,{min:corta?1:PF.ciclo?(fc>.5?2:1):av>9?2:1,max:corta?1:PF.ciclo?(fc>.6?3:2):av>18?3:2,lo:suelo(meta),hi:tch(meta),idea});D=libre(f.n,lim(e+.04+(PF.ciclo?.6*(fc-.45):0),0,1),1,f.foco);if(PF.ciclo)D=D.map((y,i)=>y*(i===D.length-1?(corta?.55:1)*mez(.8,.6,fc):mez(1.7,.6,fc)))}
    else{const posa=(dhr?PF.dhrupad:PF.aire&&ses.forma==='khayal')&&rnd()<(dhr?.6:mez(.5,.34,x)*mez(1.5,.4,fc));f=rnd()<.22||t-uf>95?firma(suelo(meta),tch(meta)):frase(meta,{min:2,max:4,lo:suelo(meta),hi:tch(meta),idea});
     const g=rnd.de(av2T&&!dhr&&rnd()<(T<.55?.6:.9)-1.9*fc?(T<.55?[[2],[2,1,1],[1]]:[[1],[1,.5,.5],[1.5,.5]]):dhr?(PF.dhrupad&&rnd()<.75?[[1],[1.5,.5,1],[1,1,.5,.5]]:LAYA[Math.min(3,Math.floor(x*4))]):x<.3?[[.5],[1,.5,.5],[.5,.5,1]]:[[.5],[.75,.75,.5],[.25,.25,.5],[.75,.25],[.5,.25,.25]]);D=f.n.map((q,i)=>i===f.n.length-1?(posa?T*Math.max(1,Math.round(rnd.r(...(dhr?[2,5.5]:[1.6,4.2]))/T*2)/2):T*rnd.de([1,1.5,2])):q.an?T:T*g[i%g.length]*(T<.36&&g.length>1?2:1))}
    const mw=R.nombre==='Marwa'?.4:1,gs=f.n.map((q,i)=>(D[i]<.62&&i<f.n.length-1?rnd()<(lento?.3+.4*x:mez(.7,.92,x))*mw:!lento&&!q.an&&!(av2T&&D[i]>1.2)&&rnd()<mez(.5,.8,x)*mw)?rnd.r(.8,1.05):0);
    let s=D.reduce((a,b)=>a+b,0);if(av2T&&s>av-.05&&D[D.length-1]-(s-av+.06)>=T){D[D.length-1]-=s-av+.06;s=av-.06}if(s>av-.05){if(lento&&s<av*1.3){D=D.map(y=>y*(av-.05)/s)}else{t+=lento?1:T/2;continue}}
    emitir(f.n,D,{v:mez(.72,.95,e),rap,gk:gs,pu:dhr&&x>.2?T/4:0});pausa(lento?(PF.aire?mez(.75,.5,e):mez(2.4,.9,e))*rnd.r(.6,1.3):PF.aire?T/2*Math.max(1,Math.round(rnd.r(.45,1)/T*2)):T*rnd.de([.5,1]));descanso(tope,x)}
   if(tih){if(t<tope)pausa(tope-t);const gt=tih.f.n.map(()=>tih.u<.62&&rnd()<.7*(R.nombre==='Marwa'?.4:1)?rnd.r(.8,1.05):0),rep=[];for(let r=0;r<3;r++){t=tope+r*(tih.k+tih.g)*tih.u;rep.push(t);const fin3=r===2,D=tih.f.n.map((_,i)=>i===tih.k?(fin3?Math.min(3.5,T*3):tih.u*(tih.g-.4)):tih.u);
     if(fin3){emitir(tih.f.n,D,{v:1.02,rol:'tihai',cae:sig,gk:gt});S.sams.push(sig)}else emitir(tih.f.n,D,{v:.9+.05*r,rol:'tihai',gk:gt})}
    S.tihais.push({rep,sam:sig,k:tih.k,u:tih.u})}
   else if(cae)caer(vuelta(),sig,MK*T);
   if(cae)vuelve=lejos();else t=Math.max(t,sig); // sin llegada, el reloj de la melodía tampoco se queda atrás: un gesto no puede tocar lo ya sonado
   sam=sig;if(ultimo){golpe(sig,dhr?'Dha':'dha',1);golpe(sig,'sub',.8);S.pulsos.push({t:sig,m:0,n:K.n,T,c:c+1,fin:true});PU=0;pausa(1.5);break}}}
 /* dos manos, no tres: si esa mano acaba de golpear, el relleno se calla (el theka se escribe antes y manda) */
 const LADO={Dha:3,Dhu:3,Ga:1,Ka:1,Ki:1},palma=(tt,b,v)=>{const l=LADO[b]||2;for(let i=S.perc.length-1,n=0;i>=0&&n<90;i--,n++){const e=S.perc[i];if(e.b[0]<'a'&&Math.abs(e.t-tt)<.07&&(LADO[e.b]||2)&l)return}golpe(tt,b,v)};
 /* pakhawaj: el theka de chautal y, entre medias, cadenas dhumakita-takadhuma-kitataka-gadigana a cuatro por tiempo; de vez en cuando un tihai propio que cae en el sam.
    El pulso no se acelera: lo que se dobla es la subdivisión (layakari) */
 function pakhawaj(K,sam,T,e,lento,remate,c,x){const q=T/4,CAD=[['Dhu','Ma','Ki','Tt'],['Ta','Ka','Dhu','Ma'],['Ki','Tt','Ta','Ka'],['Ga','Di','Ga','Na']],ORD=[0,0,1,2,0,1,2,3,0,1,2,3],paran=c>0&&rnd()>mez(.8,.35,x),aire=rnd.r(-.05,.12); // la mano mece un poco las cuatro sílabas
  for(let m=0;m<K.n;m++){const b0=sam+m*T,h=K.b[m],mudo=K.khali.includes(m),corre=(L,v,todo)=>L.forEach((b,i)=>{if(i&&!todo&&rnd()<.1)return;palma(b0+(i?(i+aire+rnd.r(-.09,.09))*q:0),b,v*(i?.62+.1*(i===2):.85)*rnd.r(.85,1.1))});S.pulsos.push({t:b0,m,n:K.n,T,c});
   if(remate&&m>=4){const k=(m-4)%3;if(k<2)corre(CAD[2+k],.62+.03*m,true);else palma(b0,'Dha',.8+.02*m)}
   else if(paran){if(m===0)palma(b0,'Dha',1);corre(m?CAD[ORD[m]]:['Di','Ma','Ki','Tt'].map((b,i)=>i?b:'Ta'),mez(.5,.72,e))}
   else{h.forEach((b,i)=>palma(b0+i*T/h.length,b,(m===0?1:K.tali.includes(m)?.82:.72)*(i?.7:.9)*rnd.r(.88,1.06)));
    if(rnd()<.35+.55*e){const tr=rnd()<.3,w=tr?T/3:q;palma(b0+(tr?1:2)*w+q*rnd.r(-.08,.1),h.length>1?'Tt':'Ki',.32*rnd.r(.8,1.2));if(rnd()<.6)palma(b0+(tr?2:3)*w+q*rnd.r(-.08,.1),rnd()<.5?'Ka':'Tt',.3*rnd.r(.8,1.2))}}
   if(K.tali.includes(m)&&!mudo)golpe(b0,'kick',.35+.45*e);if(m===0)golpe(b0,'sub',.35+.4*e)}}
 /* relevo: la veena calla y el tambor habla. Su acompañamiento se retira y entra una cadena que crece hasta devolver la palabra */
 function relevo(h,sam,T){const q=T/4,i0=Math.ceil((t+q*.5-sam)/T-1e-6),i1=Math.floor((h-sam)/T+1e-6);if(i1<=i0)return;const a=sam+i0*T-.02,b=sam+i1*T-.02;S.perc=S.perc.filter(e=>!(e.b[0]<'a'&&e.t>=a&&e.t<b));
  const CAD=[['Dhu','Ma','Ki','Tt'],['Ta','Ka','Dhu','Ma'],['Ki','Tt','Ta','Ka'],['Ga','Di','Ga','Na']],k0=Math.floor(rnd()*3);for(let i=i0;i<i1;i++){const z=(i-i0+1)/(i1-i0),L=i===i1-1?CAD[3]:CAD[(k0+i-i0)%3];L.forEach((s,j)=>palma(sam+i*T+(j?(j+rnd.r(-.08,.08))*q:0),s,mez(.5,.85,z)*(j?.72:.95)*rnd.r(.9,1.08)))}}
 /* theka con vida: el esqueleto no cambia; varían los rellenos, el peso y la llegada al sam */
 function percusion(K,sam,T,e,lento,remate,c){const dens=rnd.r(.45,.9),n=K.n;
  for(let m=0;m<n;m++){const b0=sam+m*T,h=K.b[m];S.pulsos.push({t:b0,m,n,T,c});
   h.forEach((b,i)=>golpe(b0+i*T/h.length,b,(m===0?1:K.tali.includes(m)?.8:.7)*(h.length>2?.55:.88)*rnd.r(.88,1.06)));
   const mudo=(K.mudo||K.khali).includes(m)||K.khali.includes(m),ge=(x,v,k)=>{if(!mudo)golpe(b0+x*T,'ge',v,k)};
   if(lento){
    if(m===n-1||(m===n-2&&remate)){ // tirakita que conduce al sam; cada cuatro ciclos, un remate más largo
     const L=T>1.6&&remate?['ti','ra','kat','na','ti','ra','ki','ti']:['ti','ra','ki','ti'],q=L.length*2;for(let i=0;i<L.length;i++)golpe(b0+T*(.5+i/q),L[i],(.3+.3*i/L.length)*rnd.r(.85,1.1))}
    else if(h.length<3){if(rnd()<dens)golpe(b0+T*.5,rnd()<.6?'na':'tin',.24*rnd.r(.7,1.2));if(rnd()<dens*.8)golpe(b0+T*.25,'ti',.2);if(rnd()<dens*.9){golpe(b0+T*.75,'ti',.24);if(rnd()<.5)golpe(b0+T*.875,'ra',.2)}
     if(rnd()<.45)ge(.5+.25*(rnd()<.5),.34,1+Math.floor(rnd()*3))}}
   else{if(h.length<2&&rnd()<.22+e*.3){golpe(b0+T/2,rnd()<.5?'ti':'na',.3);if(rnd()<.35)golpe(b0+T*.75,'ra',.24)}if(!mudo&&rnd()<.16)ge(.5,.4,1+Math.floor(rnd()*3));
    if(remate&&m>=n-2)['ti','ra','ki','ti'].forEach((b,i)=>i&&golpe(b0+i*T/4,b,.34+.05*i))}
   // capa electrónica: solo se oye en la escucha Electrónica
   if(K.tali.includes(m)&&!mudo)golpe(b0,'kick',.35+.55*e);if(!mudo&&!lento&&e>.55&&K.tali.includes(m))golpe(b0+T*.75,'kick',.3*e);
   if(e>.3)for(let i=0;i<(lento?4:2);i++)if(i||lento)golpe(b0+i*T/(lento?4:2),'hat',e*(mudo?.16:.3)*(i%2?1:.6));
   if(m===0)golpe(b0,'sub',.35+.4*e)}}

 const laya=(id,T0,fin)=>[T0,T0*Math.pow(1-LENTA[id],(fin-t)/60)];
 const suma=F.plan.reduce((a,p)=>a+p[1],0);let ac=0;
 for(const [id,fr] of F.plan){ac+=fr/suma;const fin=id==='tanpura'?11:ac*total;escuchar();parteNueva(id);
  const M=R.metas,alto=M.slice(Math.floor(M.length/2)),med=M.slice(2);
  if(id==='tanpura'){cama(.4,18);pausa(Math.max(1,fin-t))}
  else if(id==='alap'){if(ses.forma==='khayal')alap(fin,PF.registro?esbozo(M):camino(M).slice(0,4),.2,.34);else alap(fin,camino(M),ses.forma==='contemplativa'?.1:.16,ses.forma==='contemplativa'?.36:.44)}
  else if(id==='pulso')conPulso(fin,[...alto].slice(0,5),1.7,1.15,'pulso');
  else if(id==='jor'){mohra(.42);conPulso(fin,[...M.slice(1)],1.05,.56,'jor')}
  else if(id==='jhala'){mohra(.26);conPulso(fin,alto,.2,.125,'jhala')}
  else if(id==='vilambit')tala('tintal',fin,1.55,1.2,'lento',med,{e0:.3,e1:.55});
  else if(id==='bada')tala('ektaal',fin,...(PF.tempo?laya(id,3.6,fin):[4,2.8]),'lento',PF.registro?M.filter((m,i)=>m>=0||!i&&m<0):camino(M),{e0:.27,e1:.6});
  else if(id==='madhya')tala(ses.forma==='instrumental'?'jhaptal':'tintal',fin,...(PF.tempo&&ses.forma==='khayal'?laya(id,.76,fin):[.82,.58]),'medio',ses.forma==='khayal'?moradas(M):med,{e0:.4,e1:.66});
  else if(id==='drut')tala('tintal',fin,...(PF.tempo&&ses.forma==='khayal'?laya(id,.4,fin):[.42,.28]),'rapido',ses.forma==='khayal'?(PF.registro?moradas(M):moradas(M,true)):alto,{e0:.66,e1:.96});
  else if(id==='chautal')tala('chautal',fin,...(PF.dhrupad?laya(id,1.4,fin):[1.18,1.06]),'dhrupad',moradas(M),{e0:.4,e1:.8});
  else if(id==='regreso'){alap(fin-16,R.vuelta,.3,.04,{memoria:true});
   const c=(R.cierre.length?R.cierre:R.pak.filter(p=>p.z===0)),q=rnd.de(c),D=libre(q.n,.1);D[D.length-1]=6.5;const s=D.reduce((a,b)=>a+b,0),cab=total-t-14;emitir(q.n,s>cab?D.map(x=>x*cab/s):D,{v:.62,rol:'cierre'})}
  else if(id==='silencio'){cama(.35,16)}}
 // dos tanpuras, cada una con su paso; ninguna atiende al tala
 for(const w of[0,1]){const rt=azar('tan'+w+ses.semilla);let q=.1+w*2.3,i=0;while(q<total-3){S.tan.push({t:q,i:i%4,v:rt.r(.86,1),k:Math.floor(rt()*2),w});q+=[1.32,.8,.8,1.34][i%4]*(1+.07*w)*rt.r(.96,1.04);i++}}S.tan.sort((a,b)=>a.t-b.t);
 S.perc.sort((a,b)=>a.t-b.t);S.caps.sort((a,b)=>a.t-b.t);return S}
const nuevaSesion=(raga,forma,min,semilla,inst)=>({app:'nada',v:VERSION,raga,forma,inst:inst||FORMAS[forma].inst,min,semilla:semilla||Math.random().toString(36).slice(2,8),gestos:[]});
