// Native WebView2 smoke test. Only launch against a disposable NADA_DATOS library.
// Con NADA_DATOS (la misma carpeta desechable de la app) escribe en ella trazas sintéticas y prueba también la comparación con AUTRIM.
const assert=require('node:assert/strict'),fs=require('fs'),path=require('path');
const BIB=process.env.NADA_DATOS&&path.join(process.env.NADA_DATOS,'biblioteca');
if(BIB&&/Nada - Estudio|AppData.Local.Nada/i.test(BIB))throw Error('Solo en una biblioteca desechable');
const lee=(id,t)=>JSON.parse(fs.readFileSync(path.join(BIB,id+'.'+t+'.json'),'utf8'));
/* Una curva «de AUTRIM» hecha con nuestra medida y con fallos conocidos: otra octava, otra nota, huecos de una y de otra. */
function sintetica(id,{sha256,sa,rotulo}){
 const m=lee(id,'medida'),c=new Int16Array(new Uint8Array(Buffer.from(m.c,'base64')).buffer),e=Buffer.from(m.e,'base64'),k=12000*Math.log2(m.sa/sa),v=new Int16Array(m.n).fill(-32000);
 for(let i=0;i<m.n;i++)if(e[i])v[i]=Math.round(c[i]+k);
 const L=[];for(let i=1000,j=0;j<4&&i<m.n-9000;i++){let n=0;while(n<120&&e[i+n])n++;if(n===120){L.push(i);i+=1500;j++}}
 L.forEach((a,j)=>{for(let i=a;i<a+120;i++)v[i]=j===0?v[i]+12000:j===1?v[i]+3000:j===2?-32000:v[i]});
 let mudo=L[3]+200;while(mudo<m.n-60&&e.subarray(mudo,mudo+50).some(x=>x))mudo++;if(mudo<m.n-60)v.fill(0,mudo,mudo+50);
 const T={v:1,archivo:lee(id,'ficha').relativo,sha256,sa,sa_rotulo:rotulo,n:m.n,paso:.01,desfase:.05,c:Buffer.from(v.buffer).toString('base64'),resumen:{comunes:1},sam:[8,16,24,32],khali:[12,20,28],vibhag:[10,14,18,22,26,30],valido:[[0,m.n/100-20]]};
 fs.writeFileSync(path.join(BIB,id+'.autrim.json'),JSON.stringify(T));return{L,mudo}
}
(async()=>{
 const {ev,esp,log,cierra}=await require('./cdp.cjs')();
 async function check(k,code){
  const r=await ev(code);console.log(k,r);assert.equal(r,true,k);
 }
const espera=x=>ev(`for(let k=0;k<200&&!(${x});k++)await new Promise(r=>setTimeout(r,60));return !!(${x})`);
 async function autrim(){
  const id=n=>ev(`return lista.find(x=>x.raga===${JSON.stringify(n)}).id`),sha=i=>ev(`return referencias[lista.find(x=>x.id==='${i}').relativo].sha256`);
  const L=await id('Lalit'),B=await id('Basant mukhari'),A=await id('Abhogi');
  const S=sintetica(L,{sha256:await sha(L),sa:139.4,rotulo:139});
  sintetica(B,{sha256:await sha(B),sa:131.4,rotulo:139});sintetica(A,{sha256:'0'.repeat(64),sa:200,rotulo:200});
  await ev(`const f=await api('ficha?id=${L}');for(const k of ['correcciones','sams','samsFuente','sa'])delete f[k];await api('ficha?id=${L}',f)`);
  await check('otro archivo no se compara', `await carga('${A}');return await(async()=>{for(let k=0;k<200&&!hashLocal;k++)await new Promise(r=>setTimeout(r,60));return !$('autrim').hidden&&$('sigA').disabled&&ta===null&&$('oAut').hidden&&$('totA').textContent.includes('otro archivo')})()`);
  await ev(`await carga('${L}')`);assert(await espera('CA&&el.readyState>0'),'carga la traza');
  await check('clases esperadas', `const q=N.cuenta(D,CA);console.info(q);return q.octava>0&&q.otra>0&&q.solo_nada>=120&&q.solo_autrim>=45&&q.a50>95&&Math.abs(q.mediana_abs)<.2`);
  await check('fuera de valido no cuenta', `const i=D.n-1900;let nada=0;for(let j=i;j<D.n;j++)nada+=CA.k[j]===5;const sin=N.compara(D,ta,undefined);return nada===0&&!sin.k.includes(5)&&sin.k.includes(8)`);
  await check('interruptor', `ponVerA(true);$('verA').click();const no=!verA&&$('leyA').hidden;$('verA').click();return no&&verA&&!$('leyA').hidden&&$('verA').getAttribute('role')==='switch'`);
  await check('mismos hercios', `const i=${S.L[3]+40};return Math.abs(1200*Math.log2(D.sa*2**((ta[i]+D.dr[i])/1200)/(traza.sa*2**(traza._v[i]/12000))))<.01`);
  await check('siguiente desacuerdo', `va(0);$('tipoA').value='octava';$('tipoA').onchange();$('sigA').click();const o=Math.abs(sel[0]-${S.L[0]/100})<.03&&$('difA').textContent.includes('Otra octava')&&$('difA').textContent.includes('grave')===false;$('tipoA').value='otra';$('tipoA').onchange();va(0);$('sigA').click();const n=Math.abs(sel[0]-${S.L[1]/100})<.03&&/300 cents más arriba/.test($('difA').textContent);$('tipoA').value='octava';$('tipoA').onchange();va(0);$('sigA').click();await new Promise(r=>setTimeout(r,900));const i=Math.round(ultA.a*100)+50,cabe=[D.c[i],ta[i]].every(c=>Math.abs(c-cen)<850);if(!cabe)return ['no cabe',cen];return o&&n||[sel,$('difA').textContent]`);
  await check('siguiente avanza y da la vuelta', `$('tipoA').value='desacuerdo';$('tipoA').onchange();va(0);$('sigA').click();const a=sel[0];$('sigA').click();const b=sel[0];$('sigA').click();return a===${S.L[0]/100}&&b===${S.L[1]/100}&&sel[0]===a&&$('difA').textContent.includes('Vuelta')||[a,b,sel]`);
  await check('cobertura', `$('tipoA').value='cobertura';$('tipoA').onchange();va(0);const v=[];for(let k=0;k<CA.L.filter(x=>x.k>4).length;k++){$('sigA').click();v.push($('difA').textContent)}return v.some(x=>x.includes('Solo dibuja Nāda'))&&v.some(x=>x.includes('Solo dibuja AUTRIM'))&&$('sigA').textContent.includes('solo una')`);
  await check('el Sa no cambia el acuerdo', `const f=()=>JSON.stringify(N.cuenta(D,CA)),a=f();for(const s of [139,100,277.3]){ponSa(s);if(f()!==a)return [s,a,f()]}$('restaurar-sa').click();return f()===a`);
  await check('ventanas de 10 s', `estudio();const t=[...$('ventanas').children].map(b=>b.querySelector('small').textContent);$('ventanas').children[1].click();return t.every(x=>x.startsWith('AUTRIM'))&&t.some(x=>/\\d %/.test(x))&&$('lectura').textContent.includes('Con AUTRIM')`);
  await check('usar la curva aquí', `const a=${S.L[1]},b=a+120,n0=NT.length;window.antes=JSON.stringify(N.cuenta(D,CA));mae.sel(a/100,b/100);$('oAut').click();const q=N.cuenta(D,CA),c=F.correcciones.at(-1);return c.op==='autrim'&&c.cuadros===120&&q.usados===120&&q.otra===0&&D.c.slice(a,b).every((x,i)=>Math.abs(x-ta[a+i])<.02)&&D.e[a+5]===2&&$('totA').textContent.includes('no cuentan')||[c.op,q]`);
  await check('su altura no depende del Sa ni de la traza', `const i=${S.L[1]+50},h=()=>D.sa*2**((D.c[i]+D.dr[i])/1200),a=h();ponSa(100);const b=h();const z=traza;traza=null;rehaz();const c=h();traza=z;$('restaurar-sa').click();return Math.abs(a-b)<.05&&Math.abs(a-c)<.05||[a,b,c]`);
  await check('origen en lo exportado', `if(!NT.some(n=>n.o)||NT.some(n=>n.o&&(n.t<${S.L[1]/100-.2}||n.t>${S.L[1]/100+1.2})))return 'notas sin origen';const j=JSON.parse(JSON.stringify(informeEstudio())),c=j.correcciones.at(-1),t=N.textGrid(D,NT,[3],[3]);return c.procedencia.sha256===hashLocal&&/imagen/.test(c.procedencia.fuente)&&j.comparacionAutrim.total.usados===120&&j.comparacionAutrim.ventanas.length===ventanas().length&&N.csv(NT).includes('leída de AUTRIM')&&N.texto(NT).includes('*')&&t.includes('origen de la altura')&&N.samsDe(t).length===1&&new TextDecoder('latin1').decode(N.midi(D)).includes('AUTRIM: empieza')`);
  await check('deshacer la curva', `$('aviso').querySelector('button').click();return !(F.correcciones||[]).length&&JSON.stringify(N.cuenta(D,CA))===antes&&!N.deOtro(D).length`);
  await check('deshacer con Ctrl+Z', `mae.sel(20,21);document.querySelector('[data-o=calla]').click();mae.sel(22,23);document.querySelector('[data-o=calla]').click();const z=()=>document.body.dispatchEvent(new KeyboardEvent('keydown',{key:'z',ctrlKey:true,bubbles:true}));z();const uno=F.correcciones.length===1&&!!$('aviso').querySelector('button');z();return uno&&!(F.correcciones||[]).length`);
  await check('sam de AUTRIM', `F.sams=[];$('samA').click();const j=informeEstudio();return F.sams.join()==='8,16,24,32'&&/imagen/.test(F.samsFuente.fuente)&&j.procedenciaSam.marcas.length===4&&j.procedenciaSam.delUsuario.length===0&&$('rR').textContent.includes('AUTRIM')`);
  await check('sam: deshacer', `$('aviso').querySelector('button').click();return !F.sams.length&&!F.samsFuente`);
  await check('sam: pide confirmar y conserva los del usuario', `F.sams=[8.1,40];$('samA').click();const pide=!$('confA').hidden&&F.sams.length===2&&document.activeElement===$('samSi');$('samNo').click();const no=F.sams.length===2&&$('confA').hidden;$('samA').click();$('samSi').click();return pide&&no&&F.sams.join()==='8.1,16,24,32,40'&&informeEstudio().procedenciaSam.delUsuario.join()==='8.1,40'||F.sams`);
  await check('persiste', `mae.sel(${S.L[1]/100},${S.L[1]/100+1.2});$('oAut').click();await escrituras;await carga('${L}');for(let k=0;k<200&&!CA;k++)await new Promise(r=>setTimeout(r,60));return N.cuenta(D,CA).usados===120&&F.samsFuente.marcas.length===3`);
  await check('teclado: I, F y espacio en el resumen', `const k=(x,t=document.body)=>{const e=new KeyboardEvent('keydown',{key:x,code:x===' '?'Space':'',bubbles:true,cancelable:true});t.dispatchEvent(e);return e.defaultPrevented};va(5);k('i');va(7);k('f');const s=sel.join();k('Escape');return s==='5,7'&&sel===null&&!k(' ',document.querySelector('#estudio summary'))&&!on`);
  await ev(`await carga('${B}')`);assert(await espera('CA&&el.readyState>0'),'carga la segunda traza');
  await check('Sa de la curva frente al rótulo', `F.edicion='si';estudio();const t=$('eje').textContent;$('usar-eje').click();return D.sa===131.4&&t.includes('El rótulo del vídeo dice 139 Hz, pero su curva encaja con el sonido en 131,4 Hz')&&$('eje').textContent.includes('actual 0 cents')&&!$('resumen-medida').textContent.includes('Revisar Sa')||[D.sa,t]`);
  await check('avisos con el mismo Sa', `ponSa(139);const a=$('resumen-medida').textContent.includes('vídeo 131,4 Hz');delete F.observacion;$('validar-sa').click();const b=$('aviso-sa').textContent.includes('50 cents');$('restaurar-sa').click();return a&&b`);
 }
 try{
  for(let n=0;n<90&&!await ev("return !!window.mae?.e.lista.length");n++)await esp(300);
  await check('aislamiento', "return !!window.mae && lista.length===112 && RG.length===85");
  await check('propuesta inicial', "for(let k=0;k<100&&!F;k++)await new Promise(r=>setTimeout(r,50));return F?.raga==='Bibhas'");
  await check('carga', "await carga(lista.find(x=>x.raga==='Bibhas').id);return D.n>0 && !!url && !med.praat");
  for(let n=0;n<100&&!await ev("return !!hashLocal&&el.readyState>0");n++)await esp(150);
  await check('SHA-256', "return hashLocal===referencias[F.relativo].sha256");
  await check('bloquear otro archivo', "const h=hashLocal;hashLocal='otro';F.edicion='si';estudio();const ok=$('usar-eje').disabled&&[...$('guia').children].every(x=>x.disabled);hashLocal=h;estudio();return ok");
  await check('vídeo', "$('estudio').open=true;$('ver-video').click();return !el.hidden&&el.videoWidth>0&&Math.abs(el.duration-dur())<1");
  await check('vínculo', "$('vinculo').value='';$('vinculo').onchange();return $('guia').children.length>0&&[...$('guia').children].every(x=>x.disabled)");
  await check('comprobar salto', "$('vinculo').value='si';$('vinculo').onchange();$('guia').children[0].click();return Math.abs(tv-6.1)<.1&&Math.abs(sel[1]-9.1)<.01");
  await check('Sa del vídeo', "const s=saVideo().sa;$('usar-eje').click();return D.sa===+s.toFixed(2)&&(trazaVale()||s===156)");
  await check('tres saltos', "for(const k of [0,Math.floor(ventanas().length/2),ventanas().length-1]){$('ventanas').children[k].click();for(let i=0;i<100&&el.seeking;i++)await new Promise(r=>setTimeout(r,50));if(Math.abs(el.currentTime-10*k)>.10||el.seeking)return [k,el.currentTime,el.seeking,el.readyState]}return true");
  await check('reproducción', "va(3);await toca();await new Promise(r=>setTimeout(r,700));para();return el.currentTime>3.1");
  await check('timbres', "for(const i of ['trazo','bansuri','sarangi','veena']){await ponI(i);if(!listo)return false}await ponI('');return true");
  await check('revisión con discrepancia', "ponSa(139);$('validar-sa').click();const aviso=$('aviso-sa').textContent.includes('50 cents');$('criterio').value='Revisión temporal';$('criterio').onchange();$('validar-sa').click();return aviso&&F.saRevisado===139");
  await check('Sa', "for(const c of [-100,100,702]){ponSa(med.sa*2**(c/1200));if(!$('aviso-sa').textContent.includes('Comprueba'))return false}$('restaurar-sa').click();$('validar-sa').click();return D.sa===med.sa&&F.saRevisado===med.sa");
  await check('corrección y sam', "va(3);$('tala').value='Tilvada';$('tala').onchange();sam();mae.sel(3,6);document.querySelector('[data-o=calla]').click();return F.sams.includes(3)&&F.correcciones.at(-1).op==='calla'&&D.e.slice(300,600).every(x=>!x)");
  await check('exportaciones', "return N.csv(NT).length>50&&N.texto(NT).length>5&&N.midi(D).length>10&&N.pitchTier(D).length>20&&N.samsDe(N.textGrid(D,NT,F.sams)).includes(3)&&JSON.parse(JSON.stringify(informeEstudio())).tramosOriginales.reduce((n,t)=>n+t.cuadros.reduce((a,b)=>a+b),0)===D.n");
  await check('persistencia', "const id=F.id;await carga(lista.find(x=>x.raga==='Abhogi').id);if(!$('guia').children[0].disabled)return false;await carga(id);return !!F.observacion&&F.tala==='Tilvada'&&F.sams.includes(3)&&F.edicion==='si'&&F.correcciones.at(-1).op==='calla'");
  await check('sin traza no hay capa', "const id=lista.find(x=>x.raga==='Bihag')?.id||lista[5].id;const a=window.fetch;window.fetch=(r,...z)=>String(r).startsWith('/api/autrim?')?Promise.reject(Error('no')):a(r,...z);await carga(id);window.fetch=a;return $('autrim').hidden&&$('oAut').hidden&&ta===null&&informeEstudio().comparacionAutrim===null");
  if(!BIB)console.log('AUTRIM: sin NADA_DATOS, no probado');else await autrim();
  await check('componer', "return (await(await fetch('/componer')).text()).includes('Maestros')");
  console.log(log);assert(!log.some(s=>s.startsWith('EXC')))
 }finally{cierra()}
})().catch(e=>{console.error(e);process.exitCode=1})
