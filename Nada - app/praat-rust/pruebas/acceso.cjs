const assert=require('node:assert/strict');
(async()=>{
 const {ev,esp,cierra,log}=await require('../../pruebas/cdp.cjs')();
 try{
  for(let n=0;n<50;n++){
   const state=await ev("if(location.pathname==='/sonido')return !!document.querySelector('#praatRust:not([hidden])');if(document.readyState==='complete'&&location.pathname==='/')location.href='/sonido';return false");
   if(state===true)break;
   await esp(200);
  }
  const ok=await ev("return location.pathname==='/sonido'&&!document.getElementById('praatRust').hidden&&typeof document.getElementById('praatRust').onclick==='function'&&(await (await fetch('/api/modulo-praat')).json())===true");
  console.log('Acceso desde Laboratorio',ok,log);assert.equal(ok,true)
 }finally{cierra()}
})().catch(e=>{console.error(e);process.exitCode=1})
