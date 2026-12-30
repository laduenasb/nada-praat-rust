/* Una sola vez (~1 min): lee los videos y deja en cache/ rasgos, notas y la estadistica del medidor. node extraer-real.cjs */
const K=require('./comun.cjs'),{fs,path}=K,A=JSON.parse(fs.readFileSync(path.join(K.RAIZ,'Nada - app/ui/autrim.json'))),C=JSON.parse(fs.readFileSync(path.join(K.LAB,'catalogo.json'))).videos;
const O=[],ruido=[];for(const v of C){const a=A[v.archivo];if(!a||a.duplicate)continue;const m=JSON.parse(fs.readFileSync(path.join(K.LAB,'medidas-eje',v.resultado))),T=JSON.parse(fs.readFileSync(path.join(K.LAB,'traza-autrim',v.resultado)));
 const D=K.Notas.aplica(K.Notas.abre(m),[]),sam=(T.sam||[]).slice().sort((x,y)=>x-y),df=sam.slice(1).map((x,i)=>x-sam[i]),mt=(K.MATRAS.find(q=>q[0].test(a.tal))||[0,0])[1],mat=df.length&&mt?K.med(df)/mt:null;
 const dhr=/dhrupad|dhamar|alap/.test(a.form)&&a.artist==='Uday Bhawalkar',fin=D.n/100,s0=sam[0];let es=dhr?'dhrupad':mat?(mat>1?'lento':'vivo'):/slow/.test(a.tal)?'lento':'vivo';
 const tr=[];if(s0==null)tr.push([0,fin,dhr?'dhr-alap':es]);else{const al=s0-Math.min(15,(K.med(df)||8)*.5);if(al>=60)tr.push([al-60*Math.floor(al/60),al,dhr?'dhr-alap':'alap']);tr.push([s0,fin,dhr?'dhr-tala':es])}
 const esc=[...a.scale].map(x=>K.SW.indexOf(x)),M=K.mide(D.c,D.e),id=v.resultado.slice(0,3);
 const F1=Uint8Array.from(D.e,x=>x===1?1:0),M1=K.mide(D.c,F1);
 const res=K.RESERVA.includes(a.artist);
 O.push({id,raga:v.archivo.split('/')[0],artista:a.artist,forma:a.form,tal:a.tal,matra:mat,es,reserva:res,dur:fin,esc,vent:K.ventanas(M,tr,esc,D.c,D.e),firme:K.ventanas(M1,tr,esc,D.c,F1),notas:K.cort(M.N),tramos:tr});
 // estadistica del medidor, solo desarrollo: huecos donde AUTRIM si dibuja; grano en notas quietas
 if(!res&&!dhr){const t=K.Notas.traza(D,{sa:T.sa,v:K.Notas.cents(T.c)}),lg=[];let h=0,so=0,oc=0,oa=0;for(let i=1;i<D.n;i++){so+=D.e[i]>0;const falta=!D.e[i]&&!isNaN(t[i]);if(falta)h++;else{if(h>=2)lg.push(Math.min(h,150));h=0}const o=D.e[i]&&!isNaN(t[i])&&Math.abs(Math.abs(D.c[i]-t[i])-1200)<100;if(o&&!oa)oc++;oa=o}
  const g=[];for(const q of M.N)if(!q.k&&q.d>.3)for(let i=Math.round(q.t*100)+4;i<(q.t+q.d)*100-4;i++)if(D.e[i]===1&&D.e[i-1]===1&&D.e[i+1]===1)g.push(Math.abs(D.c[i-1]-2*D.c[i]+D.c[i+1]));
  ruido.push({id,grano2:K.media(g),tasa:lg.length/(so/100),largos:lg.length?lg:[3],octavas:oc/(so/100)})}
 process.stderr.write(id+' ')}
/* grano: ruido AR(1) (phi .6) cuya segunda diferencia media iguala la medida; se calibra numericamente */
{const rnd=K.azar(7),z=[];let x=0;for(let i=0;i<50000;i++){x=.6*x+rnd.g();z.push(x)}let s=0;for(let i=1;i<z.length-1;i++)s+=Math.abs(z[i-1]-2*z[i]+z[i+1]);s/=z.length-2;for(const r of ruido)r.grano=r.grano2/s}
fs.writeFileSync(path.join(__dirname,'cache/real.json'),JSON.stringify(O));fs.writeFileSync(path.join(__dirname,'cache/ruido.json'),JSON.stringify(ruido));
console.log(O.length,'videos',O.reduce((a,x)=>a+x.vent.length,0),'ventanas');for(const k of['grano','tasa','octavas'])console.log(k,K.med(ruido.map(r=>r[k])),Math.min(...ruido.map(r=>r[k])),Math.max(...ruido.map(r=>r[k])));console.log('largo mediano hueco',K.med(ruido.flatMap(r=>r.largos)));
