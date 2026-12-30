const $=i=>document.getElementById(i),mmss=t=>Math.floor(t/60)+':'+String(Math.floor(t%60)).padStart(2,'0');
let ses,S,R,TR=[],sel=null,AC=null,nodo=null,on=false,pos=0,posT=0,nivel=0,AU=null,modo='escuchar',tocado=false,listo=false,turno=0;const SR=44100;
const mezcla={melodia:.85,tanpura:.8,tabla:.8,simpaticas:.5,brillo:.5,sala:.5,electronica:0};
const ROT={melodia:'Melodía',tanpura:'Tanpura',tabla:'Percusión',simpaticas:'Cuerdas simpáticas',brillo:'Brillo',sala:'Sala',electronica:'Capa electrónica'};
const guardar=(k,v)=>{try{localStorage.setItem('nada-'+k,JSON.stringify(v));return true}catch(e){return false}},leer=(k,d)=>{try{return JSON.parse(localStorage.getItem('nada-'+k))??d}catch(e){return d}};
const ahora=()=>Math.min(S.dur,on&&AC&&listo?pos+(AC.currentTime-posT):pos);
const decir=t=>{$('avT').textContent=t};
/* en la app de Windows pregunta dónde guardar; en un navegador, descarga. Devuelve la ruta, true, o null si se cancela */
const EN_APP=location.hostname==='nada.localhost'||location.protocol==='nada:';
const bajar=async(b,n)=>{if(EN_APP){const r=await fetch('/api/guardar?nombre='+encodeURIComponent(n),{method:'POST',body:b});if(!r.ok)throw Error(await r.text());return r.json()}const a=document.createElement('a');a.href=URL.createObjectURL(b);a.download=n;a.click();setTimeout(()=>URL.revokeObjectURL(a.href),6e4);return true};
const dicho=(r,que)=>{$('xT').textContent=r==null?'No se ha guardado nada.':typeof r==='string'?que+' en '+r+'.':que+' en tu carpeta de descargas.'},malo=e=>{$('xT').textContent=e.message||String(e)};
const nombreArch=()=>`${ses.raga} ${FORMAS[ses.forma].nombre} ${ses.min} min ${ses.semilla}`;
/* de varias semillas se queda con la que el auditor juzga mejor */
function buscar(raga,forma,min,ins){let m=null;for(let i=0;i<8;i++){const s=nuevaSesion(raga,forma,min,null,ins),P=componer(s),A=auditar(P),f=A.pruebas.reduce((a,p)=>a+(p.ok?0:p.tipo==='error'?10:1),0);if(!m||f<m.f)m={s,P,A,f};if(!f)break}return m}
function pieza(raga,forma,min,ins){const m=buscar(raga,forma,min,ins);poner(m.s,m.P,m.A,0)}
/* las cuerdas y la tabla se calculan en tres hilos, y se guardan las de los tres últimos ragas */
const bancos=new Map();function banco(raga,ins){const o=ajustes(raga,ins),k=Sinte.clave(o);if(bancos.has(k))return bancos.get(k);
 const u=URL.createObjectURL(new Blob([fuente()+';onmessage=e=>postMessage(Sinte.banco(e.data.sr,e.data.o,e.data.k))'],{type:'text/javascript'}));
 const p=Promise.all([0,1,2].map(k=>new Promise((si,no)=>{const w=new Worker(u);w.onmessage=e=>{w.terminate();si(e.data)};w.onerror=no;w.postMessage({sr:SR,o,k})}))).then(L=>{URL.revokeObjectURL(u);return Sinte.une(L)});
 bancos.set(k,p);p.catch(()=>bancos.delete(k));if(bancos.size>3)bancos.delete(bancos.keys().next().value);return p}
async function cargarNodo(en,primera){const yo=++turno;listo=false;pos=en;if(on)decir('Afinando las cuerdas para '+ses.raga+'…');nodo.port.postMessage({t:'on',v:false});const b=await banco(ses.raga,ses.inst);if(yo!==turno)return;
 nodo.port.postMessage({t:'prep',o:ajustes(ses.raga,ses.inst),S:S.I,en,b,mez:primera?mezcla:null});listo=true;posT=AC.currentTime;if(on){nodo.port.postMessage({t:'on',v:true});if(/^Afinando/.test($('avT').textContent))decir('')}}
function poner(s,P,A,en){ses=s;S=P||obra(s);if(!S.I)S.I=interpretar(S,s.inst);TR=trozos(S);AU=A||auditar(S);R=RAGAS[s.raga];if(sel&&(sel.op==='parte'?!S.partes[sel.i]:!TR.some(u=>Math.abs(u.a-sel.t)<.002)))sel=null;
 if(en!=null){pos=en;if(AC)posT=AC.currentTime}
 document.documentElement.style.setProperty('--bg',R.bg);document.documentElement.style.setProperty('--deep',R.deep);
 if(nodo){if(en!=null)cargarNodo(en);else nodo.port.postMessage({t:'S',S:S.I})}else banco(s.raga,s.inst).catch(()=>{});
 pintarUI();rioCache=null;guardar('ultima',{...ses,suya})}
function pintarUI(){document.querySelectorAll('#dia button').forEach(b=>b.setAttribute('aria-pressed',b.dataset.r===ses.raga));
 document.querySelectorAll('#forma button').forEach(b=>b.setAttribute('aria-pressed',b.dataset.f===ses.forma));document.querySelectorAll('#dur button').forEach(b=>b.setAttribute('aria-pressed',+b.dataset.d===ses.min));
 document.querySelectorAll('#ins button').forEach(b=>b.setAttribute('aria-pressed',b.dataset.i===ses.inst));$('desc').textContent=FORMAS[ses.forma].desc+' '+INSTR[ses.inst].nota;$('pNom').textContent=ses.raga;$('pHora').textContent='La costumbre lo sitúa '+R.cuando+(R===sug?': ahora.':'.');$('pAni').textContent=rasgo(R);pintaTaller();$('quees').textContent=`${INSTR[ses.inst].nombre.replace(/ \(.*/,'')} · ${FORMAS[ses.forma].nombre} · ${ses.min} min${(ses.cambios||[]).length?` · ${ses.cambios.length} ${ses.cambios.length>1?'cambios tuyos':'cambio tuyo'}`:''}`;$('tB').textContent=mmss(S.dur);$('rio').setAttribute('aria-valuemax',S.dur);
 const er=AU.pruebas.filter(p=>!p.ok&&p.tipo==='error').length,av=AU.pruebas.filter(p=>!p.ok&&p.tipo==='aviso').length;
 $('audR').textContent=er?`${er} ${er>1?'reglas incumplidas':'regla incumplida'}. Prueba con otra pieza o deshaz el último cambio.`:av?`Cumple las reglas. ${av>1?av+' puntos merecen':'Un punto merece'} escucha.`:'Cumple todas las reglas que sabemos comprobar.';
 $('aud').innerHTML=AU.pruebas.filter(p=>!/^Esta forma no lleva/.test(p.detalle)).map(p=>`<li><span aria-hidden="true">${p.ok?'✓':p.tipo==='error'?'✕':'·'}</span><div>${p.nombre}${p.ok?'':p.tipo==='error'?' (no se cumple)':' (escúchalo)'}<small>${p.detalle}</small></div></li>`).join('')}
/* ---- audio ---- */
const fuente=()=>['fisica','solista','sinte'].map(k=>$('g-'+k).textContent).join('\n');
async function arrancar(){AC=new (window.AudioContext||window.webkitAudioContext)({latencyHint:'playback',sampleRate:SR});
 const w=fuente()+`
class Nodo extends AudioWorkletProcessor{constructor(){super();this.on=false;this.k=0;this.g=0;this.port.onmessage=e=>{const m=e.data;
 if(m.t==='prep'){if(!this.s)this.s=new Sinte(sampleRate,m.o,m.b);else{this.s.S=null;this.s.prep(m.o,m.b)}if(m.mez){this.s.mez={...m.mez};this.s.act={...m.mez}}this.s.cargar(m.S);this.s.ir(m.en);this.avisa()}
 else if(m.t==='S')this.s.cargar(m.S);else if(m.t==='ir'){this.s.ir(m.en);this.avisa()}else if(m.t==='mez')this.s.mez[m.k]=m.v;else if(m.t==='on'){this.on=m.v;this.avisa()}}}
 avisa(){this.port.postMessage({p:this.s?this.s.pos/sampleRate:0,q:currentTime,n:this.n||0,on:this.on})}
 process(_,o){const L=o[0][0],R=o[0][1]||L;if(this.s&&(this.on||this.g>1e-4)){this.s.render(L,R,L.length);let q=0;const a=this.on?1:0;for(let i=0;i<L.length;i++){this.g+=(a-this.g)*.0012;L[i]*=this.g;if(R!==L)R[i]*=this.g;q+=L[i]*L[i]}this.n=(this.n||0)*.9+.1*Math.sqrt(q/L.length)}
  if(++this.k%24===0)this.avisa();return true}}registerProcessor('nada',Nodo);`;
 // desde un archivo local Chrome rechaza blob: para worklets, pero acepta data:
 const u=[...new TextEncoder().encode(w)].reduce((a,c)=>a+String.fromCharCode(c),'');await AC.audioWorklet.addModule('data:text/javascript;charset=utf-8;base64,'+btoa(u));
 nodo=new AudioWorkletNode(AC,'nada',{numberOfInputs:0,outputChannelCount:[2]});nodo.connect(AC.destination);nodo.onprocessorerror=()=>decir('El sonido se detuvo por un error. Recarga la página.');
 nodo.port.onmessage=e=>{const m=e.data;if(!listo||m.on!==on)return;pos=m.p;posT=m.q;nivel=m.n;if(rep&&on){const o=objetivo();if(o&&pos>=o.b-.05)return ir(o.a-.4)}if(on&&pos>=S.dur){tocar(false);pos=S.dur;$('play').textContent='Desde el principio';decir('La música terminó.')}};
 decir('Afinando las cuerdas…');await cargarNodo(pos,true);decir('')}
async function tocar(v){if(v){if(pos>=S.dur-1){pos=0;if(nodo)nodo.port.postMessage({t:'ir',en:0})}$('play').disabled=true;decir('Preparando el sonido…');try{if(!AC)await arrancar();await AC.resume()}catch(e){decir('Este navegador no pudo iniciar el sonido. Prueba con Chrome o Edge.');AC=null;return}finally{$('play').disabled=false}posT=AC.currentTime}else if(on)pos=ahora();
 on=v;nodo&&nodo.port.postMessage({t:'on',v});$('play').textContent=v?'Pausa':'Seguir';if(v)decir(listo?'':'Afinando las cuerdas…')}
const ir=t=>{pos=Math.max(0,Math.min(S.dur-1,t));if(AC)posT=AC.currentTime;if(nodo)nodo.port.postMessage({t:'ir',en:pos})};
/* gestos: ya no se crean, pero las recetas antiguas que los llevan siguen sonando igual */
const TXG={calma:1,fuego:1,quedate:1,abre:1,silencio:1,eco:1,ecofin:1};
const parteEn=t=>{let r=S.partes[0];for(const p of S.partes)if(p.t<=t)r=p;return r},capEn=t=>{let r=null;for(const c of S.caps){if(c.t<=t)r=c;else break}return r};
/* ---- cambiar la música sin saber teoría ----
   Cada decisión se añade a la receta (ses.cambios, ses.fijas). Deshacer es volver a la receta anterior. */
let rep=false,suya=false,ocupado=false,alcance='frase',VER=leer('ver',16);const hist=[],fut=[];
const DUR=[5,10,20,30,45,60];
const bonita=s=>nota(s).replace('’',' agudo').replace('‚',' grave');
const rasgo=R=>{const n=R.grados.map(g=>nota(g)),v=R.vadiG.map(g=>nota(g));return`${n.length} notas: ${n.join(' ')}. Da más peso a ${v.join(' y ')}.`};
function apunta(){if(!ses)return;hist.push({s:JSON.stringify(ses),pos:ahora()});if(hist.length>200)hist.shift();fut.length=0}
function vuelve(adelante){if(ocupado)return;const de=adelante?fut:hist,a=adelante?hist:fut,u=de.pop();if(!u)return decir(adelante?'No hay nada que rehacer.':'No hay nada que deshacer.');
 const s=JSON.parse(u.s),otra=['raga','forma','inst','min','semilla'].some(k=>s[k]!==ses[k]);a.push({s:JSON.stringify(ses),pos:ahora()});poner(s,null,null,otra?u.pos:null);decir(adelante?'Rehecho.':'Deshecho.')}
/* lo que se va a cambiar: lo que has elegido o, si no, lo que suena ahora */
function objetivo(){if(!S)return null;if(sel){if(sel.op==='parte')return{...sel,a:S.partes[sel.i].t,b:finParte(S,sel.i)};const u=TR.find(u=>Math.abs(u.a-sel.t)<.002);return u?{op:'frase',t:u.a,...u}:null}
 const t=ahora();if(alcance==='parte'){const i=iParte(S,t);return{op:'parte',i,a:S.partes[i].t,b:finParte(S,i)}}
 const u=TR.find(u=>t>=u.a-1e-3&&t<u.b)||(t<11.5?TR.find(u=>!u.fijo):null);return u?{op:'frase',t:u.a,...u}:null}
const FIJO={entrada:'Es la entrada del estribillo. Solo cambia con la parte entera.',final:'Es el final de la parte. Solo cambia con la parte entera.',mohra:'Es la figura que abre la parte. Solo cambia con la parte entera.',cierre:'Es el cierre de la pieza. Solo cambia con la parte entera.'};
const porque=o=>!o?'Aquí no hay melodía que cambiar.':['tanpura','silencio'].includes(S.partes[o.i].id)?'Aquí solo suena la tanpura.':(ses.fijas||[]).includes(o.i)?'Esta parte está bloqueada.':o.op==='frase'&&o.fijo?FIJO[o.fijo]:'';
const HECHO={otra:()=>'Otra idea.',calma:x=>`Más calma: ${x.despues.n} notas; antes, ${x.antes.n}.`,viva:x=>`Más viva: ${x.despues.n} notas; antes, ${x.antes.n}.`,grave:x=>`Más grave: ${Math.round(x.antes.alto-x.despues.alto)} semitonos menos de media.`,aguda:x=>`Más aguda: ${Math.round(x.despues.alto-x.antes.alto)} semitonos más de media.`};
const respiro=()=>new Promise(r=>setTimeout(r,30)),bloquea=v=>{ocupado=v;pintaTaller()};
async function cambiaMusica(pide){if(ocupado)return;const o=objetivo(),no=porque(o);if(no)return decir(no);const q=o.op==='parte'?{op:'parte',i:o.i}:{op:'frase',t:o.t},foco=document.activeElement;bloquea(true);decir('Buscando…');await respiro();
 try{const x=busca(S,q,pide);if(!x)return decir(`No he encontrado ${pide==='otra'?'otra idea':'una versión más '+{calma:'tranquila',viva:'viva',grave:'grave',aguda:'aguda'}[pide]} que respete el raga. ${o.op==='frase'?'Prueba con otra frase o con la parte entera.':'Prueba otra vez.'} No he cambiado nada.`);
  apunta();suya=true;sel=q;poner(conCambio(ses,S,x.c),null,null,null);ir(x.a-1);decir(HECHO[pide](x)+` El resto sigue igual. ${on?'Suena desde ahí.':'Pulsa «Escuchar» para oírla desde ahí.'}`)}
 finally{bloquea(false);if(foco&&foco.focus)foco.focus()}}
/* rehace todas las partes que no has bloqueado */
async function lodemas(){if(ocupado)return;const L=S.partes.map((p,i)=>i).filter(i=>!porque({op:'parte',i}));if(!L.length)return decir('Todas las partes están bloqueadas.');bloquea(true);let s=ses,T=S,n=0;const foco=document.activeElement;
 try{for(const i of L){decir(`Componiendo… ${++n} de ${L.length}`);await respiro();const x=busca(T,{op:'parte',i},'otra',undefined,5);if(x){s=conCambio(s,T,x.c);T=obra(s)}}if(s===ses)return decir('No he encontrado otra versión. Prueba otra vez.');apunta();suya=true;sel=null;poner(s,T,null,null);decir('He vuelto a componer todo menos lo bloqueado.')}finally{bloquea(false);if(foco&&foco.focus)foco.focus()}}
function pintaTaller(){const f=ses.fijas||[];$('partes').replaceChildren(...S.partes.map((p,i)=>{const b=document.createElement('button'),m=document.createElement('small');b.textContent=p.nombre;m.textContent=mmss(p.t)+(f.includes(i)?' · bloqueada':'');b.append(m);b.onclick=()=>{const q=['tanpura','silencio'].includes(p.id);sel=q?null:{op:'parte',i};if(!q)ponAlcance('parte',true);ir(p.t)};return b}));
 $('deshacer').disabled=ocupado||!hist.length;$('rehacer').disabled=ocupado||!fut.length;$('otra').disabled=ocupado;$('otra').textContent=f.length?'Componer otra, salvo lo bloqueado':'Componer otra';uT=''}
/* se repinta solo cuando algo cambia */
let uT='',uP=-1;function sigueTaller(t,ini){const i=iParte(S,t);if(i!==uP||!$('partes').querySelector('[aria-current]')){uP=i;[...$('partes').children].forEach((b,k)=>k===i?b.setAttribute('aria-current','true'):b.removeAttribute('aria-current'))}
 const q=ini?rasgoForma():cuenta(S,t);if($('que').textContent!==q)$('que').textContent=q;
 const o=objetivo(),no=porque(o),fi=!!o&&(ses.fijas||[]).includes(o.i),k=[o&&o.op,o&&o.a,no,sel?1:0,on,rep,fi,ocupado].join('|');if(k===uT)return;uT=k;
 $('cual').textContent=o?`${sel?'Has elegido':on?'Suena ahora':'En este punto'}: ${o.op==='parte'?'la parte':'la frase'} de ${mmss(o.a)} a ${mmss(o.b)}${o.op==='parte'?', '+S.partes[o.i].nombre:' ('+S.partes[o.i].nombre+')'}.`:'Aquí no hay melodía que cambiar.';$('porque').textContent=o?no:'';
 document.querySelectorAll('#pide button').forEach(b=>{b.disabled=ocupado||!!no});$('repite').setAttribute('aria-pressed',rep);$('suelta').hidden=!sel;$('fija').disabled=ocupado||!o||['tanpura','silencio'].includes(S.partes[o.i].id);$('fija').setAttribute('aria-pressed',fi);$('fija').textContent=o&&o.i!=null?`Bloquear ${S.partes[o.i].nombre}`:'Bloquear esta parte'}
const rasgoForma=()=>FORMAS[ses.forma].nombre+': '+S.partes.map(p=>p.nombre.toLowerCase()).join(', ')+'.';
const ponAlcance=(a,queda)=>{alcance=a;if(!queda)sel=null;document.querySelectorAll('#alcance button').forEach(b=>b.setAttribute('aria-pressed',b.dataset.a===a));uT=''};
document.querySelectorAll('#alcance button').forEach(b=>b.onclick=()=>ponAlcance(b.dataset.a));ponAlcance('frase');
document.querySelectorAll('#pide button').forEach(b=>b.onclick=()=>cambiaMusica(b.dataset.p).catch(e=>decir('Algo ha fallado y no he cambiado nada. '+e.message)));
$('deshacer').onclick=()=>vuelve(false);$('rehacer').onclick=()=>vuelve(true);$('version').onclick=archivar;
$('repite').onclick=()=>{rep=!rep;if(rep){const o=objetivo();if(!o)return rep=false;if(!sel)sel=o.op==='parte'?{op:'parte',i:o.i}:{op:'frase',t:o.t};ir(o.a-.4);if(!on)tocar(true)}};
$('suelta').onclick=()=>{sel=null;rep=false;$('repite').focus()};
$('fija').onclick=()=>{const o=objetivo();if(!o)return;apunta();suya=true;const f=ses.fijas||[],si=!f.includes(o.i),n=si?[...f,o.i].sort((a,b)=>a-b):f.filter(i=>i!==o.i);ses={...ses,fijas:n};if(!n.length)delete ses.fijas;S.ses=ses;guardar('ultima',{...ses,suya});pintaTaller();decir(si?`${S.partes[o.i].nombre}: bloqueada. No cambiará hasta que la desbloquees.`:`${S.partes[o.i].nombre}: desbloqueada.`)};
const salta=d=>{const L=TR.filter(u=>!u.fijo);if(!L.length)return;const o=objetivo(),a=o?o.a:ahora();let u=d>0?L.find(q=>q.a>a+.002):[...L].reverse().find(q=>q.a<a-.002);u=u||(d>0?L[0]:L[L.length-1]);ponAlcance('frase');sel={op:'frase',t:u.a};ir(u.a-.4)};
$('fAnt').onclick=()=>salta(-1);$('fSig').onclick=()=>salta(1);
const ponVer=v=>{VER=Math.max(8,Math.min(60,+v||16));$('ver').value=VER;$('verT').textContent=VER+' s';guardar('ver',VER)};$('ver').oninput=()=>ponVer($('ver').value);ponVer(VER);
$('cv').onclick=e=>{if(!S||!on&&ahora()<.5)return;const b=$('cv').getBoundingClientRect(),x0=b.width<520?46:68,t=ahora()+(e.clientX-b.left-x0-(b.width-x0)*.42)/((b.width-x0)/VER),u=TR.find(q=>t>=q.a&&t<q.b);if(!u||e.clientX-b.left<x0)return;if(u.fijo)decir(FIJO[u.fijo]);ponAlcance('frase');sel={op:'frase',t:u.a};rep=false};
/* nombres de las notas sobre la curva, como en Maestros */
function nombres(t,V,xt,yc,x0,w,h){X.font='15px "Palatino Linotype",Palatino,serif';let ux=-99;for(let i=Math.max(0,desde(S.notas,t-V)-1);i<S.notas.length;i++){const n=S.notas[i],x=xt(n.t);if(x>w)break;if(x<x0||x<ux)continue;const y=yc(centsR(R,n.s))-17;if(y<70||y>h-40)continue;const tx=nota(n.s),si=n.t<=t&&t<n.t+n.d;X.globalAlpha=si?1:.9;X.fillStyle=si?'#ffc94d':'#fdf3e3';X.strokeStyle=R.bg;X.lineWidth=4;X.strokeText(tx,x,y);X.fillText(tx,x,y);ux=x+X.measureText(tx).width+6}X.font='14px "Segoe UI",sans-serif'}
/* la melodía en letras: una línea por frase */
function escrita(S){const l=[`${S.ses.raga} · ${FORMAS[S.ses.forma].nombre} · ${INSTR[S.ses.inst].nombre} · ${S.ses.min} min`,`Notas del raga: ${R.grados.map(g=>nota(g)).join(' ')}`,'Una línea por frase. ’ es la octava aguda y ‚ la grave. Ḿa es Ma tivra. Una raya tras la nota: se sostiene más de un segundo. (sam): la nota cae en el primer tiempo del ciclo.',''];
 S.partes.forEach((p,i)=>{l.push('',`${mmss(p.t)}  ${p.nombre}${p.tala?' ('+p.tala+')':''}${p.id==='tanpura'||p.id==='silencio'?'. Solo la tanpura.':''}`);for(const g of grupos(S.notas))if(enV(g[0].t,p.t,finParte(S,i)))l.push(`${mmss(g[0].t).padStart(6)}  ${g.map(n=>nota(n.s)+(n.d>1?' –':'')+(n.r==='sam'||n.r==='tihai'&&S.sams.some(s=>Math.abs(s-n.t)<.001)?' (sam)':'')).join(' ')}`)});return l.join('\r\n')+'\r\n'}
/* ---- controles ---- */
const h0=new Date().getHours()+new Date().getMinutes()/60,toca=(r)=>h0>=r.hora[0]&&h0<r.hora[1];
let sug=Object.values(RAGAS).find(toca);if(!sug)sug=Object.values(RAGAS).slice().sort((a,b)=>{const d=r=>Math.min(...[0,24,-24].map(k=>Math.abs((r.hora[0]+r.hora[1])/2-h0+k)));return d(a)-d(b)})[0];
/* la letra crema necesita un contraste de 4,5 a 1 con todos los fondos: el de Deshkar no llegaba */
const luz=c=>{const v=[1,3,5].map(i=>parseInt(c.slice(i,i+2),16)/255).map(x=>x<=.03928?x/12.92:((x+.055)/1.055)**2.4);return .2126*v[0]+.7152*v[1]+.0722*v[2]};
for(const r of Object.values(RAGAS))while((luz('#fdf3e3')+.05)/(luz(r.bg)+.05)<4.6)r.bg='#'+[1,3,5].map(i=>Math.round(parseInt(r.bg.slice(i,i+2),16)*.96).toString(16).padStart(2,'0')).join('');
$('dia').innerHTML=Object.values(RAGAS).map(r=>`<button data-r="${r.nombre}" style="--c:${r.bg}"><b>${r.nombre}</b><small>${r===sug?'Ahora, según la costumbre':r.cuando[0].toUpperCase()+r.cuando.slice(1)}<br>${r.grados.length} notas</small></button>`).join('');
$('ins').innerHTML=Object.entries(INSTR).map(([k,f])=>`<button data-i="${k}">${f.nombre.replace(/ \((.*)\)/,'')}</button>`).join('');$('forma').innerHTML=Object.entries(FORMAS).map(([k,f])=>`<button data-f="${k}">${f.nombre}</button>`).join('');$('dur').innerHTML=DUR.map(d=>`<button data-d="${d}">${d} min</button>`).join('');
const cambia=(r,f,d,i)=>{if(ocupado)return;apunta();suya=true;sel=null;decir('');pieza(r,f,d,i);if(!on)$('play').textContent='Escuchar'};
document.querySelectorAll('#dia button').forEach(b=>b.onclick=()=>cambia(b.dataset.r,ses.forma,ses.min,ses.inst));
document.querySelectorAll('#forma button').forEach(b=>b.onclick=()=>cambia(ses.raga,b.dataset.f,ses.min,tocado?ses.inst:FORMAS[b.dataset.f].inst));
document.querySelectorAll('#dur button').forEach(b=>b.onclick=()=>cambia(ses.raga,ses.forma,+b.dataset.d,ses.inst));
document.querySelectorAll('#ins button').forEach(b=>b.onclick=()=>{tocado=true;cambia(ses.raga,ses.forma,ses.min,b.dataset.i)});
$('cambiar').onclick=()=>{const h=$('elegir').hidden;$('elegir').hidden=!h;$('cambiar').setAttribute('aria-expanded',h);$('cambiar').textContent=h?'Ocultar opciones':'Elegir raga, forma y duración'};
$('otra').onclick=()=>(ses.fijas||[]).length?lodemas():(cambia(ses.raga,ses.forma,ses.min,ses.inst),decir('Otra pieza en '+ses.raga+', con ideas nuevas. Con «Deshacer» vuelves a la anterior.'));$('play').onclick=()=>tocar(!on);
$('mz').innerHTML=Object.keys(mezcla).map(k=>`<label for="z-${k}">${ROT[k]}</label><input type="range" id="z-${k}" min="0" max="1" step=".01">`).join('');Object.assign(mezcla,leer('mezcla2',{}));
for(const k in mezcla){const i=$('z-'+k);i.value=mezcla[k];i.oninput=()=>{mezcla[k]=+i.value;if(nodo)nodo.port.postMessage({t:'mez',k,v:mezcla[k]});guardar('mezcla2',mezcla);if(k==='electronica')pintaEsc()}}
const pintaEsc=()=>document.querySelectorAll('#esq button').forEach(b=>b.setAttribute('aria-pressed',(b.dataset.e==='el')===(mezcla.electronica>0)));pintaEsc();
document.querySelectorAll('#esq button').forEach(b=>b.onclick=()=>{const i=$('z-electronica');i.value=b.dataset.e==='el'?.5:0;i.oninput()});

const ponModo=m=>{modo=m;guardar('modo',m);document.querySelectorAll('#modo button').forEach(b=>b.setAttribute('aria-pressed',b.dataset.m===m))};document.querySelectorAll('#modo button').forEach(b=>b.onclick=()=>ponModo(b.dataset.m));ponModo(leer('modo','escuchar'));
for(const d of['Cuerpo','Conceptos','Reglas','Piezas']){$('b'+d).onclick=()=>{if(d==='Piezas')listar();$('d'+d).showModal()};$('d'+d).onclick=e=>{if(e.target===$('d'+d)||e.target.className==='c')$('d'+d).close()}}
document.addEventListener('keydown',e=>{if(document.querySelector('dialog[open]')||/^(INPUT|SELECT|TEXTAREA)$/.test(e.target.tagName)&&e.target.type!=='range')return;if(e.ctrlKey&&!e.altKey&&/^[zy]$/i.test(e.key)){e.preventDefault();return vuelve(e.key.toLowerCase()==='y'||e.shiftKey)}if(e.code==='Space'&&!/^(BUTTON|SUMMARY|A|INPUT)$/.test(e.target.tagName)){e.preventDefault();if(!$('play').disabled)tocar(!on)}});
/* ---- guardar y exportar ---- */
const valida=s=>s&&s.app==='nada'&&RAGAS[s.raga]&&FORMAS[s.forma]&&(s.inst==null||INSTR[s.inst])&&DUR.includes(s.min)&&/^[\w-]{1,24}$/.test(s.semilla)&&Array.isArray(s.gestos)&&s.gestos.length<500&&s.gestos.every(g=>g&&isFinite(g.t)&&TXG[g.tipo])&&(s.cambios==null||Array.isArray(s.cambios)&&s.cambios.length<400&&s.cambios.every(validaCambio))&&(s.fijas==null||Array.isArray(s.fijas)&&s.fijas.every(i=>Number.isInteger(i)&&i>=0&&i<20));
const limpia=s=>({app:'nada',v:VERSION,raga:s.raga,forma:s.forma,inst:s.inst||FORMAS[s.forma].inst,min:s.min,semilla:s.semilla,gestos:s.gestos.map(g=>({t:+g.t,tipo:g.tipo})),...(s.cambios?.length?{cambios:s.cambios.map(c=>({...c}))}:{}),...(s.fijas?.length?{fijas:[...s.fijas]}:{})});
const conSonido=()=>({...ses,sonido:{mezcla:{...mezcla}}});
/* cada pieza guardada es una versión: el mismo raga con otros cambios no borra la anterior */
const mismas=s=>JSON.stringify([s.raga,s.forma,s.inst,s.min,s.semilla,s.gestos,s.cambios||[]]);
function archivar(){const l=leer('piezas',[]).filter(x=>x&&x.s&&mismas(x.s)!==mismas(ses)),t=new Date();l.unshift({s:conSonido(),d:t.toLocaleDateString('es')+', '+t.toLocaleTimeString('es',{hour:'2-digit',minute:'2-digit'})});
 if(l.length>100)return decir('Ya hay 100 piezas guardadas. Quita alguna en «Mis piezas».');decir(guardar('piezas',l)?'Versión guardada en «Mis piezas».':'No se ha podido guardar: este equipo no lo permite. Guarda la receta en un archivo.')}
function listar(){const l=leer('piezas',[]).filter(x=>x&&valida(x.s)),ul=$('lista');ul.replaceChildren();
 if(!l.length){const q=document.createElement('li');q.textContent='Todavía no has guardado ninguna. Usa «Guardar esta versión».';ul.append(q);return}
 l.forEach((x,i)=>{const li=document.createElement('li'),d=document.createElement('div'),n=document.createElement('input'),m=document.createElement('small'),nc=(x.s.cambios||[]).length,k=x.s.raga+', '+FORMAS[x.s.forma].nombre.toLowerCase();
  n.value=x.n||k;n.maxLength=80;n.setAttribute('aria-label','Nombre de la pieza');n.onchange=()=>{x.n=n.value.trim();guardar('piezas',l)};m.textContent=[k,x.s.min+' min',nc?nc+(nc>1?' cambios':' cambio'):'',x.d].filter(Boolean).join(' · ');d.append(n,m);
  const b=(t,f)=>{const q=document.createElement('button');q.className='lk';q.textContent=t;q.setAttribute('aria-label',t+': '+n.value);q.onclick=f;return q};
  li.append(d,b('Abrir',()=>{$('dPiezas').close();abrirS(x.s)}),b('Quitar',()=>{l.splice(i,1);guardar('piezas',l);listar();($('lista').querySelector('button')||$('dPiezas').querySelector('.c')).focus()}));ul.append(li)})}
function abrirS(s){if(!valida(s))return decir('Ese archivo no es una receta de Nāda.');if(ocupado)return;apunta();suya=true;sel=null;const so=s.sonido||{};
 for(const k in mezcla){const v=so.mezcla&&+so.mezcla[k];if(v>=0&&v<=1){mezcla[k]=v;$('z-'+k).value=v;if(nodo)nodo.port.postMessage({t:'mez',k,v})}}guardar('mezcla2',mezcla);pintaEsc();
 poner(limpia(s),null,null,0);if(!on)$('play').textContent='Escuchar';decir(s.v!==VERSION?'La receta es de otra versión de Nāda: la música puede variar.':S.fallos?`Pieza abierta, pero ${S.fallos} de sus cambios ya no encajan y no suenan.`:'Pieza abierta.')}
$('xSes').onclick=()=>bajar(new Blob([JSON.stringify(conSonido(),null,1)],{type:'application/json'}),nombreArch()+'.json').then(r=>dicho(r,'Receta guardada')).catch(malo);
$('xTxt').onclick=()=>bajar(new Blob(['\ufeff'+escrita(S)],{type:'text/plain;charset=utf-8'}),nombreArch()+'.txt').then(r=>dicho(r,'Notas guardadas')).catch(malo);
$('abrir').onchange=async e=>{const f=e.target.files[0];e.target.value='';if(!f)return;$('dPiezas').close();try{abrirS(JSON.parse(await f.text()))}catch(x){decir('Ese archivo no es una receta de Nāda.')}};
$('xMid').onclick=()=>bajar(new Blob([midi(sinPisar(S))],{type:'audio/midi'}),nombreArch()+'.mid').then(r=>{dicho(r,'MIDI guardado');if(r)$('xT').textContent+=' En tu programa, pon el rango de pitch bend en 24 semitonos. Sa está escrito como Do central.'}).catch(malo);
/* el audio se calcula por tramos en varios hilos; cada tramo arranca 10 s antes para llegar con las cuerdas y la sala ya sonando, y se funde con el siguiente */
let W=null;const finW=()=>{if(W)W.forEach(w=>w.terminate());W=null;$('xWav').textContent='Audio (WAV)'};
$('xWav').onclick=async()=>{if(W){finW();$('xT').textContent='Exportación cancelada.';return}
 const N=Math.round(S.dur*SR),nom=nombreArch(),t0=performance.now(),TR=SR*60,FU=SR/4,nt=Math.ceil(N/TR),hechos=[],mz={...mezcla},I=S.I,o=ajustes(ses.raga,ses.inst);W=[];$('xWav').textContent='Cancelar exportación';$('xT').textContent=`Preparando ${Math.round(N*4/1e6)} MB…`;
 let b;try{b=await banco(ses.raga,ses.inst)}catch(e){finW();$('xT').textContent='La exportación falló. Recarga la página y prueba otra vez.';return}if(!W)return;
 const u=URL.createObjectURL(new Blob([fuente()+`;let s;onmessage=e=>{const m=e.data;if(m.o){s=new Sinte(m.sr,m.o,m.b);s.mez={...m.mz};s.act={...m.mz};s.cargar(m.I);return}const pre=m.a?s.sr*10:0;s.act={...s.mez};s.ir((m.a-pre)/s.sr);if(pre)s.render(new Float32Array(pre),new Float32Array(pre),pre);const L=new Float32Array(m.n),R=new Float32Array(m.n),b=new Int16Array(m.n*2);s.render(L,R,m.n);for(let i=0;i<m.n;i++){b[i*2]=L[i]*32767;b[i*2+1]=R[i]*32767}postMessage({i:m.i,b:b.buffer},[b.buffer])}`],{type:'text/javascript'}));
 let sig=0,listos=0,cola=null,esc=0;const partes=[],nw=Math.max(1,Math.min(4,(navigator.hardwareConcurrency||4)-2));
 const dar=w=>{if(sig<nt){const i=sig++;w.postMessage({i,a:i*TR,n:Math.min(TR+(i<nt-1?FU:0),N-i*TR)})}};
 const junta=()=>{while(hechos[esc]){const v=hechos[esc];if(cola)for(let i=0;i<FU;i++){const z=i/FU;for(let c=0;c<2;c++)v[i*2+c]=cola[i*2+c]*(1-z)+v[i*2+c]*z}const n=esc<nt-1?TR*2:v.length;cola=esc<nt-1?v.slice(n):null;partes.push(new Blob([v.subarray(0,n)]));hechos[esc]=null;esc++}};
 for(let k=0;k<nw;k++){const w=new Worker(u);W.push(w);w.onerror=()=>{finW();$('xT').textContent='La exportación falló. Cierra otras pestañas y prueba otra vez.'};
  w.onmessage=e=>{hechos[e.data.i]=new Int16Array(e.data.b);junta();const f=++listos/nt,s=(performance.now()-t0)/1000;if(listos<nt){$('xT').textContent=`${Math.round(f*100)} %. Faltan unos ${Math.ceil(s/f-s)} s. Puedes seguir escuchando.`;return dar(w)}
   const h=new DataView(new ArrayBuffer(44)),tx=(o,s)=>[...s].forEach((c,i)=>h.setUint8(o+i,c.charCodeAt(0)));tx(0,'RIFF');h.setUint32(4,36+N*4,true);tx(8,'WAVEfmt ');h.setUint32(16,16,true);h.setUint16(20,1,true);h.setUint16(22,2,true);h.setUint32(24,SR,true);h.setUint32(28,SR*4,true);h.setUint16(32,4,true);h.setUint16(34,16,true);tx(36,'data');h.setUint32(40,N*4,true);
   const B=new Blob([h.buffer,...partes],{type:'audio/wav'});window.__wav={bytes:B.size,esperado:44+N*4};finW();URL.revokeObjectURL(u);$('xT').textContent='Audio listo. Elige dónde guardarlo.';bajar(B,nom+'.wav').then(r=>dicho(r,`Audio de ${mmss(N/SR)} guardado`)).catch(malo)};
  w.postMessage({o,b,I,mz,sr:SR});dar(w)}};
/* ---- guías ---- */
const GE={tanpura:['Deja que el sonido llegue. No lo busques.'],alap:['Escucha con todo el cuerpo, no solo con los oídos.','¿Dónde lo sientes? No hace falta ponerle nombre.','Cuando la melodía calla, sigue escuchando.',''],pulso:['Nota el latido sin seguirlo.',''],jor:['El cuerpo quizá quiera moverse. Déjalo.',''],jhala:[''],vilambit:['Espera el sam: ahí se encuentran melodía y tabla.','','Escucha cómo la frase vuelve a casa.',''],bada:['Espera el sam: ahí se encuentran melodía y tabla.','','Escucha cómo la frase vuelve a casa.',''],madhya:[''],chautal:['Entra el pakhawaj. Doce tiempos: espera el uno.','','La melodía fija vuelve una y otra vez.',''],drut:[''],regreso:['Todo vuelve a Sa.','Hay menos música y más espacio.',''],silencio:['Quédate con lo que queda cuando el sonido cesa.']};
const MIN1=[[1,10,'Hay un sonido que no se va. Es Sa, la casa.'],[12.5,23,()=>'Entra '+ses.raga+'. No va directo a las notas: las roza y se posa.'],[34,44,'Cuando la melodía calla, el fondo sigue ahí.'],[50,60,'Si te nace, tararea ese fondo con la boca cerrada.']];
function guia(t){const p=parteEn(t),c=capEn(t),k=t-p.t;if(modo==='nada')return['',''];
 if(modo==='escuchar'&&t<75){const m=MIN1.find(([a,b])=>t>=a&&t<b);return[m?(typeof m[2]==='function'?m[2]():m[2]):'','']}
 if(modo==='cantar'){if(p.id==='tanpura')return['Busca Sa en la tanpura y tararéalo con «mmm», sin forzar.','Según Sadhguru, el sonido que emites tú te afecta más que el que oyes.'];if(p.id==='silencio')return['Deja de cantar y escucha lo que sigue.',''];if(['jhala','drut'].includes(p.id))return['Aquí, solo escucha.',''];
  if(c&&t-c.t<26)return[`Sostén ${nota(c.meta).replace(/[’‚]/,'')} con ${c.meta<0?'«aaa»':c.meta<12?'«uuu»':'«mmm»'}, en la octava que te sea cómoda.`,'La vocal es solo una propuesta.'];return['','']}
 const g=GE[p.id],i=Math.floor(k/75);return[k%75<22?(g[i%g.length]||''):'',p.id==='alap'&&i===0?'A partir de «Can Music Become Yoga?», de Sadhguru.':'']}
/* ---- dibujo ---- */
const cv=$('cv'),X=cv.getContext('2d'),rio=$('rio'),Y=rio.getContext('2d');let rioCache=null,gAnt='';
const med=(c,x)=>{const w=c.clientWidth,h=c.clientHeight,r=Math.min(2,devicePixelRatio||1);if(c.width!==Math.round(w*r)||c.height!==Math.round(h*r)){c.width=Math.round(w*r);c.height=Math.round(h*r);if(c===rio)rioCache=null}x.setTransform(r,0,0,r,0,0);return[w,h]};
const alt=(n,x)=>{const P=n.p;let l=1,r=P.length-1;while(l<r){const m=l+r>>1;P[m][0]<x?l=m+1:r=m}const a=P[l-1]||P[0],b=P[l]||a;return a[1]+(b[1]-a[1])*Math.min(1,Math.max(0,(x-a[0])/Math.max(1e-6,b[0]-a[0])))};
const desde=(a,t)=>{let l=0,r=a.length;while(l<r){const m=l+r>>1;a[m].t<t?l=m+1:r=m}return l};
let cLo=-700,cHi=1700,prev={};
function dibuja(){requestAnimationFrame(dibuja);if(!S)return;const t=ahora(),[w,h]=med(cv,X),x0=w<520?46:68,V=VER,nx=x0+(w-x0)*(on||t>.5?.42:.66),px=(w-x0)/V,xt=s=>nx+(s-t)*px;
 const c=capEn(t),cen=c?centsR(R,c.meta):0,lo=Math.min(-900,cen-1500)+0,obj=cen<300?-900:cen<900?-600:-250;cLo+=(obj-cLo)*.02;cHi=cLo+2350;const ini=!on&&t<.5;if(ini)if(prev.r!==R.nombre){let ac=0;const F=R.pak[0].n.map((q,i,L)=>{const d=(q.br||q.an||q.sl||i===L.length-1)?1.6:.6,o={t:ac,d,s:q.s,v:.8,z:i===L.length-1,r:'',kan:q.kan,an:q.an,gl:q.gl,br:q.br};ac+=d;return o});prev={r:R.nombre,W:ac,p:pronuncia(F,R,'sarangi',azar(R.nombre)).p};const L=prev.p.map(q=>q[1]);prev.lo=Math.min(...L)-120;prev.hi=Math.max(...L)+120}
 const yc=ini?s=>h-58-(s-prev.lo)/(prev.hi-prev.lo)*(h*.4-58):s=>h-46-(s-cLo)/(cHi-cLo)*(h-118);
 X.clearRect(0,0,w,h);X.font='14px "Segoe UI",sans-serif';X.textBaseline='middle';const etq=[];
 for(let s=-12;s<=26;s++){if(!R.grados.includes(grado(s)))continue;const y=yc(centsR(R,s));if(y<(ini?h*.58:64)||y>h-(ini?52:34))continue;const sa=grado(s)===0,me=!ini&&c&&c.meta===s;X.globalAlpha=me?1:sa?.6:.2;X.strokeStyle=me?'#ffc94d':'#fdf3e3';X.lineWidth=me||sa?1.5:1;X.beginPath();X.moveTo(x0,y);X.lineTo(w,y);X.stroke();;etq.push([sa||me?0:1,y,nota(s),me])}
 etq.sort((a,b)=>a[0]-b[0]);const pu0=[];for(const[k,y,n,me]of etq){if(pu0.some(z=>Math.abs(z-y)<15))continue;pu0.push(y);X.globalAlpha=k?.8:1;X.fillStyle=me?'#ffc94d':'#fdf3e3';X.fillText(n,12,y)}
 {const o=objetivo();if(o&&!ini){const a=Math.max(x0,xt(o.a)),b=Math.min(w,xt(o.b));if(b>a){X.globalAlpha=sel?.17:.08;X.fillStyle='#fdf3e3';X.fillRect(a,64,b-a,h-98)}}}
 for(let i=desde(S.pulsos,t-V);i<S.pulsos.length&&S.pulsos[i].t<t+V;i++){const p=S.pulsos[i],x=xt(p.t),K=Object.values(TALAS).find(k=>k.n===p.n);if(x<x0||ini)continue;const sam=!p.m,ta=K.tali.includes(p.m),kh=K.khali.includes(p.m);if(!sam&&p.T*px<7&&!ta&&!kh)continue;
  X.globalAlpha=sam?.9:ta||kh?.45:.16;X.strokeStyle=sam?'#ffc94d':'#fdf3e3';X.lineWidth=sam?2.5:1;X.setLineDash(kh?[3,5]:[]);X.beginPath();X.moveTo(x,64);X.lineTo(x,h-34);X.stroke();X.setLineDash([]);if(sam&&p.n*p.T*px>44){X.globalAlpha=1;X.fillStyle='#ffc94d';X.fillText('sam',x+6,72)}}
 X.lineJoin=X.lineCap='round';let fy=null;const Nn=S.I.notas,traz=fut=>{X.beginPath();for(let i=Math.max(0,desde(Nn,t-V)-1);i<Nn.length&&Nn[i].t<t+V*.6;i++){const n=Nn[i],a=Math.max(n.t,fut?t:t-V),b=fut?n.t+n.d:Math.min(n.t+n.d,t);if(b<=a)continue;let pr=true;const pt=(q,ce)=>{const x=xt(q),y=yc(ce);if(x<x0)return;pr?X.moveTo(x,y):X.lineTo(x,y);pr=false};pt(a,alt(n,a-n.t));for(const[u,ce]of n.p){const q=n.t+u;if(q>a&&q<b)pt(q,ce)}pt(b,alt(n,b-n.t));if(t>=n.t&&t<n.t+n.d)fy=yc(alt(n,t-n.t))}X.stroke()};
 X.strokeStyle='#fdf3e3';X.globalAlpha=.6;X.lineWidth=2.5;if(!ini)traz(true);X.strokeStyle='#ffc94d';X.globalAlpha=1;X.lineWidth=4;traz(false);if(!ini){nombres(t,V,xt,yc,x0,w,h);X.globalAlpha=.8;X.strokeStyle='#fdf3e3';X.lineWidth=1.5;X.beginPath();X.moveTo(nx,64);X.lineTo(nx,h-34);X.stroke();X.globalAlpha=1}
 if(fy!=null){X.fillStyle='#fdf3e3';X.beginPath();X.arc(nx,fy,6+Math.min(9,nivel*55),0,7);X.fill()}
 // antes de empezar: la frase firma del raga, tal como se pronuncia
 if(ini){X.strokeStyle='#ffc94d';X.lineWidth=4;X.beginPath();prev.p.forEach(([u,ce],i)=>{const x=x0+20+u/prev.W*(w-x0-40),y=yc(ce);i?X.lineTo(x,y):X.moveTo(x,y)});X.stroke()}
 // rueda del tala
 let pu=null;const ip=desde(S.pulsos,t+1e-3)-1;if(ip>=0&&t<S.pulsos[ip].t+S.pulsos[ip].T*1.02&&!S.pulsos[ip].fin)pu=S.pulsos[ip];
 if(pu){const cx=w-52,cy=h/2+6,K=Object.values(TALAS).find(k=>k.n===pu.n);X.globalAlpha=.94;X.fillStyle=R.bg;X.beginPath();X.arc(cx,cy,46,0,7);X.fill();for(let i=0;i<pu.n;i++){const a=i/pu.n*2*Math.PI-Math.PI/2,ac=i===pu.m,x=cx+Math.cos(a)*32,y=cy+Math.sin(a)*32;X.globalAlpha=ac?1:.6;X.fillStyle=X.strokeStyle=ac?'#ffc94d':'#fdf3e3';X.lineWidth=1.5;X.beginPath();X.arc(x,y,ac?6.5:i===0||K.tali.includes(i)?4:2.2,0,7);K.khali.includes(i)&&!ac?X.stroke():X.fill()}X.globalAlpha=1;X.textAlign='center';X.fillStyle='#fdf3e3';X.fillText(pu.m+1,cx,cy);X.textAlign='left'}
 if($('resp').checked){const f=(performance.now()/1e4)%1,k=.5-.5*Math.cos(2*Math.PI*f),cx=x0+46,cy=h/2+6;X.globalAlpha=.9;X.fillStyle=R.bg;X.beginPath();X.arc(cx,cy+10,54,0,7);X.fill();X.globalAlpha=.85;X.strokeStyle='#fdf3e3';X.lineWidth=2;X.beginPath();X.arc(cx,cy,12+20*k,0,7);X.stroke();X.globalAlpha=1;X.textAlign='center';X.fillStyle='#fdf3e3';X.fillText(f<.5?'inspira':'espira',cx,cy+48);X.textAlign='left'}
 X.globalAlpha=1;$('port').hidden=!ini;$('leyenda').hidden=ini;const p=parteEn(t);if($('ptN').textContent!==p.nombre){$('ptN').textContent=p.nombre;$('ptT').textContent=p.texto+(p.tala?` Ciclo: ${p.tala}.`:'')}
 sigueTaller(t,ini);const mt=c&&!['silencio','tanpura'].includes(p.id)?`Alrededor de ${bonita(c.meta)}`:'';if($('metaN').textContent!==mt)$('metaN').textContent=mt;
 const g=ini?[`Así se reconoce ${R.nombre}: ${R.pak[0].n.map(q=>nota(q.s)).join(' ')}`,'']:guia(t),gk=g.join('|');if(gk!==gAnt){gAnt=gk;$('gu').textContent=g[0];if(g[0]&&g[1]){const s=document.createElement('small');s.textContent=g[1];$('gu').append(s)}}
 $('tA').textContent=mmss(t);dibRio(t)}
function dibRio(t){const[w,h]=med(rio,Y),x=s=>s/S.dur*w;if(!rioCache){const n=Math.floor(w/3),d=Array.from({length:n},()=>[0,99,-99]);for(const q of S.notas){const b=d[Math.min(n-1,Math.floor(q.t/S.dur*n))];b[0]++;b[1]=Math.min(b[1],q.s);b[2]=Math.max(b[2],q.s)}rioCache=d}
 Y.clearRect(0,0,w,h);const mx=Math.sqrt(Math.max(...rioCache.map(b=>b[0])));rioCache.forEach((b,i)=>{if(!b[0])return;const y=s=>h-8-(s+12)/36*(h-30);const ta=y(b[2]),ba=y(b[1])+2;Y.globalAlpha=.3+.7*Math.sqrt(b[0])/mx;Y.fillStyle=i*3<x(t)?'#ffc94d':'#fdf3e3';Y.fillRect(i*3,ta,2,Math.max(3,ba-ta))});
 {const o=objetivo();if(o){Y.globalAlpha=.22;Y.fillStyle='#fdf3e3';Y.fillRect(x(o.a),14,Math.max(3,x(o.b-o.a)),h-14)}Y.globalAlpha=1;Y.fillStyle='#ffc94d';for(const i of ses.fijas||[])if(S.partes[i])Y.fillRect(x(S.partes[i].t)+1,h-3,x(finParte(S,i)-S.partes[i].t)-2,3)}
 Y.globalAlpha=1;Y.font='13px "Segoe UI",sans-serif';Y.textBaseline='top';let ul=-99;S.partes.forEach((p,i)=>{const a=x(p.t),sg=S.partes[i+1]?x(S.partes[i+1].t):w;Y.fillStyle='#fdf3e3';Y.globalAlpha=.4;Y.fillRect(a,0,1,h);Y.globalAlpha=1;const tw=Y.measureText(p.nombre).width;if(a>=ul&&a+tw+5<Math.max(sg,p.id==='silencio'?0:sg)){Y.fillText(p.nombre,a+5,0);ul=a+tw+8}});
 for(const g of ses.gestos){Y.fillStyle='#ffc94d';Y.beginPath();Y.arc(x(g.t),h-4,3.5,0,7);Y.fill()}Y.fillStyle='#fdf3e3';Y.fillRect(x(t)-1,14,2.5,h-14);
 rio.setAttribute('aria-valuenow',Math.round(t));rio.setAttribute('aria-valuetext',mmss(t)+', '+parteEn(t).nombre)}
rio.onclick=e=>ir((e.clientX-rio.getBoundingClientRect().left)/rio.clientWidth*S.dur);rio.onkeydown=e=>{const d={ArrowRight:15,ArrowLeft:-15,PageUp:120,PageDown:-120}[e.key];if(d||/^(Home|End)$/.test(e.key)){e.preventDefault();ir(d?ahora()+d:e.key==='Home'?0:S.dur-1)}};
{const u=leer('ultima',null),pide=new URLSearchParams(location.search).get('raga'),vale=valida(u)&&u.v===VERSION&&(u.suya||u.gestos.length);
 if(pide&&Object.hasOwn(RAGAS,pide)){if(vale)hist.push({s:JSON.stringify(limpia(u)),pos:0});suya=true;pieza(pide,'khayal',10);history.replaceState(null,'',location.pathname);decir(`Pieza nueva en ${pide}. Sigue las reglas del raga y no copia ninguna grabación.${vale?' Con «Deshacer» vuelves a tu última pieza.':''}`)}
 else if(vale){suya=true;poner(limpia(u),null,null,0);decir('He recuperado tu última pieza.')}else pieza(sug.nombre,'contemplativa',30)}
requestAnimationFrame(dibuja);window.nada={get e(){return{on,pos:ahora(),nivel,ses,S,AU,listo,nodo:!!nodo,AC}},ir,valida,tocar};
