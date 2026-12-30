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
