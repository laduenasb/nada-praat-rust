// node nada.cjs <interprete.js> <salida> [semillas] [optica 0|1]: mide lo que pronuncia interpretar() con el mismo medidor
const fs=require('fs'),path=require('path'),{mide,optica,Notas,med,pct,SW,RAIZ}=require('./mide.cjs');const src=path.join(RAIZ,'Nada - codigo/src/');
const carga=int=>new Function(['ragas.js','compositor.js'].map(f=>fs.readFileSync(src+f,'utf8')).join('\n')+'\n'+fs.readFileSync(int,'utf8')+'\nreturn{RAGAS,componer,nuevaSesion,interpretar,centsR,vecinas}')();
/* el sintetizador añade su propio temblor de mano (solista.js, bloque de 32 muestras): se suma aquí para medir lo que de verdad suena */
const MANO={bansuri:21,voz:38,sarangi:27};
function mano(n,k){let s=22222;const R=()=>{s^=s<<13;s^=s>>>17;s^=s<<5;return(s>>>0)/2147483648-1},o=new Float32Array(n),pa=44100/32/100;let a=0,b=0,j=0;for(let i=0;i<n;i++){for(;j<(i+1)*pa;j++){a+=R()*.09-a*.012;b+=(a-b)*.1}o[i]=b*k}return o}
function raster(I,dur,opt=true){const n=Math.ceil(dur*100),x=new Float32Array(n),am=new Float32Array(n),tm=mano(n,opt==='sin'?0:(module.exports.MANO||MANO)[I.ins]||0);for(const q of I.notas){const a=Math.max(0,Math.ceil(q.t*100)),b=Math.min(n,Math.ceil((q.t+q.d)*100));let i=0,j=0;const P=q.p,A=q.a;for(let k=a;k<b;k++){const u=k/100-q.t;while(i<P.length-1&&P[i+1][0]<=u)i++;while(j<A.length-1&&A[j+1][0]<=u)j++;const l=(L,i)=>i>=L.length-1?L[L.length-1][1]:u<=L[i][0]?L[i][1]:L[i][1]+(L[i+1][1]-L[i][1])*(u-L[i][0])/(L[i+1][0]-L[i][0]||1);const v=Math.max(0,l(A,j));x[k]=l(P,i)+tm[k];am[k]=v}}
 // la presión del intérprete se redondea en el sintetizador con ataque; el medidor promedia 50 ms y corta por debajo de 0,224 del percentil 95
 const s=new Float32Array(n);for(let k=0;k<n;k++){let q=0;for(let d=-2;d<=2;d++)q+=am[Math.max(0,Math.min(n-1,k+d))];s[k]=q/5}
 const p95=pct(Array.from(s).filter(v=>v>0),.95),c=opt?optica(x,am):x,e=new Uint8Array(n),f=new Uint8Array(n);for(let k=0;k<n;k++){const r=s[k]/p95;if(r>.224&&am[k]>0){e[k]=1;f[k]=Math.min(255,255*Math.sqrt(Math.min(1.5,r)/1.5))}}
 if(opt)for(let k=1;k<n;k++)if(e[k]&&Math.abs(c[k]-c[k-1])>65)e[k]=0;return{n,c,e,f}}
if(require.main===module){const M=carga(process.argv[2]),ns=+process.argv[4]||2,op=process.argv[5]!=='0',R=(process.argv[6]||Object.keys(M.RAGAS).join()).split(','),out=[],MAP={0:0};
 for(const r of R)for(const[f,ins]of[['khayal','bansuri'],['khayal','voz'],['khayal','sarangi']])for(let k=0;k<ns;k++){const S=M.componer(M.nuevaSesion(r,f,30,(process.env.PREF||'p')+k,ins)),I=M.interpretar(S,ins),D=raster(I,S.dur,op),pa=S.partes;
  const zona=t=>{let id='';for(const p of pa)if(p.t<=t)id=p.id;return{alap:'alap',regreso:'alap',pulso:'alap',bada:'lento',vilambit:'lento',madhya:'medio',drut:'rapido'}[id]||null};
  const G=M.RAGAS[r].grados.slice(),o=mide(D,G,zona);const sm=S.sams;out.push({id:r+f+ins+k,raga:r,int:ins,forma:f,G,...o})}
 fs.writeFileSync(process.argv[3],JSON.stringify(out));console.log(out.length,'piezas')}
module.exports={raster,carga,MANO};
