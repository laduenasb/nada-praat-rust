// node pruebas/forma.cjs [semillas] : la forma grande. En las grabaciones medidas el registro se abre poco a poco: grave primero, y el Sa agudo como un acontecimiento.
// grave = piezas que bajan al menos a la cuarta o quinta grave antes de pisar el Sa agudo;
// llega = momento en que se pisa el Sa agudo por primera vez (parte de la pieza); vaivén = cuánto retrocede el techo antes de su punto más alto, en semitonos; suena = parte con melodía
const M=require('./cargar.cjs')(['ragas.js','compositor.js','auditor.js','interprete.js']),n=+process.argv[2]||4,med=v=>v.sort((a,b)=>a-b)[v.length>>1];let mal=0;
for(const f in M.FORMAS){const ll=[],va=[],su=[],gr=[];for(const r in M.RAGAS)for(let s=0;s<n;s++){const S=M.componer(M.nuevaSesion(r,f,30,'f'+s)),N=S.notas,T=S.dur,a=N.find(x=>x.s>=12),D=[...Array(10)].map((_,i)=>{const v=N.filter(x=>x.t>=T*i/10&&x.t<T*(i+1)/10).map(x=>x.s).sort((p,q)=>p-q);return v[Math.floor(v.length*.97)]});
  const pico=D.indexOf(Math.max(...D));let w=0;for(let i=1;i<=pico;i++)w+=Math.max(0,D[i-1]-D[i]);ll.push(a?a.t/T:1);va.push(w);gr.push(N.some(x=>x.s<=-5&&(!a||x.t<a.t))?1:0);su.push(N.reduce((p,x)=>p+x.d,0)/T);if(f==='contemplativa'&&(!a||a.t/T<.15)){mal++;console.log('MAL: el Sa agudo llega pronto',r,s)}}
 console.log(f.padEnd(14),'Sa agudo al',(100*med(ll)).toFixed(0)+' %  vaivén medio',(va.reduce((p,x)=>p+x,0)/va.length).toFixed(1),'st  grave antes',(100*(gr.reduce((p,x)=>p+x,0)/gr.length)).toFixed(0)+' %  suena',med(su).toFixed(2))}
console.log(mal?'':'ok la forma se abre poco a poco');
