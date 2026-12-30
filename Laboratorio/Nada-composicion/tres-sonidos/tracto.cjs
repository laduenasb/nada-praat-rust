/* Nivel y rapidez del tracto que se mueve frente al fijo, y que cambiar de vocal no haga clic. node tracto.cjs */
const fs=require('fs'),p=require('path');const{Solista}=new Function(['fisica','solista'].map(f=>fs.readFileSync(p.join(__dirname,'../integra/src',f+'.js'),'utf8')).join('\n')+'\nreturn{Solista}')();
const sr=44100;const da=(vo,f,seg=3)=>{const s=new Solista(sr,'voz',140,1),N=Math.floor(seg*sr/32)*32,o=new Float32Array(N),b=new Float32Array(32);s.exacto=true;for(let i=0;i<N;i+=32){s.vocal&&s.vocal(vo,i/sr);s.bloque(b,32,f,.6,.5);o.set(b,i)}return o};
const db=(o,a=.5,z=3)=>{let e=0,n=0;for(let i=Math.floor(a*sr);i<z*sr&&i<o.length;i++){e+=o[i]*o[i];n++}return 10*Math.log10(e/n)},pico=o=>o.reduce((m,x)=>Math.max(m,Math.abs(x)),0);
for(const f of[110,165,220,330,440])console.log(f,'fija',db(da(null,f)).toFixed(1),...'aAeioumnlr'.split('').map(v=>v+' '+db(da([[0,v,.03]],f)).toFixed(1)));
let t=Date.now();da(null,200,30);const a=Date.now()-t;t=Date.now();da([[0,'a',.03],[5,'i',.1]],200,30);console.log('ms por 30 s: fija',a,'móvil',Date.now()-t);
// clic: energía por encima de 8 kHz en el cambio frente a la vocal quieta
const hf=o=>{let m=0;const L=[];for(let k=0;k+441<o.length;k+=441){let e=0;for(let i=k+3;i<k+441;i++){const d=o[i]-3*o[i-1]+3*o[i-2]-o[i-3];e+=d*d}L.push(e)}L.sort((x,y)=>x-y);return[L[Math.floor(L.length*.5)],L[L.length-2]]};
const q=[];for(let i=0;i<14;i++)q.push([.5+i*.17,'aienouml'[i%8],.03]);console.log('chasquidos: quieta',hf(da([[0,'a',.03]],200)).map(x=>x.toExponential(1)),'cambiando',hf(da([[0,'a',.03],...q],200)).map(x=>x.toExponential(1)),'pico',pico(da(q,200)).toFixed(2),pico(da(null,200)).toFixed(2));
