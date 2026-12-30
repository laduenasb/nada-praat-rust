// node entera.cjs raga forma semilla salida.wav [inst] : una pieza entera de 30 min en WAV mono a 16 kHz, para medir su forma
const fs=require('fs'),M=require('./guia.cjs');const[,,raga,forma,sem,sal,inst='bansuri',son='sarangi']=process.argv;
const S=M.componer(M.nuevaSesion(raga,forma,30,sem,inst)),I=M.interpretar(S,inst),sr=44100,s=new M.Sinte(sr,M.ajustes(raga,son));s.cargar(I);s.ir(0);
const N=sr*1800,o=[],B=sr*10;let c=0,a1=0,a2=0,fase=0;const k=1-Math.exp(-2*Math.PI*6500/sr),paso=sr/16000;let prev=0,pos=0;
for(let i=0;i<N;i+=B){const L=new Float32Array(B),R=new Float32Array(B);s.render(L,R,B);for(let j=0;j<B;j++){a1+=k*((L[j]+R[j])/2-a1);a2+=k*(a1-a2);if(pos<=i+j){o.push(a2);pos+=paso}}}
const b=Buffer.alloc(44+o.length*2);b.write('RIFF',0);b.writeUInt32LE(36+o.length*2,4);b.write('WAVEfmt ',8);b.writeUInt32LE(16,16);b.writeUInt16LE(1,20);b.writeUInt16LE(1,22);b.writeUInt32LE(16000,24);b.writeUInt32LE(32000,28);b.writeUInt16LE(2,32);b.writeUInt16LE(16,34);b.write('data',36);b.writeUInt32LE(o.length*2,40);o.forEach((x,i)=>b.writeInt16LE(Math.round(Math.max(-1,Math.min(1,x))*32767),44+i*2));fs.writeFileSync(sal,b);console.log(sal,M.ajustes(raga,son).sa)
