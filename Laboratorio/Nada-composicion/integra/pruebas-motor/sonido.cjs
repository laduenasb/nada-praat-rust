// node pruebas/sonido.cjs raga forma [min] [desde] [hasta] [salida.wav] [instrumento] [solo capa]
const fs=require('fs'),path=require('path'),src=path.join(__dirname,'../src/');
const M=new Function(['ragas.js','compositor.js','auditor.js','interprete.js','fisica.js','solista.js','sinte.js','ajustes.js'].map(f=>fs.readFileSync(src+f,'utf8')).join('\n')+'\nreturn{componer,nuevaSesion,Sinte,ajustes,FORMAS,interpretar}')();
const [,,raga='Yaman',forma='khayal',min='30',a='0',b,sal,ins,solo]=process.argv,sr=44100,S=M.componer(M.nuevaSesion(raga,forma,+min,'prueba',ins)),I=M.interpretar(S,S.ses.inst);
const tb=Date.now(),s=new M.Sinte(sr,M.ajustes(raga,S.ses.inst));console.log('banco',Date.now()-tb,'ms');if(solo){for(const k in s.mez)if(!['brillo','sala',...solo.split('+')].includes(k))s.mez[k]=0;s.act={...s.mez}}s.cargar(I);s.ir(+a);const hasta=+b||S.dur,N=Math.round((hasta-a)*sr),B=sr*10|0,L=new Float32Array(B),R=new Float32Array(B);
let pk=0,e=0,nan=0,salto=0,pl=0,sil=0,maxsil=0,mudos=0;const fd=sal?fs.openSync(sal,'w'):0,x0=Date.now();
if(fd){const h=Buffer.alloc(44);h.write('RIFF',0);h.writeUInt32LE(36+N*4,4);h.write('WAVEfmt ',8);h.writeUInt32LE(16,16);h.writeUInt16LE(1,20);h.writeUInt16LE(2,22);h.writeUInt32LE(sr,24);h.writeUInt32LE(sr*4,28);h.writeUInt16LE(4,32);h.writeUInt16LE(16,34);h.write('data',36);h.writeUInt32LE(N*4,40);fs.writeSync(fd,h)}
const niv=[];for(let o=0;o<N;o+=B){const n=Math.min(B,N-o);s.render(L,R,n);const buf=fd&&Buffer.alloc(n*4);let q=0;
 for(let i=0;i<n;i++){const l=L[i],r=R[i];if(!isFinite(l)||!isFinite(r))nan++;pk=Math.max(pk,Math.abs(l),Math.abs(r));q+=l*l;salto=Math.max(salto,Math.abs(l-pl));pl=l;if(fd){buf.writeInt16LE(l*32767|0,i*4);buf.writeInt16LE(r*32767|0,i*4+2)}}
 niv.push(Math.round(10*Math.log10(q/n+1e-12)));if(fd)fs.writeSync(fd,buf)}
const sg=(Date.now()-x0)/1000;console.log(raga,forma,{segundos:N/sr,tarda:+sg.toFixed(1),vecesReal:+(N/sr/sg).toFixed(0),pico:+pk.toFixed(3),nan,saltoMax:+salto.toFixed(3),partes:S.partes.map(p=>p.id+'@'+Math.round(p.t)).join(' ')});console.log('dB cada 10 s:',niv.filter((_,i)=>niv.length<40||i%6===0).join(' '));
