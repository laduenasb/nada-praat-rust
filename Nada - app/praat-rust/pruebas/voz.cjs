// Ensayo de la sección de altura y voz en la ventana real. Se ejecuta igual que ventana.cjs.
const assert=require('node:assert/strict'),path=require('path');
(async()=>{
 const {ev,s,esp,cierra,foto,log}=await require('../../pruebas/cdp.cjs')();
 try{
  for(let i=0;i<40;i++){if(await ev("return document.readyState==='complete'&&!!document.getElementById('vzRun')")===true)break;await esp(150)}
  const measure=()=>ev("await $('vzForm').onsubmit(new Event('submit',{cancelable:true}));return $('vzMsg').textContent");
  assert((await measure()).includes('Primero elige'));
  const doc=await s('DOM.getDocument');
  const field=await s('DOM.querySelector',{nodeId:doc.result.root.nodeId,selector:'#file'});
  await s('DOM.setFileInputFiles',{nodeId:field.result.nodeId,files:[path.resolve(process.argv[2])]});
  await ev("await $('form').onsubmit(new Event('submit',{cancelable:true}));return true");
  let m=await measure();console.log(m);
  assert(m.startsWith('Tramo de 0.000 a '),m);
  console.log(await ev("return $('vzTable').tBodies[0].innerText"));
  assert.equal(await ev("return $('vzOut').hidden"),false);
  await ev("$('vzOut').scrollIntoView();return 1");if(process.argv[3])await foto(process.argv[3]);
  // Los pulsos enviados a jitter deben reproducir el mismo valor.
  const r=await ev("const a=$('vzTable').rows[5].cells[1].textContent;$('vzPulses').click();await $('jtForm').onsubmit(new Event('submit',{cancelable:true}));return [a,$('jtOut').tBodies[0].textContent]");
  const shown=r[0].split(' %')[0];console.log(shown,r[1].slice(0,120));assert(r[1].includes(shown.slice(0,4)),'jitter distinto');
  await ev("$('vzAmps').click();await $('shForm').onsubmit(new Event('submit',{cancelable:true}));return 1");
  assert.equal(await ev("return $('shOut').hidden"),false);
  m=await ev("sel=[1,2];overlay();for(const v of ['formants','harmonicity','pitch']){$('vzView').value=v;$('vzView').onchange()};await $('vzForm').onsubmit(new Event('submit',{cancelable:true}));return $('vzMsg').textContent");
  assert(m.startsWith('Tramo de 1.000 a 2.000'),m);
  m=await ev("$('vzFloor').value='900';await $('vzForm').onsubmit(new Event('submit',{cancelable:true}));return $('vzMsg').textContent");
  assert(m.includes('altura máxima'),m);
  assert(!log.some(x=>x.startsWith('EXC')),log.join());
  console.log('Medidas, tramo elegido, envío a jitter y shimmer y errores correctos');
 }finally{cierra()}
})().catch(e=>{console.error(e);process.exitCode=1})
