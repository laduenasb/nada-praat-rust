/* Nāda · Maestros: ver, medir y tocar la melodía de una grabación. */
const $=i=>document.getElementById(i),N=Notas,SR=44100,mmss=N.mmss,co=(x,d=1)=>Number(x).toFixed(d).replace('.',',');
const api=async(r,b,m)=>{const x=await fetch('/api/'+r,b===undefined?{}:{method:'POST',body:b instanceof Blob||b instanceof Uint8Array?b:JSON.stringify(b)});if(!x.ok)throw Error(await x.text());return m==='t'?x.text():x.json()};
const di=t=>{$('aviso').textContent=t||''},falla=e=>di(e.message||String(e));
let RG=[],F=null,D=null,NT=[],med=null,sel=null,rep=false,V=15,hist=[],lista=[],inst='',ve=1;
const guardaG=(k,v)=>{try{localStorage.setItem('mae-'+k,JSON.stringify(v))}catch(e){}},leeG=(k,d)=>{try{return JSON.parse(localStorage.getItem('mae-'+k))??d}catch(e){return d}};
const TA={'':null,Tintal:[4,4,4,4],Ektal:[2,2,2,2,2,2],Jhumra:[3,4,3,4],Tilvada:[4,4,4,4],Jhaptal:[2,3,2,3],Rupak:[3,2,2],Dadra:[3,3],Keherva:[4,4],Dipchandi:[3,4,3,4],Chautal:[2,2,2,2,2,2],Dhamar:[5,2,3,4],Sultal:[2,2,2,2,2]};
/* ---- ragas ---- */
const plano=s=>s.normalize('NFD').replace(/[\u0300-\u036f]/g,'').toLowerCase().replace(/[^a-z]+/g,' ').replace(/aa/g,'a').replace(/ee/g,'i').replace(/oo/g,'u').replace(/sh/g,'s').replace(/w/g,'v').replace(/th/g,'t').replace(/dh/g,'d').replace(/bh/g,'b').replace(/kh/g,'k').trim();
const OTROS={'puriya danasri':'Puriya dhanashri',todi:'Miyan ki todi',darbari:'Darbari kanada','bilaskani todi':'Bilaskhani todi',malhar:'Miyan ki malhar',bupali:'Bhupali',rageshri:'Rageshri',bagesvari:'Bageshri',bibas:'Bibhas','lalita sohni':'Lalita sohini'};
const raga=n=>{const p=plano(n||'');return p?RG.find(r=>plano(r.n)===p)||RG.find(r=>r.n===OTROS[p]):null};
function adivina(t){const p=' '+plano(t)+' ';let m=null,l=0;for(const r of RG){const q=plano(r.n);if(q.length>l&&p.includes(' '+q+' ')){m=r.n;l=q.length}}for(const k in OTROS)if(k.length>l&&p.includes(' '+k+' ')){m=OTROS[k];l=k.length}return m}
const MUS=['Jasraj','Bhimsen Joshi','Kumar Gandharva','Mallikarjun Mansur','Kishori Amonkar','Aslam Khan','Uday Bhawalkar','Ravi Shankar','Vilayat Khan','Nikhil Banerjee','Hariprasad Chaurasia','Bismillah Khan','Zia Mohiuddin Dagar','Bahauddin Dagar','Ali Akbar Khan','Ram Narayan','Rashid Khan','Ajoy Chakrabarty','Amir Khan','Shivkumar Sharma','Asad Ali Khan','NCERT'];
const adivinaM=t=>MUS.filter(m=>plano(t).includes(plano(m))).map(m=>m==='NCERT'?'Voz (NCERT)':m).join(', ');
const grados=()=>{const r=raga(F&&F.raga);return r?.notas?[...r.notas].map(c=>N.SW.indexOf(c)):null};
const FO=[[/amanecer|madrugada/,'#7d3326','#3f1712'],[/mañana/,'#855a1f','#40290c'],[/tarde/,'#8a4526','#432012'],[/sol/,'#7a2c4c','#3b1226'],[/lluvias/,'#1f5554','#0d2b2c'],[/primavera/,'#55601f','#282e0c'],[/noche|día|anochecer/,'#40285f','#1f1232']];
const viste=()=>{const r=raga(F&&F.raga),k=r&&FO.find(q=>q[0].test(r.hora));fondo=k?k[1]:'#6e2046';document.documentElement.style.setProperty('--bg',k?k[1]:'#6e2046');document.documentElement.style.setProperty('--deep',k?k[2]:'#35102a')};
/* ---- biblioteca ---- */
function pintaBiblioteca(){
 const filtro=plano($('filtro-bib').value);
 const filas=lista.filter(q=>plano([q.raga,q.musico,q.archivo].filter(Boolean).join(' ')).includes(filtro))
  .sort((a,b)=>(a.raga||a.archivo||'').localeCompare(b.raga||b.archivo||'','es'));
 const elementos=filas.map(q=>{
  const l=document.createElement('li'), b=document.createElement('button');
  const titulo=document.createElement('b'), detalle=document.createElement('small');
  titulo.textContent=q.raga||q.archivo;
  detalle.textContent=q.existe?[q.musico||q.archivo,q.medida?'Medida disponible':'Por medir'].filter(Boolean).join(' · '):'Archivo ausente';
  b.append(titulo,detalle);b.title=detalle.textContent;b.dataset.id=q.id;
  b.setAttribute('aria-current',String(F?.id===q.id));
  b.onclick=()=>carga(q.id).catch(falla);l.append(b);return l;
 });
 $('bib').replaceChildren(...elementos);
 if(filtro)$('coleccion-estado').textContent=filas.length+' resultados';
 else{
  const corpus=lista.filter(q=>q.coleccion==='Videos de ragas');
  $('coleccion-estado').textContent=corpus.length?`${corpus.length} vídeos · ${corpus.filter(q=>q.medida).length} medidos`:'';
 }
}
async function pinta(){lista=await api('lista');pintaBiblioteca();
 if(!lista.length){F=null;D=null;traza=null;ver('vacio')}}
$('filtro-bib').oninput=pintaBiblioteca;
$('importar-ragas').onclick=async()=>{
 const boton=$('importar-ragas');boton.disabled=true;
 try{
  await escrituras;const resumen=await api('importar-ragas',null);if(!resumen)return;
  $('filtro-bib').value='';await pinta();
  if(!F){const primera=lista.find(x=>x.medida&&x.coleccion==='Videos de ragas');if(primera)await carga(primera.id)}
  $('coleccion-estado').textContent=`${resumen.carpetas} carpetas · ${resumen.videos} vídeos · ${resumen.medidas} medidos${resumen.trazas?` · ${resumen.trazas} con la curva de AUTRIM`:''}`;
 }catch(e){$('coleccion-estado').textContent=e.message}
 finally{boton.disabled=false}
};
const ver=k=>{for(const i of['vacio','mide','obra'])$(i).hidden=i!==k};
const abrir=async()=>{try{const l=await api('abrir',null);if(l.length)await llegan(l)}catch(e){falla(e)}};$('abrir').onclick=$('abrir2').onclick=abrir;
window.alSoltar=async p=>{try{const l=await api('anade',p);if(l&&l.length)await llegan(l)}catch(e){falla(e)}};
async function llegan(l){for(const id of l){const f=await api('ficha?id='+id);if(f.raga===undefined){f.raga=adivina(f.archivo||'')||'';f.musico=adivinaM(f.archivo||'');await api('ficha?id='+id,f)}}await pinta();await carga(l[0])}
let escrituras=Promise.resolve();
const guarda=()=>{const id=F.id,f=JSON.stringify(F);
 escrituras=escrituras.then(async()=>{const r=await fetch('/api/ficha?id='+id,{method:'POST',body:f});if(!r.ok)throw Error('No se pudo guardar el último cambio.')}).catch(falla);
 return escrituras};
const quien=()=>F.raga||F.archivo;let turno=0;
async function carga(id){const yo=++turno;para();turI++;listo=false;clearTimeout(corrige.t);document.activeElement?.blur();el.removeAttribute('src');el.load();if(url){URL.revokeObjectURL(url);url=null}D=null;med=null;traza=null;sel=null;rep=false;hist=[];pSel();di('');ver('mide');$('mT').textContent='Abriendo…';await escrituras;if(yo!==turno)return;const ficha=await api('ficha?id='+id);if(yo!==turno)return;F=ficha;guardaG('ult',id);viste();pintaBiblioteca();
 const q=lista.find(x=>x.id===id);if(q&&!q.medida)return mide(yo);await muestra(yo)}
async function mide(yo,sa){const id=F.id,r=raga(F.raga);ver('mide');$('mQ').hidden=true;$('mT').textContent=quien();document.title='Nāda';await api('medir?id='+id,{sa:sa||null,notas:r?r.notas:''});
 for(;;){await new Promise(r=>setTimeout(r,300));if(yo!==turno)return;const p=await api('progreso?id='+id);if(yo!==turno)return;$('mB').value=p.p;$('mP').textContent=p.p<3?'Leyendo el audio…':p.p<14?'Buscando Sa en la tanpura y en la melodía…':p.p<62?'Siguiendo la melodía…':p.p<90?'Contrastando con el segundo medidor…':'Escribiendo las notas…';
  if(p.fin){if(p.error){$('mP').textContent=p.error;$('mB').value=0;$('mQ').hidden=false;return}break}}await pinta();await muestra(yo)}
async function muestra(yo){if(yo!==turno)return;const[medida,tz]=await Promise.all([api('medida?id='+F.id),api('autrim?id='+F.id).catch(()=>null)]);if(yo!==turno)return;med=medida;traza=tz;hashLocal=null;tv=0;rehaz();ver('obra');datos();
 $('ver-video').textContent='Ver vídeo original';
 $('ver-video').hidden=!/\.mp4$/i.test(F.ruta||'');el.hidden=true;$('ver-video').setAttribute('aria-expanded','false');
 let b;try{const r=await fetch('/audio?id='+F.id);if(!r.ok)throw Error(await r.text());b=await r.blob()}catch(e){if(yo!==turno)return;di(e.message+' ');const k=document.createElement('button');k.className='lk';k.textContent='Buscarla';k.onclick=async()=>{if(await api('buscar-audio?id='+F.id,null))carga(F.id)};$('aviso').append(k);return}
 if(yo!==turno)return;if(url)URL.revokeObjectURL(url);url=URL.createObjectURL(b);el.src=url;el.playbackRate=ve;tv=0;
 identificaVideo(b,yo).catch(()=>{if(yo===turno){hashLocal='error';comparaAutrim();estudio()}});if(med.praat)di(med.praat)}
/* todo lo que depende de la medida, del Sa elegido y de las correcciones */
function rehaz(){D=N.abre(med);if(F.sa&&Math.abs(F.sa-D.sa)>.005){const k=1200*Math.log2(F.sa/D.sa);for(let i=0;i<D.n;i++){D.c0[i]-=k;D.a[i]-=k}D.sa=F.sa}N.aplica(D,F.correcciones);NT=N.saca(D);vC=null;sucio=true;tabla();afina();ritmo();comparaAutrim()}
/* ---- sonido ---- */
const el=$('video-original');el.preservesPitch=true;let url=null,AC=null,gO,gI,nodo=null,listo=false,sucio=true,tNodo=0,tv=0,tp=0,on=false;
$('ver-video').onclick=()=>{el.hidden=!el.hidden;$('ver-video').setAttribute('aria-expanded',String(!el.hidden));$('ver-video').textContent=el.hidden?'Ver vídeo original':'Ocultar vídeo'};
const dur=()=>D?D.n/100:0;
async function motor(){if(AC)return AC.resume();AC=new AudioContext({latencyHint:'playback',sampleRate:SR});gO=AC.createGain();gI=AC.createGain();gI.gain.value=0;AC.createMediaElementSource(el).connect(gO);gO.connect(AC.destination);gI.connect(AC.destination)}
const FU=Promise.all(['fisica','solista','sinte'].map(k=>fetch('/'+k+'.js').then(r=>r.text()))).then(a=>a.join('\n'));
const NODO=`class Nodo extends AudioWorkletProcessor{constructor(){super();this.on=false;this.k=0;this.g=0;this.port.onmessage=e=>{const m=e.data;if(m.t==='prep'){this.s=new Sinte(sampleRate,m.o,m.b);this.s.mez={...m.mez};this.s.act={...m.mez};this.s.cargar(m.S);this.s.ir(m.en)}else if(m.t==='S'){this.s.cargar(m.S);this.s.ir(m.en)}else if(m.t==='ir'&&this.s)this.s.ir(m.en);else if(m.t==='on')this.on=m.v}}
process(_,o){const L=o[0][0],R=o[0][1]||L;if(this.s&&(this.on||this.g>1e-4)){this.s.render(L,R,L.length);const a=this.on?1:0;for(let i=0;i<L.length;i++){this.g+=(a-this.g)*.003;L[i]*=this.g;if(R!==L)R[i]*=this.g}}if(++this.k%40===0)this.port.postMessage({p:this.s?this.s.pos/sampleRate:0,q:currentTime,on:this.on});return true}}registerProcessor('nada-m',Nodo);`;
/* el instrumento toca en hercios reales: mismo Sa y misma octava que la grabación */
function ajuste(i){let sa=D.sa,oct=0;while(sa>200){sa/=2;oct+=1200}const g=grados()||[0,2,4,5,7,9,11],pa=g.includes(7),q=x=>2**(x/12),taraf=[];for(const o of[1,2])for(const x of g)taraf.push({r:q(x)*o,g:.35/Math.sqrt(o)});
 return{oct,o:{sa,tan:pa||!g.includes(5)?1.5:4/3,taraf,arm:[2,3,4,6,8].filter(x=>pa||x%3),inst:i,oct:1,exacto:true,gan:{trazo:1,bansuri:.95,sarangi:1.9,veena:2.9}[i],sim:{trazo:0,bansuri:.1,sarangi:.6,veena:.1}[i],sombra:null,sw:[]},mez:{tanpura:.5,melodia:.9,tabla:0,electronica:0,simpaticas:.4,brillo:.5,sala:i==='trazo'?0:.35}}}
const bancos=new Map();async function banco(o){const k=[o.sa,o.tan].join();if(bancos.has(k))return bancos.get(k);const u=URL.createObjectURL(new Blob([await FU+';onmessage=e=>postMessage(Sinte.banco(e.data.sr,e.data.o,e.data.k))'],{type:'text/javascript'}));
 const p=Promise.all([0,1,2].map(j=>new Promise((si,no)=>{const w=new Worker(u);w.onmessage=e=>{w.terminate();si(e.data)};w.onerror=no;w.postMessage({sr:SR,o,k:j})}))).then(L=>Object.assign({},...L,{tan:[...L[0].t0,...L[1].t1]}));bancos.set(k,p);if(bancos.size>2)bancos.delete(bancos.keys().next().value);return p}
const part=(i,A)=>N.partitura(D,NT,{ve,oct:A.oct,tanpura:i!=='trazo'});let P0=2,turI=0;
async function prepara(){if(!inst||!D)return;const yo=++turI,i=inst;listo=false;if($('aviso').textContent!=='Afinando el instrumento…')prepara.av=[...$('aviso').childNodes];di('Afinando el instrumento…');await motor();if(!nodo){await AC.audioWorklet.addModule(URL.createObjectURL(new Blob([await FU+NODO],{type:'text/javascript'})));nodo=new AudioWorkletNode(AC,'nada-m',{numberOfInputs:0,outputChannelCount:[2]});nodo.connect(gI);nodo.port.onmessage=e=>{tNodo=e.data}}
 const A=ajuste(i),b=await banco(A.o);if(yo!==turI||!D)return;const S=part(i,A);P0=S.t0;nodo.port.postMessage({t:'prep',o:A.o,b,S,mez:A.mez,en:P0+el.currentTime/ve});sucio=false;listo=true;if($('aviso').textContent==='Afinando el instrumento…')$('aviso').replaceChildren(...prepara.av||[]);prepara.av=null;nodo.port.postMessage({t:'on',v:on});cruza()}
const cruza=()=>{if(!AC)return;const t=AC.currentTime,i=inst&&listo;for(const[g,v]of[[gO,i?0:1],[gI,i?1:0]]){g.gain.cancelScheduledValues(t);g.gain.setTargetAtTime(v,t,.012)}};
const junta=()=>{if(nodo&&listo){nodo.port.postMessage({t:'ir',en:P0+el.currentTime/ve});uJ=performance.now()}};let uJ=0;
async function toca(){if(!D||!url)return;await motor();if(tv>=dur()-.05)va(0);if(inst&&(sucio||!listo))await prepara();try{await el.play()}catch(e){return di('Este audio no se puede reproducir aquí.')}on=true;tp=performance.now();junta();if(nodo)nodo.port.postMessage({t:'on',v:true});cruza();$('play').textContent='Pausa'}
function para(){on=false;el.pause();if(nodo)nodo.port.postMessage({t:'on',v:false});$('play').textContent='Escuchar'}
function va(t){t=Math.max(0,Math.min(dur()-.02,t));el.currentTime=t;tv=t;tp=performance.now();junta()}
$('play').onclick=()=>on?para():toca().catch(falla);el.onended=()=>{para();tv=dur()};
let ultI='trazo';const ponI=async i=>{inst=i;if(i)ultI=i;document.querySelectorAll('#oir button').forEach(b=>b.setAttribute('aria-pressed',b.dataset.i===i));if(i){sucio=true;await prepara();if(on)junta()}else{turI++;listo=false;if($('aviso').textContent==='Afinando el instrumento…')di('');cruza()}};document.querySelectorAll('#oir button').forEach(b=>b.onclick=()=>ponI(b.dataset.i).catch(falla));
const ponV=v=>{ve=v;el.playbackRate=v;document.querySelectorAll('#vel button').forEach(b=>b.setAttribute('aria-pressed',+b.dataset.v===v));if(inst)ponI(inst).catch(falla)};document.querySelectorAll('#vel button').forEach(b=>b.onclick=()=>ponV(+b.dataset.v));
/* ---- dibujo ---- */
const cr=$('rio'),X=cr.getContext('2d'),cv=$('vista'),Y=cv.getContext('2d'),ct=$('tona'),Z=ct.getContext('2d');let vC=null,cen=600,FR=.4,fondo='#6e2046';
const med2=(c,x)=>{const w=c.clientWidth,h=c.clientHeight,r=Math.min(2,devicePixelRatio||1);if(c.width!==Math.round(w*r)||c.height!==Math.round(h*r)){c.width=Math.round(w*r);c.height=Math.round(h*r);if(c===cv)vC=null}x.setTransform(r,0,0,r,0,0);x.clearRect(0,0,w,h);return[w,h]};
const X0=66,desde=t=>{let l=0,r=NT.length;while(l<r){const m=l+r>>1;NT[m].t<t?l=m+1:r=m}return l};
function dibuja(){requestAnimationFrame(dibuja);if(!D||$('obra').hidden)return;const ah=performance.now();
 if(on){tv+=(ah-tp)/1000*ve;const r=el.currentTime;tv+=(r-tv)*(Math.abs(r-tv)>.25?1:.08);if(rep&&sel&&(tv>=sel[1]||tv<sel[0]-.3))va(sel[0]);if(inst&&listo&&tNodo.on&&ah-uJ>1500){const p=(tNodo.p+(AC.currentTime-tNodo.q)-P0)*ve;if(Math.abs(p-el.currentTime)>.09)junta()}}tp=ah;
 const t=tv,[w,h]=med2(cr,X),px=(w-X0)/V,cx=X0+(w-X0)*FR,xt=s=>cx+(s-t)*px,t0=t-(cx-X0)/px,tb=t+(w-cx)/px,{c,e,a,r,o}=D,G=grados();
 let s=0,k=0;for(let i=Math.max(0,Math.floor((t-V*.25)*100));i<Math.min(D.n,(t+V*.35)*100);i+=4)if(e[i]===1){s+=c[i];k++}const v=ultA&&sel&&sel[0]===ultA.a&&t>ultA.a-1&&t<sel[1]+.2?ultA.m:null;if(v!==null||k>8){const o=v??s/k;cen+=(o-cen)*(on?.02:.15)}
 const sp=Math.max(1700,h*4.4),yc=q=>h/2-(q-cen)/sp*h,lo=Math.floor((cen-sp/2)/100),hi=Math.ceil((cen+sp/2)/100);X.font='15px "Segoe UI",sans-serif';X.textBaseline='middle';X.lineCap='round';X.lineJoin='round';
 for(let q=lo;q<=hi;q++){const y=yc(q*100),g=((q%12)+12)%12,en=!G||G.includes(g);X.globalAlpha=g===0?.75:en?.3:.1;X.strokeStyle='#fdf3e3';X.lineWidth=g===0?1.6:1;X.beginPath();X.moveTo(X0,y);X.lineTo(w,y);X.stroke();if(en&&(G||[0,2,4,5,7,9,11].includes(g))){X.globalAlpha=1;X.fillStyle='#fdf3e3';X.fillText(N.nombre(q),14,y);if(q===0){X.globalAlpha=.85;X.font='11px "Segoe UI",sans-serif';X.fillText(Math.round(D.sa)+' Hz',26,y);X.font='15px "Segoe UI",sans-serif'}}}
 // tala: sam, y los demás tiempos si se sabe cuál es
 const sm=F.sams||[],K=TA[F.tala||''];for(let i=0;i<sm.length;i++){const u=sm[i],v=sm[i+1];const ra=(z,al,an,co2)=>{const x=xt(z);if(x<X0||x>w)return;X.globalAlpha=al;X.strokeStyle=co2;X.lineWidth=an;X.beginPath();X.moveTo(x,0);X.lineTo(x,h);X.stroke()};if(v>t0-20&&u<tb+20||v===undefined){ra(u,.95,3,'#ff7a66');if(v!==undefined&&K&&v-u<120){const n=K.reduce((p,q)=>p+q,0);let m=0;K.forEach((q,j)=>{if(j)ra(u+(v-u)*m/n,.8,1.2,'#ff7a66');for(let z=1;z<q;z++)ra(u+(v-u)*(m+z)/n,.28,1,'#fdf3e3');m+=q})}}}
 if(sel){const x1=Math.max(X0,xt(sel[0])),x2=Math.min(w,xt(sel[1]));if(x2>x1){X.globalAlpha=.16;X.fillStyle='#fdf3e3';X.fillRect(x1,0,x2-x1,h)}}
 X.save();X.beginPath();X.rect(X0,0,w-X0,h);X.clip();const i0=Math.max(0,Math.floor(t0*100)),i1=Math.min(D.n,Math.ceil(tb*100));
 dibujaAutrim(X,{t0,t1:tb,i0,i1,xt,yc,h,x0:X0,w});
 for(const pas of[1,0]){const p0=pas?i0:Math.max(i0,Math.floor(t*100)),p1=pas?Math.min(i1,Math.floor(t*100)+1):i1;X.strokeStyle=X.fillStyle=pas?'#ffc94d':'#fdf3e3';X.globalAlpha=1;X.lineWidth=3;X.beginPath();let d=false;for(let i=p0;i<p1;i++){if(e[i]!==1){d=false;continue}const x=xt(i/100),y=yc(c[i]);if(d&&Math.abs(c[i]-c[i-1])<90)X.lineTo(x,y);else X.moveTo(x,y);d=true}X.stroke();
  const st=Math.max(1,Math.round(5/px*100));X.globalAlpha=.85;for(let i=p0-p0%st;i<p1;i+=st)if(e[i]>1){X.beginPath();X.arc(xt(i/100),yc(c[i]),1.5,0,7);X.fill()}
  if(V<=10){X.globalAlpha=.4;for(let i=p0-p0%st;i<p1;i+=st)if(e[i]===3&&!isNaN(a[i])){X.beginPath();X.arc(xt(i/100),yc(a[i]),1.2,0,7);X.fill()}}}
 X.globalAlpha=.9;X.fillStyle='#fdf3e3';for(let i=i0;i<i1;i++)if(r[i]){const u=i;while(i<i1&&r[i]&&o[i]===o[u])i++;const an=(i-u)/100*px;X.fillRect(xt(u/100),h-4,an,3);if(o[u]){X.fillStyle=VERDE;X.fillRect(xt(u/100),h-9,an,3);X.fillStyle='#fdf3e3'}}
 X.font='17px "Palatino Linotype",Palatino,serif';X.textAlign='left';let ux=-99;for(let i=Math.max(0,desde(t0)-1);i<NT.length&&NT[i].t<tb;i++){const n=NT[i],x=xt(n.t),nw=n.t<=t&&t<n.t+n.d;if(n.k&&V>8||x<ux)continue;X.globalAlpha=nw?1:n.du?.55:.9;X.fillStyle=nw?'#9fe3ff':'#fdf3e3';const tx=(n.g||'')+N.nombre(n.s);X.fillText(tx,x,yc(n.ce)-17);ux=x+X.measureText(tx).width+5}X.restore();
 X.globalAlpha=1;X.strokeStyle='#7fd4ff';X.lineWidth=2;X.beginPath();X.moveTo(cx,0);X.lineTo(cx,h);X.stroke();const j=Math.floor(t*100);if(e[j]){X.fillStyle='#fff';X.beginPath();X.arc(cx,yc(c[j]),5.5,0,7);X.fill();const q=Math.round(c[j]/100);X.textAlign='right';X.font='400 34px "Palatino Linotype",Palatino,serif';X.fillText(N.largo(q),w-16,28);X.textAlign='left'}notaAutrim(X,j,w);
 dVista(t,t0,tb);$('reloj').textContent=mmss(t)+' de '+mmss(dur());fila(t)}
function dVista(t,t0,tb){const[w,h]=med2(cv,Y),T=dur(),x=s=>s/T*w;if(!vC){vC=document.createElement('canvas');vC.width=cv.width;vC.height=cv.height;const z=vC.getContext('2d'),q=cv.width/w;z.scale(q,q);const v=[];for(let i=0;i<D.n;i+=50)if(D.e[i]===1)v.push(D.c[i]);v.sort((a,b)=>a-b);const lo=(v[Math.floor(v.length*.01)]??-600)-150,hi=(v[Math.floor(v.length*.99)]??1800)+150,y=c=>h-4-(c-lo)/(hi-lo)*(h-8);z.fillStyle='#fdf3e3';z.globalAlpha=.3;for(const s of[0,1200])if(s>lo&&s<hi)z.fillRect(0,y(s),w,1);const st=Math.max(1,Math.floor(D.n/w/7));for(let i=0;i<D.n;i+=st)if(D.e[i]){z.globalAlpha=D.e[i]===1?.55:.18;z.fillRect(i/D.n*w,y(D.c[i])-.6,1.1,1.6)}}
 Y.save();Y.setTransform(1,0,0,1,0,0);Y.drawImage(vC,0,0);Y.restore();marcasAutrim(Y,x);for(const s of F.sams||[]){Y.globalAlpha=.7;Y.fillStyle='#ff7a66';Y.fillRect(x(s),0,1,h)}if(sel){Y.globalAlpha=.25;Y.fillStyle='#fdf3e3';Y.fillRect(x(sel[0]),0,Math.max(2,x(sel[1]-sel[0])),h)}Y.globalAlpha=.16;Y.fillStyle='#7fd4ff';Y.fillRect(x(t0),0,x(tb-t0),h);Y.globalAlpha=1;Y.fillRect(x(t)-1,0,2,h);cv.setAttribute('aria-valuemax',Math.round(T));cv.setAttribute('aria-valuenow',Math.round(t));cv.setAttribute('aria-valuetext',mmss(t))}
let arr=false;const vx=e=>va((e.clientX-cv.getBoundingClientRect().left)/cv.clientWidth*dur());cv.onpointerdown=e=>{arr=true;cv.setPointerCapture(e.pointerId);vx(e)};cv.onpointermove=e=>arr&&vx(e);cv.onpointerup=()=>arr=false;
/* clic: ir ahí · arrastrar: elegir un trozo */
let ini=null;const tx=e=>{const b=cr.getBoundingClientRect(),w=b.width,px=(w-X0)/V;return Math.max(0,Math.min(dur(),tv+(e.clientX-b.left-X0-(w-X0)*FR)/px))};
cr.onpointerdown=e=>{ini={x:e.clientX,t:tx(e)};cr.setPointerCapture(e.pointerId)};cr.onpointermove=e=>{if(ini&&Math.abs(e.clientX-ini.x)>5){const q=tx(e);sel=[Math.min(ini.t,q),Math.max(ini.t,q)];pSel()}};cr.onpointerup=e=>{if(ini&&Math.abs(e.clientX-ini.x)<=5)va(ini.t);else afina();ini=null};
cr.addEventListener('wheel',e=>{e.preventDefault();if(e.ctrlKey){ponZ(V+(e.deltaY>0?1:-1))}else va(tv+(e.deltaY+e.deltaX)/100*V*.06)},{passive:false});
const pSel=()=>{$('sel').hidden=!sel;if(sel)$('selT').textContent=`${mmss(sel[0])} a ${mmss(sel[1])} (${co(sel[1]-sel[0])} s)`;document.querySelector('[data-o=rep]').textContent=rep?'Dejar de repetir':'Repetir'};
document.querySelectorAll('[data-o]').forEach(b=>b.onclick=()=>{const o=b.dataset.o;if(o==='fuera'){sel=null;rep=false;pSel();afina();return}if(o==='rep'){rep=!rep;pSel();if(rep){va(sel[0]);if(!on)toca().catch(falla)}return}
 const de=Math.round(sel[0]*100),hasta=Math.round(sel[1]*100);let q={a:de,b:hasta,op:o};if(o==='autrim'){if(!trazaVale())return;q=correccionAutrim(de,hasta);if(!q)return di('AUTRIM no dibuja nada en ese trozo. No he cambiado nada.')}
 apunta('correcciones');F.correcciones=[...(F.correcciones||[]),{...q,fecha:new Date().toISOString()}];corrige();conDeshacer(o==='autrim'?`Ahí se usa la curva de AUTRIM${q.cuadros<hasta-de?'. Donde AUTRIM no dibuja, sigue la medida':''}. `:'Corregido. ')});
/* deshacer: cada paso guarda cómo estaba lo que cambió. También con Ctrl+Z */
function apunta(...k){hist.push(k.map(k=>[k,F[k]]))}
function conDeshacer(t){di(t);const d=document.createElement('button');d.className='lk';d.textContent='Deshacer';d.onclick=deshaz;$('aviso').append(d)}
function deshaz(){const u=hist.pop();if(!u)return di('No hay nada que deshacer.');const foco=$('aviso').contains(document.activeElement);for(const[k,v]of u)if(v===undefined)delete F[k];else F[k]=v;if(u.some(q=>q[0]==='correcciones'))corrige();else{guarda();ritmo()}
 if(hist.length){conDeshacer('Deshecho. ');if(foco)$('aviso').querySelector('button').focus()}else di('Deshecho.')}
const corrige=()=>{guarda();rehaz();if(inst){listo=false;clearTimeout(corrige.t);corrige.t=setTimeout(()=>prepara().catch(falla),500)}};
const ponZ=v=>{V=Math.max(3,Math.min(40,v));$('zoom').value=V;$('zT').textContent=V+' s';guardaG('zoom',V)};$('zoom').oninput=()=>ponZ(+$('zoom').value);ponZ(leeG('zoom',15));
/* ---- paneles ---- */
const TB=[...document.querySelectorAll('[role=tab]')],ponP=p=>{TB.forEach(b=>{const s=b.dataset.p===p;b.setAttribute('aria-selected',s);b.tabIndex=s?0:-1;$(b.dataset.p).hidden=!s});if(p==='pAfina')afina()};TB.forEach((b,i)=>{b.onclick=()=>ponP(b.dataset.p);b.onkeydown=e=>{const d={ArrowRight:1,ArrowLeft:-1}[e.key];if(d){e.stopPropagation();const n=TB[(i+d+TB.length)%TB.length];n.focus();n.click()}}});$('datos').onclick=()=>{ponP('pRaga');$('fR').focus()};
let pag=0,uF=-1;const GE={'/':'sube deslizando','\\':'baja deslizando','~':'oscila'},PAG=200;
function tabla(){const m=NT.filter(n=>!n.k).length;$('nR').textContent=`${m} notas y ${NT.length-m} toques rápidos. Los dos medidores coinciden en el ${co(100*D.e.reduce((s,x)=>s+(x===1),0)/Math.max(1,D.e.reduce((s,x)=>s+(x>0),0)),0)} % de la melodía. Pulsa una nota para oírla.`;pag=-1;fila(tv,true)}
function fila(t,f){let i=desde(t+.001)-1;if(i===uF&&!f)return;uF=i;const p=Math.max(0,Math.floor(i/PAG));if(p!==pag){pag=p;$('tb').innerHTML=NT.slice(p*PAG,(p+1)*PAG).map((n,j)=>`<tr data-j="${p*PAG+j}"><td>${mmss(n.t)},${Math.floor(n.t%1*10)}</td><td>${co(n.d,2)} s</td><td>${N.nombre(n.s).replace(/'/g,'’')}</td><td>${n.of>0?'+':n.of<0?'−':''}${Math.abs(n.of)} cents</td><td>${[n.k?'toque':'',GE[n.g]||''].filter(Boolean).join(', ')}</td><td>${n.o?'leída de AUTRIM':n.du?'dudosa':'contrastada'}</td></tr>`).join('')}
 document.querySelectorAll('#tb .ya').forEach(r=>r.classList.remove('ya'));const r=i>=0&&$('tb').children[i-pag*PAG];if(r){r.classList.add('ya');if(on&&!$('pNotas').hidden){const l=$('lin');l.scrollTop=r.offsetTop-l.clientHeight/2}}}
$('tb').onclick=e=>{const r=e.target.closest('tr');if(r){va(NT[+r.dataset.j].t-.05);if(!on)toca().catch(falla)}};
function afina(){if(!D||$('pAfina').hidden)return;const T=sel?N.tonagrama(D,sel[0]*100|0,sel[1]*100|0):N.tonagrama(D),[w,h]=med2(ct,Z),x=c=>30+(c+60)/1320*(w-60),G=grados();$('aR').textContent=T.tot<100?'No hay notas sostenidas suficientes en este trozo.':`Cuánto se detiene la melodía en cada altura, ${sel?'en el trozo elegido':'en toda la grabación'}. El número es la distancia desde Sa en cents; un semitono son 100. Las octavas se suman.`;Z.font='13px "Segoe UI",sans-serif';Z.textAlign='center';
 for(let g=0;g<=12;g++){const en=!G||G.includes(g%12);Z.globalAlpha=en?.4:.12;Z.fillStyle='#fdf3e3';Z.fillRect(x(g*100),24,1,h-48);Z.globalAlpha=en?1:.6;Z.fillText(N.letra(g),x(g*100),h-8)}if(!T.mx)return;Z.globalAlpha=1;Z.strokeStyle='#ffc94d';Z.lineWidth=2;Z.beginPath();for(let c=-60;c<=1260;c++){const y=h-26-Math.sqrt(T.s[(c+1200)%1200]/T.mx)*(h-70);c===-60?Z.moveTo(x(c),y):Z.lineTo(x(c),y)}Z.stroke();for(const p of T.P){const y=h-26-Math.sqrt(T.s[(p.ce+1200)%1200]/T.mx)*(h-70);Z.fillText(p.ce,x(p.ce),y-10)}}
/* ritmo */
$('tala').innerHTML=Object.keys(TA).map(k=>`<option value="${k}">${k?k+' ('+TA[k].reduce((a,b)=>a+b)+')':'Sin elegir'}</option>`).join('');$('tala').onchange=()=>{F.tala=$('tala').value;guarda();ritmo()};
const sam=()=>{apunta('sams');F.sams=[...(F.sams||[]),+tv.toFixed(3)].sort((a,b)=>a-b).filter((s,i,l)=>!i||s-l[i-1]>.25);guarda();ritmo()};$('bSam').onclick=sam;$('xSam').onclick=()=>{const l=F.sams||[];if(l.length){const j=l.reduce((m,s,i)=>Math.abs(s-tv)<Math.abs(l[m]-tv)?i:m,0);apunta('sams');F.sams=l.filter((_,i)=>i!==j);guarda();ritmo()}};$('xSams').onclick=()=>{const a=F.sams||[];if(!a.length)return;apunta('sams','samsFuente');F.sams=[];delete F.samsFuente;guarda();ritmo();conDeshacer('Marcas quitadas. ')};
function ritmo(){$('tala').value=F.tala||'';const l=F.sams||[],d=l.slice(1).map((s,i)=>s-l[i]).sort((a,b)=>a-b),m=d[d.length>>1],K=TA[F.tala||''];$('rR').textContent=!l.length?'Todavía no hay marcas.':l.length===1?'Una marca. Hace falta otra para medir el ciclo.':`${l.length} marcas. El ciclo dura unos ${co(m)} s${K?`, y cada tiempo unos ${co(m/K.reduce((a,b)=>a+b),2)} s`:''}.`;const c=quedan().length;if(c)$('rR').textContent+=` ${c===l.length?'Todas vienen':c===1?'Una viene':c+' vienen'} de las rayas rojas del vídeo de AUTRIM.`}
$('tg').onchange=async e=>{const f=e.target.files[0];e.target.value='';if(!f)return;let t=await f.arrayBuffer();const u=new Uint8Array(t);t=new TextDecoder(u[0]===254?'utf-16be':u[0]===255?'utf-16le':'utf-8').decode(t);const s=N.samsDe(t);if(!s.length)return di('Ese TextGrid no tiene puntos con la etiqueta «sam».');apunta('sams','samsFuente');F.sams=s;delete F.samsFuente;guarda();ritmo();conDeshacer(`${s.length} marcas leídas. Sustituyen a las que había. `)};
/* raga y Sa */
/* ragas que Componer conoce, con el nombre que les da AUTRIM. Solo viaja el nombre del raga: nada de la grabación */
const COMPONE={Bhairav:'Bhairav',Deshkar:'Deshkar','Miyan ki todi':'Todi',Bhimpalasi:'Bhimpalasi',Marva:'Marwa',Yaman:'Yaman',Bhupali:'Bhoopali',Kamod:'Kamod',Malkauns:'Malkauns','Durga':'Durga','Darbari kanada':'Darbari','Kedar':'Kedar','Hansadhvani':'Hansadhwani','Hindol':'Hindol','Gujari todi':'Gujari','Multani':'Multani','Madhuvanti':'Madhuvanti','Patdip':'Patdeep','Jaunpuri':'Jaunpuri','Puriya':'Puriya','Bageshri':'Bageshri'};
function datos(){viste();estudio();$('alLab').href='/sonido?id='+F.id;const r=raga(F.raga),nu=r&&COMPONE[r.n];$('nuevo').hidden=!nu;if(nu){$('nuevo').href='/componer?raga='+nu;$('nuevo').title='Música nueva con las reglas del raga. No copia esta grabación.'}$('tit').textContent=quien();$('sub').textContent=[F.musico,F.raga?F.archivo:''].filter(Boolean).join(' · ');document.title=quien()+' · Nāda';$('fR').value=F.raga||'';$('fM').value=F.musico||'';$('fS').value=co(D.sa,1);
 const p=$('rI');p.textContent=r&&!r.notas?'Ver la comparación con Jhinjhoti. ':r?`Notas: ${[...r.notas].join(' ')}. ${r.hora?'Se toca '+r.hora+'. ':''}`:F.raga?'Este raga no está en el catálogo de AUTRIM: no puedo comprobar sus notas. ':'Si sabes el raga, escríbelo: ayuda a encontrar Sa. ';if(r){const b=document.createElement('button');b.className='lk';b.textContent='Verlo en Music in Motion';b.onclick=()=>api('fuera','https://autrimncpa.wordpress.com/'+r.u+'/').catch(falla);p.append(b)}
 const G=grados(),en=sa=>{if(!G)return null;const k=1200*Math.log2(sa/D.sa),h=G.map(g=>g*100);let a=0,b=0;for(let i=0;i<D.n;i+=2)if(D.e[i]===1&&i>8&&Math.abs(D.c[i]-D.c[i-8])<12){b++;const z=(((D.c[i]-k)%1200)+1200)%1200;if(h.some(q=>Math.abs(z-q)<40||z>1160&&!q))a++}return b?Math.round(100*a/b):null};
 const C=med.cand.map(c=>{let s=c[0];while(s<D.sa/1.42)s*=2;while(s>D.sa*1.42)s/=2;return s});if(!C.some(s=>Math.abs(1200*Math.log2(s/D.sa))<8))C.unshift(D.sa);$('cand').innerHTML='';for(const s of C){const b=document.createElement('button'),q=en(s),m=document.createElement('small');b.textContent=co(s,1)+' Hz';m.textContent=q==null?'':q+' % en las notas del raga';b.append(m);b.setAttribute('aria-pressed',Math.abs(1200*Math.log2(s/D.sa))<8);b.onclick=()=>ponSa(s);$('cand').append(b)}}
function ponSa(s){if(!(s>=50&&s<=600))return di('Sa tiene que estar entre 50 y 600 Hz.');delete F.saRevisado;F.sa=+s.toFixed(2);guarda();rehaz();datos();if(inst)prepara().catch(falla)}
$('fS').onchange=()=>ponSa(+$('fS').value.replace(',','.'));$('fR').onchange=()=>{F.raga=$('fR').value.trim();const r=raga(F.raga);if(r)F.raga=r.n;guarda();datos();rehaz();pinta();if(inst)prepara().catch(falla)};$('fM').onchange=()=>{F.musico=$('fM').value.trim();guarda();datos();setTimeout(pinta,400)};
let os=null;$('oSa').onclick=async()=>{await motor();if(os){os.stop();os=null;return}const o=AC.createOscillator(),g=AC.createGain(),t=AC.currentTime;o.type='triangle';o.frequency.value=D.sa;g.gain.setValueAtTime(0,t);g.gain.linearRampToValueAtTime(.16,t+.1);g.gain.setValueAtTime(.16,t+5);g.gain.linearRampToValueAtTime(0,t+6);o.connect(g).connect(AC.destination);o.start();o.stop(t+6);o.onended=()=>{if(os===o)os=null};os=o};
$('reM').onclick=async()=>{await escrituras;await api('ficha?id='+F.id,F);para();delete F.saRevisado;await guarda();const yo=++turno;turI++;listo=false;D=null;mide(yo).catch(falla)};
$('mQ').onclick=$('qui').onclick=async()=>{const id=F.id;para();turno++;await escrituras;await api('quitar?id='+id,null);F=null;D=null;await pinta();if(lista[0])carga(lista[0].id).catch(falla)};
/* ---- guardar ---- */
const limpio=()=>(quien()+(F.musico?' - '+F.musico:'')).replace(/[\\/:*?"<>|]+/g,' ').slice(0,80);let W=null;
async function saca(x){const n=limpio()+'.'+x,g=async b=>{const r=await api('guardar?nombre='+encodeURIComponent(n),b instanceof Blob||b instanceof Uint8Array?b:new Blob([b]));di(r?'Guardado en '+r+(/PitchTier|wav/.test(x)&&N.deOtro(D).length?'. Este formato no dice qué trozos vienen de AUTRIM: guarda también el estudio (JSON).':''):'')};
 if(x==='json')return g(JSON.stringify(informeEstudio(),null,2));if(x==='csv')return g(N.csv(NT));if(x==='txt')return g(`${quien()}\nSa = ${co(D.sa)} Hz\n(entre paréntesis, toques rápidos; con ?, nota dudosa; los toques dudosos no se escriben${N.deOtro(D).length?'; con *, altura leída de la imagen del vídeo de AUTRIM':''})\n\n`+N.texto(NT).replace(/\n/g,'\r\n'));if(x==='mid')return g(N.midi(D));if(x==='PitchTier')return g(N.pitchTier(D));if(x==='TextGrid')return g(N.textGrid(D,NT,F.sams||[],quedan()));
 if(W){W.terminate();W=null;$('xW').textContent='Audio del instrumento (WAV)';return di('Cancelado.')}const i=inst||ultI,A=ajuste(i),b=await banco(A.o),S=part(i,A),a=(sel?sel[0]:0)/ve,z=(sel?sel[1]:dur())/ve;di('Tocando la pieza…');$('xW').textContent='Cancelar';
 const u=URL.createObjectURL(new Blob([await FU+`;onmessage=e=>{const m=e.data,s=new Sinte(m.sr,m.o,m.b);s.mez={...m.mez};s.act={...m.mez};s.cargar(m.S);s.ir(m.a);const n=Math.round((m.z-m.a+1.2)*m.sr),o=new Int16Array(n*2),B=4096,L=new Float32Array(B),R=new Float32Array(B);for(let i=0;i<n;i+=B){s.render(L,R,B);for(let j=0;j<B&&i+j<n;j++){const f=Math.min(1,(n-i-j)/m.sr);o[(i+j)*2]=Math.max(-1,Math.min(1,L[j]*f))*32767;o[(i+j)*2+1]=Math.max(-1,Math.min(1,R[j]*f))*32767}if(i%(B*64)===0)postMessage(i/n)}const h=new DataView(new ArrayBuffer(44)),t=(p,s)=>[...s].forEach((c,k)=>h.setUint8(p+k,c.charCodeAt(0)));t(0,'RIFF');h.setUint32(4,36+n*4,true);t(8,'WAVEfmt ');h.setUint32(16,16,true);h.setUint16(20,1,true);h.setUint16(22,2,true);h.setUint32(24,m.sr,true);h.setUint32(28,m.sr*4,true);h.setUint16(32,4,true);h.setUint16(34,16,true);t(36,'data');h.setUint32(40,n*4,true);postMessage(new Blob([h.buffer,o.buffer]))}`],{type:'text/javascript'}));
 const w=W=new Worker(u);w.onerror=()=>{W=null;$('xW').textContent='Audio del instrumento (WAV)';di('No se pudo crear el audio.')};w.onmessage=e=>{if(typeof e.data==='number')return di(`Tocando la pieza… ${Math.round(e.data*100)} %`);w.terminate();W=null;$('xW').textContent='Audio del instrumento (WAV)';g(e.data).catch(falla)};w.postMessage({sr:SR,o:A.o,b,S,mez:A.mez,a:S.t0+a,z:S.t0+z})}
document.querySelectorAll('[data-x]').forEach(b=>b.onclick=()=>saca(b.dataset.x).catch(falla));
/* ---- ventanas y teclas ---- */
for(const d of['Ayuda','Ragas']){$('b'+d).onclick=()=>$('d'+d).showModal();$('d'+d).onclick=e=>{if(e.target===$('d'+d)||e.target.className==='c')$('d'+d).close()}}document.querySelectorAll('[data-u]').forEach(b=>b.onclick=()=>api('fuera',b.dataset.u).catch(falla));
const cat=()=>{const p=plano($('busca').value);$('tR').innerHTML=RG.map((r,i)=>[r,i]).filter(([r])=>!p||plano(r.n+' '+r.por.join(' ')).includes(p)).map(([r,i])=>`<tr><td style="font:inherit"><button class="lk" data-r="${i}">${r.n}</button></td><td>${[...r.notas].join(' ')}</td><td style="font:inherit">${r.hora}</td><td>${r.por.join(', ')}</td></tr>`).join('')};$('busca').oninput=cat;$('tR').onclick=e=>{const i=e.target.dataset.r;if(i)api('fuera','https://autrimncpa.wordpress.com/'+RG[i].u+'/').catch(falla)};
document.addEventListener('keydown',e=>{if(document.querySelector('dialog[open]')||/INPUT|SELECT/.test(e.target.tagName)&&e.target.type!=='range'||!D)return;if(e.ctrlKey&&!e.shiftKey&&!e.altKey&&e.key.toLowerCase()==='z'){e.preventDefault();return deshaz()}if(e.ctrlKey||e.altKey||e.metaKey)return;const k=e.key.toLowerCase();if(e.code==='Space'&&!/BUTTON|SUMMARY/.test(e.target.tagName)){e.preventDefault();on?para():toca().catch(falla)}else if(k==='arrowleft'||k==='arrowright'){if(e.target.type==='range')return;e.preventDefault();va(tv+(k==='arrowleft'?-5:5))}else if(k==='t')sam();else if(k==='i'||k==='f'){const u=+tv.toFixed(2);sel=k==='i'?[u,Math.max(u+.1,sel&&sel[1]>u?sel[1]:Math.min(dur(),u+1))]:[Math.min(sel&&sel[0]<u?sel[0]:Math.max(0,u-1),Math.max(0,u-.1)),u];pSel();afina()}else if(k==='a')ponI(inst?'':ultI).catch(falla);else if(k==='escape'){sel=null;rep=false;pSel()}});
new ResizeObserver(()=>{vC=null;afina()}).observe($('esc'));
(async()=>{RG=await (await fetch('/ragas.json')).json();await iniciaEstudio();$('lR').innerHTML=RG.map(r=>`<option value="${r.n}">`).join('');cat();ponP('pNotas');ponI('');ponV(1);await pinta();const nu=lista.filter(q=>q.raga===undefined).map(q=>q.id);if(nu.length)await llegan(nu);else if(lista.length)await carga((lista.find(q=>q.id===leeG('ult'))||lista.find(q=>q.relativo&&q.medida&&q.raga==='Bibhas')||lista[lista.length-1]).id);requestAnimationFrame(dibuja)})().catch(falla);
addEventListener('pagehide',()=>{if(F)guardaG('ult',F.id)});
window.mae={get e(){return{F,D,NT,med,on,tv,el,nodo,AC,listo,inst,ve,tNodo,P0,lista,gO,gI}},va,toca,para,ponI,ponV,carga,llegan,part,ajuste,ponSa,sel:(a,b)=>{sel=[a,b];pSel()}};
