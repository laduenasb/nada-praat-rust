/* AUTRIM describes one performance. Never treat the descriptive text as detector output. */
let referencias={},hashLocal=null;
/* ---- la curva que dibujó AUTRIM, leída de la imagen del vídeo ----
   traza: el archivo tal cual · ta: esa curva en el Sa actual · CA: comparación cuadro a cuadro, siempre al día con las correcciones */
let traza=null,ta=null,CA=null,verA=leeA(),ultA=null;
function leeA(){try{return JSON.parse(localStorage.getItem('mae-autrim'))??true}catch(e){return true}}
const VERDE='#8ff5c6',CL=Notas.CL;
const trazaVale=()=>!!traza&&hashLocal===traza.sha256.toLowerCase()&&Math.abs(traza.n-med.n)<=100;
/* el Sa del vídeo: el que hace encajar su curva con el sonido y, si no hay curva, el rotulado en el eje */
function saVideo(r=referencias[F.relativo]){
 if(trazaVale())return{sa:traza.sa,rotulo:traza.sa_rotulo??r?.sa??null,curva:true};
 return r?{sa:r.sa,rotulo:r.sa,curva:false}:null
}
function avisoRotulo(v){
 return v?.curva&&v.rotulo&&Math.abs(1200*Math.log2(v.sa/v.rotulo))>15?' El rótulo del vídeo dice '+co(v.rotulo,Number.isInteger(v.rotulo)?0:1)+' Hz, pero su curva encaja con el sonido en '+co(v.sa)+' Hz.':''
}
const minutos=n=>mmss(Math.round(n/100)),decimas=t=>mmss(t)+','+Math.floor(t%1*10+1e-6);
function comparaAutrim(){
 ta=CA=null;ultA=null;
 $('autrim').hidden=!traza;$('oAut').hidden=true;
 if(!D||!traza)return;
 const vale=trazaVale();
 for(const i of['verA','tipoA','sigA','samA'])$(i).disabled=!vale;
 $('samA').hidden=!traza.sam?.length;for(const i of['leyR','notaR'])$(i).hidden=!['sam','khali','vibhag'].some(k=>traza[k]?.length);$('confA').hidden=true;$('difA').textContent='';
 if(!vale){
  $('totA').textContent=hashLocal?'La curva guardada es de otro archivo de vídeo. No se muestra ni se compara.':'Comprobando que el vídeo es el mismo…';
  return
 }
 traza._v??=N.cents(traza.c);$('oAut').hidden=false;
 ta=N.traza(D,{sa:traza.sa,v:traza._v});CA=N.compara(D,ta,traza.valido);
 const q=N.cuenta(D,CA);
 $('totA').textContent=(q.comunes?`Donde suenan las dos (${minutos(q.comunes)}), coinciden a 50 cents o menos en el ${co(q.a50)} %${q.firme_a50===null?'':`; en lo que Nāda da por firme, en el ${co(q.firme_a50)} %`}. Otra octava: ${co(q.octava)} %. Otra nota: ${co(q.otra)} %.`:'No hay ningún momento en que suenen las dos.')
  +` Solo dibuja Nāda: ${minutos(q.solo_nada)}. Solo dibuja AUTRIM: ${minutos(q.solo_autrim)}.`
  +(q.sin_dato>=100?(traza.valido?` Durante ${minutos(q.sin_dato)} el vídeo no enseña la curva: eso no cuenta.`:' No consta cuándo enseña la curva el vídeo, así que no se sabe dónde calla AUTRIM.'):'')
  +(q.usados?` ${co(q.usados/100)} s ya usan la curva de AUTRIM y no cuentan.`:'');
 $('totA').textContent=$('totA').textContent.replace(/ %/g,'\u00a0%');
 CA.L=[CL.OTRA,CL.OCTAVA,CL.NADA,CL.AUTRIM].flatMap(k=>N.tramosDe(CA,k)).sort((a,b)=>a.a-b.a);
 const n=(...k)=>CA.L.filter(x=>k.includes(x.k)).length,v=$('tipoA').value||'desacuerdo';
 $('tipoA').replaceChildren(...Object.entries({desacuerdo:['Todos los desacuerdos',4,3],otra:['Otra nota',4],octava:['Otra octava',3],cobertura:['Solo dibuja una',5,6],nada:['Solo dibuja Nāda',5],autrim:['Solo dibuja AUTRIM',6]}).map(([k,[t,...c]])=>{
  const o=new Option(`${t} (${n(...c)})`,k);o.dataset.c=c.join();return o}));
 $('tipoA').value=v;tipoAutrim();rotulaVentanas()
}
function tipoAutrim(){
 const o=$('tipoA').selectedOptions[0];
 $('sigA').textContent=/cobertura|nada|autrim/.test(o?.value)?'Siguiente tramo que dibuja solo una':'Siguiente desacuerdo con AUTRIM'
}
function describe(x){
 const med1=v=>{const l=[];for(let i=Math.round(x.a*100);i<Math.round(x.b*100);i++)if(CA.k[i]===x.k&&!isNaN(v[i]))l.push(v[i]);return l.sort((a,b)=>a-b)[l.length>>1]};
 const cu=decimas(x.a)+' a '+decimas(x.b)+' · ',nom=c=>N.largo(Math.round(c/100));
 if(x.k===CL.NADA)return cu+'Solo dibuja Nāda ('+nom(med1(D.c))+'). Puede ser acompañamiento o ruido, o algo que AUTRIM no dibujó.';
 if(x.k===CL.AUTRIM)return cu+'Solo dibuja AUTRIM ('+nom(med1(ta))+'). Nāda no encontró ahí la melodía.';
 const c=med1(D.c),t=med1(ta),d=Math.round(med1(CA.d));
 if(x.k===CL.OCTAVA){const o=Math.round(Math.abs(d)/1200);return cu+`Otra octava: AUTRIM dibuja la misma nota ${o===1?'una octava':o+' octavas'} más ${d<0?'aguda':'grave'}. Escucha en qué registro está la voz.`}
 return cu+`Otra nota: Nāda mide ${nom(c)} y AUTRIM dibuja ${nom(t)}, ${Math.abs(d)} cents más ${d<0?'arriba':'abajo'}. Escucha cuál sigue a la voz principal.`
}
/* altura media de las dos curvas en el tramo: así caben ambas en pantalla aunque estén a una octava */
function centro(x){const v=[];for(let i=Math.round(x.a*100);i<Math.round(x.b*100);i++)if(CA.k[i]===x.k)v.push(isNaN(ta[i])?D.c[i]:D.e[i]?(D.c[i]+ta[i])/2:ta[i]);return v.sort((a,b)=>a-b)[v.length>>1]}
function siguienteAutrim(){
 if(!CA)return;
 if(!url||!el.readyState)return di('Espera a que se cargue la grabación.');
 const c=$('tipoA').selectedOptions[0].dataset.c.split(',').map(Number),l=CA.L.filter(x=>c.includes(x.k));
 if(!l.length){$('difA').textContent='No queda ninguno de 0,3 s o más.';return}
 const cerca=ultA&&tv>=ultA.p-.05&&tv<=ultA.a,desde=cerca?ultA.a+.001:tv-.001,x=l.find(q=>q.a>desde)||l[0],vuelta=!(x.a>desde);
 if(!verA)ponVerA(true);
 rep=false;sel=[x.a,x.b];pSel();va(Math.max(0,x.a-.4));ultA={a:x.a,p:tv,m:centro(x)};
 $('difA').textContent=`${l.indexOf(x)+1} de ${l.length}. `+(vuelta&&l.length>1?'Vuelta al principio. ':'')+describe(x)
}
function ponVerA(v){verA=v;$('verA').checked=v;$('leyA').hidden=!v;guardaG('autrim',v)}
/* copia la curva dentro de la corrección: así sigue siendo la misma aunque la traza se vuelva a leer */
function correccionAutrim(a,b){
 b=Math.min(b,D.n,traza._v.length);const v=traza._v.slice(a,b),cuadros=v.reduce((n,x)=>n+(x>-32000),0);
 if(!cuadros)return null;
 let s='';for(const x of new Uint8Array(v.buffer))s+=String.fromCharCode(x);
 return{a,b,op:'autrim',sa:traza.sa,c:btoa(s),cuadros,procedencia:{fuente:'AUTRIM (Music in Motion), curva leída de la imagen del vídeo',resolucion:'unos 6 cents por píxel',archivo:traza.archivo,sha256:traza.sha256,desfase:traza.desfase??null}}
}
const quedan=()=>(F.samsFuente?.marcas||[]).filter(s=>(F.sams||[]).includes(s));
function usaSam(seguro){
 if(!trazaVale())return;
 const mios=F.sams||[],S=traza.sam.filter(s=>s<dur()).map(s=>+s.toFixed(3)),h=S.slice(1).map((s,i)=>s-S[i]).sort((a,b)=>a-b),tol=Math.min(1,(h[h.length>>1]||4)/4);
 const nuevos=S.filter(s=>!mios.some(m=>Math.abs(m-s)<=tol));
 $('confA').hidden=true;
 if(!nuevos.length){$('difA').textContent='Tus marcas ya cubren todos los sam de AUTRIM.';return}
 if(mios.length&&seguro!==true){
  $('confT').textContent=`Ya tienes ${mios.length} ${mios.length===1?'marca':'marcas'} de sam. ¿Añadir ${nuevos.length} de AUTRIM? Las tuyas se conservan.`;
  $('confA').hidden=false;$('samSi').focus();return
 }
 apunta('sams','samsFuente');
 const marcas=[...quedan(),...nuevos].sort((a,b)=>a-b);
 F.sams=[...mios,...nuevos].sort((a,b)=>a-b);
 F.samsFuente={fuente:'AUTRIM (Music in Motion), rayas leídas de la imagen del vídeo',interpretacion:'Raya roja entera = sam. Lo deduce la app por el color y el orden.',archivo:traza.archivo,sha256:traza.sha256,fecha:new Date().toISOString(),marcas};
 guarda();ritmo();conDeshacer(`${nuevos.length} sam copiados de AUTRIM. `);$('samA').focus()
}
/* se dibuja debajo de nuestra curva: un tubo hueco, para distinguirlo también sin color */
function dibujaAutrim(X,{t0,t1,i0,i1,xt,yc,h,x0,w}){
 if(!verA||!ta)return;
 X.save();
 const raya=(s,f)=>{for(const z of s||[]){if(z<t0-1||z>t1+1)continue;const x=xt(z);if(x>=x0&&x<=w)f(x)}},linea=x=>{X.beginPath();X.moveTo(x,0);X.lineTo(x,h);X.stroke()};
 X.strokeStyle=X.fillStyle=VERDE;X.font='12px "Segoe UI",sans-serif';
 X.lineWidth=1;X.globalAlpha=.3;raya(traza.vibhag,linea);
 X.globalAlpha=.85;X.lineWidth=1.5;X.setLineDash([2,6]);raya(traza.khali,x=>{linea(x);X.fillText('khali',x+5,10)});X.setLineDash([]);
 raya(traza.sam,x=>{linea(x-2.5);linea(x+2.5);X.fillText('sam',x+7,10)});
 X.globalAlpha=1;X.beginPath();let d=false;
 for(let i=i0;i<i1;i++){if(isNaN(ta[i])){d=false;continue}const x=xt(i/100),y=yc(ta[i]);if(d&&Math.abs(ta[i]-ta[i-1])<150)X.lineTo(x,y);else{X.moveTo(x,y);X.lineTo(x+.1,y)}d=true}
 X.lineWidth=9;X.stroke();X.strokeStyle=fondo;X.lineWidth=5.5;X.stroke();
 X.restore()
}
function marcasAutrim(Y,x){if(!verA||!CA)return;Y.globalAlpha=1;Y.fillStyle=VERDE;for(const q of CA.L)if(q.k===CL.OTRA||q.k===CL.OCTAVA)Y.fillRect(x(q.a),0,Math.max(1.5,x(q.b-q.a)),5)}
/* la altura de AUTRIM bajo la raya azul, solo si no es la nuestra */
function notaAutrim(X,j,w){if(!verA||!CA||![CL.OTRA,CL.OCTAVA,CL.AUTRIM].includes(CA.k[j]))return;X.fillStyle=VERDE;X.textAlign='right';X.font='17px "Segoe UI",sans-serif';X.fillText('AUTRIM: '+N.largo(Math.round(ta[j]/100)),w-16,56);X.textAlign='left'}
function rotulaVentanas(){
 [...$('ventanas').children].forEach((b,i)=>{const s=b.querySelector('small');if(!s)return;const q=CA&&N.cuenta(D,CA,i*1000,(i+1)*1000);s.hidden=!CA;s.textContent=!q?'':q.comunes<50?'AUTRIM: sin datos':'AUTRIM '+co(q.a50,0)+' %'})
}
function resumenAutrim(){
 if(!CA)return null;
 const lim=q=>({...q,segundosComparados:q.comunes/100});
 return{procedencia:'Curva leída de la imagen del vídeo; unos 6 cents por píxel. Es la lectura de AUTRIM, no la verdad absoluta.',archivo:traza.archivo,sha256:traza.sha256,saHz:traza.sa,saRotuladoHz:traza.sa_rotulo??null,desfaseSegundos:traza.desfase??null,
  comparadoCon:'Melodía de Nāda con las correcciones del usuario, en hercios absolutos. Los porcentajes son sobre los cuadros comunes; solo_nada, solo_autrim, usados y sin_dato son cuadros de 10 ms. sin_dato: suena Nāda y no consta que el vídeo enseñe la curva. usados: ya copian la curva de AUTRIM y no cuentan.',
  total:lim(N.cuenta(D,CA)),ventanas:ventanas().map((v,i)=>({inicio:v.inicio,fin:v.fin,...N.cuenta(D,CA,i*1000,(i+1)*1000)})),tramos:CA.L.map(x=>({inicio:x.a,fin:x.b,tipo:{3:'octava',4:'otra nota',5:'solo Nāda',6:'solo AUTRIM'}[x.k]})),
  resumenDelLector:traza.resumen??null,valido:traza.valido??null,ritmo:traza.sam||traza.khali||traza.vibhag?{sam:traza.sam||[],khali:traza.khali||[],vibhag:traza.vibhag||[],interpretacion:'Roja entera = sam, roja de puntos = khali, gris = vibhag. Lo deduce la app por el color y el orden.'}:null}
}
async function identificaVideo(blob,yo){
 if(!referencias[F.relativo]&&!traza)return;
 const hash=await crypto.subtle.digest('SHA-256',await blob.arrayBuffer());
 if(yo!==turno)return;
 hashLocal=Array.from(new Uint8Array(hash),x=>x.toString(16).padStart(2,'0')).join('');
 comparaAutrim();estudio();
}
async function iniciaEstudio(){
 referencias=await (await fetch('/autrim.json')).json();
 for(const r of RG){
  const artistas=Object.values(referencias).filter(x=>x.slug===r.u).map(x=>x.artist);
  if(artistas.length)r.por=[...new Set(artistas)]
 }
 RG.push({n:'Kambhoji',u:'kambhoji',notas:'',hora:'Ver Jhinjhoti',por:['Uday Bhawalkar']});
 $('criterio').onchange=()=>{F.observacion=$('criterio').value.trim();guarda()};
 $('duda').onclick=()=>{
  const saltos=ventanas().filter(v=>v.porcentajes[3]>=10);
  const x=saltos.find(v=>v.inicio>tv+.05)||saltos[0];
  if(x)$('ventanas').children[Math.round(x.inicio/10)].click()
 };
 $('revisar-sa').onclick=()=>$('datos').click();
 $('validar-sa').onclick=()=>{const r=saVideo();
  if(r&&F.edicion==='si'&&F.saRevisado!==D.sa&&Math.abs(1200*Math.log2(D.sa/r.sa))>50&&!F.observacion){
   $('aviso-sa').textContent='Hay más de 50 cents de diferencia con el Sa del vídeo. Antes de confirmar, anota por qué mantienes este valor o elige el Sa del vídeo.';
   $('criterio').focus();return
  }
  F.saRevisado=F.saRevisado===D.sa?null:D.sa;guarda();estudio()};
 $('restaurar-sa').onclick=()=>{delete F.sa;delete F.saRevisado;guarda();rehaz();datos();if(inst)prepara().catch(falla)};
 ponVerA(verA);
 $('verA').onchange=()=>ponVerA($('verA').checked);$('tipoA').onchange=()=>{tipoAutrim();$('difA').textContent=''};$('sigA').onclick=siguienteAutrim;
 $('samA').onclick=()=>usaSam();$('samSi').onclick=()=>usaSam(true);$('samNo').onclick=()=>{$('confA').hidden=true;$('samA').focus()};
 $('informe').onclick=()=>saca('json').catch(falla);
 $('vinculo').onchange=()=>{F.edicion=$('vinculo').value;delete F.saRevisado;guarda();estudio()};
}
function tramo(a,b){
 const q=[0,0,0,0];
 for(let i=Math.round(a*100);i<Math.min(D.n,Math.round(b*100));i++)q[D.e0[i]]++;
 const n=q.reduce((s,x)=>s+x,0);
 return {inicio:a,fin:b,porcentajes:q.map(x=>n?100*x/n:0),cuadros:q}
}
function ventanas(){
 const l=[];for(let t=0;t<dur();t+=10)l.push(tramo(t,Math.min(t+10,dur())));return l
}
function informeEstudio(){
 const r=referencias[F.relativo];
 return {version:1,observacion:F.observacion||'',sha256Local:hashLocal,archivo:F.archivo,raga:F.raga,musico:F.musico,fuente:r?{url:'https://autrimncpa.wordpress.com/'+r.slug+'/',video:r.vimeo,edicion:F.edicion||'pendiente',interprete:r.artist,forma:r.form,tala:r.tal}:null,
  saHz:D.sa,origen:F.sa?'manual':med.sa_origen||'automático',saAutomaticoHz:med.sa_auto??(med.sa_origen?null:med.sa),referenciaVisualHz:r?.sa,referenciaCurvaHz:trazaVale()?traza.sa:null,revisado:F.saRevisado===D.sa,saInicialHz:med.sa,candidatos:med.cand,
  clases:['sin traza','firme','dudosa','discrepancia'],pasoSegundos:0.01,versionMedida:med.v,segundoMedidor:med.contraste_cents10?'Nāda':'Praat',errorPraat:med.praat,rescatadas:med.rescatadas??null,contrasteCompleto:!!segunda(),tramosOriginales:ventanas(),
  correcciones:F.correcciones||[],sam:F.sams||[],procedenciaSam:F.samsFuente?{...F.samsFuente,marcas:quedan(),delUsuario:(F.sams||[]).filter(s=>!quedan().includes(s))}:null,comparacionAutrim:resumenAutrim(),talaManual:F.tala||''}
}
const segunda=()=>med.contraste_cents10||med.praat_cents10,nombre2=()=>med.contraste_cents10?'el segundo medidor':'Praat';
function detalleTramo(t){
 const [h,f,d,x]=t.porcentajes;
 let detalle='';
 if(segunda()&&!med.praat){
  if(!med._p){
   const dec=s=>new Int16Array(Uint8Array.from(atob(s),c=>c.charCodeAt(0)).buffer);
   med._p=dec(segunda());med._c=dec(med.c)
  }
  let pares=0,acuerdos=0;
  for(let i=Math.round(t.inicio*100);i<Math.round(t.fin*100);i++)if(D.e0[i]&&med._p[i]>-32000&&med._c[i]>-32000){
   pares++;if(Math.abs(med._p[i]-med._c[i])<=350)acuerdos++
  }
  detalle=pares?' · '+acuerdos+' de '+pares+' pares a ≤35 cents':' · Sin pares comparables'
 }
 $('lectura').textContent=mmss(t.inicio)+' – '+mmss(t.fin)+'  ·  '+['sin traza','firme','dudosa','discrepancia'].map((k,i)=>k+' '+co(t.porcentajes[i])+' %').join('  ·  ')+detalle+(q=>q?.comunes?'  ·  Con AUTRIM: '+co(q.a50)+' % a ≤50 cents, otra octava '+co(q.octava)+' %, otra nota '+co(q.otra)+' %':'')(CA&&N.cuenta(D,CA,Math.round(t.inicio*100),Math.round(t.fin*100)))+(x>=10?'  ·  Aquí el segundo medidor da otra altura. En los vídeos de canto de AUTRIM, Nāda acertó unas 9 de cada 10 veces en estos puntos. Compara antes de corregir.':'')
}
function saltaTramo(t,boton){
 if(!url||!el.readyState)return di('Espera a que se cargue la grabación.');
 rep=false;sel=[t.inicio,t.fin];pSel();va(t.inicio);detalleTramo(t);
 document.querySelectorAll('#estudio button[aria-pressed]').forEach(b=>b.setAttribute('aria-pressed',String(b===boton)));
 $('vista').scrollIntoView({block:'nearest'})
}
function temas(tags){
 const nombres=new Set();
 for(const t of tags){
  if(/andol|oscillation/.test(t))nombres.add('oscilación');
  else if(/meend|glide/.test(t))nombres.add('deslizamiento');
  else if(/held|sustained/.test(t))nombres.add('sostén');
  else nombres.add(({composition:'composición',refrain:'estribillo',resting:'reposo',cadence:'cadencia'})[t]||t)
 }
 return [...nombres].join(' · ')
}
function estudio(){
 const r=referencias[F.relativo],manual=!!F.sa,rev=F.saRevisado===D.sa;
 if(document.activeElement!==$('criterio'))$('criterio').value=F.observacion||'';
 $('resumen-medida').textContent='Sa '+co(D.sa,2)+' Hz · '+(manual?'manual':med.sa_origen?'según el vídeo de AUTRIM':'estimado')+' · '+(rev?'revisado':'provisional')+'   |   Altura en '+co(med.suena)+' % del tiempo   |   '+(med.praat?'Sin contraste':med.suena?co(med.coinciden)+' % firme sobre lo medido':'Sin traza');
 const sv=saVideo(r);
 if(r&&hashLocal===r.sha256&&Math.abs(1200*Math.log2(D.sa/sv.sa))>50)$('resumen-medida').textContent+='   |   Revisar Sa · vídeo '+co(sv.sa,Number.isInteger(sv.sa)?0:1)+' Hz';
 const dist=1200*Math.log2(D.sa/med.sa);
 $('aviso-sa').textContent=(rev?'Revisión personal guardada.':'Notas provisionales. Compara Sa con la tanpura y los puntos de reposo.')+(!manual&&med.sa_origen?' Este Sa sale de encajar la curva de AUTRIM con el sonido.'+(med.sa_auto&&Math.abs(1200*Math.log2(med.sa_auto/med.sa))>50?' Por su cuenta, la app propone '+co(med.sa_auto,1)+' Hz.':''):'')+(!manual&&!med.sa_origen&&med.cand.length>1&&med.cand[0][1]-med.cand[1][1]<2?' Sa dudoso: la app casi elige '+co(med.cand[1][0],1)+' Hz. Pruébalo en «Raga y Sa»; con el nombre del raga puesto, acierta más.':'')+(manual?' Diferencia con el valor inicial de '+co(med.sa,2)+' Hz, '+co(dist,0)+' cents.':'')+(Math.abs(dist)>=50?' Comprueba el cambio de referencia.':'');
 $('validar-sa').textContent=rev?'Retirar revisión de Sa':'Marcar Sa como revisado';
 $('restaurar-sa').hidden=!manual;
 $('referencia').hidden=!r;
 if(r){
  $('fuente-datos').textContent=[F.relativo.split('/')[0],r.artist,r.form,r.tal,r.time,r.scale?'Material tonal '+r.scale:'',r.duplicate?'Copia de la actuación en Jhinjhoti':''].filter(Boolean).join(' · ');
  $('contraste').textContent='Para escuchar · '+r.question;
  const diff=1200*Math.log2(D.sa/sv.sa);
  $('eje').textContent=(sv.curva?'Sa que encaja la curva del vídeo con el sonido · '+co(sv.sa)+' Hz.'+avisoRotulo(sv):'Sa del eje del vídeo local (0:45) · '+r.sa+' Hz.')+' Diferencia actual '+co(diff,0)+' cents.'+(Math.abs(diff)>=50?(Math.abs(diff-1200*Math.round(diff/1200))<50?' Revisa la octava.':' Revisa la tónica antes de leer los grados.'):'');
  $('usar-eje').disabled=F.edicion!=='si'||hashLocal!==r.sha256||Math.abs(r.duration-dur())>1;
  $('usar-eje').onclick=()=>ponSa(saVideo(r).sa);
  $('ver-eje').onclick=()=>{if(!el.readyState)return;el.hidden=false;$('ver-video').textContent='Ocultar vídeo';$('ver-video').setAttribute('aria-expanded','true');va(45);el.scrollIntoView({block:'nearest'})};
  $('ficha-web').onclick=()=>api('fuera','https://autrimncpa.wordpress.com/'+r.slug+'/').catch(falla);
   $('vinculo').value=F.edicion||'';
  $('vinculo').disabled=hashLocal!==r.sha256;
  if(hashLocal&&hashLocal!==r.sha256){
   $('resumen-medida').textContent='Archivo sin verificar. Vuelve a medir si cambió el contenido. No apliques las indicaciones de la ficha.';
  }
  const compatible=hashLocal===r.sha256&&Math.abs(r.duration-dur())<=1;
  $('instruccion').textContent=!compatible?(hashLocal?'El archivo o su duración difieren del corpus. Revisa el origen antes de usar sus marcas.':'Comprobando el archivo local…'):F.edicion==='si'?'Marcas de la ficha, pasadas al reloj de este vídeo (3 s más que en la web, por la cabecera). Un instante aislado abre hasta 10 s. El tala y el sam se anotan aparte.':F.edicion==='no'?'Tiempos desactivados para esta edición.':'Propuesta por nombre e intérprete. Compara créditos, inicio y duración con el vídeo de la ficha para habilitar los saltos.';
  $('guia').replaceChildren(...r.cues.map(([a,b,tags])=>{
   const btn=document.createElement('button'),mal=b<a||a>=dur()||b>dur()+.1;
   btn.disabled=mal||F.edicion!=='si'||!compatible;
   btn.textContent=mmss(a)+(a===b?'':'–'+mmss(b))+' '+(mal?'Revisar tiempo':temas(tags));
   btn.setAttribute('aria-pressed','false');btn.onclick=()=>saltaTramo(tramo(a,Math.min(dur(),b===a?a+10:b)),btn);return btn
  }))
 }
 const listaT=ventanas();
 $('duda').disabled=!listaT.some(t=>t.porcentajes[3]>=10);
 $('pares').textContent=med.praat?'No hay contraste.':segunda()?
  'Contrastada con '+nombre2()+'. Cuadros recuperados como dudosos · '+med.rescatadas:
  'Medida inicial. Las alternativas solo se guardaron en discrepancias mayores de 100 cents.';
 $('ventanas').replaceChildren(...listaT.map(t=>{
  const b=document.createElement('button');
  b.textContent=mmss(t.inicio)+' · '+co(t.porcentajes[1],0)+' % firme';b.append(document.createElement('small'));
  b.style.borderBottomColor=t.porcentajes[3]>=10?'#ff907f':t.porcentajes[1]>=60?'#78d9bf':'#e9c58a';
  b.setAttribute('aria-pressed','false');b.onclick=()=>saltaTramo(t,b);return b
 }));
 rotulaVentanas();
 if(listaT.length)detalleTramo(listaT[Math.floor(tv/10)]||listaT[0])
}
