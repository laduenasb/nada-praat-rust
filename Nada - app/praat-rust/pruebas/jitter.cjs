// Ensayo de la sección de jitter en la ventana real. Se ejecuta igual que ventana.cjs.
const assert=require('node:assert/strict');
(async()=>{
 const {ev,esp,cierra,log}=await require('../../pruebas/cdp.cjs')();
 try{
  for(let i=0;i<40;i++){if(await ev("return document.readyState==='complete'&&!!document.getElementById('jtRun')")===true)break;await esp(150)}
  const measure=async text=>{
   await ev(`$('jtText').value=${JSON.stringify(text)};await $('jtForm').onsubmit(new Event('submit',{cancelable:true}));return true`);
   return {msg:await ev("return $('jtMsg').textContent"),hidden:await ev("return $('jtOut').hidden"),table:await ev("return $('jtOut').tBodies[0].textContent")};
  };
  // Periodos de 10, 11, 10, 11 y 10 ms.
  let r=await measure('0.100 0.110 0.121 0.131 0.142 0.152');
  console.log(r);
  assert.equal(r.hidden,false);
  assert(r.msg.includes('lista escrita')&&r.msg.includes('5 periodos'));
  for(const v of ['9.61538 %','1000 µs','6.41026 %','3.84615 %','19.2308 %','10.4 ms'])assert(r.table.includes(v),v);
  r=await measure('File type = "ooTextFile"\nObject class = "PointProcess"\n\n0\n1\n3\n0.1\n0.11\n0.12\n');
  assert(r.msg.includes('PointProcess de Praat')&&r.msg.includes('2 periodos'),r.msg);
  assert(r.table.includes('indefinido'));
  r=await measure('0,1 0,2');
  assert.equal(r.hidden,true);assert(r.msg.includes('punto decimal'),r.msg);
  assert(!log.some(x=>x.startsWith('EXC')));
  console.log('Lista, archivo de Praat, indefinidos y errores correctos');
 }finally{cierra()}
})().catch(e=>{console.error(e);process.exitCode=1})
