// Abre un Chrome sin ventana, con perfil propio y desechable, y devuelve el mismo manejador que cdp.cjs
const{spawn}=require('child_process'),p=require('path'),fs=require('fs');process.env.PUERTO=process.env.PUERTO||'9360';
module.exports=async(url,tam='1280,1000')=>{const perfil=p.join(__dirname,'../perfil-'+Date.now()),c=spawn('C:/Program Files/Google/Chrome/Application/chrome.exe',['--headless=new','--remote-debugging-port='+process.env.PUERTO,'--user-data-dir='+perfil,'--autoplay-policy=no-user-gesture-required','--no-first-run','--mute-audio','--window-size='+tam,url],{stdio:'ignore'});
 const w=await require('../../../../Nada - app/pruebas/cdp.cjs')();return{...w,fin:async()=>{try{w.s('Browser.close')}catch(e){}await new Promise(r=>setTimeout(r,1500));c.kill();fs.rmSync(perfil,{recursive:true,force:true,maxRetries:5,retryDelay:400})}}};
module.exports.url=require('url').pathToFileURL(p.join(__dirname,'../Nada - Raga electronico.html')).href;
