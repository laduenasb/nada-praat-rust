/* Nāda · edición. Cambia una parte o una frase de una pieza y deja igual el resto.
   No compone por su cuenta: pide a componer() otra pieza entera con otra semilla y trasplanta de ella solo la ventana elegida.
   La receta guarda cada decisión en ses.cambios, así que todo sigue siendo reproducible:
     {op:'parte',i,sem,ges,reg}        i = número de la parte
     {op:'frase',t,sem,ges,reg,j}      t = inicio de la frase cambiada; j = qué trozo de la otra pieza la sustituye
   ges = -2..2 (calma o viveza, con los gestos que componer() ya entiende) · reg = -1, 0, 1 (grave o agudo: cambia las notas-meta).
   Sin ses.cambios el resultado es componer() + interpretar(), sin tocar nada: las recetas antiguas suenan igual. */
const EPS=1e-6,CON_TALA=['vilambit','bada','madhya','drut','chautal'],QUIETAS=['tanpura','silencio'];
const enV=(t,a,b)=>t>=a-EPS&&t<b-EPS;
const finParte=(S,i)=>S.partes[i+1]?S.partes[i+1].t:S.dur,iParte=(S,t)=>{let r=0;S.partes.forEach((p,i)=>{if(p.t<=t+EPS)r=i});return r};
/* frases de la partitura: notas seguidas con el mismo número */
const grupos=N=>{const G=[];for(const n of N){const u=G[G.length-1];if(u&&u[0].f===n.f)u.push(n);else G.push([n])}return G};
/* otra pieza del mismo raga, forma y duración. El registro se pide cambiando las notas-meta por otras del mismo raga */
function ragaCon(R,reg){if(!reg)return R;const vale=reg<0?m=>m<=5:m=>m>=7,en=L=>{const v=L.filter(vale);if(!v.length)return L;let k=0,u=null;return L.map(m=>{let x=vale(m)?m:v[k++%v.length];if(x===u&&v.length>1)x=v[k++%v.length];return u=x})};return{...R,metas:en(R.metas),vuelta:reg<0?R.vuelta:en(R.vuelta)}}
const _otras=new Map();
function otraPieza(ses,c){const k=[ses.v,ses.raga,ses.forma,ses.inst,ses.min,c.sem,c.ges||0,c.reg||0].join('|');if(_otras.has(k))return _otras.get(k);
 const s={app:'nada',v:ses.v,raga:ses.raga,forma:ses.forma,inst:ses.inst,min:ses.min,semilla:c.sem,gestos:Array.from({length:Math.abs(c.ges||0)},()=>({t:0,tipo:c.ges<0?'calma':'fuego'}))};
 const S=componer(s,ragaCon(ragasDe(ses)[ses.raga],c.reg||0));_otras.set(k,S);if(_otras.size>40)_otras.delete(_otras.keys().next().value);return S}
/* trozos que se pueden cambiar sueltos. Sin tala, una frase con el silencio que la sigue. Con tala, lo que va de una llegada al sam a la siguiente */
function trozos(S){const o=[],G=grupos(S.notas);S.partes.forEach((p,i)=>{if(QUIETAS.includes(p.id))return;const a=p.t,b=finParte(S,i);
  if(CON_TALA.includes(p.id)){const s=S.sams.filter(t=>enV(t,a,b)),ini=S.pulsos.filter(q=>q.m===0&&enV(q.t,a,b)).map(q=>q.t);if(!s.length)return;o.push({a,b:s[0],i,fijo:'entrada'});
   for(let k=1;k<s.length;k++)o.push({a:s[k-1],b:s[k],i,tala:true,cortes:ini.filter(t=>t>=s[k-1]-EPS&&t<=s[k]+EPS)});if(b-s[s.length-1]>EPS)o.push({a:s[s.length-1],b,i,fijo:'final'})}
  else{const g=G.filter(f=>enV(f[0].t,a,b));g.forEach((f,k)=>o.push({a:f[0].t,b:g[k+1]?g[k+1][0].t:b,i,fijo:f[0].r==='mohra'?'mohra':f[0].r==='cierre'?'cierre':undefined}))}});return o}
/* función de tiempo a trozos rectos; fuera de los extremos sigue con la última pendiente */
const mapa=(x,y)=>t=>{let k=1;while(k<x.length-1&&t>x[k])k++;return y[k-1]+(t-x[k-1])*(y[k]-y[k-1])/(x[k]-x[k-1])};
/* sustituye la ventana [a,b) de S por la ventana de O que empieza en x[0] y acaba en x[último] */
function trasplanta(S,O,x,y,todo){const f=mapa(x,y),a=y[0],b=y[y.length-1],a1=x[0],b1=x[x.length-1],k0=(b-a)/(b1-a1),f0=1+S.notas.reduce((m,n)=>Math.max(m,n.f),0);
 const fuera=new Set(grupos(S.notas).filter(g=>enV(g[0].t,a,b)).map(g=>g[0].f)),dentro=new Set(grupos(O.notas).filter(g=>enV(g[0].t,a1,b1)).map(g=>g[0].f)),ids=new Map([...dentro].map((q,i)=>[q,f0+i]));
 const nn=O.notas.filter(n=>dentro.has(n.f)).map(n=>{const t=f(n.t);return{...n,t,d:f(n.t+n.d)-t,f:ids.get(n.f),pu:n.pu?n.pu*k0:n.pu}});if(!nn.length)return null;
 const ant=S.notas.filter(n=>!fuera.has(n.f)&&n.t<nn[0].t),pos=S.notas.filter(n=>!fuera.has(n.f)&&n.t>=nn[0].t),u=ant[ant.length-1],s=pos[0],z=nn[nn.length-1];
 if(u&&u.t+u.d>nn[0].t+.01)return null;if(s&&s.t<z.t+.3)return null;if(s&&z.t+z.d>s.t-.05){const d=s.t-.05-z.t;if(d<Math.min(.6,z.d*.6))return null;z.d=d}
 const cam=(L,m)=>[...L.filter(e=>!enV(e.t,a,b)),...m].sort((p,q)=>p.t-q.t),mov=L=>L.filter(e=>enV(e.t,a1,b1)).map(e=>({...e,t:f(e.t)}));
 const T={...S,notas:[...ant,...nn,...pos],perc:cam(S.perc,mov(O.perc)),tihais:[...S.tihais.filter(h=>!enV(h.rep[0],a,b)),...O.tihais.filter(h=>enV(h.rep[0],a1,b1)).map(h=>({...h,rep:h.rep.map(f),sam:f(h.sam),u:f(h.rep[0]+h.u)-f(h.rep[0])}))].sort((p,q)=>p.sam-q.sam)};
 if(todo){T.cama=cam(S.cama,mov(O.cama));T.caps=cam(S.caps,mov(O.caps));T.pulsos=cam(S.pulsos,mov(O.pulsos).map(p=>({...p,T:p.T*k0})));T.sams=[...S.sams.filter(t=>!enV(t,a,b)),...O.sams.filter(t=>enV(t,a1,b1)).map(f)].sort((p,q)=>p-q)}
 T.nuevo={a,b,f:new Set(ids.values()),quita:fuera};return T}
/* aplica un cambio a una partitura. Devuelve null si ya no encaja */
function aplica(S,c){const O=otraPieza(S.ses,c);
 if(c.op==='parte'){if(!S.partes[c.i]||!O.partes[c.i])return null;return trasplanta(S,O,[O.partes[c.i].t,finParte(O,c.i)],[S.partes[c.i].t,finParte(S,c.i)],true)}
 const u=trozos(S).find(q=>Math.abs(q.a-c.t)<.002),v=trozos(O)[c.j];if(!u||!v||u.fijo||v.fijo||v.i!==u.i)return null;
 if(u.tala)return u.cortes.length===v.cortes.length?trasplanta(S,O,v.cortes,u.cortes,false):null;return trasplanta(S,O,[v.a,v.b],[u.a,u.b],false)}
/* la interpretación también se trasplanta: solo se pronuncia de nuevo la ventana. Fuera de ella no cambia ni una milésima */
function pronunciaVentana(S,I,ins){const{a,b,f,quita}=S.nuevo,G=grupos(S.notas),k0=G.findIndex(g=>f.has(g[0].f)),k1=G.length-1-[...G].reverse().findIndex(g=>f.has(g[0].f));
 const J=interpretar({...S,notas:G.slice(Math.max(0,k0-1),k1+2).flat(),perc:S.perc.filter(e=>enV(e.t,a,b)).map(e=>({...e,o:e.t})),tan:[]},ins),su=e=>enV(e.o??e.t,a,b),ai=e=>enV(e.t+e.d+.031,a,b),or=(p,q)=>p.t-q.t;
 return{...I,cama:S.cama,notas:[...I.notas.filter(n=>!quita.has(n.f)),...J.notas.filter(n=>f.has(n.f))].sort(or),sombra:[...I.sombra.filter(n=>!quita.has(n.f)),...J.sombra.filter(n=>f.has(n.f))].sort(or),
  perc:[...I.perc.filter(e=>!su(e)),...J.perc.filter(su)].sort(or),aire:[...I.aire.filter(e=>!ai(e)),...J.aire.filter(ai)].sort(or)}}
/* receta -> partitura con su interpretación (S.I). `fallos` cuenta los cambios que ya no encajan */
let _base={k:'',S:null,I:null};
function obra(ses){const L=ses.cambios||[],k=JSON.stringify([ses.v,ses.raga,ses.forma,ses.inst,ses.min,ses.semilla,ses.gestos]);
 if(!L.length){const S=componer(ses);S.I=interpretar(S,ses.inst);S.fallos=0;return S}
 if(_base.k!==k){const S=componer(ses);_base={k,S,I:interpretar({...S,perc:S.perc.map(e=>({...e,o:e.t}))},ses.inst)}}
 let S={..._base.S,ses},I=_base.I,fallos=0;for(const c of L){let T=null;try{T=aplica(S,c)}catch(e){}if(!T){fallos++;continue}I=pronunciaVentana(T,I,ses.inst);S=T}
 delete S.nuevo;S.I=I;S.fallos=fallos;return S}
/* qué hay en una ventana: cuántas notas y a qué altura media */
function mira(S,a,b){const N=S.notas.filter(n=>enV(n.t,a,b)),w=N.reduce((x,n)=>x+n.d,0)||1;return{n:N.length,alto:N.reduce((x,n)=>x+n.s*n.d,0)/w,k:N.map(n=>n.s).join(' '),ini:N[0]&&N[0].s,fin:N.length?N[N.length-1].s:null,z:Math.max(-99,...N.map(n=>n.s))}}
const PIDE={otra:{},calma:{ges:-2},viva:{ges:2},grave:{reg:-1},aguda:{reg:1}};
/* ¿el resultado cumple lo pedido? Menos del 15 % de notas o de un semitono y medio de diferencia no se anuncia como cambio */
const cumple=(p,x,y)=>p==='calma'?y.n<=x.n*.85:p==='viva'?y.n>=Math.max(x.n+1,x.n*1.15):p==='grave'?y.alto<=x.alto-1.5:p==='aguda'?y.alto>=x.alto+1.5:y.k!==x.k;
const errores=A=>A.pruebas.filter(p=>!p.ok&&p.tipo==='error').length;
/* busca un cambio que cumpla lo pedido y las reglas del raga. que={op:'parte',i} o {op:'frase',t}. semillas: función que da semillas nuevas */
function busca(S,que,pide='otra',semillas=()=>Math.random().toString(36).slice(2,8),intentos=que.op==='parte'?14:10){
 const u=que.op==='parte'?{a:S.partes[que.i].t,b:finParte(S,que.i),i:que.i}:trozos(S).find(q=>Math.abs(q.a-que.t)<.002);if(!u||u.fijo||QUIETAS.includes(S.partes[u.i].id))return null;
 const x=mira(S,u.a,u.b),prev=[...S.notas].reverse().find(n=>n.t<u.a-EPS),L=[],libre=!CON_TALA.includes(S.partes[u.i].id)&&!['pulso','jor','jhala'].includes(S.partes[u.i].id);
 const pon=(c,O,a,b,cor)=>{const y=mira(O,a,b);if(!y.n||!cumple(pide,x,y))return;const r=Math.abs(Math.log((u.b-u.a)/(b-a))),salto=prev&&y.ini!=null?Math.max(0,Math.abs(y.ini-prev.s)-4):0;if(r>(que.op==='parte'?.12:libre?.25:.17))return;
  const ej=pide==='calma'||pide==='viva'?Math.abs(Math.log(Math.max(1,y.n)/Math.max(1,x.n))+(pide==='calma'?.45:-.45))*2:pide==='grave'||pide==='aguda'?Math.abs(Math.abs(y.alto-x.alto)-4)*.35:Math.abs(y.alto-x.alto)*.3+Math.abs(Math.log(Math.max(1,y.n)/Math.max(1,x.n)));
  L.push({c,y,p:r*8+salto*.5+ej+(que.op==='frase'&&!['grave','aguda'].includes(pide)&&y.fin!==x.fin?1.5:0)})};
 const e0=errores(auditar(S));
 for(let ronda=0;ronda<3;ronda++){L.length=0;for(let k=0;k<intentos;k++){const c={...que,sem:semillas(),...PIDE[pide]},O=otraPieza(S.ses,c);
  if(que.op==='parte')pon(c,O,O.partes[u.i].t,finParte(O,u.i));else trozos(O).forEach((v,j)=>{if(v.i!==u.i||v.fijo||!!v.tala!==!!u.tala||v.tala&&v.cortes.length!==u.cortes.length)return;const xa=(v.a-O.partes[v.i].t)/(finParte(O,v.i)-O.partes[v.i].t),xu=(u.a-S.partes[u.i].t)/(finParte(S,u.i)-S.partes[u.i].t);if(Math.abs(xa-xu)>.3)return;pon({...c,j},O,v.a,v.b)})}
 L.sort((p,q)=>p.p-q.p);for(const q of L.slice(0,16)){let T=null;try{T=aplica(S,q.c)}catch(e){}if(!T)continue;const y=mira(T,u.a,u.b);if(cumple(pide,x,y)&&errores(auditar(T))<=e0)return{c:q.c,antes:x,despues:y,a:u.a,b:u.b}}}return null}
/* añade un cambio a la receta sin modificar la anterior. Rehacer una parte entera vuelve inútiles los cambios anteriores de esa parte */
function conCambio(ses,S,c){let L=ses.cambios||[];if(c.op==='parte'){const a=S.partes[c.i].t,b=finParte(S,c.i);L=L.filter(q=>q.op==='parte'?q.i!==c.i:!enV(q.t,a,b))}return{...ses,cambios:[...L,c]}}
const validaCambio=c=>c&&/^[\w-]{1,24}$/.test(c.sem)&&[undefined,-2,-1,0,1,2].includes(c.ges)&&[undefined,-1,0,1].includes(c.reg)&&(c.op==='parte'?Number.isInteger(c.i)&&c.i>=0&&c.i<20:c.op==='frase'&&Number.isFinite(c.t)&&Number.isInteger(c.j)&&c.j>=0);
/* MIDI: copia en la que ninguna frase pisa a la siguiente */
function sinPisar(S){const N=S.I.notas.map((n,i,L)=>{const s=L[i+1];if(!s||n.t+Math.max(n.d,n.p[n.p.length-1][0])<=s.t-.005)return n;const d=Math.max(.02,s.t-.006-n.t),p=n.p.filter(q=>q[0]<d);return{...n,d,p:[...p,[d,(p[p.length-1]||n.p[0])[1]]]}});return{...S,I:{...S.I,notas:N}}}
/* qué está pasando, en una frase corta */
function cuenta(S,t){const p=S.partes[iParte(S,t)],N=S.notas;if(p.id==='tanpura')return'Suena la tanpura sola. La melodía aún no ha entrado.';if(p.id==='silencio')return'La melodía ha terminado. Queda la tanpura.';
 let l=0,r=N.length;while(l<r){const m=l+r>>1;N[m].t<=t+.02?l=m+1:r=m}const n=N[l-1],s=N[l];if(!n||t>n.t+n.d+.05){if(!s||s.t<p.t)return'La melodía calla.';const g=s.t-t,ta=CON_TALA.includes(p.id);return n&&t-n.t-n.d<.6&&g<1?'Un respiro entre dos frases.':ta?'La melodía calla y habla la percusión.':'La melodía calla. Escucha lo que queda sonando.'}
 let i=l-1,j=l-1;while(N[i-1]&&N[i-1].f===n.f)i--;while(N[j+1]&&N[j+1].f===n.f)j++;const z=N[j],a=N[i],nz=nota(z.s).replace('’',' agudo').replace('‚',' grave');
 if(a.r==='tihai')return'La misma frase, tres veces seguidas. La tercera acaba en el sam.';if(n.r==='sam')return'Llega al sam, el primer tiempo del ciclo.';if(a.r==='mukhda')return'Vuelve el estribillo y busca el sam.';if(a.r==='laya')return'El estribillo, más rápido. El pulso no cambia.';
 if(a.r==='mohra')return'Una figura sobre Sa cierra este tramo.';if(a.r==='cierre')return n===z?'Descansa en '+nz+', la nota de partida.':'Última frase: vuelve a '+nz+'.';if(a.rap&&n!==z)return'Una carrera rápida de notas, un taan.';
 if(n===z)return(a.r==='llamada'?'Ha llegado: sostiene ':'Reposa en ')+nz+'.';if(a.r==='llamada')return'Sube a buscar '+nz+'.';const d=z.s-n.s;return d>1?'Sube hacia '+nz+'.':d<-1?'Baja hacia '+nz+'.':'Da vueltas cerca de '+nz+'.'}
