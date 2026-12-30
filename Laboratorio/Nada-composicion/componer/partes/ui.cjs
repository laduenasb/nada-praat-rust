// Aplica los cambios de pantalla sobre app.js, pagina.html y maestros.* originales. node partes/ui.cjs
const fs=require('fs'),p=require('path'),D=p.join(__dirname,'..'),O=f=>fs.readFileSync(p.join(D,'original',f),'utf8').replace(/\r\n/g,'\n');
const hace=(f,sal,L,crlf)=>{let t=O(f);for(const[a,b]of L){const n=t.split(a).length-1;if(n!==1)throw Error(`${f}: ${n} veces «${a.slice(0,90)}»`);t=t.replace(a,()=>b)}fs.mkdirSync(p.dirname(p.join(D,sal)),{recursive:true});fs.writeFileSync(p.join(D,sal),crlf?t.replace(/\n/g,'\r\n'):t)};
const parte=f=>fs.readFileSync(p.join(__dirname,f),'utf8').replace(/\r\n/g,'\n').trimEnd();
/* ---------------- app.js ---------------- */
hace('app.js','src/app.js',[
 // guardar dice si pudo
 ["JSON.stringify(v))}catch(e){}},leer=","JSON.stringify(v));return true}catch(e){return false}},leer="],
 ["const bajar=(b,n)=>{const a=","/* en la app de Windows pregunta dónde guardar; en un navegador, descarga. Devuelve la ruta, true, o null si se cancela */\nconst EN_APP=location.hostname==='nada.localhost'||location.protocol==='nada:';\nconst bajar=async(b,n)=>{if(EN_APP){const r=await fetch('/api/guardar?nombre='+encodeURIComponent(n),{method:'POST',body:b});if(!r.ok)throw Error(await r.text());return r.json()}const a="],
 ["setTimeout(()=>URL.revokeObjectURL(a.href),6e4)};","setTimeout(()=>URL.revokeObjectURL(a.href),6e4);return true};\nconst dicho=(r,que)=>{$('xT').textContent=r==null?'No se ha guardado nada.':typeof r==='string'?que+' en '+r+'.':que+' en tu carpeta de descargas.'},malo=e=>{$('xT').textContent=e.message||String(e)};"],
 ["S=P||componer(s);AU=A||auditar(S);S.I=interpretar(S,s.inst);R=RAGAS[s.raga];","S=P||obra(s);if(!S.I)S.I=interpretar(S,s.inst);TR=trozos(S);AU=A||auditar(S);R=RAGAS[s.raga];if(sel&&(sel.op==='parte'?!S.partes[sel.i]:!TR.some(u=>Math.abs(u.a-sel.t)<.002)))sel=null;"],
 ["let ses,S,R,","let ses,S,R,TR=[],sel=null,"],
 ["guardar('ultima',ses)}","guardar('ultima',{...ses,suya})}"],
 ["(R===sug?'Es su hora: ':'Raga ')+(R===sug?R.cuando:'de '+R.cuando.replace(/^(al|a|en|por) /,'').replace(/^el /,'el '))","'La costumbre lo sitúa '+R.cuando+(R===sug?': ahora.':'.')"],
 ["$('pAni').textContent=R.animo[0].toUpperCase()+R.animo.slice(1);","$('pAni').textContent=rasgo(R);pintaTaller();"],
 ["· ${ses.min} min`;","· ${ses.min} min${(ses.cambios||[]).length?` · ${ses.cambios.length} ${ses.cambios.length>1?'cambios tuyos':'cambio tuyo'}`:''}`;"],
 ["Prueba a componer otra.`","Prueba con otra pieza o deshaz el último cambio.`"],
 ["on&&pos>=S.dur){tocar(false)","rep&&on){const o=objetivo();if(o&&pos>=o.b-.05)return ir(o.a-.4)}if(on&&pos>=S.dur){tocar(false)"],
 ["try{if(!AC)await arrancar();","decir('Preparando el sonido…');try{if(!AC)await arrancar();"],
 ["La música terminó. Quédate un momento con lo que queda.","La música terminó."],
 ["<small>${r===sug?'Su hora es ahora':r.cuando[0].toUpperCase()+r.cuando.slice(1)}<br>${r.animo}</small>","<small>${r===sug?'Ahora, según la costumbre':r.cuando[0].toUpperCase()+r.cuando.slice(1)}<br>${r.grados.length} notas</small>"],
 ["$('dia').innerHTML=","/* la letra crema necesita un contraste de 4,5 a 1 con todos los fondos: el de Deshkar no llegaba */\nconst luz=c=>{const v=[1,3,5].map(i=>parseInt(c.slice(i,i+2),16)/255).map(x=>x<=.03928?x/12.92:((x+.055)/1.055)**2.4);return .2126*v[0]+.7152*v[1]+.0722*v[2]};\nfor(const r of Object.values(RAGAS))while((luz('#fdf3e3')+.05)/(luz(r.bg)+.05)<4.6)r.bg='#'+[1,3,5].map(i=>Math.round(parseInt(r.bg.slice(i,i+2),16)*.96).toString(16).padStart(2,'0')).join('');\n$('dia').innerHTML="],
 ["$('dur').innerHTML=[30,45,60].map","$('dur').innerHTML=DUR.map"],
 ["const cambia=(r,f,d,i)=>{if(ahora()>20&&ses.gestos.length)archivar();decir('');pieza(r,f,d,i);if(!on)$('play').textContent='Escuchar'};","const cambia=(r,f,d,i)=>{if(ocupado)return;apunta();suya=true;sel=null;decir('');pieza(r,f,d,i);if(!on)$('play').textContent='Escuchar'};"],
 ["$('elegir').hidden=!h;$('cambiar').setAttribute('aria-expanded',h);$('cambiar').textContent=h?'Ocultar':'Cambiar'","$('elegir').hidden=!h;$('cambiar').setAttribute('aria-expanded',h);$('cambiar').textContent=h?'Ocultar opciones':'Elegir raga, forma y duración'"],
 ["$('otra').onclick=()=>{cambia(ses.raga,ses.forma,ses.min,ses.inst);if(!on)decir('Otra pieza en '+ses.raga+', con ideas nuevas.')};","$('otra').onclick=()=>(ses.fijas||[]).length?lodemas():(cambia(ses.raga,ses.forma,ses.min,ses.inst),decir('Otra pieza en '+ses.raga+', con ideas nuevas. Con «Deshacer» vuelves a la anterior.'));"],
 ["for(const d of['Cuerpo','Reglas','Piezas'])","for(const d of['Cuerpo','Conceptos','Reglas','Piezas'])"],
 ["e.code==='Space'&&!/INPUT|SELECT|BUTTON|A/.test(e.target.tagName)&&!document.querySelector('dialog[open]')){e.preventDefault();tocar(!on)}","document.querySelector('dialog[open]')||/^(INPUT|SELECT|TEXTAREA)$/.test(e.target.tagName)&&e.target.type!=='range')return;if(e.ctrlKey&&!e.altKey&&/^[zy]$/i.test(e.key)){e.preventDefault();return vuelve(e.key.toLowerCase()==='y'||e.shiftKey)}if(e.code==='Space'&&!/^(BUTTON|SUMMARY|A|INPUT)$/.test(e.target.tagName)){e.preventDefault();if(!$('play').disabled)tocar(!on)}"],
 ["&&[30,45,60].includes(s.min)&&","&&DUR.includes(s.min)&&"],
 ["isFinite(g.t)&&TXG[g.tipo]);","isFinite(g.t)&&TXG[g.tipo])&&(s.cambios==null||Array.isArray(s.cambios)&&s.cambios.length<400&&s.cambios.every(validaCambio))&&(s.fijas==null||Array.isArray(s.fijas)&&s.fijas.every(i=>Number.isInteger(i)&&i>=0&&i<20));\nconst limpia=s=>({app:'nada',v:VERSION,raga:s.raga,forma:s.forma,inst:s.inst||FORMAS[s.forma].inst,min:s.min,semilla:s.semilla,gestos:s.gestos.map(g=>({t:+g.t,tipo:g.tipo})),...(s.cambios?.length?{cambios:s.cambios.map(c=>({...c}))}:{}),...(s.fijas?.length?{fijas:[...s.fijas]}:{})});"],
 [O('app.js').match(/function archivar\(\)\{[\s\S]*?(?=\nfunction abrirS)/)[0],parte('piezas.js')],
 ["if(s.v!==VERSION)decir('La receta es de otra versión: la música puede variar.');const so=","if(ocupado)return;apunta();suya=true;sel=null;const so="],
 ["poner({app:'nada',v:VERSION,raga:s.raga,forma:s.forma,inst:s.inst||FORMAS[s.forma].inst,min:s.min,semilla:s.semilla,gestos:s.gestos.map(g=>({t:+g.t,tipo:g.tipo}))},null,null,0);if(!on)$('play').textContent='Escuchar'}","poner(limpia(s),null,null,0);if(!on)$('play').textContent='Escuchar';decir(s.v!==VERSION?'La receta es de otra versión de Nāda: la música puede variar.':S.fallos?`Pieza abierta, pero ${S.fallos} de sus cambios ya no encajan y no suenan.`:'Pieza abierta.')}"],
 ["$('xSes').onclick=()=>{archivar();bajar(new Blob([JSON.stringify(conSonido(),null,1)],{type:'application/json'}),nombreArch()+'.json');$('xT').textContent='Receta guardada en Mis piezas y descargada.'};","$('xSes').onclick=()=>bajar(new Blob([JSON.stringify(conSonido(),null,1)],{type:'application/json'}),nombreArch()+'.json').then(r=>dicho(r,'Receta guardada')).catch(malo);\n$('xTxt').onclick=()=>bajar(new Blob(['\\ufeff'+escrita(S)],{type:'text/plain;charset=utf-8'}),nombreArch()+'.txt').then(r=>dicho(r,'Notas guardadas')).catch(malo);"],
 ["$('xMid').onclick=()=>{bajar(new Blob([midi(S)],{type:'audio/midi'}),nombreArch()+'.mid');$('xT').textContent='En tu programa, pon el rango de pitch bend en 24 semitonos. Sa está escrito como Do central.'};","$('xMid').onclick=()=>bajar(new Blob([midi(sinPisar(S))],{type:'audio/midi'}),nombreArch()+'.mid').then(r=>{dicho(r,'MIDI guardado');if(r)$('xT').textContent+=' En tu programa, pon el rango de pitch bend en 24 semitonos. Sa está escrito como Do central.'}).catch(malo);"],
 ["bajar(B,nom+'.wav');finW();URL.revokeObjectURL(u);$('xT').textContent=`Listo: ${nom}.wav, ${mmss(N/SR)}.`}","finW();URL.revokeObjectURL(u);$('xT').textContent='Audio listo. Elige dónde guardarlo.';bajar(B,nom+'.wav').then(r=>dicho(r,`Audio de ${mmss(N/SR)} guardado`)).catch(malo)}"],
 ["$('xWav').textContent='Exportar audio (WAV)'};","$('xWav').textContent='Audio (WAV)'};"],
 // guía: sin promesas ni órdenes al cuerpo que se lean como efecto
 ["'Las vocales son una propuesta para explorar, no un efecto asignado.'","'La vocal es solo una propuesta.'"],
 // dibujo
 ["V=16,nx=x0+(w-x0)*.66,","V=VER,nx=x0+(w-x0)*(on||t>.5?.42:.66),"],
 ["for(let i=desde(S.pulsos,t-V);i<S.pulsos.length&&S.pulsos[i].t<t+V;i++){const p=S.pulsos[i];if(p.m)continue;const x=xt(p.t);if(x<x0)continue;X.globalAlpha=.55;X.strokeStyle='#ffc94d';X.lineWidth=2;X.beginPath();X.moveTo(x,64);X.lineTo(x,h-34);X.stroke()}",parte('tala.js')],
 ["Nn[i].t<t+V*.4;i++)","Nn[i].t<t+V*.6;i++)"],
 ["X.strokeStyle='#fdf3e3';X.globalAlpha=.3;X.lineWidth=2;if(!ini)traz(true);","X.strokeStyle='#fdf3e3';X.globalAlpha=.6;X.lineWidth=2.5;if(!ini)traz(true);"],
 ["X.lineWidth=4;traz(false);\n","X.lineWidth=4;traz(false);if(!ini){nombres(t,V,xt,yc,x0,w,h);X.globalAlpha=.8;X.strokeStyle='#fdf3e3';X.lineWidth=1.5;X.beginPath();X.moveTo(nx,64);X.lineTo(nx,h-34);X.stroke();X.globalAlpha=1}\n"],
 ["const mt=c&&!['silencio','tanpura'].includes(p.id)?`Alrededor de ${nota(c.meta)}`:'';","sigueTaller(t,ini);const mt=c&&!['silencio','tanpura'].includes(p.id)?`Alrededor de ${bonita(c.meta)}`:'';"],
 ["Y.globalAlpha=1;Y.font='13px","{const o=objetivo();if(o){Y.globalAlpha=.22;Y.fillStyle='#fdf3e3';Y.fillRect(x(o.a),14,Math.max(3,x(o.b-o.a)),h-14)}Y.globalAlpha=1;Y.fillStyle='#ffc94d';for(const i of ses.fijas||[])if(S.partes[i])Y.fillRect(x(S.partes[i].t)+1,h-3,x(finParte(S,i)-S.partes[i].t)-2,3)}\n Y.globalAlpha=1;Y.font='13px"],
 ["PageDown:-120}[e.key];if(d){e.preventDefault();ir(ahora()+d)}","PageDown:-120}[e.key];if(d||/^(Home|End)$/.test(e.key)){e.preventDefault();ir(d?ahora()+d:e.key==='Home'?0:S.dur-1)}"],
 [O('app.js').match(/\{const u=leer\('ultima',null\)[\s\S]*?\}else pieza\(sug\.nombre,'contemplativa',30\)\}/)[0],parte('inicio.js')],
 ["/* ---- controles ---- */",parte("taller.js")+"\n/* ---- controles ---- */"],
 ["ir,valida};","ir,valida,tocar};"]
],true);
/* ---------------- pagina.html ---------------- */
const ELIGE=O('pagina.html').match(/<div id="elegir" hidden>[\s\S]*?<button class="lk" id="otra">Componer otra<\/button><\/div>\n/)[0],FILA='<div class="fila" id="pieza"><span id="quees"></span><button class="lk" id="cambiar" aria-expanded="false" aria-controls="elegir">Elegir raga, forma y duración</button><button class="lk" id="otra">Componer otra</button></div>\n';
hace('pagina.html','src/pagina.html',[
 [ELIGE,''],["<section id=\"esc\">",FILA+ELIGE.replace('<button class="lk" id="otra">Componer otra</button>','')+"<section id=\"esc\">"],
 ["height:min(56vh,540px);min-height:340px","height:min(50vh,520px);min-height:330px"],["width:100%;height:92px","width:100%;height:74px"],["color:var(--cr);max-width:52ch}","color:var(--cr);max-width:90ch}"],
 ["<p></p><button class=\"lk\" id=\"bCuerpo\">","<span style=\"flex:1\"></span><button class=\"lk\" id=\"bConceptos\">Conceptos</button><button class=\"lk\" id=\"bCuerpo\">"],
 ["grid-template-columns:repeat(8,1fr)","grid-template-columns:repeat(9,1fr)"],
 ["@media(max-width:900px){#dia{grid-template-columns:repeat(4,1fr)}","@media(max-width:1100px){#dia{grid-template-columns:repeat(3,1fr)}#dia button{border-radius:0!important}}@media(max-width:900px){"],
 ["#dia button{border-radius:0!important}.dos{grid-template-columns:1fr}}",".dos{grid-template-columns:1fr}}"],
 ["@media(prefers-reduced-motion",parte('estilo.css')+"\n@media(prefers-reduced-motion"],
 ["aria-label=\"Curva de la melodía en tiempo real sobre las notas del rāga\"","aria-label=\"Melodía de la pieza, que avanza con el sonido sobre las notas del rāga\""],
 ["<p id=\"pInv\">Escucha un momento. Hay un sonido que permanece mientras todo lo demás cambia.</p>","<p id=\"pInv\">Una pieza nueva, compuesta por la app. Escúchala y cambia lo que quieras.</p>"],
 ["<div class=\"fila\" id=\"barra\"><button id=\"play\">Escuchar</button><span id=\"quees\"></span><button class=\"lk\" id=\"cambiar\" aria-expanded=\"false\" aria-controls=\"elegir\">Cambiar</button></div>","<div class=\"fila\" id=\"barra\"><button id=\"play\">Escuchar</button><p id=\"que\"></p><label class=\"zo\">Ver <input type=\"range\" id=\"ver\" min=\"8\" max=\"60\" step=\"2\"><span id=\"verT\"></span></label></div>"],
 ["<div id=\"aviso\" role=\"status\">",parte('taller.html')+"\n<div id=\"aviso\" role=\"status\">"],
 ["<summary>Sonido, compañía y descarga</summary>","<summary>Sonido, guía y archivos</summary>"],
 ["<h3>Compañía</h3>","<h3>Guía de escucha</h3>"],
 ["<h3>Llevártela</h3><div class=\"fila\"><button class=\"lk\" id=\"xWav\">Exportar audio (WAV)</button><button class=\"lk\" id=\"xMid\">Exportar MIDI</button><button class=\"lk\" id=\"xSes\">Guardar receta</button></div>","<h3>Guardar en un archivo</h3><div class=\"fila\"><button class=\"lk\" id=\"xWav\">Audio (WAV)</button><button class=\"lk\" id=\"xMid\">MIDI</button><button class=\"lk\" id=\"xTxt\">Notas escritas (TXT)</button><button class=\"lk\" id=\"xSes\">Receta de Nāda</button></div>"],
 ["<dialog id=\"dReglas\">",parte('conceptos.html')+"\n<dialog id=\"dReglas\">"],
 ["<p>Una receta guarda el raga, la forma y la semilla. Con ella la app reconstruye la misma música.</p>","<p>Cada pieza guarda sus decisiones, no el sonido. Con ellas la app reconstruye la misma música, cambios incluidos. Las piezas están en este equipo; para llevarlas a otro, guarda la receta en un archivo.</p>"],
 ["Abrir una receta<input","Abrir una receta de un archivo<input"]
],true);
/* ---------------- Maestros ---------------- */
hace('maestros.html','app/ui/maestros.html',[
 ["<button class=\"lk\" id=\"datos\">Raga y Sa</button></div>","<a class=\"lk\" id=\"nuevo\" style=\"color:inherit\" hidden>Componer algo nuevo en este raga</a><button class=\"lk\" id=\"datos\">Raga y Sa</button></div>"]],true);
hace('maestros.js','app/ui/maestros.js',[
 ["/* raga y Sa */\n","/* raga y Sa */\n/* ragas que Componer conoce, con el nombre que les da AUTRIM. Solo viaja el nombre del raga: nada de la grabación */\nconst COMPONE={Bhairav:'Bhairav',Deshkar:'Deshkar','Miyan ki todi':'Todi',Bhimpalasi:'Bhimpalasi',Marva:'Marwa',Yaman:'Yaman',Bhupali:'Bhoopali',Kamod:'Kamod',Malkauns:'Malkauns'};\n"],
 ["function datos(){viste();estudio();const r=raga(F.raga);","function datos(){viste();estudio();const r=raga(F.raga),nu=r&&COMPONE[r.n];$('nuevo').hidden=!nu;if(nu){$('nuevo').href='/componer?raga='+nu;$('nuevo').title='Música nueva con las reglas del raga. No copia esta grabación.'}"]
],false);
console.log('hecho');
