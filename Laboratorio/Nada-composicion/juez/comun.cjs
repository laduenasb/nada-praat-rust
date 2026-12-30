/* Juez de Nada · piezas comunes. Todo lo que se mide pasa por el mismo tubo: lava() -> Notas.saca() -> rasgos(). */
const fs=require('fs'),path=require('path'),RAIZ=path.join(__dirname,'../../..');
const Notas=require(path.join(RAIZ,'Nada - app/ui/notas.js'));
const LAB=path.join(RAIZ,'Laboratorio/Nada-ragas');
const RESERVA=['Jayateerth Mevundi','Mashkoor Ali Khan','Veena Sahasrabuddhe']; // ver RESERVA.md
const SW='SrRgGmMPdDnN'; // letras de los datos: m natural, M tivra
const MATRAS=[[/ektal/i,12],[/sitarkhani|tin?tal|tinal|tilvada|addha/i,16],[/jhumra|dhamar|dipchandi/i,14],[/rupak/i,7],[/jhaptal|sultal/i,10],[/chautal/i,12],[/mattatal/i,9]];
const med=v=>{if(!v.length)return NaN;v=[...v].sort((a,b)=>a-b);const m=v.length>>1;return v.length%2?v[m]:(v[m-1]+v[m])/2},
 cuan=(v,q)=>{if(!v.length)return NaN;v=[...v].sort((a,b)=>a-b);return v[Math.min(v.length-1,Math.floor(q*v.length))]},
 media=v=>v.length?v.reduce((a,b)=>a+b,0)/v.length:NaN,desv=v=>{if(v.length<2)return NaN;const m=media(v);return Math.sqrt(v.reduce((a,x)=>a+(x-m)**2,0)/(v.length-1))},
 frac=(v,f)=>v.length?v.filter(f).length/v.length:NaN;
function azar(a){a=a>>>0;const f=()=>{a=a+0x6D2B79F5|0;let t=Math.imul(a^a>>>15,1|a);t=t+Math.imul(t^t>>>7,61|t)^t;return((t^t>>>14)>>>0)/4294967296};f.g=()=>Math.sqrt(-2*Math.log(1-f()))*Math.cos(6.2832*f());return f}
const semilla=s=>{let a=2166136261;for(const c of String(s)){a^=c.charCodeAt(0);a=Math.imul(a,16777619)}return a>>>0};
function mm(c,e,k){const n=c.length,o=new Float32Array(n);let s=0,m=0,a=0,b=0;for(let i=0;i<n;i++){while(b<n&&b<=i+k){if(e[b]){s+=c[b];m++}b++}while(a<i-k){if(e[a]){s-=c[a];m--}a++}o[i]=m?s/m:c[i]}return o}
/* lavado igual para real y Nada: quita saltos de octava breves y motas, salva huecos cortos (consonantes o medida perdida) y alisa 50 ms */
const PUENTE=12;
function lava(c0,e0){const n=c0.length,e=Uint8Array.from(e0,x=>x?1:0),c=Float32Array.from(c0),micro={huecos:0,medios:0,motas:0};
 const T=[];for(let i=0;i<n;){if(!e[i]){i++;continue}let a=i;i++;while(i<n&&e[i]&&Math.abs(c[i]-c[i-1])<700)i++;T.push([a,i])}
 for(let k=0;k<T.length;k++){const[a,b]=T[k],p=T[k-1],q=T[k+1];const toca=(p&&a-p[1]<3)||(q&&q[0]-b<3);if(b-a<8||(b-a<30&&toca&&(!p||Math.abs(c[a]-c[p[1]-1])>700)&&(!q||Math.abs(c[q[0]]-c[b-1])>700))){e.fill(0,a,b);micro.motas++}}
 let u=-1;for(let i=0;i<n;i++)if(e[i]){if(u>=0&&i-u>1){const h=i-u-1;if(h<=PUENTE&&Math.abs(c[i]-c[u])<500){for(let j=u+1;j<i;j++){c[j]=c[u]+(c[i]-c[u])*(j-u)/(i-u);e[j]=1}micro.huecos++}else if(h<=35)micro.medios++}u=i}
 const l=mm(c,e,2);for(let i=0;i<n;i++)if(e[i])c[i]=l[i];return{c,e,micro}}
function mide(c0,e0){const w=lava(c0,e0),n=w.c.length,D={n,c:w.c,e:w.e,f:new Uint8Array(n),sa:200,deriva:[]};return{...w,n,N:Notas.saca(D)}}
/* rasgos de una ventana [a,b) en segundos. esc: clases de altura del raga */
function rasgos(M,a,b,esc,c0,e0){const i0=Math.round(a*100),i1=Math.min(M.n,Math.round(b*100)),{c,e}=M,N=M.N.filter(q=>q.t>=a&&q.t+q.d<=b+.3),Q=N.filter(q=>!q.k),r={},n=i1-i0;
 let so=0;for(let i=i0;i<i1;i++)so+=e[i];if(so<n*.25||Q.length<8)return null;
 const S=[...esc].sort((x,y)=>x-y),gr=s=>{const o=Math.floor(s/12),g=((s%12)+12)%12;let k=0,mi=9;S.forEach((x,i)=>{const d=Math.abs(x-g);if(d<mi){mi=d;k=i}});return o*S.length+k};
 // frases: separadas por mas de 0,35 s de silencio
 const F=[];{let p=-1,u=-1;for(let i=i0;i<i1;i++)if(e[i]){if(p<0)p=i;else if(i-u>35){F.push([p,u+1]);p=i}u=i}if(p>=0)F.push([p,u+1])}
 const pausas=F.slice(1).map((f,i)=>(f[0]-F[i][1])/100),FN=F.filter(f=>f[1]-f[0]>=30).map(f=>({f,q:Q.filter(x=>x.t*100>=f[0]-1&&x.t*100<f[1])})).filter(x=>x.q.length);
 const s=Q.map(x=>x.s),mv=[];for(let i=1;i<Q.length;i++)if(Q[i].t-Q[i-1].t-Q[i-1].d<.35)mv.push([i,s[i]-s[i-1]]);const mz=mv.filter(x=>x[1]);
 r.a_repite=frac(mv,x=>x[1]===0);r.a_vecina=frac(mz,x=>Math.abs(gr(s[x[0]])-gr(s[x[0]-1]))<=1);r.a_salto=frac(mz,x=>Math.abs(gr(s[x[0]])-gr(s[x[0]-1]))>=3);
 r.a_intervalo=media(mz.map(x=>Math.abs(x[1])));r.a_sube=frac(mz,x=>x[1]>0);
 let g=0,gt=0,ida=0,it=0;for(let i=1;i<mz.length;i++)if(mz[i][0]===mz[i-1][0]+1){gt++;if(mz[i][1]*mz[i-1][1]<0){g++;}it++;if(mz[i][1]===-mz[i-1][1])ida++}r.a_giro=gt?g/gt:NaN;r.a_idayvuelta=it?ida/it:NaN;
 const v=[];for(let i=i0;i<i1;i+=3)if(e[i])v.push(c[i]/100);r.a_ambito=cuan(v,.9)-cuan(v,.1);
 const du={};let td=0;for(const q of Q){du[q.s]=(du[q.s]||0)+q.d;td+=q.d}const pr=Object.values(du).map(x=>x/td);r.a_entropia=-pr.reduce((x,p)=>x+p*Math.log2(p),0)/Math.log2(S.length);r.a_domina=Math.max(...pr);
 r.a_notasFrase=media(FN.map(x=>Math.log2(x.q.length)));r.a_ambitoFrase=media(FN.map(x=>Math.max(...x.q.map(y=>y.s))-Math.min(...x.q.map(y=>y.s))));
 const F3=FN.filter(x=>x.q.length>2);r.a_finLargo=frac(F3,x=>x.q.at(-1).d>=Math.max(...x.q.map(y=>y.d)));r.a_finMismo=FN.length>2?FN.slice(1).filter((x,i)=>x.q.at(-1).s===FN[i].q.at(-1).s).length/(FN.length-1):NaN;
 r.a_cima=media(F3.map(x=>{const y=x.q.map(z=>z.s);return y.indexOf(Math.max(...y))/(y.length-1)}));r.a_finAltura=media(F3.map(x=>x.q.at(-1).s-media(x.q.map(z=>z.s))));
 // tiempo
 const sg=so/100;r.b_notas_s=Math.log2(Q.length/sg);r.b_toques_s=(N.length-Q.length)/sg;const io=[];for(let i=1;i<N.length;i++){const d=N[i].t-N[i-1].t;if(d<3&&N[i].t-N[i-1].t-N[i-1].d<.35)io.push(Math.log2(Math.max(.05,d)))}
 r.b_ioi=med(io);r.b_ioiVaria=desv(io);r.b_rapidas=frac(io,x=>x<Math.log2(.2));const dd=[];for(let i=1;i<io.length;i++)dd.push(Math.abs(io[i]-io[i-1]));r.b_ioiSalto=media(dd)/(desv(io)||NaN);
 const L=Q.map(q=>Math.log2(q.d));r.b_dur=med(L);r.b_durVaria=desv(L);r.b_larga=cuan(Q.map(q=>q.d),.95);r.b_suena=so/n;
 const fd=F.map(f=>Math.log2((f[1]-f[0])/100));r.b_frase=media(fd);r.b_fraseVaria=desv(fd);const pl=pausas.map(x=>Math.log2(x));r.b_pausa=media(pl);r.b_pausaVaria=desv(pl);r.b_quieta=td/sg;
 const ve=[];for(let i=i0+3;i<i1-3;i++){let ok=1;for(let j=-3;j<=3;j++)ok&=e[i+j];if(ok)ve.push(Math.abs(c[i+3]-c[i-3])/.06)}const mu=ve.filter(x=>x>250);r.b_seMueve=mu.length/(ve.length||1);r.b_vel=Math.log2(med(mu)||NaN);r.b_velAlta=Math.log2(cuan(mu,.9)||NaN);
 const me=M.b1||(M.b1=mm(c,e,5)),l2=M.b2||(M.b2=mm(c,e,15)),l3=M.b3||(M.b3=mm(c,e,50));const nq=[],ns=[],nl=[],ds=[];
 for(const q of Q)if(q.d>=.3){const x=Math.round(q.t*100),y=x+Math.round(q.d*100);let p1=0,p2=0,k=0;const w=[];for(let i=x+4;i<y-4;i++){if(!e[i])continue;p1+=(c[i]-me[i])**2;p2+=(me[i]-l2[i])**2;w.push(c[i]);k++}if(k>8){nq.push(Math.sqrt(p1/k));ns.push(Math.sqrt(p2/k));nl.push(desv(w));ds.push(q.of)}}
 r.m_temblor=Math.log2(med(nq)+.3||NaN);r.b_ondula=Math.log2(med(ns)+.3||NaN);r.b_notaMovida=Math.log2(med(nl)+.3||NaN);r.b_afinaVaria=desv(ds);
 {let p=0,k=0;for(let i=i0;i<i1;i++)if(e[i]){p+=(l2[i]-l3[i])**2;k++}r.b_ondaLenta=Math.log2(Math.sqrt(p/k)+1)}
 r.b_entrada=media(FN.map(x=>{const i=x.f[0]+3;return Math.abs(c[i]-x.q[0].ce)/100}).map(x=>Math.min(x,7)));
 // solo diagnostico: huellas del medidor, fuera de los jueces A y B
 if(c0){const R=[];let hc=0,hm=0,u=-1;for(let i=i0;i<i1;i++){if(e0[i]){if(u>=0){const h=i-u-1;if(h>0&&h<=12)hc++;else if(h>12&&h<=35)hm++}u=i}}for(const q of Q)if(q.d>=.25){const x=Math.round(q.t*100)+3,y=x+Math.round(q.d*100)-6;for(let i=x;i<y;i++)if(e0[i]&&e0[i-1]&&e0[i+1])R.push(Math.abs(c0[i-1]-2*c0[i]+c0[i+1]))}
  r.m_grano=Math.log2((R.length?media(R):NaN)+.1);r.m_huecosCortos=hc/sg;r.m_huecosMedios=hm/sg}
 r.x_altura=media(v);r.x_ajenas=Q.reduce((z,q)=>z+(S.includes(((q.s%12)+12)%12)?0:q.d),0)/td;return r}
/* compositor desde cualquier carpeta src; los .js nuevos entran antes que compositor.js (o despues, si se llaman z_*.js) */
function carga(src,orden){const no=['app.js','sinte.js','solista.js','fisica.js','ajustes.js'],nu=['ragas.js','compositor.js','auditor.js','interprete.js'];let fl=orden;
 if(!fl){const ex=fs.readdirSync(src).filter(f=>f.endsWith('.js')&&!no.includes(f)&&!nu.includes(f)).sort();fl=['ragas.js',...ex.filter(f=>!f.startsWith('z_')),...nu.slice(1),...ex.filter(f=>f.startsWith('z_'))]}
 return new Function(fl.map(f=>fs.readFileSync(path.join(src,f),'utf8')).join('\n')+'\nreturn{RAGAS,componer,interpretar,nuevaSesion,FORMAS,auditar:typeof auditar!=="undefined"?auditar:null}')()}
/* lo que suena de una interpretacion, cada 10 ms. En cuerda pulsada el sonido se da por apagado tras `cola` s sin pulsar */
function curva(I,dur,ins){const n=Math.ceil(dur*100),c=new Float32Array(n),e=new Uint8Array(n),cola={sitar:1.6,veena:3}[ins];
 for(const q of I.notas){let k=0,j=0;const p=q.p,a=q.a;let mx=0;for(const x of a)mx=Math.max(mx,x[1]);const pl=(q.pl||[]).map(x=>x[0]);let z=0;
  for(let i=Math.max(0,Math.ceil(q.t*100));i<Math.min(n,(q.t+q.d)*100);i++){const t=i/100-q.t;while(k<p.length-2&&p[k+1][0]<=t)k++;while(j<a.length-2&&a[j+1][0]<=t)j++;const y=(L,m)=>{const A=L[m],B=L[m+1]||A;return t>=B[0]?B[1]:t<=A[0]?A[1]:A[1]+(B[1]-A[1])*(t-A[0])/(B[0]-A[0]||1)};
   c[i]=y(p,k);if(cola){while(z<pl.length-1&&pl[z+1]<=t)z++;e[i]=y(a,j)>.3&&(!pl.length||t-pl[z]<cola)?1:0}else e[i]=y(a,j)>.2*mx?1:0}}return{c,e}}
/* degradacion: ruido de altura, huecos y octavas con la estadistica del medidor (ruido.json, solo interpretes de desarrollo) */
function degrada(c0,e0,R,sem,k=1,tb=0){const rnd=azar(semilla('deg'+sem)),n=c0.length,V=R[Math.floor(rnd()*R.length)],e=Uint8Array.from(e0),l=mm(c0,e0,1),c=new Float32Array(n);let x=0,y=0;
 for(let i=0;i<n;i++){x=.6*x+rnd.g()*V.grano*k;if(tb)y=.85*y+rnd.g()*tb;c[i]=l[i]+x+y}
 let so=0;for(let i=0;i<n;i++)so+=e[i];const pone=(m,f)=>{for(let q=0;q<m;q++){const i=Math.floor(rnd()*n);if(e0[i])f(i);else q-=rnd()<.9?1:0}};
 pone(Math.round(so/100*V.tasa*k),i=>{const h=V.largos[Math.floor(rnd()*V.largos.length)];e.fill(0,i,Math.min(n,i+h))});
 pone(Math.round(so/100*V.octavas*k),i=>{const h=5+Math.floor(rnd()*25),o=rnd()<.5?1200:-1200;for(let j=i;j<Math.min(n,i+h);j++)c[j]+=o});return{c,e}}
function ventanas(M,tramos,esc,c0,e0,W=60){const o=[];for(const[a,b,es]of tramos)for(let t=a;t+W<=b+.01;t+=W){const r=rasgos(M,t,t+W,esc,c0,e0);if(r)o.push({t:+t.toFixed(1),es,r})}return o}
const cort=N=>N.filter(q=>!q.k).map(q=>[+q.t.toFixed(2),+q.d.toFixed(2),q.s,q.fr]);
module.exports={fs,path,RAIZ,LAB,Notas,RESERVA,SW,MATRAS,med,media,desv,cuan,azar,semilla,mide,rasgos,ventanas,carga,curva,degrada,cort,mm};
