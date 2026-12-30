/* Medidas de forma. Mismo código para grabaciones y para Nāda. Recibe el objeto de carga.cjs; devuelve números. */
const {med,cua}=require('./carga.cjs');
const media=v=>{v=v.filter(isFinite);return v.length?v.reduce((a,b)=>a+b,0)/v.length:NaN};
const rng=s=>{let a=s|0;return()=>{a=a+0x6D2B79F5|0;let t=Math.imul(a^a>>>15,1|a);t=t+Math.imul(t^t>>>7,61|t)^t;return((t^t>>>14)>>>0)/4294967296}};
const PM=8; // puntos por matra
/* ventana de `w` matras que acaba en la matra `m` del ciclo c (m=n es el sam siguiente); NaN donde no suena */
function ventana(o,c,m,w){const T=c.T,z=c.a+m*T,N=Math.round(w*PM),v=new Float32Array(N);for(let k=0;k<N;k++){const i=Math.round((z-w*T+(k+.5)*T/PM)*100);v[k]=i>=0&&i<o.N&&o.E[i]?o.C[i]:NaN}return v}
/* parecido 0..1 con alineación elástica de ±media matra: 300 cents o más, o silencio contra sonido, es desacuerdo total */
function parecido(a,b){const n=a.length,B=Math.max(2,PM>>1),INF=1e9;let p=new Float32Array(n+1).fill(INF),q;p[0]=0;const co=(x,y)=>isNaN(x)?(isNaN(y)?.35:1):isNaN(y)?1:Math.min(1,Math.abs(x-y)/300);
 for(let i=1;i<=n;i++){q=new Float32Array(n+1).fill(INF);for(let j=Math.max(1,i-B);j<=Math.min(n,i+B);j++)q[j]=co(a[i-1],b[j-1])+Math.min(p[j-1],p[j]+.12,q[j-1]+.12);p=q}return Math.max(0,1-p[n]/n)}
const canta=v=>{let k=0;for(const x of v)if(!isNaN(x))k++;return k/v.length};
/* mukhda: ¿se repite la melodía que lleva al sam? Contraste: ventanas del mismo vídeo que acaban en otra matra, buscadas entre el mismo número de candidatas.
   Una vuelta = hay otra llegada parecida (por encima del 95 % del contraste). El comienzo se lee alargando la ventana hacia atrás, media matra cada vez, mientras siga el parecido */
function mukhda(o,seg=2.2){const cs=o.cic.filter(c=>c.ok);if(cs.length<4)return null;const T=o.matra,n=o.n;if(o.sam[0]-T*n>1)cs.unshift({a:o.sam[0]-T*n,b:o.sam[0],d:T*n,n,T,ok:true});const w=Math.min(n*.4,Math.max(1,Math.round(seg/T*2)/2)),r=rng(7),V=cs.map(c=>ventana(o,c,n,w)),K=cs.length;
 const mejor=(v,L,no)=>{let b=0,bj=-1;L.forEach((u,j)=>{if(j===no||!u||canta(u)<.4)return;const s=parecido(v,u);if(s>b){b=s;bj=j}});return[b,bj]};
 const nul=[];for(let k=0;k<Math.max(40,K);k++){const i=Math.floor(r()*K),m=w+r()*(n-w-1.5),v=ventana(o,cs[i],m,w);if(canta(v)<.4)continue;nul.push(mejor(v,V,i)[0])}
 const thr=cua(nul,.95),mj=V.map((v,i)=>canta(v)<.4?[0,-1]:mejor(v,V,i)),vu=mj.map(x=>x[0]>thr);
 // contraste de media matra para el comienzo
 const h=.5,nh=[];for(let k=0;k<150;k++){const i=Math.floor(r()*K),j=Math.floor(r()*K);if(i===j)continue;nh.push(parecido(ventana(o,cs[i],1+r()*(n-1.5),h*2),ventana(o,cs[j],1+r()*(n-1.5),h*2)))}const th=cua(nh,.85),lar=[];
 mj.forEach(([s,j],i)=>{if(!vu[i])return;let m=n,fallo=0,u=n;while(m>1&&n-m<n-1){const s2=parecido(ventana(o,cs[i],m,h*2),ventana(o,cs[j],m,h*2));if(s2>th){fallo=0;u=m-h}else if(++fallo>1)break;m-=h}lar.push(n-u)});
 const g=[];let ult=-1;vu.forEach((x,i)=>{if(x){if(ult>=0)g.push(i-ult);ult=i}});
 // perfil: cuánto se repite cada matra del ciclo (misma fase, otros ciclos), menos el fondo de fases distintas
 return{w,thr,vu,cs,parte:vu.filter(x=>x).length/K,falsa:nul.filter(x=>x>thr).length/nul.length,largo:med(lar),cada:med(g),cadaMedia:K/Math.max(1,vu.filter(x=>x).length),sim:med(mj.map(x=>x[0]))-med(nul)}}
/* frases y silencios: un corte de menos de 0,3 s es articulación */
function frases(o,a,b){const F=[];for(const[p,q]of o.trozos){const x=p/100,y=q/100;if(y<a||x>b)continue;const u=F[F.length-1];if(u&&x-u[1]<.3)u[1]=y;else F.push([x,y])}return F.filter(f=>f[1]-f[0]>.15)}
const suena=(o,a,b)=>{let k=0,n=0;for(let i=Math.max(0,Math.round(a*100));i<Math.min(o.N,b*100);i++){n++;if(o.E[i])k++}return n?k/n:NaN};
/* carreras: 12 o más notas o toques seguidos, a menos de 0,45 s uno de otro y a menos de 0,22 de media */
function carreras(o,a,b){const N=o.notas.filter(x=>x.t>=a&&x.t<b),L=[];let c=[];const cierra=()=>{if(c.length>=12&&(c[c.length-1].t-c[0].t)/(c.length-1)<.22){const t=c.map(x=>x.t),io=t.slice(1).map((x,i)=>x-t[i]),s=c.map(x=>x.s),d=s.slice(1).map((x,i)=>x-s[i]).filter(x=>x),sg=d.map(Math.sign);let mis=0;for(let i=1;i<sg.length;i++)if(sg[i]===sg[i-1])mis++;let osc=0;for(let i=3;i<s.length;i++)if(s[i]===s[i-2]&&s[i-1]===s[i-3]&&s[i]!==s[i-1])osc++;
   let al=0;for(let p=2;p<=5;p++){let k=0,m=0;for(let i=p;i<d.length;i++){m++;if(sg[i]===sg[i-p]&&Math.abs(d[i]-d[i-p])<=1)k++}if(m>=5)al=Math.max(al,k/m)}
   L.push({t:t[0],d:t[t.length-1]-t[0],n:c.length,io:med(io),recto:sg.length>1?mis/(sg.length-1):0,osc:osc/Math.max(1,s.length-3),al,amb:Math.max(...s)-Math.min(...s),alto:Math.max(...s)})}c=[]};
 for(const x of N){if(c.length&&x.t-c[c.length-1].t>.45)cierra();c.push(x)}cierra();return L}
function medir(o){const cs=o.cic.filter(c=>c.ok),r=rng(3),M={},a=o.sam.length?o.sam[0]:o.a,b=o.sam.length?o.sam[o.sam.length-1]:o.b,T=o.matra,q=o.notas.filter(x=>!x.k);
 M.matra=T;M.ciclo=T*o.n;if(cs.length>3){const k=Math.max(2,cs.length>>2),x0=media(cs.slice(0,k).map(c=>(c.a+c.b)/2)),x1=media(cs.slice(-k).map(c=>(c.a+c.b)/2)),f=med(cs.slice(-k).map(c=>c.T))/med(cs.slice(0,k).map(c=>c.T));M.tempoMin=(Math.pow(f,60/(x1-x0))-1)*100;M.frena=cs.slice(1).filter((c,i)=>Math.abs(c.a-cs[i].b)<.01&&c.T>cs[i].T*1.02).length/(cs.length-1);let mx=0,mn=1e9;for(const c of cs){mn=Math.min(mn,c.T);mx=Math.max(mx,c.T/mn)}M.peorFreno=(mx-1)*100}
 // llegada al sam
 const on=q.map(x=>x.t),cerca=t=>{let l=0,h=on.length;while(l<h){const m=l+h>>1;on[m]<t?l=m+1:h=m}const x=(on[l]??1e9)-t,y=(on[l-1]??-1e9)-t;return Math.abs(x)<Math.abs(y)?x:y},en=t=>{let u=null;for(const x of q){if(x.t<=t+.1&&x.t+x.d>=t-.02)u=x;if(x.t>t+.1)break}return u};
 if(cs.length>3){const S=cs.map(c=>c.b),Z=[];for(const c of cs)for(let k=0;k<6;k++)Z.push(c.a+(.12+.76*r())*c.d);
  const pr=L=>{const d=L.map(cerca),e=L.map(en),c={},cc=e.filter(x=>x).map(x=>((x.s%12)+12)%12);cc.forEach(x=>c[x]=(c[x]||0)+1);const ho=Object.values(c).sort((x,y)=>y-x);let par=0;for(const x in c)par+=c[x]*(c[x]-1);return{suena:L.filter(t=>suena(o,t-.05,t+.15)>.5).length/L.length,ataque:d.filter(x=>x>=-.1&&x<=.25).length/L.length,des:med(d.filter(x=>Math.abs(x)<=Math.min(.5,.5*Math.max(T,.6)))),dur:med(e.filter(x=>x).map(x=>x.d)),top:ho[0]/cc.length,conc:par/(cc.length*(cc.length-1)),clase:+Object.keys(c).sort((x,y)=>c[y]-c[x])[0]}};
  const s=pr(S),z=pr(Z);Object.assign(M,{samSuena:s.suena,samSuena0:z.suena,samAtaque:s.ataque,samAtaque0:z.ataque,samDesfase:s.des*1000,samDur:s.dur/z.dur,samMisma:s.conc,samMisma0:z.conc,samNota:s.clase,samRep:s.conc-z.conc});
  // tras el sam: cuánto tarda en callar
  const F=frases(o,a-20,b+5);M.trasSam=med(S.map(t=>{const f=F.find(f=>f[0]<=t+.15&&f[1]>t+.05);return f?f[1]-t:NaN}));
  // perfiles dentro del ciclo, en octavos
  const pS=Array(8).fill(0),pN=Array(8).fill(0),pC=Array(8).fill(0);for(const c of cs)for(let k=0;k<8;k++){const x=c.a+c.d*k/8,y=x+c.d/8;pS[k]+=suena(o,x,y);pN[k]+=o.notas.filter(v=>v.t>=x&&v.t<y).length/(c.d/8);pC[k]+=F.filter(f=>f[1]>=x&&f[1]<y).length}
  const tn=media(pN),tc=pC.reduce((x,y)=>x+y,0)||1;M.pSuena=pS.map(x=>x/cs.length);M.pNotas=pN.map(x=>x/tn);M.pCalla=pC.map(x=>8*x/tc);M.primerOct=M.pSuena[0]-media(M.pSuena);M.ultOct=M.pSuena[7]-media(M.pSuena);M.densFin=(M.pNotas[6]+M.pNotas[7])/(M.pNotas[1]+M.pNotas[2]);
  const mk=mukhda(o);if(mk&&isFinite(mk.thr)){const SV=cs.filter((c,i)=>mk.vu[i]).map(c=>c.b);if(SV.length>2){const z=pr(SV);M.vSuena=z.suena;M.vAtaque=z.ataque;M.vDesfase=z.des*1000;M.vMisma=z.conc}Object.assign(M,{mkParte:mk.parte,mkLargo:mk.largo,mkSeg:mk.largo*T,mkFrac:mk.largo/o.n,mkCada:mk.cada,mkSim:mk.sim,mkCadaSeg:mk.cadaMedia*T*o.n})}}
 // frases y silencios
 const F=frases(o,a,b),D=F.map(f=>f[1]-f[0]),H=F.slice(1).map((f,i)=>f[0]-F[i][1]).filter(x=>x<25);M.canta=suena(o,a,b);M.fraseMed=med(D);M.fraseP90=cua(D,.9);M.silMed=med(H);M.silP90=cua(H,.9);M.silMin=H.length/(b-a)*60;M.silLargo=H.filter(x=>x>2).length/(b-a)*60;
 // registro y densidad
 const dec=[...Array(10)].map((_,i)=>{const x=a+(b-a)*i/10,y=x+(b-a)/10,v=q.filter(n=>n.t>=x&&n.t<y),su=suena(o,x,y)*(y-x);return{nps:o.notas.filter(n=>n.t>=x&&n.t<y).length/Math.max(1,su),alt:cua(v.map(n=>n.s),.95),baj:cua(v.map(n=>n.s),.05),med:v.length?v.reduce((p,n)=>p+n.s*n.d,0)/v.reduce((p,n)=>p+n.d,0):NaN}});
 M.nps=media(dec.map(d=>d.nps));M.npsIni=media(dec.slice(0,3).map(d=>d.nps));M.npsFin=media(dec.slice(7).map(d=>d.nps));M.npsCrece=M.npsFin/M.npsIni;M.npsDec=dec.map(d=>d.nps);M.regDec=dec.map(d=>d.med);M.altDec=dec.map(d=>d.alt);
 // variación de densidad y registro entre ventanas de 10 s: contraste local
 const w=[];for(let t=a;t+10<=b;t+=10){const v=o.notas.filter(n=>n.t>=t&&n.t<t+10),k=v.filter(n=>!n.k);w.push([v.length/10,k.length?k.reduce((p,n)=>p+n.s*n.d,0)/k.reduce((p,n)=>p+n.d,0):NaN,suena(o,t,t+10)])}M.contraste=cua(w.map(x=>x[0]),.9)/Math.max(.2,cua(w.map(x=>x[0]),.1));{const v=[];for(let i=1;i<w.length;i++)v.push(Math.abs(w[i][1]-w[i-1][1]));M.saltoReg=med(v)}
 const td=q.reduce((p,n)=>p+(n.t>=a&&n.t<b?n.d:0),0),en2=(x,y)=>q.reduce((p,n)=>p+(n.t>=a&&n.t<b&&n.s>=x&&n.s<y?n.d:0),0)/td;M.agudo=en2(12,99);M.grave=en2(-99,0);const sa=q.find(n=>n.t>=o.a&&n.s>=12&&n.d>=.3);M.saAgudo=sa?(sa.t-o.a)/(o.b-o.a):1;M.saAgudoSeg=sa?sa.t-o.a:NaN;
 // notas sostenidas y duración
 const du=q.filter(n=>n.t>=a&&n.t<b).map(n=>n.d);M.notaMed=med(du);M.notaP90=cua(du,.9);M.largas=du.filter(x=>x>1.5).length/(b-a)*60;
 // carreras
 const R=carreras(o,a,b);M.carMin=R.length/(b-a)*60;M.carParte=R.reduce((p,x)=>p+x.d,0)/(b-a);M.carDur=med(R.map(x=>x.d));M.carP90=cua(R.map(x=>x.d),.9);M.carIO=med(R.map(x=>x.io));M.carRecto=med(R.map(x=>x.recto));M.carOsc=media(R.map(x=>x.osc));M.carAl=media(R.map(x=>x.al>.7?1:0));M.carAmb=med(R.map(x=>x.amb));M.carPorMatra=T/med(R.map(x=>x.io));M.car1=R.length?(R[0].t-a)/(b-a):1;const tl=R.filter(x=>x.d>=2.5);M.taan1=tl.length?(tl[0].t-a)/(b-a):1;M.taanMin=tl.length/(b-a)*60;const hf=t=>R.filter(x=>x.t<a+(b-a)/2).reduce((p,x)=>p+x.d,0);M.carMitad2=R.length?1-hf()/R.reduce((p,x)=>p+x.d,0):NaN;
 // memoria: probabilidad de que un giro de cuatro notas vuelva en una ventana de 20 s situada a distintas distancias
 const G=new Map(),L=[];for(let i=3;i<q.length;i++){if(q[i].t<a||q[i].t>=b||q[i].t-q[i-3].t>8)continue;const k=q.slice(i-3,i+1).map(x=>x.s).join();if(!G.has(k))G.set(k,[]);G.get(k).push(q[i].t);L.push([k,q[i].t])}
 const hay=(k,x,y)=>G.get(k).some(t=>t>=x&&t<y);for(const[n,d]of[['m2',2],['m20',20],['m60',60],['m120',120],['m200',200]]){let s=0,k=0;for(const[g,t]of L){if(t+d+20>b)continue;k++;if(hay(g,t+d,t+d+20))s++}M[n]=k>40?s/k:NaN}M.gInv=G.size/L.length;M.mCae=M.m2/M.m120;
 return M}
module.exports={medir,mukhda,frases,carreras,suena,media,ventana,parecido};
