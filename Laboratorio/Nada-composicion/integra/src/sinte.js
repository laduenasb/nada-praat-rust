/* Nāda · sala y mezcla. El mismo código suena en vivo (AudioWorklet) y exporta (Worker / Node). Sin muestras grabadas. */
class Sinte{
 constructor(sr,o,banco){this.sr=sr;this.mez={tanpura:.8,melodia:.85,tabla:.8,electronica:0,simpaticas:.5,brillo:.5,sala:.5};this.act={...this.mez};
  this.r=new Ruido(o.sem||22222);this.o1=new Float32Array(32);this.prep(o,banco)}
 /* el banco (tanpuras, tabla, swarmandal) tarda unos segundos: se puede calcular antes, en otro hilo */
 static banco(sr,o,parte){const r=new Ruido(977),sa=o.sa,t=(f,x,A)=>cuerdaTanpura(sr,f,{x,A}),B={sr,clave:Sinte.clave(o)},hay=k=>parte==null||parte===k;
  if(hay(0))B.t0=[[t(sa/2*o.tan,.42,.0023),t(sa/2*o.tan,.36,.0027)],[t(sa,.42,.0021),t(sa,.35,.0026)]];if(hay(1))B.t1=[[t(sa*1.0007,.45,.0022),t(sa*1.0007,.33,.0027)],[t(sa/2,.42,.0025),t(sa/2,.37,.003)]];
  if(hay(2)){B.tab=golpesTabla(sr,sa,()=>r.n());B.chi=[cuerdaSimple(sr,sa*2,2.2,{x:.09,an:.003,c:{kap:3,xb:.0095,h:-2e-6}}),cuerdaSimple(sr,sa*4,1.6,{x:.11,an:.003,c:{kap:3,xb:.0095,h:-2e-6,np:4}})];B.jod=cuerdaSimple(sr,sa*(o.oct||1),2.4,{x:.1,an:.008,cu:[[150,2.5,.85],[290,2.5,.6],[620,2.5,.6],[1250,2,.3]],c:{s0:7,s1:.02,s3:1.2e-4,kap:.22,xb:.0088,paso:.005,np:7}});B.sw=o.sw.map(q=>cuerdaSimple(sr,sa*q,3.4,{x:.16,an:.004}))}
  return parte==null?Sinte.une([B]):B}
 static une(L){const B=Object.assign({},...L);B.tan=[...B.t0,...B.t1];return B}
 static clave(o){return[o.sa,o.tan,o.sw.length,o.sw.join()].join('|')}
 prep(o,banco){Object.assign(this,{o,sa:o.sa,eg:{}});const sa=o.sa,sr=this.sr;
  if(banco&&banco.clave===Sinte.clave(o)&&banco.sr===sr)this.b=banco;else if(!this.b||this.b.clave!==Sinte.clave(o)||this.b.sr!==sr)this.b=Sinte.banco(sr,o);
  this.sol=new Solista(sr,o.inst,sa*(o.oct||1),1);this.sol.exacto=!!o.exacto;this.som=o.sombra?new Solista(sr,o.sombra,sa,5):null;
  this.mano=null;
  // simpáticas: tres parciales por cuerda y una caída distinta en cada una
  this.res=[];o.taraf.forEach((x,k)=>{for(let h=1;h<=3;h++){const f=sa*x.r*h;if(f>6000)continue;const w=2*Math.PI*f/sr,T=(3.6-.9*Math.log2(x.r))*(1-.18*(h-1))*(.85+.3*((k*.618)%1)),r=Math.pow(.001,1/(sr*Math.max(1.1,T)));this.res.push({c:2*r*Math.cos(w),r2:-r*r,g:(1-r*r)*Math.sin(w)*x.g*3.4/h,y1:0,y2:0,p:.5+.38*Math.sin(k*2.4+h)})}});
  // sala: primeras reflexiones y cola
  const u=x=>Math.max(1,Math.round(x*sr));this.pre=new Float32Array(u(.2));this.pi=0;this.er=[[.0113,.5,.9],[.0171,.9,.35],[.0233,.35,.75],[.0297,.7,.3],[.0383,.28,.6],[.0467,.52,.24],[.0592,.2,.45],[.0711,.36,.18]].map(([t,l,r])=>[u(t),l,r]);this.pd=u(.024);this.erl=[0,0];
  this.fd=[1427,1789,2137,2557,2999,3433,3847,4271].map(x=>{const n=Math.round(x*sr/44100);return{b:new Float32Array(n),n,i:0,l:0,h:0,o:0}});
  const n=Math.ceil(sr*1.5);this.eb=[new Float32Array(n),new Float32Array(n)];this.ei=0;this.et=Math.round(sr*.61);
  this.limpia();this.pos=this.pos||0;if(this.S)this.cargar(this.S)}
 limpia(){this.voc=[];this.L={n:null,i:0,j:0,k:0};this.M={n:null,i:0,j:0,k:0};this.sw=[0,0,0,0];this.bd={ph:0,e:0};this.cam=null;this.sol.calla();if(this.som)this.som.calla();this.ut={};this.air={t:0,d:0,v:0,l:0,b:0};
  this.res.forEach(r=>r.y1=r.y2=0);this.fd.forEach(d=>{d.b.fill(0);d.l=d.h=d.o=0});this.eb.forEach(b=>b.fill(0));this.pre.fill(0)}
 cargar(S){this.S=S;const i=(a,t)=>{let l=0,r=a.length;while(l<r){const m=l+r>>1;a[m].t<t?l=m+1:r=m}return l};const t=this.pos/this.sr;this.in=i(S.notas,t);this.ip=i(S.perc,t);this.it=i(S.tan,t);this.ic=i(S.cama,t);this.ia=i(S.aire||[],t);this.is=i(S.sombra||[],t);this.fin=S.dur}
 ir(t){const u=this.ult;if(u&&(Math.abs(u[0])>1e-3||Math.abs(u[1])>1e-3))this.cola=[u[0],u[1]];this.pos=Math.max(0,Math.round(t*this.sr));this.limpia();if(this.S){this.cargar(this.S);const n=this.S.notas[this.in-1];if(n&&n.t+n.d>t+.3){this.L.n=n;while(this.L.k<(n.pl||[]).length&&n.pl[this.L.k][0]<t-n.t-.05)this.L.k++;if(n.pl&&n.pl.length)this.sol.pulsa(n.v*.8)}}}
 suena(buf,ret,l,r,rv,bus,cu){this.voc.push({b:buf,i:-ret,l,r,rv,bus,cu,g:1,ap:0})}
 az(a,b){return a+(b-a)*(this.r.n()*.5+.5)}
 /* sigue una línea de notas: devuelve [Hz, presión] y lanza las pulsaciones */
 sigue(L,sol,lista,ix,t,t1,sa){while(this[ix]<lista.length&&lista[this[ix]].t<t1){L.n=lista[this[ix]++];L.i=L.j=L.k=0}
  const a=L.n;if(!a)return[0,0];const x=t1-a.t,P=a.p;while(L.i<P.length-2&&P[L.i+1][0]<x)L.i++;const p=P[L.i],q=P[L.i+1]||p,z=q[0]>p[0]?Math.min(1,Math.max(0,(x-p[0])/(q[0]-p[0]))):1,ce=p[1]+(q[1]-p[1])*z;
  const pl=a.pl;if(pl)while(L.k<pl.length&&pl[L.k][0]<=x){sol.pulsa(pl[L.k][1],pl[L.k][2]);L.k++}
  let v=0;if(x<a.d){const A=a.a;while(L.j<A.length-2&&A[L.j+1][0]<x)L.j++;const m=A[L.j],w=A[L.j+1]||m,y=w[0]>m[0]?Math.min(1,Math.max(0,(x-m[0])/(w[0]-m[0]))):1;v=m[1]+(w[1]-m[1])*y}
  return[sa*Math.pow(2,ce/1200),v]}
 /* tv: en 71 vídeos, cuando la voz calla en el alap el sonido baja unos 17 dB; con la tanpura de antes bajaba 10 */
 render(OL,OR,N){const tv=this.o.exacto?1:.42,sr=this.sr,BK=32,S=this.S,m=this.act,TP=2*Math.PI,D=Math.round,b=this.b;
  for(let o=0;o<N;o+=BK){const n=Math.min(BK,N-o),t=this.pos/sr,t1=t+n/sr;for(const k in this.mez)m[k]=(m[k]||0)+(this.mez[k]-(m[k]||0))*.004;
   if(S){
    while(this.it<S.tan.length&&S.tan[this.it].t<t1){const e=S.tan[this.it++],w=e.w||0,cu='t'+w+e.i,B=b.tan[e.i],v=e.v*(w?.055:.082)*[1,.9,.9,1.12][e.i],pn=w?.62:.4;for(const q of this.voc)if(q.cu===cu)q.ap=1;const bf=B[(e.k||0)%B.length];this.suena(bf,Math.max(0,D((e.t-t)*sr)),v*2*(1-pn),v*2*pn,.42,0,cu)}
    while(this.ip<S.perc.length&&S.perc[this.ip].t<t1){const e=S.perc[this.ip++],r0=Math.max(0,D((e.t-t)*sr));
     if(e.b==='chik'){this.suena(b.chi[0],r0,e.v*.2,e.v*.15,.25,3);this.suena(b.chi[1],r0+D(sr*.004),e.v*.1,e.v*.125,.25,3);continue}
     if(e.b==='jod'){this.suena(b.jod,r0,e.v*.074,e.v*.066,.25,3);continue}
     if(e.b==='sw'){this.suena(b.sw[e.k%b.sw.length],r0,e.v*.10,e.v*.17,.6,4);continue}
     if(e.b==='kick'||e.b==='hat'||e.b==='sub'||e.b==='latido'){if(m.electronica>.001)this.suena(this.elec(e.b),r0,e.v*.42,e.v*.42,.12,2);continue}
     (MANOS[e.b]||[]).forEach((h,j)=>{const V=b.tab[h],hh=h[0]==='p'?h.slice(1):h,gr=hh==='ge'||hh==='kat';let k=e.k!=null&&h==='ge'?e.k:Math.floor(this.az(0,V.length));if(h==='ge'&&e.k==null&&e.v>.8)k=4+k%4;k=Math.min(V.length-1,k);
      if(this.ut[h]===k&&V.length>1&&h!=='ge')k=(k+1)%V.length;this.ut[h]=k;const cu=gr?'ba':'da';for(const q of this.voc)if(q.cu===cu)q.ap=gr||hh==='ti'||hh==='ra'?2:1;
      const v=e.v**1.35*.5*(gr?.62:1),pn=gr?.56:.44;this.suena(V[k],r0+D(sr*j*this.az(0,.006)),v*2*(1-pn),v*2*pn,.3,1,cu)})}
    while(this.ic<S.cama.length&&S.cama[this.ic].t<t1)this.cam=S.cama[this.ic++];
    const AI=S.aire||[];while(this.ia<AI.length&&AI[this.ia].t<t1){const a=AI[this.ia++];this.air={...this.air,t:a.t,d:a.d,v:a.v}}}
   // solista
   const O=this.o1,[f1,pr]=S?this.sigue(this.L,this.sol,S.notas,'in',t,t1,this.sa*(this.o.oct||1)):[0,0];if(f1){const nn=this.L.n;if(this.o.inst==='voz')this.sol.vocal(nn.vo,t1-nn.t);if(nn.at&&t1-nn.t<.02&&this.sol.sop<.5)this.sol.sop=1;this.sol.bloque(O,n,f1,pr,m.brillo,nn.at||.04)}else O.fill(0);
   let O2=null;if(this.som&&S&&S.sombra){O2=this.o2||(this.o2=new Float32Array(32));const[g1,g2]=this.sigue(this.M,this.som,S.sombra,'is',t,t1,this.sa);if(g1)this.som.bloque(O2,n,g1,g2,m.brillo*.7,.09);else O2.fill(0)}
   const ar=this.o.arm,c9=t/11,j9=Math.floor(c9),fr=c9-j9,sm=fr<.6?0:(fr-.6)/.4,h0=ar[(j9*5+1)%ar.length],h1=ar[((j9+1)*5+1)%ar.length],sf=this.sa*h0*Math.pow(h1/h0,sm*sm*(3-2*sm)),sg=Math.tan(Math.PI*Math.min(sf,sr*.4)/sr),sk=.07,sa1=1/(1+sg*(sg+sk));
   const cm=this.cam,ce=cm&&t<cm.t+cm.d?cm.v*Math.pow(Math.sin(Math.PI*(t-cm.t)/cm.d),2):0,gf=!S||t>=this.fin?0:Math.min(1,t/1.2,(this.fin-t)/9),el=m.electronica,mel=m.melodia*.62*(this.o.gan||1),sim=m.simpaticas*(this.o.sim||1);
   const seco=this.o.inst==='veena'||this.o.inst==='sitar'?.3:.5,sala=.35+1.3*m.sala,dc=1-Math.exp(-TP*(2300+2200*m.brillo)/sr),fb=.80+.085*m.sala,A=this.air,ta=t-A.t,av=ta<A.d?A.v*Math.sin(Math.PI*ta/A.d)**1.5:0;
   for(let i=0;i<n;i++){let l=0,r=0,rv=0,tn=0;const V=this.voc;
    for(let v=V.length-1;v>=0;v--){const q=V[v];if(q.i>=0){if(q.ap)q.g*=q.ap===2?.9985:.9994;const s=q.b[q.i]*q.g,w=q.bus,gg=w===0?m.tanpura*tv:w===1?m.tabla:w===2?el*1.5:m.melodia,s1=s*gg;l+=s1*q.l;r+=s1*q.r;rv+=s1*(q.l+q.r)*.5*q.rv;if(w===0)tn+=s*q.l}if(++q.i>=q.b.length||q.g<1e-4){V[v]=V[V.length-1];V.pop()}}
    let x=O[i];if(av>1e-4){const w=this.r.n();A.l+=(w-A.l)*.22;A.b+=(A.l-A.b)*.04;x+=(A.l-A.b)*av*.05}
    const ml=x*mel;l+=ml*1.03;r+=ml*.97;rv+=ml*seco;let ta2=x*(this.o.gan||1);
    if(O2){const gs=S.gs||.42,y=O2[i]*mel*gs;l+=y*.55;r+=y*1.35;rv+=y*.7;ta2+=O2[i]*.3*gs/.42}
    let rl=0,rr=0;const RS=this.res;for(let k=0;k<RS.length;k++){const q=RS[k],s=ta2*q.g+q.c*q.y1+q.r2*q.y2;q.y2=q.y1;q.y1=s;rl+=s*q.p;rr+=s*(1-q.p)}
    rl*=sim*.55;rr*=sim*.55;rl/=1+Math.abs(rl)*4;rr/=1+Math.abs(rr)*4;l+=rl;r+=rr;rv+=(rl+rr)*.35;
    if(el>.001){const s=this.sw,v3=tn-s[1],v1=sa1*(s[0]+sg*v3),v2=s[1]+sg*v1;s[0]=2*v1-s[0];s[1]=2*v2-s[1];const y=v1*sk*el*6;l+=y*.7;r+=y;rv+=y*1.1;
     this.bd.e+=(ce-this.bd.e)*.0005;if(this.bd.e>1e-4){this.bd.ph+=this.sa/2/sr;if(this.bd.ph>=1)this.bd.ph-=1;const z=(Math.sin(TP*this.bd.ph)+.25*Math.sin(2*TP*this.bd.ph))*this.bd.e*el*.3;l+=z;r+=z}
     const E=this.eb,en=E[0].length,ri=(this.ei-this.et+en)%en,e0=E[0][ri],e1=E[1][ri];E[0][this.ei]=ml*.8*el+e1*.42;E[1][this.ei]=e0*.42;if(++this.ei>=en)this.ei=0;l+=e0*.3;r+=e1*.3;rv+=(e0+e1)*.22}
    const PR=this.pre,pn=PR.length;PR[this.pi]=rv;let el1=0,er1=0;for(const[d,gl,gr]of this.er){let j=this.pi-d;if(j<0)j+=pn;const s=PR[j];el1+=s*gl;er1+=s*gr}this.erl[0]+=(el1-this.erl[0])*.5;this.erl[1]+=(er1-this.erl[1])*.5;let j=this.pi-this.pd;if(j<0)j+=pn;const rp=PR[j];if(++this.pi>=pn)this.pi=0;
    const Q=this.fd;let su=0;for(let k=0;k<8;k++){const d=Q[k],w=d.b[d.i];d.l+=(w-d.l)*dc;d.h+=(d.l-d.h)*.012;d.o=(d.l-d.h*.35)*fb;su+=d.o}su*=.25;let a1=0,a2=0;for(let k=0;k<8;k++){const d=Q[k];d.b[d.i]=(k&2?-rp:rp)*.42+d.o-su;if(++d.i>=d.n)d.i=0;if(k&1)a2+=d.o;else a1+=d.o}
    l=(l+(this.erl[0]*.5+a1*.42)*sala)*gf*1.5;r=(r+(this.erl[1]*.5+a2*.42)*sala)*gf*1.5;
    l=l/Math.sqrt(1+l*l*.55)*.94;r=r/Math.sqrt(1+r*r*.55)*.94;
    // techo blando: por debajo de 0,8 no toca nada; ningún golpe pasa de 0,98
    if(l>.8||l<-.8)l=Math.sign(l)*(.8+.18*Math.tanh((Math.abs(l)-.8)/.18));if(r>.8||r<-.8)r=Math.sign(r)*(.8+.18*Math.tanh((Math.abs(r)-.8)/.18));OL[o+i]=l;OR[o+i]=r}
   const K=this.cola;if(K){const d=Math.exp(-1/(sr*.004));for(let i=0;i<n;i++){OL[o+i]+=K[0];OR[o+i]+=K[1];K[0]*=d;K[1]*=d}if(Math.abs(K[0])+Math.abs(K[1])<1e-5)this.cola=null}this.ult=[OL[o+n-1],OR[o+n-1]]; // al saltar de punto, lo que sonaba se apaga en unos milisegundos: sin chasquido
   this.pos+=n}}
 /* golpes electrónicos: solo en la escucha Electrónica */
 elec(k){this.eg=this.eg||{};if(this.eg[k])return this.eg[k];const sr=this.sr,sa=this.sa,T=2*Math.PI/sr,z={kick:.5,hat:.09,sub:2.6,latido:1.1}[k],n=Math.floor(z*sr),b=new Float32Array(n);
  const ton=(f0,f1,tau,a,at=.001)=>{let p=0;for(let i=0;i<n;i++){const t=i/sr;p+=T*(f1+(f0-f1)*Math.exp(-t*16));b[i]+=Math.sin(p)*a*Math.exp(-t/tau)*Math.min(1,t/at)}};
  if(k==='kick')ton(165,46,.15,.95);else if(k==='sub'){ton(sa/2,sa/2,.8,.38,.02)}else if(k==='latido')ton(sa*.55,sa/2,.3,.6,.012);else{let u=0;for(let i=0;i<n;i++){const w=this.r.n();b[i]=(w-u)*.2*Math.exp(-i/sr/.018);u=w}}
  for(let i=0;i<Math.min(n,sr*.01);i++)b[n-1-i]*=i/(sr*.01);return this.eg[k]=b}}
