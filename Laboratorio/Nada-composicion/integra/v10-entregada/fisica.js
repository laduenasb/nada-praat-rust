/* Nāda · modelos físicos. Ninguna muestra grabada: cada golpe se calcula.
   Cuerda: suma de modos con pérdidas; roza un puente curvo a pocos milímetros del hilo (jiva). Ese roce, y no un filtro,
   crea el jivari. Pérdidas, rigidez y distancia hilo-puente: Van Walstijn, Bridges y Mehes, DAFx 2016, tabla 1. */
class Cuerda{
 /* o={sr,f,nm,tope,s0,s1,s3 (pérdidas), lon (largo),disp,xb (roce),kap (curvatura),h (altura),np,paso,pos (salida)} */
 constructor(o){this.o={tope:9500,s0:.6,s1:6.5e-3,s3:5e-6,disp:1.8e-5,lon:1,xb:.0065,kap:4,h:0,np:6,paso:.0016,...o};const q=this.o;this.sr=q.sr;
  this.nm=q.nm||Math.min(150,Math.floor(q.tope/q.f));const n=this.nm;this.q=new Float64Array(n);this.p=new Float64Array(n);this.a=new Float64Array(n);this.b=new Float64Array(n);this.np=q.kap?q.np:0;
  this.fi=[];this.hb=new Float64Array(this.np);let sf=0;for(let j=0;j<this.np;j++){const x=q.xb+(j-(this.np-1)/2)*q.paso,v=new Float64Array(n);let s=0;for(let i=0;i<n;i++){v[i]=Math.sin((i+1)*Math.PI*x);s+=v[i]*v[i]}sf+=s;this.fi.push(v);this.hb[j]=q.h-q.kap*(x-q.xb)*(x-q.xb)}
  this.K=sf?.9/sf:0;this.fz=new Float64Array(this.np);this.ex=0;this.afina(q.f)}
 afina(f){const q=this.o,T=2*Math.PI/this.sr;this.f=f;for(let i=0;i<this.nm;i++){const h=i+1,fr=f*h*Math.sqrt(1+q.disp*h*h),be=h*Math.PI/q.lon,s=q.s0+(q.s1+q.s3*be*be)*be+(this.ex||0)*(1+h*.15);if(fr>this.sr*.45){this.a[i]=0;this.b[i]=0;this.q[i]=this.p[i]=0;continue}const r=Math.exp(-s/this.sr);this.a[i]=2*r*Math.cos(T*fr);this.b[i]=r*r}}
 /* pulsación: desplazamiento triangular en `x`, redondeado por el dedo o la púa, sobre lo que quede sonando */
 pulsa(A,x,ancho,resto=.12){for(let i=0;i<this.nm;i++){const h=i+1,w=h*Math.PI,g=2*A*Math.sin(w*x)/(w*w*x*(1-x))*Math.exp(-.5*(w*ancho)**2);this.q[i]=this.q[i]*resto+g;this.p[i]=this.p[i]*resto+g}}
 /* cada modo tiembla por su cuenta, despacio, como en las cuerdas medidas; r: ruido, g: tamaño. Solo cambia lo que se oye de cada modo: tocar el estado de la cuerda le inyectaba energía */
 vibra(r,g){const n=this.nm,U=this.vu||(this.vu=new Float64Array(n)),W=this.vw||(this.vw=new Float64Array(n)),G=this.G||(this.G=new Float64Array(n).fill(1));this.vg=(this.vg||0)+(g-(this.vg||0))*.02;for(let i=0;i<n;i++){U[i]+=r.n()*.16-U[i]*.02;W[i]+=(U[i]-W[i])*.12;G[i]=Math.exp(Math.max(-1.1,Math.min(.7,W[i]*this.vg)))}}
 paso(){const n=this.nm,q=this.q,p=this.p,a=this.a,b=this.b,m=this.np;let any=false;
  for(let j=0;j<m;j++){const v=this.fi[j];let y=0;for(let i=0;i<n;i++)y+=v[i]*q[i];const d=this.hb[j]-y;this.fz[j]=d>0?(any=true,this.K*d):0}
  let s=0;for(let i=0;i<n;i++){const z=a[i]*q[i]-b[i]*p[i];p[i]=q[i];q[i]=z}
  if(any)for(let j=0;j<m;j++){const F=this.fz[j];if(F){const v=this.fi[j];for(let i=0;i<n;i++)q[i]+=F*v[i]}}
  const G=this.G;if(G)for(let i=0;i<n;i++)s+=(i+1)*q[i]*G[i];else for(let i=0;i<n;i++)s+=(i+1)*q[i];return s}}
/* resonancias del cuerpo: [Hz, Q, ganancia] en paralelo con el sonido directo */
class Cuerpo{constructor(sr,R,dir=1){this.d=dir;this.m=R.map(([f,Q,g])=>{const w=2*Math.PI*f/sr,al=Math.sin(w)/(2*Q),a0=1+al;return{b:al*g/a0,a1:-2*Math.cos(w)/a0,a2:(1-al)/a0,x1:0,x2:0,y1:0,y2:0}})}
 paso(x){let s=x*this.d;for(const m of this.m){const y=m.b*(x-m.x2)-m.a1*m.y1-m.a2*m.y2;m.x2=m.x1;m.x1=x;m.y2=m.y1;m.y1=y;s+=y}return s}}
const normaliza=(d,pico=1)=>{let m=0;for(const x of d)m=Math.max(m,Math.abs(x));for(let i=0;i<d.length;i++)d[i]*=pico/m;return d};
/* paso alto suave: el cuerpo radia poco por debajo de unos 250 Hz, por eso la tanpura parece crecer tras el toque */
class Alto{constructor(sr,f){const w=Math.tan(Math.PI*f/sr);this.k=(1-w)/(1+w);this.g=1/(1+w);this.x=0;this.y=0}paso(x){const y=this.g*(x-this.x)+this.k*this.y;this.x=x;this.y=y;return y}}
/* una pulsación de tanpura. La caja está ajustada al color medio de cinco tramos de tanpura real (Jasraj, Joshi y rudra veena) */
function cuerdaTanpura(sr,f,o={}){const n=Math.floor(sr*(o.dur||8.5)),d=new Float32Array(n),c=new Cuerda({sr,f,...o.c}),B=new Cuerpo(sr,[[205,6.1,.58],[390,4.25,1.1],[760,4.6,.55],[1500,2.5,.09],[2900,3.9,-.16],[5200,1.5,1.82]],.136),H=new Alto(sr,o.pa||340);c.pulsa(o.A||.0024,o.x||.42,.02);
 for(let i=0;i<n;i++)d[i]=H.paso(B.paso(c.paso()))*Math.min(1,i/(sr*.012))*Math.min(1,(n-i)/(sr*1.4));return normaliza(d)}
/* cuerda de adorno: swarmandal, chikari */
function cuerdaSimple(sr,f,dur,o={}){const n=Math.floor(sr*dur),d=new Float32Array(n),c=new Cuerda({sr,f,tope:10000,s0:1.6,s1:.012,s3:1.2e-5,kap:0,...o.c}),B=new Cuerpo(sr,o.cu||[[420,4,.6],[1100,3,.5],[2600,2,.4]],.6),H=new Alto(sr,220);c.pulsa(.002,o.x||.13,o.an||.006);
 for(let i=0;i<n;i++)d[i]=H.paso(B.paso(c.paso()))*Math.min(1,i/(sr*.0008))*Math.min(1,(n-i)/(sr*.3));return normaliza(d)}
/* tabla: modos casi armónicos del dayan (razones medidas en golpes abiertos: 1,09 1,98 2,98 3,99 5,04 6,06; ICSV 2021) con pares degenerados que baten; el bayan cambia de altura con la muñeca */
function golpesTabla(sr,sa,azar){const G={},T=2*Math.PI/sr,u=(a,b)=>a+(b-a)*(azar()*.5+.5);
 const mk=(dur,fn)=>{const n=Math.floor(dur*sr),b=new Float32Array(n);fn(b,n);const k=Math.floor(sr*.015);for(let i=0;i<k;i++)b[n-1-i]*=i/k;return b};
 const modo=(b,f,tau,a,at=.0006,caida=0)=>{let p=u(0,.6);for(let i=0;i<b.length;i++){const t=i/sr;p+=T*f*(1+caida*Math.exp(-t/.02));b[i]+=Math.sin(p)*a*Math.exp(-t/tau)*(1-Math.exp(-t/at))}};
 const ruido=(b,f,q,tau,a,t0=0)=>{const w=2*Math.PI*f/sr,al=Math.sin(w)/(2*q),a0=1+al,c1=-2*Math.cos(w)/a0,c2=(1-al)/a0;let x1=0,x2=0,y1=0,y2=0;for(let i=Math.floor(t0*sr);i<b.length;i++){const t=i/sr-t0,x=t<tau*7?azar()*Math.exp(-t/tau):0,y=al/a0*(x-x2)-c1*y1-c2*y2;x2=x1;x1=x;y2=y1;y1=y;b[i]+=y*a}};
 const D=sa*2; // el dayan se afina a Sa
 const dayan=(b,L)=>L.forEach(([m,a,tau])=>{const f=D*m*(1+u(-.004,.004));modo(b,f,tau*u(.9,1.1),a*.62*u(.85,1.1));modo(b,f*(1+.0025*u(.6,1.6)),tau*u(.75,.95),a*.38*u(.8,1.1))});
 const caja=(b,a)=>{ruido(b,D*1.02,4,.02,a*.5);ruido(b,760,3,.008,a*.5)};
 const V=(k,n,dur,fn)=>{G[k]=[];for(let i=0;i<n;i++)G[k].push(mk(dur,(b,N)=>fn(b,n>1?i/(n-1):.5,N)))};
 V('na',4,1.1,(b,x)=>{dayan(b,[[1.088,.06,.12],[1.98,.30,.2],[2.98,.34,.17],[3.99,.17,.11],[5.04,.11,.08],[6.06,.05,.05],[7.17,.03,.04]]);ruido(b,u(3300,4300),1.6,.0045,1.1+.7*x);ruido(b,u(1700,2100),2.5,.007,.7);caja(b,.5)});
 V('tin',3,1.6,(b,x)=>{dayan(b,[[1.088,.09,.3],[1.98,.42,.33],[2.98,.18,.25],[3.99,.05,.16],[5.04,.02,.1]]);ruido(b,u(1900,2500),1.6,.004,.42+.3*x);caja(b,.3)});
 V('tun',2,1.5,(b)=>{dayan(b,[[1.088,.55,.3],[1.98,.08,.17],[2.98,.03,.1]]);ruido(b,1300,1.4,.005,.4)});
 V('ti',3,.16,(b)=>{ruido(b,u(1500,1900),1.3,.011,1.5);ruido(b,u(3000,3800),1.6,.005,.7);dayan(b,[[2.08,.10,.018],[3.1,.09,.014]])});
 V('ra',3,.16,(b)=>{ruido(b,u(1150,1450),1.3,.012,1.5);ruido(b,u(2500,3100),1.6,.005,.6);dayan(b,[[2.02,.13,.02],[1.05,.08,.02]])});
 V('kat',3,.2,(b)=>{ruido(b,u(560,700),1.1,.014,1.6);ruido(b,u(1500,2100),1.2,.008,1.1);modo(b,95,.02,.35)});
 // bayan: cuatro maneras de guiar la altura con la muñeca
 const F0=sa*(sa>135?.56:.6);const curvas=[t=>1+.05*Math.exp(-t/.03),t=>1+.34*(1-Math.exp(-t/.09))*Math.exp(-t/.5),t=>1.34-.34*(1-Math.exp(-t/.11)),t=>1+.42*Math.sin(Math.PI*Math.min(1,t/.42))];
 V('ge',8,1.3,(b,x)=>{const j=Math.round(x*7),cu=curvas[j%4],f0=F0*u(.985,1.015),fuerte=j>3;let p=0,p2=1,p3=2;for(let i=0;i<b.length;i++){const t=i/sr,f=f0*cu(t);p+=T*f;p2+=T*f*1.98;p3+=T*f*3.02;const e=1-Math.exp(-t/.0014);b[i]+=e*(.78*Math.sin(p)*Math.exp(-t/(fuerte?.36:.27))+.24*Math.sin(p2)*Math.exp(-t/.13)+.1*Math.sin(p3)*Math.exp(-t/.06))}ruido(b,u(420,560),1.1,.009,.9);ruido(b,1800,1.3,.004,.28)});
  /* pakhawaj: un solo cuerpo de dos caras. El lado grave lleva masa de harina y canta plano y largo; el agudo, abierto, se afina a Sa; los golpes cerrados son de palma */
 const P0=sa*(sa>125?.62:.8);V('pge',6,1.5,(b,x)=>{const j=Math.round(x*5),f0=P0*u(.988,1.012),sube=j>3;let p=0;for(let i=0;i<b.length;i++){const t=i/sr,f=f0*(1+.07*Math.exp(-t/.035)+(sube?.32*(1-Math.exp(-Math.max(0,t-(j>4?.34:.2))/.06)):0));p+=T*f;b[i]+=(1-Math.exp(-t/.0018))*(.8*Math.sin(p)*Math.exp(-t/.4)+.34*Math.sin(2*p+.4)*Math.exp(-t/.2)+.16*Math.sin(3.01*p)*Math.exp(-t/.09))}ruido(b,u(240,330),1.2,.013,1.1);ruido(b,900,1.3,.004,.3)});
 V('pta',4,1.4,(b,x)=>{dayan(b,[[1.01,.22,.3],[1.99,.36,.3],[2.99,.26,.24],[4,.12,.15],[5.02,.06,.09]]);ruido(b,u(1400,1900),1.4,.005,.22+.2*x);ruido(b,u(600,800),1.6,.01,.6)});
 V('pdin',3,1.7,(b)=>{dayan(b,[[1.01,.55,.42],[1.99,.24,.26],[2.99,.07,.12]]);ruido(b,u(900,1300),1.4,.006,.45)});
 V('pti',4,.2,(b)=>{ruido(b,u(800,1150),1.2,.014,1.5);ruido(b,u(1700,2200),1.5,.005,.13);dayan(b,[[2.02,.12,.03],[1.01,.1,.03]])});
 V('pkat',3,.22,(b)=>{ruido(b,u(380,520),1.1,.018,1.6);ruido(b,u(1100,1500),1.2,.007,.28);modo(b,88,.03,.35)});
 return G}
/* bol escrito -> manos que suenan */
const MANOS={dha:['ge','na'],dhin:['ge','tin'],na:['na'],ta:['na'],tin:['tin'],tu:['tun'],ge:['ge'],kat:['kat'],ki:['kat'],ti:['ti'],ra:['ra'],te:['ti'],
 Dha:['pge','pta'],Din:['pdin'],Ta:['pta'],Na:['pta'],Ga:['pge'],Di:['pdin'],Dhu:['pge','pti'],Ma:['pti'],Ki:['pkat'],Ka:['pkat'],Ti:['pti'],Tt:['pti']};
