// node pruebas/intensidad.cjs [semillas] : cómo crece la agitación de la melodía por doceavos, leída en la curva que se toca (sin errores del extractor)
// giros/s = cambios de sentido de más de 70 cents por segundo cantado. En las grabaciones medidas sube: Bhatiyar 0,9→4,5; Shiv Stuti 2,1→4,5; Joshi 2,1→5,4; veenas 1,1→3,2
const M=require('./cargar.cjs')(['ragas.js','compositor.js','auditor.js','interprete.js']),n=+process.argv[2]||2;let mal=0;
for(const f in M.FORMAS){const G=Array(12).fill(0),D=Array(12).fill(0),P=Array(12).fill(0);let k=0,pico=[];for(const r in M.RAGAS)for(let s=0;s<n;s++){k++;const S=M.componer(M.nuevaSesion(r,f,30,'i'+s)),I=M.interpretar(S,S.ses.inst),W=S.dur/12,g20=Array(Math.ceil(S.dur/20)).fill(0),d20=g20.slice();
  for(const N of S.notas){D[Math.min(11,Math.floor(N.t/W))]+=N.d;d20[Math.floor(N.t/20)]+=N.d}
  for(const N of I.notas){let d=1,ref=N.p[0][1],it=0;for(const[t,c]of N.p){if(d>0?c>=ref:c<=ref){ref=c;it=t}else if(Math.abs(c-ref)>70){const T=N.t+it;G[Math.min(11,Math.floor(T/W))]++;g20[Math.min(g20.length-1,Math.floor(T/20))]++;d=-d;ref=c;it=t}}}
  pico.push(Math.max(...g20.map((x,i)=>d20[i]>5?x/d20[i]:0)))}
 const v=G.map((x,i)=>x/D[i]),W=1800/12;pico.sort((a,b)=>a-b);console.log(f.padEnd(14),'giros/s',v.map(x=>x.toFixed(1)).join(' '),' pico',pico[k>>1].toFixed(1),' suena',D.map(x=>(x/k/W).toFixed(2)).join(' '));
 const a=(v[0]+v[1]+v[2])/3,b=(v[7]+v[8]+v[9]+v[10])/4;if(f!=='contemplativa'&&b<a*(f==='khayal'?1.3:1.4)){mal++;console.log('  MAL: no crece')}}
process.exit(mal?1:0)
