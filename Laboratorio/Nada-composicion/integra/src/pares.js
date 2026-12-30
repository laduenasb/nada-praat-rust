/* Mismas notas, otro raga. Fragmentos nuevos de dos ragas con las mismas notas, para aprender a distinguirlos.
   Los dos llevan el mismo Sa, la misma tanpura y el mismo instrumento: solo cambia la melodía. */
const PARES=[
 {a:'Bhoopali',b:'Deshkar',sa:138.6,tan:7,da:'descansa en Ga y se mueve sobre todo por abajo.',db:'insiste en Dha, descansa en Pa y se mueve más arriba.'},
 {a:'Marwa',b:'Puriya',sa:130.8,tan:11,da:'insiste en re y en Dha, y hace esperar a Sa.',db:'descansa en Ga y en Ni, a menudo en lo grave.'},
 {a:'Todi',b:'Multani',sa:138.6,tan:7,da:'da peso a re y a dha, y sube pasando por ellas.',db:'se salta re y dha al subir, y descansa en Pa.'}];
/* frases seguidas de una pieza nueva, con algún giro propio del raga y ninguno del otro; los silencios largos se acortan */
function trozoPar(raga,rival,semilla,ins='bansuri'){
 const G=x=>'SrRgGMmPdDnN'.indexOf(x.replace(/[.^]/g,'')),giros=r=>RAGAS[r].aud.firma.split('|').map(x=>x.split(' ').map(G)),mios=giros(raga),suyos=giros(rival);
 const S=componer(nuevaSesion(raga,'khayal',20,semilla,ins)),I=interpretar(S,ins),A=azar('par'+semilla+raga),ini=S.partes.find(p=>p.id==='bada').t,fin=S.partes.find(p=>p.id==='drut').t;
 const F=new Map();for(const n of S.notas)if(n.t>=ini&&n.t<fin){if(!F.has(n.f))F.set(n.f,[]);F.get(n.f).push(n)}
 const L=[...F.values()].filter(f=>!f.some(n=>n.rap)),tiene=(f,g)=>{const q=[];for(const n of f){const k=grado(n.s);if(q[q.length-1]!==k)q.push(k)}return g.some(x=>q.some((_,i)=>x.every((y,j)=>q[i+j]===y)))},I2=new Map();
 for(const n of I.notas){if(!I2.has(n.f))I2.set(n.f,[]);I2.get(n.f).push(n)}
 const salida=Math.floor(A()*L.length);
 for(let v=0;v<L.length;v++){const i=(salida+v)%L.length,g=[];let t=1.8,propio=0;
  for(let j=i;j<L.length&&g.length<5;j++){const f=L[j],m=I2.get(f[0].f);if(!m||tiene(f,suyos))break;const z=m[m.length-1],d=z.t+Math.max(z.d,z.p[z.p.length-1][0])-m[0].t;if(t+d>17)break;
   g.push({f,m,en:t});propio+=tiene(f,mios);t+=d+.9;if(t>10.5&&propio&&g.length>1)break}
  if(!propio||g.length<2||t<9.5)continue;
  const dur=t+1.6,mueve=(l,a)=>(l||[]).filter(x=>x.t>=a&&x.t<a+dur).map(x=>({...x,t:x.t-a})),notas=g.flatMap(({f,m,en})=>f.map(n=>({t:n.t-f[0].t+en,d:n.d,s:n.s,z:n.z})));
  return{raga,dur,notas,I:{dur,ins,notas:g.flatMap(({m,en})=>m.map(n=>({...n,t:n.t-m[0].t+en}))),tan:mueve(I.tan,20),cama:[],perc:[],aire:[],sombra:[]}}}
 return null}
function ajustesPar(P,ins='bansuri'){const o=ajustes(P.a,ins);return{...o,sa:P.sa,tan:Math.pow(2,CEN[P.tan]/1200)}}
/* ---------- pantalla ---------- */
function pantallaPares(){
 let P=PARES[0],caso=null,nodoP=null,Wk=[],turnoP=0,suena=null,t0=0,CX=null; // contexto propio: el de la pieza lo crea arrancar()
 const cla=()=>P.a+'-'+P.b,cu=()=>leer('pares',{}),dice=t=>{$('oT').textContent=t};
 const calla=()=>{if(nodoP){nodoP.onended=null;try{nodoP.stop()}catch(e){}nodoP=null}suena=null},corta=()=>{turnoP++;Wk.forEach(w=>w.terminate());Wk=[];calla()};
 const bancoP=()=>{const o=ajustesPar(P),k='par'+Sinte.clave(o);if(!bancos.has(k)){const u=URL.createObjectURL(new Blob([fuente()+';onmessage=e=>postMessage(Sinte.banco(e.data.sr,e.data.o,e.data.k))'],{type:'text/javascript'}));const p=Promise.all([0,1,2].map(k=>new Promise((si,no)=>{const w=new Worker(u);w.onmessage=e=>{w.terminate();si(e.data)};w.onerror=no;w.postMessage({sr:SR,o,k})}))).then(L=>{URL.revokeObjectURL(u);return Sinte.une(L)});bancos.set(k,p);p.catch(()=>bancos.delete(k));if(bancos.size>3)bancos.delete(bancos.keys().next().value)}return bancos.get(k)};
 async function rinde(x){const b=await bancoP(),u=URL.createObjectURL(new Blob([fuente()+';onmessage=e=>{const m=e.data,s=new Sinte(m.sr,m.o,m.b);s.mez={...m.mz};s.act={...m.mz};s.cargar(m.I);s.ir(0);const L=new Float32Array(m.n),R=new Float32Array(m.n);s.render(L,R,m.n);postMessage([L,R],[L.buffer,R.buffer])}'],{type:'text/javascript'}));
  return new Promise((si,no)=>{const w=new Worker(u);Wk.push(w);w.onerror=()=>no(Error('sonido'));w.onmessage=e=>{w.terminate();Wk=Wk.filter(q=>q!==w);URL.revokeObjectURL(u);si(e.data)};w.postMessage({sr:SR,o:ajustesPar(P),b,I:x.I,n:Math.round(x.dur*SR),mz:{melodia:.85,tanpura:.7,tabla:0,simpaticas:.4,brillo:.5,sala:.5,electronica:0}})})}
 async function pon(x,ve){corta();const yo=turnoP;if(on)await tocar(false);dice('Preparando el fragmento…');
  try{if(!CX)CX=new (window.AudioContext||window.webkitAudioContext)({latencyHint:'playback',sampleRate:SR});await CX.resume();if(!x.pcm)x.pcm=await rinde(x)}catch(e){if(yo===turnoP)dice('No se pudo preparar el sonido. Prueba otra vez.');return false}
  if(yo!==turnoP)return false;const n=x.pcm[0].length,B=CX.createBuffer(2,n,SR);x.pcm.forEach((d,c)=>{const q=B.getChannelData(c);for(let i=0;i<n;i++)q[i]=d[i]*Math.min(1,(n-i)/(SR*.8),i/(SR*.05))});
  nodoP=CX.createBufferSource();nodoP.buffer=B;nodoP.connect(CX.destination);nodoP.onended=()=>{suena=null;pintaC(x,ve())};nodoP.start();t0=CX.currentTime;suena=x;dice('');const bucle=()=>{if(suena!==x)return;pintaC(x,ve());requestAnimationFrame(bucle)};bucle();return true}
 function pintaC(x,ve){const c=$('oC'),[w,h]=med(c,c.getContext('2d')),X=c.getContext('2d');X.clearRect(0,0,w,h);const t=suena===x?CX.currentTime-t0:x.dur;
  X.fillStyle='#4a2f2a';X.font='15px "Segoe UI",sans-serif';if(!ve){X.fillText('La melodía se dibuja cuando respondes.',12,24);X.fillRect(0,h-4,w*Math.min(1,t/x.dur),4);return}
  let lo=99,hi=-99;for(const n of x.I.notas)for(const q of n.p){lo=Math.min(lo,q[1]/100);hi=Math.max(hi,q[1]/100)}lo-=.8;hi+=.8;const y=s=>h-12-(s-lo)/(hi-lo)*(h-24),px=q=>58+q/x.dur*(w-66),R=RAGAS[x.raga];
  X.textBaseline='middle';for(let s=Math.ceil(lo);s<=hi;s++)if(R.grados.includes(grado(s))){const r=R.nyasG.includes(grado(s));X.globalAlpha=r?1:.55;X.fillStyle=r?'#8a2f12':'#2c1a16';X.fillText(nota(s),8,y(s));X.globalAlpha=r?.6:.18;X.fillRect(54,y(s)-(r?1:.5),w-54,r?2:1)}X.globalAlpha=1;
  X.lineWidth=3;X.lineJoin='round';X.strokeStyle='#5a1d3c';let f=null;X.beginPath();for(const n of x.I.notas)for(const[a,q]of n.p){if(n.t+a>t&&!(caso&&caso.dicho))break;const X1=px(n.t+a),Y1=y(q/100);if(n.f!==f){X.moveTo(X1,Y1);f=n.f}else X.lineTo(X1,Y1)}X.stroke();
  if(suena===x){X.fillStyle='#2c1a16';X.fillRect(px(t),0,2,h)}}
 const semilla=()=>Math.random().toString(36).slice(2,9),otro=r=>r===P.a?P.b:P.a,texto=r=>r+' '+(r===P.a?P.da:P.db);
 function cuenta(){const u=cu()[cla()];$('oN').textContent=!u||!u.n?'Todavía no has respondido en esta pareja.':`Llevas ${u.ok} de ${u.n}. Al azar se acierta la mitad.`+(u.n>=20?'':' Con 20 respuestas ya se puede sacar una conclusión.')}
 function pinta(){document.querySelectorAll('#oP button').forEach((b,i)=>b.setAttribute('aria-pressed',PARES[i]===P));for(const[k,r]of[['A',P.a],['B',P.b]]){$('oE'+k).textContent='Escuchar '+r;$('oD'+k).textContent=texto(r);$('oR'+k).textContent=r;$('oR'+k).disabled=!caso||caso.dicho}$('oOtra').disabled=!caso;$('oQ').textContent=caso&&!caso.dicho?'Saltar y poner otro':'Poner un fragmento';cuenta()}
 const limpiaC=()=>{const c=$('oC'),X=c.getContext('2d');med(c,X);X.clearRect(0,0,c.width,c.height)};
 PARES.forEach(q=>{const b=document.createElement('button');b.textContent=q.a+' y '+q.b;b.onclick=()=>{corta();P=q;caso=null;dice('');$('oV').textContent='';limpiaC();pinta()};$('oP').append(b)});
 for(const[k,r]of[['A',()=>P.a],['B',()=>P.b]]){
  $('oE'+k).onclick=async()=>{caso=null;$('oV').textContent='';pinta();const x=trozoPar(r(),otro(r()),semilla());$('oC').setAttribute('aria-label','Melodía de '+r());await pon(x,()=>true)};
  $('oR'+k).onclick=()=>{if(!caso||caso.dicho)return;const bien=r()===caso.x.raga,t=cu(),u=t[cla()]||{ok:0,n:0};u.n++;if(bien)u.ok++;t[cla()]=u;guardar('pares',t);caso.dicho=true;caso.ve=true;$('oV').textContent=(bien?'Sí, era ':'Era ')+texto(caso.x.raga).replace(' ',': ')+' Las rayas gruesas son sus notas de reposo.';$('oC').setAttribute('aria-label','Melodía de '+caso.x.raga);pinta();pintaC(caso.x,true);$('oQ').focus()}}
 $('oQ').onclick=async()=>{const r=Math.random()<.5?P.a:P.b;caso={x:trozoPar(r,otro(r),semilla()),dicho:false,ve:false};const c=caso;$('oV').textContent='¿Cuál es? Fíjate en la nota donde la melodía se queda.';$('oC').setAttribute('aria-label','Melodía oculta hasta que respondas');pinta();await pon(c.x,()=>c.ve)};
 $('oOtra').onclick=()=>{const c=caso;if(c)pon(c.x,()=>c.ve)};
 $('bOido').onclick=async()=>{const e=PARES.find(q=>[q.a,q.b].includes(ses.raga));if(e&&e!==P&&!caso)P=e;$('dOido').showModal();limpiaC();pinta();if(on)await tocar(false)};
 $('dOido').onclick=e=>{if(e.target===$('dOido')||e.target.className==='c')$('dOido').close()};$('dOido').addEventListener('close',()=>{corta();caso=null;$('oV').textContent='';dice('')});
 window.nada.pares={get caso(){return caso},get suena(){return!!suena}}}
