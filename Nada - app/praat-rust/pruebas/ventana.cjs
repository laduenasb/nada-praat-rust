const assert=require('node:assert/strict'),path=require('path');
(async()=>{
 const {ev,s,esp,cierra,log}=await require('../../pruebas/cdp.cjs')();
 try{
  for(let i=0;i<40;i++){if(await ev("return document.readyState==='complete'&&!!document.getElementById('run')")===true)break;await esp(150)}
  const doc=await s('DOM.getDocument');
  const field=await s('DOM.querySelector',{nodeId:doc.result.root.nodeId,selector:'#file'});
  await s('DOM.setFileInputFiles',{nodeId:field.result.nodeId,files:[path.resolve('../../Laboratorio/Nada-ragas/banco-sintetico/Bhairav_chau_todo.wav')]});
  await ev("document.getElementById('run').click()");
  for(let i=0;i<100;i++){
   if(await ev("return !document.getElementById('run').disabled")===true)break;
   await esp(200);
  }
  const msg=await ev("return document.getElementById('status').textContent");
  console.log(msg,log);assert(msg.includes('valores'));
  assert.equal(await ev("return data.times.length===data.values.length&&data.values.length>100&&data.values.every(Number.isFinite)"),true);
  assert.equal(await ev("sel=[1,2];overlay();$('zoom').click();const z=view[0]===1&&view[1]===2;$('back').click();return z&&view[0]===0&&!$('csv').disabled"),true);
  assert.equal(await ev("audio.currentTime=3;await audio.play();await new Promise(r=>setTimeout(r,400));audio.pause();return audio.currentTime>3.05"),true);
  const spec=await ev("sel=[2,3];await $('sgRun').onclick();return $('sgMsg').textContent");
  console.log('Espectrograma',spec);assert(spec.includes('2.000')&&spec.includes('3.000'));
  assert(!log.some(x=>x.startsWith('EXC')));
  console.log('Carga, cálculo, zoom, retorno y reproducción correctos');
 } finally {cierra()}
})().catch(e=>{console.error(e);process.exitCode=1})
