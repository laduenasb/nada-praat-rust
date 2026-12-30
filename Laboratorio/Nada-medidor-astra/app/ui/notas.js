/* Nāda · de la curva medida a las notas, a la partitura de los instrumentos y a los archivos. Sin ventana: también corre en Node.
   Signos de AUTRIM: S r R g G m M P d D n N (m = Ma natural, M = Ma tivra), / sube deslizando, \ baja deslizando, ~ oscila. */
const Notas=(()=>{
const SW='SrRgGmMPdDnN',NOM=['Sa','re','Re','ga','Ga','ma','Ma','Pa','dha','Dha','ni','Ni'];
const letra=s=>SW[((s%12)+12)%12],octava=s=>Math.floor(s/12),nombre=s=>{const o=octava(s);return (o<0?'.'.repeat(-o):'')+letra(s)+(o>0?"'".repeat(o):'')},largo=s=>NOM[((s%12)+12)%12]+(octava(s)<0?' grave':octava(s)>1?' muy agudo':octava(s)>0?' agudo':'');
const by=b=>{const s=atob(b),o=new Uint8Array(s.length);for(let i=0;i<s.length;i++)o[i]=s.charCodeAt(i);return o};
function abre(m){const c=new Int16Array(by(m.c).buffer),a=new Int16Array(by(m.a).buffer),n=m.n,C=new Float32Array(n),A=new Float32Array(n),R=new Float32Array(n),dv=m.deriva||[];let k=0;
 for(let i=0;i<n;i++){let d=0;if(dv.length){const t=i/100;while(k<dv.length-2&&dv[k+1][0]<t)k++;const p=dv[k],q=dv[k+1]||p;d=t<=p[0]?p[1]:t>=q[0]?q[1]:p[1]+(q[1]-p[1])*(t-p[0])/(q[0]-p[0])}R[i]=d;C[i]=c[i]/10-d;A[i]=a[i]<=-32000?NaN:a[i]/10-d}
 return{n,sa:m.sa,c0:C,a:A,e0:by(m.e),f:by(m.f),deriva:dv,dr:R}}
const cents=s=>new Int16Array(by(s).buffer),SIN=-32000;
/* correcciones: [{a,b,op}] en centésimas; se aplican sobre la medida, que no se toca.
   'autrim' lleva dentro la curva copiada ({sa,c}): sigue valiendo aunque la traza se refresque o falte. D.o marca lo que viene de ahí. */
const copias=new WeakMap,copia=q=>{let v=copias.get(q);if(!v){try{v=cents(q.c)}catch(e){v=new Int16Array(0)}copias.set(q,v)}return v};
function aplica(D,L){const c=Float32Array.from(D.c0),e=Uint8Array.from(D.e0),r=new Uint8Array(D.n),o=new Uint8Array(D.n);for(const q of L||[]){const{a,b,op}=q,v=op==='autrim'?copia(q):null,K=v?1200*Math.log2(q.sa/D.sa):0;for(let i=Math.max(0,a);i<Math.min(D.n,b);i++){
  if(op==='sube'&&e[i])c[i]+=1200;else if(op==='baja'&&e[i])c[i]-=1200;else if(op==='calla')e[i]=0;else if(op==='bien'&&e[i])e[i]=1;else if(op==='praat'){if(!isNaN(D.a[i])){c[i]=D.a[i];e[i]=2;o[i]=0}else continue}else if(op==='autrim'){const x=v[i-a];if(x>SIN){c[i]=x/10+K-D.dr[i];e[i]=2;o[i]=1}else continue}else if(op==='auto'){c[i]=D.c0[i];e[i]=D.e0[i];r[i]=o[i]=0;continue}else continue;r[i]=1}}
 D.c=c;D.e=e;D.r=r;D.o=o;return D}
/* ---- comparación con la curva que dibujó AUTRIM ----
   T: {sa, v: cents×10 sobre su propio Sa}. Aquí se pasa al Sa y a la deriva de D, así que la misma altura en Hz cae en el mismo sitio. */
function traza(D,T){const t=new Float32Array(D.n).fill(NaN),K=1200*Math.log2(T.sa/D.sa);for(let i=0;i<Math.min(D.n,T.v.length);i++)if(T.v[i]>SIN)t[i]=T.v[i]/10+K-D.dr[i];return t}
/* clase de cada cuadro: 0 nada suena · 1 a ≤35 cents · 2 a ≤50 · 3 misma nota en otra octava · 4 otra nota · 5 solo Nāda · 6 solo AUTRIM · 7 ya usa la curva de AUTRIM (no cuenta) · 8 Nāda suena y no consta que el vídeo enseñe ahí la curva */
const CL={IGUAL:1,CERCA:2,OCTAVA:3,OTRA:4,NADA:5,AUTRIM:6,USADA:7,NOSE:8};
function compara(D,t,valido){const k=new Uint8Array(D.n),d=new Float32Array(D.n).fill(NaN),ve=new Uint8Array(D.n);for(const[a,b]of valido||[])ve.fill(1,Math.max(0,Math.round(a*100)),Math.max(0,Math.round(b*100)));
 for(let i=0;i<D.n;i++){const s=D.e[i]>0,h=!isNaN(t[i]);if(s&&D.o[i]){k[i]=7;continue}if(!s&&!h)continue;if(!h){k[i]=ve[i]?5:8;continue}if(!s){k[i]=6;continue}
  const x=d[i]=Math.round((D.c[i]-t[i])*10)/10,q=Math.abs(x),w=Math.round(q/1200);k[i]=q<=35?1:q<=50?2:w&&Math.abs(q-1200*w)<=50?3:4}return{k,d}}
/* tramos de al menos `min` cuadros de una clase; admite cortes de hasta 50 ms */
function tramosDe(C,cl,min=30){const o=[];let a=-1,u=-1,m=0;const cierra=()=>{if(a>=0&&m>=min)o.push({a:a/100,b:(u+1)/100,k:cl});a=-1;m=0};for(let i=0;i<C.k.length;i++)if(C.k[i]===cl){if(a>=0&&i-u>6)cierra();if(a<0)a=i;u=i;m++}cierra();return o}
function cuenta(D,C,a=0,b=D.n){const q=new Uint32Array(9),v=[];let f=0,g=0;for(let i=Math.max(0,a);i<Math.min(D.n,b);i++){const k=C.k[i];q[k]++;if(k>0&&k<5){v.push(Math.abs(C.d[i]));if(D.e[i]===1){f++;if(k<3)g++}}}const n=v.length,p=x=>n?100*x/n:null;
 return{comunes:n,mediana_abs:n?mediana(v):null,a35:p(q[1]),a50:p(q[1]+q[2]),octava:p(q[3]),otra:p(q[4]),firme_a50:f?100*g/f:null,solo_nada:q[5],solo_autrim:q[6],usados:q[7],sin_dato:q[8]}}
const media=(c,a,b,i,k)=>{let s=0,n=0;for(let j=Math.max(a,i-k);j<=Math.min(b-1,i+k);j++){s+=c[j];n++}return s/n};
const mediana=v=>{v=[...v].sort((x,y)=>x-y);return v[v.length>>1]};
/* trozos en que suena la melodía; se unen los cortes de hasta 50 ms si la altura sigue */
function trozos(D){const o=[],{c,e,n}=D;let i=0;while(i<n){if(!e[i]){i++;continue}const a=i;while(i<n&&e[i])i++;const u=o[o.length-1];if(u&&a-u[1]<=5&&Math.abs(c[a]-c[u[1]-1])<150)u[1]=i;else o.push([a,i])}return o.filter(q=>q[1]-q[0]>=5)}
/* Una nota es una altura que se queda (cambia menos de 35 cents en 80 ms, descontado el vibrato). Un toque es un giro que asoma al menos 80 cents entre dos alturas. */
function saca(D){const out=[],{c,e}=D;trozos(D).forEach(([a,b],fr)=>{const n=b-a,l=new Float32Array(n),r=new Float32Array(n);let ul=c[a];const x=i=>e[i]?ul=c[i]:ul;const z=new Float32Array(n);for(let i=0;i<n;i++)z[i]=x(a+i);
  for(let i=0;i<n;i++){r[i]=media(z,0,n,i,2);l[i]=media(z,0,n,i,8)}
  const est=(v,i,t)=>{let mi=1e9,ma=-1e9;for(let j=Math.max(0,i-4);j<=Math.min(n-1,i+4);j++){mi=Math.min(mi,v[j]);ma=Math.max(ma,v[j])}return ma-mi<t};
  const ok=new Uint8Array(n);for(let i=0;i<n;i++)ok[i]=est(r,i,35)||(est(l,i,18)&&Math.abs(z[i]-l[i])<85)?1:0;
  const N=[];let i=0;while(i<n){if(!ok[i]){i++;continue}const p=i;let s=0,k=0;while(i<n&&ok[i]&&(k<4||Math.abs(l[i]-s/k)<55)){s+=l[i];k++;i++}if(i===p)i++;N.push([p,i])}
  let L=N.filter(q=>q[1]-q[0]>=5).map(([p,q])=>{const ce=mediana(z.subarray(p,q));return{p,q,ce,s:Math.round(ce/100)}});
  // la misma nota partida por un quiebro breve vuelve a ser una
  for(let k=1;k<L.length;k++){const u=L[k-1],v=L[k];if(u.s===v.s&&v.p-u.q<=8&&Math.abs(u.ce-v.ce)<60){let mx=0;for(let j=u.q;j<v.p;j++)mx=Math.max(mx,Math.abs(r[j]-u.ce));if(mx<90){u.q=v.q;u.ce=mediana(z.subarray(u.p,u.q));u.s=Math.round(u.ce/100);L.splice(k--,1)}}}
  L=L.filter(q=>q.q-q.p>=8||L.length===1);
  // giros entre nota y nota
  const T=[],lim=[0,...L.flatMap(q=>[q.p,q.q]),n];for(let k=0;k<lim.length;k+=2){const p=lim[k],q=lim[k+1];if(q-p<4)continue;const ext=[];let dir=0,ma=r[p],mi=r[p],im=p,ii=p;for(let j=p;j<q;j++){if(r[j]>ma){ma=r[j];im=j}if(r[j]<mi){mi=r[j];ii=j}if(dir>=0&&ma-r[j]>80){if(dir>0||im>p+1)ext.push(im);dir=-1;mi=r[j];ii=j}else if(dir<=0&&r[j]-mi>80){if(dir<0||ii>p+1)ext.push(ii);dir=1;ma=r[j];im=j}}
   for(const j of ext){let g=j,h=j;const v=r[j];while(g>p&&Math.abs(r[g-1]-v)<45)g--;while(h<q-1&&Math.abs(r[h+1]-v)<45)h++;const zz=L.some(w=>Math.abs(w.ce-v)<45&&(Math.abs(w.p-h)<3||Math.abs(g-w.q)<3));if(!zz)T.push({p:g,q:Math.max(h+1,g+3),ce:v,s:Math.round(v/100),k:1})}}
  if(!L.length&&!T.length)return;const U=[...L,...T].sort((u,v)=>u.p-v.p);
  U.forEach((u,k)=>{let g=0,du=0,f=0,o=0;for(let j=u.p;j<u.q;j++){if(D.o&&D.o[a+j])o++;if(e[a+j]===3||e[a+j]===2)du++;f=Math.max(f,D.f[a+j])}const v=U[k-1];if(v&&u.p-v.q>=10&&Math.abs(u.ce-v.ce)>=80)g=u.ce>v.ce?'/':'\\';
   out.push({t:(a+u.p)/100,d:(u.q-u.p)/100,s:u.s,ce:Math.round(u.ce),of:Math.round(u.ce-100*u.s),k:u.k||0,g:g||'',fr,du:du/(u.q-u.p)>.5?1:0,o:o/(u.q-u.p)>.5?1:0,v:f/255})});
  const F=out.filter(q=>q.fr===fr);for(let k=3;k<F.length;k++){const w=F.slice(k-3,k+1);if(w[0].s===w[2].s&&w[1].s===w[3].s&&w[0].s!==w[1].s&&Math.abs(w[0].ce-w[1].ce)<=260&&w[3].t-w[0].t<1.6&&w[3].t-w[0].t>.3)w.forEach(q=>q.g='~')}});return out}
/* con *: altura leída de AUTRIM. Texto al estilo de AUTRIM: junto = rápido, con espacio = normal, guiones = largo */
function texto(N){let o='',fr=-1;for(const n of N){if(n.k&&n.du&&!n.o)continue;if(n.fr!==fr){if(fr>=0)o+=o.endsWith('\n')?'':'\n';fr=n.fr;o+=mmss(n.t)+'  '}else o+=n.k||n.d<.12?'':' ';o+=(n.k?'('+nombre(n.s)+')':(n.g==='~'?'~':n.g)+nombre(n.s)+(n.o?'*':n.du?'?':''))+' -'.repeat(Math.min(6,Math.floor(n.d/.6)))}return o+'\n'}
const mmss=t=>Math.floor(t/60)+':'+String(Math.floor(t%60)).padStart(2,'0');
/* histograma de van der Meer («tonagrama»): solo donde la nota se sostiene */
function tonagrama(D,a=0,b=D.n){const{c,e}=D,h=new Float32Array(1200);let tot=0;for(let i=Math.max(8,a);i<Math.min(D.n-8,b);i++){if(e[i]!==1)continue;let mi=1e9,ma=-1e9,k=1;for(let j=i-7;j<=i+7;j+=2){if(!e[j]){k=0;break}mi=Math.min(mi,c[j]);ma=Math.max(ma,c[j])}if(k&&ma-mi<20){h[((Math.round(c[i])%1200)+1200)%1200]++;tot++}}
 const s=new Float32Array(1200);let mx=0;for(let i=0;i<1200;i++){let q=0;for(let d=-18;d<=18;d++)q+=h[(i+d+1200)%1200]*Math.exp(-.5*(d/6)**2);s[i]=q;mx=Math.max(mx,q)}
 const P=[];for(let g=0;g<12;g++){let m=0,k=0,su=0;for(let d=-50;d<50;d++){const i=(g*100+d+1200)%1200;su+=h[i];if(s[i]>m){m=s[i];k=d}}if(su/Math.max(1,tot)>.012&&Math.abs(k)<49)P.push({g,of:k,ce:g*100+k,pc:100*su/tot})}return{s,mx,tot,P}}
/* partitura para los instrumentos: la curva punto a punto, sin redondear a ninguna nota. ve = velocidad (1 = original) */
function partitura(D,N,{ve=1,tanpura=true,t0=2,oct=0}={}){const{c,e,f}=D,I=[];trozos(D).forEach(([a,b],k)=>{const p=[],A=[[0,0]];let ul=c[a];for(let i=a;i<b;i++){if(e[i])ul=c[i];const x=(i-a)/100/ve;p.push([x,ul+oct]);const l=Math.min(1,(f[i]/255)**2*1.5);if(e[i])A.push([x+.012,.16+.78*l**.55])}
  const d=(b-a)/100/ve;A.push([d+.03,0]);const T=N.filter(q=>q.fr===k),pl=[[0,.55+.4*(T[0]?T[0].v:.5),1]];let up=0;for(const q of T){const i=Math.round(q.t*100),x=q.t-a/100;if(x-up<.09)continue;let mi=255;for(let j=Math.max(a,i-9);j<i;j++)mi=Math.min(mi,f[j]);let mx=0;for(let j=i;j<Math.min(b,i+9);j++)mx=Math.max(mx,f[j]);if(mx>mi*1.28+4||(x-up>1.3&&!q.k)){pl.push([x/ve,.35+.55*mx/255,pl.length%2]);up=x}}
  I.push({t:t0+a/100/ve,d:d+.03,s:0,f:k,v:T[0]?T[0].v:.6,p,a:A,pl,at:.02})});
 const dur=t0+D.n/100/ve+9,tan=[];if(tanpura)for(let t=.2,j=0;t<dur-4;t+=4.6,j++)for(const[i,x]of[[0,0],[1,1.15],[2,2.1],[3,3.05]])tan.push({t:t+x+.03*Math.sin(j*7+i),i,v:.8,k:j});
 return{notas:I,perc:[],tan,cama:[],aire:[],dur,t0}}
/* ---- archivos ---- */
const csv=N=>'\ufeffinicio_s;duracion_s;nota;octava;cents_desde_Sa;desvio_cents;tipo;adorno;fiabilidad\r\n'+N.map(n=>[n.t.toFixed(2),n.d.toFixed(2),letra(n.s),octava(n.s),n.ce,n.of,n.k?'toque':'nota',n.g==='/'?'sube':n.g==='\\'?'baja':n.g==='~'?'oscila':'',n.o?'leída de AUTRIM':n.du?'dudosa':'contrastada'].join(';').replace(/\./g,',')).join('\r\n')+'\r\n';
const hz=(D,i)=>{let d=0;const dv=D.deriva;if(dv.length){const t=i/100;let k=0;while(k<dv.length-2&&dv[k+1][0]<t)k++;const p=dv[k],q=dv[k+1]||p;d=t<=p[0]?p[1]:t>=q[0]?q[1]:p[1]+(q[1]-p[1])*(t-p[0])/(q[0]-p[0])}return D.sa*2**((D.c[i]+d)/1200)};
/* PitchTier de PRAAT en hercios reales: Read from file… y se superpone a la grabación */
function pitchTier(D){const L=[];for(let i=0;i<D.n;i++)if(D.e[i])L.push([(i/100).toFixed(2),hz(D,i).toFixed(3)]);return`File type = "ooTextFile"\nObject class = "PitchTier"\n\nxmin = 0\nxmax = ${D.n/100}\npoints: size = ${L.length}\n`+L.map(([t,h],i)=>`points [${i+1}]:\n    number = ${t}\n    value = ${h}\n`).join('')}
/* TextGrid: una capa de notas y otra con los sam. Si algo viene de AUTRIM, dos capas más lo dicen; `deA` son los sam copiados */
const deOtro=D=>{const o=[];for(let i=0;i<D.n;i++)if(D.o&&D.o[i]&&D.e[i]){const a=i;while(i<D.n&&D.o[i]&&D.e[i])i++;o.push([a/100,i/100])}return o};
function textGrid(D,N,sams,deA=[]){const OR=deOtro(D),ex=OR.length||deA.length;const X=D.n/100,I=[];let u=0;for(const n of N){const a=Math.max(u,n.t),b=Math.min(X,n.t+n.d);if(b-a<.005)continue;if(a>u+1e-6)I.push([u,a,'']);I.push([a,b,nombre(n.s)]);u=b}if(u<X)I.push([u,X,'']);const q=s=>String(s).replace(/"/g,'""'),S=[...sams].sort((a,b)=>a-b);
 return`File type = "ooTextFile"\nObject class = "TextGrid"\n\nxmin = 0\nxmax = ${X}\ntiers? <exists>\nsize = ${ex?4:2}\nitem []:\n    item [1]:\n        class = "IntervalTier"\n        name = "notas"\n        xmin = 0\n        xmax = ${X}\n        intervals: size = ${I.length}\n`+I.map(([a,b,s],i)=>`        intervals [${i+1}]:\n            xmin = ${+a.toFixed(4)}\n            xmax = ${+b.toFixed(4)}\n            text = "${q(s)}"\n`).join('')+`    item [2]:\n        class = "TextTier"\n        name = "sam"\n        xmin = 0\n        xmax = ${X}\n        points: size = ${S.length}\n`+S.map((t,i)=>`        points [${i+1}]:\n            number = ${+t.toFixed(4)}\n            mark = "sam"\n`).join('')+(ex?procede(OR,deA,X):'')}
function procede(OR,deA,X){const I=[];let u=0;for(const[a,b]of OR){if(a>u)I.push([u,a,'']);I.push([a,b,'AUTRIM, leida de la imagen']);u=b}if(u<X)I.push([u,X,'']);
 return`    item [3]:\n        class = "IntervalTier"\n        name = "origen de la altura"\n        xmin = 0\n        xmax = ${X}\n        intervals: size = ${I.length}\n`+I.map(([a,b,s],i)=>`        intervals [${i+1}]:\n            xmin = ${+a.toFixed(4)}\n            xmax = ${+b.toFixed(4)}\n            text = "${s}"\n`).join('')+`    item [4]:\n        class = "TextTier"\n        name = "origen del sam"\n        xmin = 0\n        xmax = ${X}\n        points: size = ${deA.length}\n`+deA.map((t,i)=>`        points [${i+1}]:\n            number = ${+t.toFixed(4)}\n            mark = "AUTRIM"\n`).join('')}
const samsDe=t=>{const k=t.search(/class = "TextTier"/);return k<0?[]:[...t.slice(k).matchAll(/number = ([\d.]+)\s+mark = "sam"/g)].map(m=>+m[1])};
/* MIDI con toda la curva en el pitch bend (rango ±24 semitonos). Do central = Sa */
function midi(D){const PP=480,tk=t=>Math.round(t*PP*2),ev=[],v=n=>{const b=[n&127];while(n>>=7)b.unshift(n&127|128);return b},bend=c=>{const x=Math.max(0,Math.min(16383,Math.round(8192+c/2400*8192)));return[224,x&127,x>>7]};
 for(const[c,d]of[[101,0],[100,0],[6,24],[38,0]])ev.push([0,0,[176,c,d]]);for(const[a,b]of trozos(D)){let u='',f=0,ul=D.c[a];for(let i=a;i<b;i++){if(D.e[i])ul=D.c[i];f=Math.max(f,D.f[i]);const q=bend(ul),k=q.join();if(k!==u){ev.push([tk(i/100),1,q]);u=k}}ev.push([tk(a/100),2,[144,60,Math.max(20,Math.round(f/255*115))]]);ev.push([tk(b/100)-2,-1,[128,60,0]])}
 const nota=s=>[255,1,s.length,...[...s].map(c=>c.charCodeAt(0))];for(const[a,b]of deOtro(D)){ev.push([tk(a),-2,nota('AUTRIM: empieza altura leida de la imagen')]);ev.push([tk(b),-3,nota('AUTRIM: termina')])}
 ev.sort((a,b)=>a[0]-b[0]||a[1]-b[1]);const d=[0,255,81,3,7,161,32];let l=0;for(const[t,,b]of ev){d.push(...v(Math.max(0,t-l)));for(const x of b)d.push(x);l=Math.max(l,t)}d.push(0,255,47,0);const u=n=>[n>>>24,n>>16&255,n>>8&255,n&255];const h=[77,84,104,100,0,0,0,6,0,0,0,1,PP>>8,PP&255,77,84,114,107,...u(d.length)],o=new Uint8Array(h.length+d.length);o.set(h);o.set(d,h.length);return o}
return{abre,aplica,cents,traza,compara,tramosDe,cuenta,CL,deOtro,trozos,saca,texto,tonagrama,partitura,csv,pitchTier,textGrid,samsDe,midi,letra,octava,nombre,largo,mmss,SW}})();
if(typeof module!=='undefined')module.exports=Notas;
