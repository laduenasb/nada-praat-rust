// Medidor común de pronunciación: recibe una curva de 10 ms ya abierta con Notas y devuelve sucesos. Lo usan igual las grabaciones y Nāda.
const fs=require('fs'),path=require('path');const RAIZ=path.join(__dirname,'../../..'),Notas=require(path.join(RAIZ,'Nada - app/ui/notas.js'));
const SW='SrRgGmMPdDnN',JI=[0,111.7,203.9,315.6,386.3,498,590.2,702,813.7,884.4,1017.6,1088.3];
const med=v=>{if(!v.length)return NaN;v=[...v].sort((a,b)=>a-b);const k=(v.length-1)/2;return(v[Math.floor(k)]+v[Math.ceil(k)])/2},pct=(v,p)=>{if(!v.length)return NaN;v=[...v].sort((a,b)=>a-b);const k=p*(v.length-1),i=Math.floor(k);return v[i]+(v[Math.min(i+1,v.length-1)]-v[i])*(k-i)},sd=v=>{let m=0;for(const x of v)m+=x;m/=v.length;let s=0;for(const x of v)s+=(x-m)**2;return Math.sqrt(s/v.length)};
const mod=(x,n)=>((x%n)+n)%n,db=f=>40*Math.log10(Math.max(f,1)/255);
function grado(c,G){let b=99,g=-1,o=0;for(const k of G){const d=mod(c-JI[k]+600,1200)-600;if(Math.abs(d)<Math.abs(b)){b=d;g=k}}if(Math.abs(b)>60)return null;return{g,of:b,o:Math.round((c-JI[g]-b)/1200)}}
const NH=120,H=Array.from({length:NH},(_,i)=>.5-.5*Math.cos(2*Math.PI*(i+.5)/NH));
/* oscilación de una ventana de 1,2 s: frecuencia y amplitud del pico, y qué parte de la variación se lleva */
function oscila(x){let mt=(NH-1)/2,m=0,q=0,w=0;for(let i=0;i<NH;i++){m+=x[i];q+=(i-mt)*x[i];w+=(i-mt)**2}m/=NH;q/=w;const r=x.map((v,i)=>v-m-q*(i-mt));let tot=0,E=0;for(let i=0;i<NH;i++){r[i]*=H[i];E+=r[i]*r[i];tot+=H[i]*H[i]}
 const P=[];for(let k=1;k<=11;k++){let a=0,b=0;for(let i=0;i<NH;i++){a+=r[i]*Math.cos(2*Math.PI*k*i/NH);b+=r[i]*Math.sin(2*Math.PI*k*i/NH)}P.push(2*(a*a+b*b)/NH)}let j=0;for(let k=1;k<P.length;k++)if(P[k]>P[j])j=k;const s=(P[j-1]||0)+P[j]+(P[j+1]||0);
 let hz=0;for(let k=Math.max(0,j-1);k<=Math.min(P.length-1,j+1);k++)hz+=(k+1)*P[k];return{hz:hz/s/1.2,am:Math.SQRT2*Math.sqrt(s/tot),con:s/(E+1e-9),cen:med(x)}}
/* zona(t) -> 'alap' | 'lento' | 'medio' | 'rapido' | null */
function mide(D,G,zona){const N=Notas.saca(D),{c,e,f,n}=D,o={notas:[],pasos:[],entradas:[],salidas:[],osc:[],largas:[],giros:[],fz:[],tot:{}},T=(z,k,v)=>{const q=o.tot[z]=o.tot[z]||{};q[k]=(q[k]||0)+v};
 // frases de aliento: cortes de hasta 0,25 s no separan
 const F=[];{let i=0;while(i<n){if(!e[i]){i++;continue}const a=i;while(i<n&&e[i])i++;const u=F[F.length-1];if(u&&a-u[1]<=25)u[1]=i;else F.push([a,i])}}
 const fr=new Int32Array(n).fill(-1);F.forEach(([a,b],k)=>fr.fill(k,a,b));
 for(let i=0;i<n;i++)if(e[i]){const z=zona(i/100);if(z)T(z,'suena',.01)}
 const L=N.map(x=>({...x,a:Math.round(x.t*100),b:Math.round((x.t+x.d)*100)}));
 for(let k=0;k<L.length;k++){const x=L[k],z=zona(x.t);if(!z)continue;if(x.k){T(z,'toques',1);continue}const q=[];const m=Math.min(4,Math.floor((x.b-x.a)*.2));for(let i=x.a+m;i<x.b-m;i++)if(e[i])q.push(c[i]);const ce=med(q);x.cc=ce;const gr=grado(ce,G);T(z,'quieta',x.d);T(z,'notas',1);
  let p=k-1;while(p>=0&&L[p].k)p--;const pr=p>=0&&L[p].cc!=null&&fr[L[p].a]===fr[x.a]&&x.a-L[p].b<60?L[p]:null;let e1=0;for(let i=x.a;i<x.b;i++)if(e[i]===1)e1++;
  if(gr)o.notas.push({t:x.t,d:x.d,g:gr.g,of:+gr.of.toFixed(1),o:gr.o,pr:pr?Math.round(pr.cc-ce):null,fr:fr[x.a],z,e1:+(e1/(x.b-x.a)).toFixed(2)});
  // cómo se llega
  if(x.d>=.15){const nuevo=x.a-F[fr[x.a]][0]<60&&!pr;let ini=x.a;while(ini>0&&e[ini-1]&&x.a-ini<60)ini--; // principio del sonido continuo
   const hueco=x.a-ini<60&&(ini===0||!e[ini-1]);const desde=pr&&pr.b>ini?pr.b:ini;let roce=0,mx=0;for(let i=Math.max(desde,x.a-30);i<x.a;i++){if(!e[i])continue;const v=c[i]-ce;if(Math.abs(v)>Math.abs(mx))mx=v}
   // roce = en los 300 ms previos se asoma ≥60 cents más allá de la nota por el lado contrario al de llegada, o arranca ahí tras un corte
   const s=pr&&pr.b>ini?Math.sign(pr.cc-ce):0;let op=0,mm=0;for(let i=Math.max(desde,x.a-30);i<x.a;i++)if(e[i]){const v=c[i]-ce;if(s&&v*s<0&&Math.abs(v)>Math.abs(op))op=v;if(s&&v*s>0&&Math.abs(v)-Math.abs(pr.cc-ce)>Math.abs(mm))mm=(Math.abs(v)-Math.abs(pr.cc-ce))*s}
   const c0=e[ini]?c[Math.min(ini+1,x.a)]-ce:0;let tipo;if(s)tipo=Math.abs(op)>=60||Math.abs(mm)>=60?'roce':Math.abs(pr.cc-ce)<60?'misma':(x.a-pr.b)>=15?'desliza':'directa';else tipo=Math.abs(mx)>=60?'desdeCorte':'seca';
   o.entradas.push({z,nuevo:nuevo?1:0,tipo,d:x.d,c0:Math.round(c0),dt:(x.a-ini)/100,mx:Math.round(s?op:mx),g:gr?gr.g:-1})}
  // paso desde la nota anterior
  if(pr&&!L.slice(p+1,k).length){const dl=ce-pr.cc;let cont=true;for(let i=pr.b;i<x.a;i++)if(!e[i])cont=false;if(cont&&Math.abs(dl)>=70&&Math.abs(dl)<900){const y=i=>(c[i]-pr.cc)/dl;let i9=pr.b-3;while(i9<x.b&&y(i9)<.9)i9++;let i1=i9;while(i1>pr.a&&y(i1)>.1)i1--;if(i9<x.b&&i1>pr.a){const fx=(i,v)=>{const u=y(i-1),w=y(i);return i-1+(w===u?0:Math.max(0,Math.min(1,(v-u)/(w-u))))};const t9=fx(i9,.9),t1=fx(i1+1,.1);let i5=i1;while(y(i5)<.5)i5++;const t5=fx(i5,.5);let ov=0;for(let i=i9;i<Math.min(x.b,i9+15);i++)ov=Math.max(ov,y(i)-1);let mi=1e9;for(let i=i1;i<=i9;i++)mi=Math.min(mi,f[i]);let q=0;for(let i=i9;i<x.b&&Math.abs(c[i]-ce)>12;i++)q++;
    const fa=med(Array.from(f.subarray(pr.a,pr.b))),fb=med(Array.from(f.subarray(x.a,x.b)));let am=0;for(let i=pr.a;i<pr.b;i++)am=0;
    o.pasos.push({z,dl:Math.round(dl),T:+((t9-t1)/100).toFixed(3),s:+((t5-t1)/(t9-t1)).toFixed(2),ov:Math.round(ov*Math.abs(dl)),q:q/100,da:pr.d,db:x.d,hu:+(db(mi)-(db(fa)+db(fb))/2).toFixed(1)})}}}
  // interior de notas largas
  if(x.d>=.8){const q=[];let ok=true;for(let i=x.a+10;i<x.b-10;i++){if(!e[i]){ok=false;break}q.push(c[i])}if(ok&&q.length>=60){const l=q.map((_,i)=>{let s=0,m=0;for(let j=Math.max(0,i-12);j<=Math.min(q.length-1,i+12);j++){s+=q[j];m++}return s/m});const mt=(l.length-1)/2;let a=0,b=0,m=0;l.forEach((v,i)=>{m+=v/l.length});l.forEach((v,i)=>{a+=(i-mt)*(v-m);b+=(i-mt)**2});const pe=a/b;o.largas.push({z,d:x.d,len:sd(l.map((v,i)=>v-m-pe*(i-mt))),rap:sd(q.map((v,i)=>v-l[i])),pe:pe*100,g:gr?gr.g:-1})}}
 }
 // extremos de frase, giros y fuerza
 F.forEach(([a,b],k)=>{const z=zona(a/100);if(!z)return;const an=k?a-F[k-1][1]:999,de=k<F.length-1?F[k+1][0]-b:999,M=L.filter(x=>!x.k&&x.cc!=null&&x.a>=a&&x.a<b);
  if(M.length&&an>=40&&b-a>=50){const p=M[0],h=c[a+1]-p.cc;o.salidas.push({z,q:'ini',h:Math.round(h),t:(p.a-a)/100})}
  if(M.length&&de>=40&&b-a>=50){const u=M[M.length-1];let i=b-1;while(i>a&&!e[i])i--;const w=[];for(let j=Math.max(a,b-10);j<b;j++)w.push(db(f[j]));let mx=-99;for(let j=Math.max(a,b-60);j<b-10;j++)mx=Math.max(mx,db(f[j]));o.salidas.push({z,q:'fin',h:Math.round(c[Math.max(a,i-1)]-u.cc),t:(b-u.b)/100,du:u.d,dec:+(med(w)-mx).toFixed(1)})}
  let dir=0,r=c[a],it=a,ul=null;for(let i=a;i<b;i++){if(!e[i])continue;const v=c[i];if(dir>=0&&v>=r||dir<=0&&v<=r){r=v;it=i}else if(Math.abs(v-r)>70){if(ul&&dir)o.giros.push({z,dt:(it-ul[0])/100,h:Math.round(Math.abs(r-ul[1]))});else if(dir)T(z,'giro1',1);ul=[it,r];dir=v>r?1:-1;r=v;it=i}if(!dir&&Math.abs(v-c[a])>70)dir=v>c[a]?1:-1}
  // fuerza y altura dentro de la frase, descontando el tiempo
  if(b-a>=150){let S=[[0,0,0],[0,0,0],[0,0,0]],Y=[0,0,0],m=0,mc=0,my=0,mt=0;const I=[];for(let i=a+10;i<b-20;i+=2)if(e[i]&&f[i]>20&&f[i]<254)I.push(i);for(const i of I){mc+=c[i];my+=db(f[i]);mt+=i}m=I.length;if(m>50){mc/=m;my/=m;mt/=m;let cc=0,ct=0,tt=0,cy=0,ty=0;for(const i of I){const u=(c[i]-mc)/1200,v=(i-mt)/100,y=db(f[i])-my;cc+=u*u;ct+=u*v;tt+=v*v;cy+=u*y;ty+=v*y}const de=cc*tt-ct*ct;if(Math.sqrt(cc/m)>.1&&de>0)o.fz.push({z,b:(cy*tt-ty*ct)/de,w:cc})}}
  for(let i=a;i+NH<=b;i+=30){let ok=true;for(let j=i;j<i+NH;j++)if(!e[j]){ok=false;break}if(!ok)continue;const q=oscila(Array.from(c.subarray(i,i+NH)));const gr=grado(q.cen,G);o.osc.push({z:zona(i/100)||z,g:gr?gr.g:-1,hz:+q.hz.toFixed(2),am:+q.am.toFixed(1),con:+q.con.toFixed(2),fr:k})}});
 return o}
/* imita la óptica del medidor real sobre una curva exacta: ventana Hann de 64 ms, mediana de 5, media 1-2-1, rejilla de altura y corte de saltos */
function optica(x,am){const n=x.length,o=new Float32Array(n),w=[.05,.2,.32,.38,.32,.2,.05]; // Hann² a pasos de 10 ms (la media de altura se pondera con la energía)
 for(let i=0;i<n;i++){if(!(am[i]>0)){o[i]=NaN;continue}let s=0,q=0;for(let k=-3;k<=3;k++){const j=i+k;if(j<0||j>=n||!(am[j]>0))continue;const g=w[k+3]*am[j];s+=g*x[j];q+=g}o[i]=s/q}
 const m=new Float32Array(n);const v=(a,i)=>i<0||i>=n||isNaN(a[i])?NaN:a[i];for(let i=0;i<n;i++){if(isNaN(o[i])){m[i]=NaN;continue}const q=[];for(let k=-2;k<=2;k++){const y=v(o,i+k);q.push(isNaN(y)?o[i]:y)}q.sort((a,b)=>a-b);m[i]=q[2]}
 const r=new Float32Array(n);for(let i=0;i<n;i++){if(isNaN(m[i])){r[i]=0;continue}const a=v(m,i-1),b=v(m,i+1);r[i]=.5*m[i]+.25*(isNaN(a)?m[i]:a)+.25*(isNaN(b)?m[i]:b)}return r}
module.exports={mide,optica,Notas,med,pct,sd,mod,db,grado,SW,JI,RAIZ};
