/* Nāda · instrumentos solistas. Reciben altura continua, presión y pulsaciones; devuelven mono en bloques cortos. */
class Ruido{constructor(s){this.s=s||22222}n(){let r=this.s;r^=r<<13;r^=r>>>17;r^=r<<5;this.s=r;return(r>>>0)/2147483648-1}}
/* rudra veena: cuerda y cuerpo ajustados a los armónicos medidos en 114 notas de una grabación real (prueba ciega/timbre.py). No contiene audio de ella */
const VEENA={x:.1126,an:.0201,kap:.22,xb:.00879,s0:.0416,s1:.00143,s3:9.57e-5,dir:.236,g:[.85,.6,.612,.17],hp:125,tono:1};
/* Vida de cada golpe de veena. Cada uno nace, se sostiene y se apaga distinto; el siguiente recuerda algo del anterior.
   brillo: reparto del brillo y del chasquido · tiembla: reparto del temblor · apaga: caída propia (nepers/s) · agudo: temblor que el agudo no comparte con el grave
   Tamaños ajustados a cinco tramos reales con Laboratorio/Nada-composicion/tres-sonidos/audio.py */
const VIDA={brillo:1.3,tiembla:.5,apaga:.4,caida:.9,agudo:.4,fondo:.4,modos:1.7,memoria:.35,nivel:.45};
/* Tracto vocal que se mueve: resonadores en serie (F1 a F5), girados paso a paso para que cambiar de vocal no haga clic. [F1..F5 en Hz, nivel en dB, anchos de F1 y F2]
   Hombre. Son valores habituales de la fonética, sin copiar a ningún cantante. m n l: aproximación con F1 bajo y más pérdidas; r: un toque que tapa el sonido */
const TRACTO={a:[700,1220,2480,3080,3900,0,80,90],A:[580,1370,2480,3080,3900,0,75,95],e:[430,1780,2520,3150,3950,0,65,90],i:[310,2080,2750,3250,4000,0,55,95],o:[460,860,2480,3000,3850,0,65,75],u:[340,720,2400,2950,3800,0,60,70],
 m:[270,1020,2200,2900,3600,-7,110,260],n:[280,1450,2450,2950,3650,-7,110,260],l:[370,1250,2650,3150,3700,-3,80,140],r:[440,1400,2100,2950,3650,-9,90,140]};
const TRV={dentro:.13,igual:.7,g:.27,b:1.2,alto:1450,sube:.42,abre:.62}; // sube, abre: la glotis se abre despacio y se cierra de golpe (Rosenberg, 1971); del golpe salen los agudos
class Tracto{constructor(sr){this.sr=sr;this.p=null;this.u=new Float64Array(5);this.v=new Float64Array(5);this.c=new Float64Array(5);this.s=new Float64Array(5);this.g=new Float64Array(5);this.n=0;this.dc=new Float64Array(5);this.ds=new Float64Array(5);this.dg=new Float64Array(5);this.dn=0;this.w=[0,0,0];this.b=Math.exp(-2*Math.PI*TRV.alto/sr);this.z=[0,0]}
 /* nivel con que saldrían los armónicos de f0 por este tracto: la garganta compensa parte de lo que gana o pierde cada vocal y cada altura */
 nivel(F,B,f0){let e=0;const H=Math.min(14,Math.floor(3600/f0));for(let h=1;h<=H;h++){const f=f0*h;let a=1/(h*h*(1+f*f/4e6));for(let i=0;i<5;i++){const x=f/F[i],y=B[i]*f/(F[i]*F[i]);a/=(1-x*x)*(1-x*x)+y*y}e+=a}return Math.log(e)/2}
 /* q: vocal a la que se va; ms: cuánto tarda; ap: apertura (deriva lenta); f0: por encima de F1, F1 sube con ella */
 va(q,seg,n,ap,f0){const T=TRACTO[q]||TRACTO.a,sr=this.sr,k=1-Math.exp(-n/sr/(Math.max(.012,seg)/3.2)),z=this.p,D=[];for(let i=0;i<8;i++)D[i]=i===5?T[5]*.115:Math.log(T[i]);
  if(!z){this.p=D.slice();this.q=D.slice()}else for(let i=0;i<8;i++){this.q[i]+=(D[i]-this.q[i])*k;z[i]+=(this.q[i]-z[i])*k}
  const P=this.p,FF=this.FF||(this.FF=[0,0,0,0,0]),BB=this.BB||(this.BB=[0,0,0,0,0]);for(let i=0;i<5;i++){let F=Math.exp(P[i]+(i<3?ap[i]*TRV.dentro:0));if(i===0)F=Math.pow(F**8+(1.04*f0)**8,1/8);const B=i===0?Math.exp(P[6])*TRV.b:i===1?Math.exp(P[7])*TRV.b:[0,0,210,230,220][i]*TRV.b,r=Math.exp(-Math.PI*B/sr),w=2*Math.PI*F/sr,c=r*Math.cos(w),s=r*Math.sin(w),g=(1-2*c+r*r)/s;FF[i]=F;BB[i]=B;
   if(!this.vivo){this.c[i]=c;this.s[i]=s;this.g[i]=g}this.dc[i]=(c-this.c[i])/n;this.ds[i]=(s-this.s[i])/n;this.dg[i]=(g-this.g[i])/n}
  const G=TRV.g*Math.exp(P[5]-TRV.igual*this.nivel(FF,BB,f0));if(!this.vivo){this.n=G;this.vivo=true}this.dn=(G-this.n)/n}
 paso(x){const U=this.u,V=this.v,C=this.c,S=this.s,G=this.g;for(let i=0;i<5;i++){const c=C[i]+=this.dc[i],s=S[i]+=this.ds[i],g=G[i]+=this.dg[i],u=U[i],v=V[i],a=c*u-s*v+x;V[i]=s*u+c*v;U[i]=a;x=V[i]*g}
  // las resonancias por encima de F5 no se calculan una a una: levantan el agudo casi como f² (Fant, 1960)
  const b=this.b,q=1/(1-b),Z=this.z,y=(x-b*Z[0])*q,w=(y-b*Z[1])*q;Z[0]=x;Z[1]=y;return w*(this.n+=this.dn)}}
class Solista{
 constructor(sr,tipo,sa,sem=1){this.sr=sr;this.tipo=tipo;this.sa=sa;this.r=new Ruido(7919*sem+13);this.ph=0;this.f=0;this.e=0;this.br=0;this.d1=0;this.d2=0;this.d3=0;this.d4=0;this.nl=0;this.pa=this.pb=this.pv=this.lh=0;this.gb=this.gv=1;this.fluc=new Float32Array(14).fill(1);this.fo=new Float32Array(14).fill(1);
  if(tipo==='sitar'||tipo==='sarod'){const st=tipo==='sitar';this.c=new Cuerda({sr,f:sa,nm:Math.min(72,Math.floor(9000/sa)),s0:st?.75:1.9,s1:st?.008:.02,s3:st?5e-6:3e-5,xb:.02,paso:.005,np:7,kap:st?.4:0,h:0,disp:st?2.2e-5:3e-5});
   this.bo=new Cuerpo(sr,st?[[230,5,.6],[415,6,.7],[820,4,.8],[1650,2.5,1.1],[3100,1.6,1.3]]:[[185,6,.9],[340,5,1],[640,4,.9],[1250,3,.5]],st?.5:.35);this.hp=new Alto(sr,st?170:110);this.pul=0;this.pf=0}
  else if(tipo==='veena'){const V=VEENA;this.c=new Cuerda({sr,f:sa,nm:Math.min(44,Math.floor(6000/sa)),s0:V.s0,s1:V.s1,s3:V.s3,xb:V.xb,paso:.005,np:7,kap:V.kap,h:0,disp:1.5e-5});this.bo=new Cuerpo(sr,[[150,2.5,V.g[0]],[290,2.5,V.g[1]],[620,2.5,V.g[2]],[1250,2,V.g[3]]],V.dir);this.hp=new Alto(sr,V.hp);this.pul=0}
  else if(tipo==='sarangi'){this.bo=new Cuerpo(sr,[[290,5,.9],[540,6,1.1],[930,6,1.2],[1420,7,.9],[2250,5,.75],[3300,4,.45]],.16);this.hp=new Alto(sr,170);this.co=new Float32Array(Math.ceil(sr/60));this.ci=0}
  else if(tipo==='voz'){this.bo=new Cuerpo(sr,[[690,8,1.5],[1120,10,1.05],[2520,13,.42],[3080,14,.4],[3700,12,.25]],.05);this.hp=new Alto(sr,90)}
  else if(tipo==='trazo')this.hp=new Alto(sr,60); // timbre neutro para oír una curva medida, sin aire ni cuerda
  else{this.nb=new Cuerpo(sr,[[900,1.2,.5],[2300,1.3,.8],[4800,1.2,.5]],0);this.hp=new Alto(sr,150);this.cp=new Float32Array(Math.ceil(sr/90));this.ci=0}}
 calla(){if(this.tr){this.tr.u.fill(0);this.tr.v.fill(0);this.tr.z=[0,0];this.tr.p=null;this.tr.vivo=false}this.pa=this.pb=this.pv=this.lh=0;this.gb=this.gv=1;this.e=0;this.f=0;this.pend=0;this.oa=null;if(this.c){this.c.q.fill(0);this.c.p.fill(0)}}
 /* vocales de la frase: V=[[segundo,sonido,transición]...], x: segundo de la frase */
 vocal(V,x){if(!V){this.voc=null;return}let q=V[0];for(const e of V)if(e[0]<=x)q=e;else break;this.voc=q}
 /* pulsación: v fuerza, da=1 hacia dentro, da=0 hacia fuera */
 pulsa(v,da=1){if(!this.c)return;this.pend=v*(da?1:.82)}
 /* o: salida; f1: altura final; a: presión objetivo 0..1; bri: brillo 0..1 */
 bloque(o,n,f1,a,bri,at){const sr=this.sr,TP=2*Math.PI,r=this.r;if(!this.f)this.f=f1;
  // la mano nunca está del todo quieta: deriva lenta
  this.d1+=r.n()*.09-this.d1*.012;this.d2+=(this.d1-this.d2)*.1;const mano=this.exacto?0:{sitar:.9,veena:17,sarod:3,sarangi:27,voz:38,bansuri:21}[this.tipo];if(this.tipo==='sitar')f1*=.9984;else if(this.tipo==='veena')f1*=VEENA.tono; // el roce acorta la cuerda y la sube unos 3 cents: se compensa
 
  f1*=Math.pow(2,this.d2*mano/1200);const f0=this.f,df=(f1-f0)/n;this.f=f1;let f=f0;
  if(this.tipo==='veena'){this.d3+=r.n()*.16-this.d3*.02;this.d4+=(this.d3-this.d4)*.12}const viva=this.tipo==='veena'&&!this.exacto;let agu=1;if(viva){this.d5=(this.d5||0)+r.n()*.16-(this.d5||0)*.02;this.d6=(this.d6||0)+(this.d5-(this.d6||0))*.12;agu=Math.exp(this.d6*VIDA.agudo*(this.kt||1))}const tre=this.tipo==='veena'?Math.exp(this.d4*(viva?VIDA.fondo*(this.kt||1):.36)):1; // la cuerda late un poco al apagarse
  if(this.c){const c=this.c;if(Math.abs(f1-c.f)/c.f>2e-5){c.o.lon=Math.min(1.4,this.sa/f1);c.afina(f1)}
   if(this.pend){const v=this.pend;let fu=1;this.pend=0;if(this.tipo==='veena'){const g=()=>(r.n()+r.n()+r.n()),m=VIDA.memoria,q=Math.sqrt(1-m*m);let an=1,du=1;fu=1;if(viva){this.kb=Math.max(-1.8,Math.min(1.8,m*(this.kb||0)+q*g()));this.kc=m*(this.kc||0)+q*g();this.kt=Math.min(2.2,Math.exp(VIDA.tiembla*this.kc));this.kd=Math.min(2.5,VIDA.apaga*Math.exp(VIDA.caida*g()));an=Math.exp(-VIDA.brillo*this.kb);du=Math.exp(VIDA.brillo*this.kb);fu=Math.exp(-VIDA.nivel*Math.max(0,this.kb))}const u=Math.min(2,Math.max(0,Math.min(1.4,(v-.35)/.6))*(1+.3*r.n())*du);this.pa=1.6*u;this.pb=1.8*u;this.gb=1/(1+1.7*u); // gota y flecha: el toque suave es redondo; el fuerte, un pico corto y brillante sobre la misma cola
     c.pulsa(fu*(.001+.0018*v*v),VEENA.x+.05*r.n(),an*VEENA.an*(1-.4*Math.min(1,u))*(1.25-.35*v-1.7*Math.max(0,Math.min(.22,v-.85))),.25);this.pul=.008*v+.09*Math.max(0,Math.min(.22,v-.85))}else{c.pulsa(.001+.0018*v*v,.105+.02*r.n(),.0035+.006*(1-v),.18);this.pul=.05*v}}
   if(viva)c.vibra(r,VIDA.modos*(this.kt||1));const oa=a>0?1:a<0?-1:0;c.ex=oa>0?(viva&&this.kd||0):oa?26:5;if(oa!==this.oa){this.oa=oa;c.afina(f1)} // a<0: el dedo apaga la cuerda entre golpe y golpe
   /* la cuerda vibra también contra el puente: esa parte muere en centésimas (dos polarizaciones, Weinreich) */
   const vee=this.tipo==='veena',ka=Math.exp(-1/(sr*.018)),kb=Math.exp(-1/(sr*.11)),kh=1-Math.exp(-TP*900/sr),ks=1-Math.exp(-1/(sr*.0012));
   for(let i=0;i<n;i++){let s=c.paso()*62;if(this.pul>1e-4){s+=r.n()*this.pul*3;this.pul*=.9965**(44100/sr*2)}let y=this.hp.paso(this.bo.paso(s));if(vee){this.pa*=ka;this.pb*=kb;this.pv+=(this.pa+this.pb-this.pv)*ks;this.gv+=(this.gb-this.gv)*ks;this.lh+=(y-this.lh)*kh;y=this.gv*(y*(1+this.pv)+1.3*this.pv*(y-this.lh));if(agu!==1)y+=(agu-1)*(y-this.gv*this.lh)}o[i]=y*(vee?tre:this.tipo==='sitar'?.62:1)}return}
  this.d3+=r.n()*.16-this.d3*.02;this.d4+=(this.d3-this.d4)*.12;if(!this.exacto)a*=Math.exp(this.d4*.05); // ni el soplo ni el arco son parejos
  const ke=1-Math.exp(-n/sr/(a>this.e?(at||.05):.032)),e0=this.e;this.e+=(a-this.e)*ke;const de=(this.e-e0)/n;let e=e0;
  if(this.e<2e-4&&a===0){for(let i=0;i<n;i++)o[i]=0;this.ph=0;return}
  if(this.tipo==='trazo'){for(let i=0;i<n;i++){f+=df;e+=de;this.ph+=f/sr;if(this.ph>=1)this.ph-=1;const t=TP*this.ph;o[i]=.34*e*(Math.sin(t)+.42*Math.sin(2*t)+.24*Math.sin(3*t)+.12*Math.sin(4*t)+.06*Math.sin(5*t))}return}
  if(this.tipo==='bansuri'){ // tubo de bambú: pocos armónicos que crecen con el soplo, y aire que pasa por el propio tubo
   const E=this.e,reg=Math.log2(f1/261.6),pr=E*(.8+.4*bri);if(r.n()>.55)for(let k=0;k<8;k++)this.fo[k]=1+r.n()*(k?.22:.05);
   const A=this.A||(this.A=new Float32Array(8)),B=this.B||(this.B=new Float32Array(8));for(let k=0;k<8;k++){this.fluc[k]+=(this.fo[k]-this.fluc[k])*.03;B[k]=A[k]}
   const gr=Math.max(0,.55-reg*.55);A[0]=1-.12*gr;A[1]=(.20+.42*gr)*pr**.7;A[2]=(.13+.34*gr)*pr;A[3]=(.045+.12*gr)*pr*pr;A[4]=(.03+.07*gr)*pr**2.3;A[5]=.022*pr**3;A[6]=.012*pr**3;A[7]=.007*pr**3;for(let k=0;k<8;k++)A[k]*=this.fluc[k]*((k+1)*f1<sr*.45?1:0);
   const L=Math.max(8,Math.min(this.cp.length-2,sr/f1)),li=Math.floor(L),lf=L-li,CP=this.cp,cn=CP.length;
   for(let i=0;i<n;i++){f+=df;e+=de;this.ph+=f/sr;if(this.ph>=1)this.ph-=1;const t=TP*this.ph;let s=0;for(let k=0;k<8;k++)s+=(B[k]+(A[k]-B[k])*i/n)*Math.sin(t*(k+1)+k*.7);
    const w=r.n()*(.7+.3*Math.sin(t));let j=this.ci-li;if(j<0)j+=cn;let j2=j-1;if(j2<0)j2+=cn;const y=w*.28+.72*(CP[j]*(1-lf)+CP[j2]*lf);CP[this.ci]=y;if(++this.ci>=cn)this.ci=0;
    this.nl+=(w-this.nl)*.35;const air=this.nb.paso(this.nl)*.05+y*.055;o[i]=this.hp.paso(s*e*.42+air*(e**.6)*(.75+.7*this.sop))}
   this.sop*=Math.exp(-n/sr/.07);return}
  const voz=this.tipo==='voz',trz=voz&&this.voc?(this.tr||(this.tr=new Tracto(sr))):null;if(trz){const D=this.dv||(this.dv=[0,0,0]),W=trz.w;for(let i=0;i<3;i++){W[i]+=(this.azarV().n()*.19-W[i]*.018);D[i]+=(W[i]-D[i])*.02}trz.va(this.voc[1],this.voc[2],n,D,f1)}
  const CO=this.co,L=sr/(f1*(8.2+.6*Math.sin(this.d1)));
  for(let i=0;i<n;i++){f+=df;e+=de;const dt=f/sr;this.ph+=dt;if(this.ph>=1){this.ph-=1;this.jit=1+r.n()*(voz?.05:.07)}const p=this.ph;let x;
   if(voz){const u=trz?(p<TRV.sube?.5-.5*Math.cos(Math.PI*p/TRV.sube):p<TRV.abre?Math.cos(Math.PI/2*(p-TRV.sube)/(TRV.abre-TRV.sube)):0):p<.62?Math.sin(Math.PI*p/.62)**2*(p/.62):0;x=(u-this.nl);this.nl=u;x=x/dt*.055*(this.jit||1)+r.n()*(.018+.05*u)}
   else{let sw=2*p-1;if(p<dt){const u=p/dt;sw-=u+u-u*u-1}else if(p>1-dt){const u=(p-1)/dt;sw-=u*u+u+u+1}sw*=this.jit||1; // arco: diente de sierra, muesca del punto de roce y ruido de resina en cada resbalón
    CO[this.ci]=sw;let j=this.ci-L;if(j<0)j+=CO.length;const j0=Math.floor(j),jf=j-j0;x=sw-.62*(CO[j0]*(1-jf)+CO[(j0+1)%CO.length]*jf);if(++this.ci>=CO.length)this.ci=0;this.nl+=(r.n()-this.nl)*.5;x+=this.nl*(.1+.34*Math.exp(-p*9))*(1.1-.5*e)}
   this.br+=((.16+.5*bri)*(.45+.75*e)-this.br)*.002;this.lp=(this.lp||0)+(x-(this.lp||0))*Math.min(.95,this.br+.12);
   o[i]=this.hp.paso(trz?trz.paso(this.lp):this.bo.paso(this.lp))*e*(voz?.5:.34)}}
 azarV(){return this.rv||(this.rv=new Ruido(60013))} // sorteo aparte: la voz de siempre no cambia
}
Solista.prototype.sop=0;
