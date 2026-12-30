/* Nāda · intérprete. Partitura -> gestos de un instrumento: curva de altura, presión, pulsaciones, aire y manos.
   La gramática (compositor) ya está decidida y auditada; aquí solo se pronuncia. Todo depende de la semilla y del instante de cada frase,
   de modo que recomponer tras un gesto no altera lo ya oído. */
const INSTR={bansuri:{nombre:'Bansuri',nota:'Flauta de bambú. Respira.',oct:2},sitar:{nombre:'Sitar',nota:'Cuerda pulsada con jivari.',oct:1},veena:{nombre:'Rudra veena',nota:'Cuerda grave del dhrupad. Cada nota se estira y tarda en apagarse.',oct:1},sarangi:{nombre:'Sarangi (en pruebas)',nota:'Arco; el que más se acerca a la voz.',oct:1},voz:{nombre:'Voz sintética (experimental)',nota:'Cambia de vocal, pero no dice palabras.',oct:1}};
/* Vecindades que el léxico del raga usa de verdad: desde qué nota de arriba se cae a cada una (`baja`) y desde cuál de abajo se sube (`sube`).
   Son las únicas que el intérprete puede rozar. `va(a,b)` dice si el paso de a a b está en el léxico: un adorno exige que existan todos sus pasos,
   y las notas débiles o ajenas (el ni de Bhairav, el Ni de Kamod) solo suenan donde la frase las escribe. */
function vecinas(R){if(R.ve)return R.ve;const baja={},sube={},vu={},entra={},pasos=new Set(),mete=(o,k,x)=>(o[k]=o[k]||new Set()).add(x),cl=(a,b)=>grado(a)+'>'+(b-a),va=(a,b)=>pasos.has(cl(a,b)),
  no=s=>!R.grados.includes(grado(s))||R.alpaG.includes(grado(s))&&R.nombre!=='Marwa',FR=[...R.cel,...R.pak];
 for(const f of FR)f.n.forEach((n,i)=>{let a=f.n[i-1]&&f.n[i-1].s;for(const k of[...(n.kan||[]),n.s]){if(a!=null)pasos.add(cl(a,k));a=k}});
 for(const f of FR)f.n.forEach((n,i)=>{const p=f.n[i-1],q=f.n[i-2],g=grado(n.s);for(const k of[...(n.kan||[]),...(p?[p.s]:[])]){const d=k-n.s;if(no(k)||!va(k,n.s))continue;if(d>0&&d<=4)mete(baja,g,d);if(d<0&&d>=-5)mete(entra,g,d);if(d<0&&d>=-4&&va(n.s,k))mete(sube,g,d)}
  if(p&&q&&q.s===n.s&&!no(p.s)&&p.s!==n.s&&Math.abs(p.s-n.s)<=4&&!n.kan)mete(vu,g,p.s-n.s)});
 const L=o=>{for(const k in o)o[k]=[...o[k]];return o};return R.ve={baja:L(baja),sube:L(sube),vu:L(vu),entra:L(entra),va}}
const DBO=2; // en la voz y en la flauta el agudo pide más presión de aire: las cuatro voces medidas suben de 2 a 6 dB por octava
const GK={alap:.42,roce:.45,posada:.4,tala:.9,toque:.75,arco:.42,ola:.35,arribaA:.25,firme:.42,posa:.12,suelta:.75,corteP:.44,baja:.5,entra:.94,entraT:.95,silaba:.75,ligaT:2.1,topeT:.95,liga:1.8,lento:.5,onda:.8,tope:.95,corte:.34};
/* Medido en 14 h de canto (111 vídeos de AUTRIM, 11 intérpretes); ajustado con seis y comprobado con los otros cinco. 0 = como antes.
   sube: al subir la voz va casi a su velocidad máxima; al bajar se toma su tiempo (11 de 11 intérpretes). llega: cents que falta o sobra según por dónde se llega.
   quieto: la nota larga con tala ligero descansa más. firme: Sa y Pa se mueven menos que las demás. kan: el roce prefiere la vecina más cercana.
   alto: parte de las primeras notas de frase que se toman desde arriba. pasa: a veces se sobrepasa la nota y se vuelve. hunde: la fuerza cede entre nota y nota. cae: la frase a veces se suelta hacia la vecina grave. andolan: hondura total, en cents. recto: parte de las carreras de voz y flauta sin gamak. silaba: notas largas con tala que se vuelven a articular (antes .75). toque: quiebros dentro de la nota con tala lento (antes .75). corta: pasos con tala separados por una sílaba (antes .92; medido: el 29 % de las notas llega ligada, Nāda el 15). hondo: entradas con tala desde dos notas más abajo. entra: cuánto dura la subida de entrada (medido: 200 ms; Nāda 310). comba: la nota no es recta, se curva unos cents por dentro (en cents; el sintetizador ya pone un temblor aparte). */
const DV={ap:.6,ap0:.03,ap1:.12,toque:.08,esp0:.05,esp1:.4,ida0:.06,ida1:.105,vu0:.9,vu1:1.7,cae0:.18,cae1:.42,sig:.35,cerca:.7,gh:.75,liga:1.5,gala:1.05,khat:.5,kv0:.8,kv1:1.2,gl0:.06,gl1:.095,du0:.45,du1:1.1,posa:.1};
const EV={dos:.8,g0:.26,v:1000,f:1.2,fija:.03};
const MD={sube:1,llega:1,quieto:1,firme:.45,kan:0,alto:.5,roce:.5,pasa:.3,hunde:.5,cae:.35,andolan:0,recto:.6,silaba:.35,toque:.3,corta:.5,hondo:.5,entra:.65,comba:0};
const suave=z=>z*z*(3-2*z);
/* curva y presión de una frase entera; los tiempos son relativos a su inicio */
/* figuras de la mano derecha, en pulsos: da ra da ra; da diri da ra; dar-da ra... Una por frase: la mano no es un metrónomo */
const BOL=[[1,1,1,1],[1,.5,.5,1,1],[1.5,.5,1,1],[1,1,2],[1.5,1.5,1],[2,.5,.5,1],[1,.5,.5,1,.5,.5],[3,1]];
const LIGA=[[1,1,1,1],[1,1,1,0],[1,0,1,1],[1,0,1,0],[1,0,0,1]]; // en las carreras de veena un golpe puede llevar dos o tres notas
function pronuncia(F,R,ins,rnd,o={}){if(MD.recto&&(F[0].rap||o.ligero)&&ins!=='sitar'&&ins!=='veena'&&rnd()<MD.recto)F=F.map(n=>({...n,gk:0})); // sapat: parte de las carreras se canta recta
 const bol=rnd.de(BOL);let bi=0,emp=0,gr=LIGA[0];
 const T0=F[0].t,P=[],A=[],pl=[],mu=[],N=F.length,corrida=!!F[0].rap,vee=ins==='veena',sitar=ins==='sitar'||vee,arco=ins==='sarangi'||ins==='voz',flauta=ins==='bansuri',ve=vecinas(R),de=v=>v[Math.floor(rnd()*v.length)],gz=()=>(rnd()+rnd()+rnd()-1.5)*1.15;
 const x=(t)=>{const u=P.length?P[P.length-1][0]:0;return Math.max(t,u+.002)},pon=(t,c)=>P.push([x(t),c]),cur=()=>P[P.length-1][1];
 /* ni la laringe ni el soplo saltan: hay una velocidad máxima de cambio de altura (Xu y Sun, 2002). Un gesto que llega tarde se retrasa; no se comprime */
 const llega=(x1,G1,to,modo)=>{const a=cur(),x0=x(x1),G=Math.max(x1+G1-x0,sitar&&!vee?0:Math.min(G1,.06)),n=Math.max(4,Math.min(9,Math.round(G/.03)));pon(x0,a);for(let i=1;i<=n;i++){const z=i/n;let y=suave(z);if(modo==='posa')y=.35*suave(z)+.65*(1-Math.pow(1-z,2.6));else if(modo==='cae')y=1-Math.exp(-3.6*z)*(1-z*z);else if(modo==='para')y=.45*y+.55*(1-Math.pow(1-z,2.4));else if(modo==='sube')y=.8*y+.2*z*z;if(modo!=='posa'&&o.libre&&!corrida&&!sitar&&G>.16)y=GK.lento*suave(z)+(1-GK.lento)*y; // en el alap el meend es parejo: se oye todo el camino
  pon(x0+G*z,a+(to-a)*y)}};
 /* un vaivén que da la vuelta sobre una altura ajena al raga la convierte en nota: el quiebro llega hasta la vecina o se queda en inflexión */
 const hondo=(s,k,fr)=>{const e=Math.abs(k*fr);return e>.6&&Math.abs(e-Math.abs(k))>.32?1+rnd.r(-.22,.1)/Math.abs(k):fr};
 const ola=rnd.r(1-GK.ola,1+GK.ola*.3),pre=o.pre||0;let cortado=false,bajo0=null;let volumen=0;const total=F[N-1].t+F[N-1].d-T0;
 for(let i=0;i<N;i++){const n=F[i],pr=F[i-1],sg=F[i+1],x0=n.t-T0,d=n.d,g=grado(n.s),fin=i===N-1,rap=!!n.rap&&!(fin&&d>.45),K=(rap?[]:n.kan||[]).map(s=>centsR(R,s));let roce=false;
  // la nota no es un punto fijo: cada vez cae un poco distinta, y depende de por dónde se llega
  let c=centsR(R,n.s)+(sitar?1.2:g===0||g===7?2.5:5)*gz();if(pr&&!rap&&g!==0&&g!==7)c+=(pr.s<n.s?-1:1)*(MD.llega||3);
  // pronunciación medida en las voces NCERT: se toca la vecina de arriba y se cae en curva a la nota
  let ar=ve.baja[g];if(ar&&pr)ar=ar.filter(k=>ve.va(pr.s,n.s+k));if(ar&&!ar.length)ar=null;if(!rap&&!K.length&&!n.an&&!n.pul&&!n.gl&&ar&&d>.34&&!(n.r==='sam'||n.z&&n.r==='tihai')&&(!pr||pr.s<n.s)&&rnd()<(sitar?.4:o.libre?(pr&&!cortado?GK.roce:0):pr?(MD.roce||.8):(o.entradaK||o.entradaV)&&ve.entra[g]?.length ? .12 : MD.alto)*(R.meend<.5?.55:R.meend<.7?.75:1)){const k=rnd()<MD.kan?ar.reduce((a,b)=>Math.abs(b)<Math.abs(a)?b:a):de(ar);K.push(c+(centsR(R,n.s+k)-centsR(R,n.s))*hondo(n.s,k,rnd.r(.62,1)));roce=true}
  // entrada: en Jasraj y Joshi la voz sube a la primera nota desde 1 a 3 semitonos por debajo y tarda medio segundo en posarse. Solo desde notas que el raga lleva hasta ella
  // En bada se prefiere el origen grave. Cada tramo está en ve.entra y solo ve.va permite el atajo.
  if(!pr){const de0=!sitar&&!rap&&!K.length&&!n.pul&&(ve.entra[g]||[]);if(de0&&de0.length&&rnd()<(o.libre?GK.entra:GK.entraT)){let k0=rnd()<.75?Math.min(...de0):de(de0),km=0;const L2=(ve.entra[grado(n.s+k0)]||[]).filter(k=>k0+k>=-7);if(L2.length&&rnd()<(o.entradaV?EV.dos:o.entradaK ? .95 : (k0>-3?.8:.45)*(o.libre?1:MD.hondo))){const k1=k0;k0+=o.entradaK||o.entradaV?Math.min(...L2):de(L2);if(!ve.va(n.s+k0,n.s))km=k1}
   if(o.entradaV){ /* medido en 39 vídeos: cuando la voz empieza a oírse ya viene subiendo, casi en línea recta, a unos 9 semitonos por segundo, y se posa en 0,26-0,40 s. La nota de en medio se recorre, no se salta */
    const H=centsR(R,n.s)-centsR(R,n.s+k0),t0=-pre+EV.fija,G=Math.min(pre+d*.6,Math.max(EV.g0,H/(EV.v*rnd.r(.75,1.35))));P.push([-pre,c-H]);pon(t0,c-H);for(let i=1;i<=8;i++){const z=i/8;pon(t0+G*z,c-H*Math.pow(1-z,EV.f))}
   }else{const h=centsR(R,n.s)-centsR(R,n.s+k0),h0=h*hondo(n.s,k0,rnd.r(.8,1.03)),G=Math.min(pre+d*.7,rnd.r(.3,.6)*(.8+h/900)*(MD.entra||1));P.push([-pre,c-h0]);if(rnd()<.75)pon(-pre+rnd.r(.05,MD.entra?.24:.14),c-h0+(MD.entra?rnd.r(.1,.3)*Math.min(h0,300):-rnd.r(0,25)));if(km){const y=centsR(R,n.s+km);llega(P[P.length-1][0]+.002,G*.35,y,'');pon(P[P.length-1][0]+(MD.entra?.05:.06),y)} // dos pasos: la voz se apoya en la nota de en medio, no la salta
   llega(P[P.length-1][0]+.002,G,c,'posa')}}
   else{const eR=rap&&!sitar&&ve.entra[g]&&rnd()<.75?centsR(R,n.s)-centsR(R,n.s+de(ve.entra[g])):0,k=K.length?K[0]:sitar?c:c-(eR||(rap?20:sitar?rnd.r(15,45):rnd.r(10,28)));P.push([-pre,k])}}
  const ligado=n.gl&&!K.length;let tir=false;
  if(n.gk&&d>.07&&(rap||d<.62&&!fin&&!n.an&&!ligado&&!K.length)){ // taan: cada nota es un ciclo; la voz la toca y se quiebra hacia una vecina que el raga recorre, mientras el centro viaja
   const jit=rnd.r(-.05,.05)*d;llega(Math.max(x0-d*.22,P[P.length-1][0]+.002),MD.sube&&!sitar&&c>cur()?Math.min(d*.48,.09+.00012*(c-cur())):d*.48,c,'');const w=(ve.sube[g]||[]).filter(k=>ve.va(n.s,n.s+k)&&ve.va(n.s+k,n.s)),W=(ve.baja[g]||[]).filter(k=>ve.va(n.s,n.s+k)&&ve.va(n.s+k,n.s)),
    pasa=k=>!sg||sg.s===n.s+k||ve.va(n.s+k,sg.s)||(sg.s-n.s)*k<0&&(d>.3||Math.abs(sg.s-n.s)<3),directo=k=>!sg||sg.s===n.s+k||ve.va(n.s+k,sg.s),a0=w.filter(directo),b0=W.filter(directo),a=a0.length?a0:w.filter(pasa),b=b0.length?b0:W.filter(pasa),baja=sg&&sg.s<n.s,k=vee||sitar||baja?(b.length?de(b):a.length?de(a):0):a.length&&(rnd()<.8||!b.length)?de(a):b.length?de(b):0; // al bajar, el quiebro va hacia arriba: si fuera hacia la nota siguiente, sería un escalón
   if(k&&!fin){const y=c+(centsR(R,n.s+k)-centsR(R,n.s))*hondo(n.s,k,Math.min(1.05,n.gk));if(directo(k))llega(x0+d*.3+jit,d*.4,y,'');else{llega(P[P.length-1][0]+.002,Math.max(.03,d*.19),y,'');llega(P[P.length-1][0]+.002,Math.max(.03,d*.18),c,'');pon(Math.min(x0+d*.76,P[P.length-1][0]+.03),c)}} // si la vecina no lleva a la nota siguiente, la voz vuelve antes a la suya y se apoya en ella; antes de un salto grande y en una nota muy breve no da tiempo: se dice recta
   else if(!fin)pon(x0+d*.6,c)}
  else{const D=Math.abs((K.length?K[0]:c)-cur()),hueco=pr?Math.min(pr.d,d):d;
  if(pr||K.length||!sitar){
   let G;if(rap)G=Math.min(sitar?.022:.055,hueco*.55);
   else if(ligado)G=Math.min((.34+.0011*D)*Math.exp(.25*gz()),pr?pr.d*.5+d*.45:d*.5);
   else if(sitar){tir=!!pr&&D<=(vee?520:420)&&(vee||n.br||fin||n.an)&&!n.pul&&rnd()<(vee?(n.s>pr.s?.42:.26):.42);G=tir?Math.min(vee?.17+.0003*D:.13+.0004*D,hueco*(vee?.75:.5)):.012}
   else G=Math.min((.13+.00052*D)*Math.exp(.35*gz())*(R.meend>1.2?1.35:R.meend<.7?.75:1)*(o.libre?GK.liga:o.desliza?DV.liga:GK.ligaT),hueco*(o.libre?GK.tope:GK.topeT));if(MD.sube&&!sitar&&!rap&&!ligado&&!K.length&&!cortado&&c>cur())G=Math.min(G,Math.max(.09+.000087*D,(o.libre?.15+.00033*D:.11+.0002*D)*Math.exp(1*gz())*(R.meend>1.2?1.2:1)));
   const reent=cortado&&!rap&&!(n.r==='sam'||n.z&&n.r==='tihai')&&n.r!=='tihai'&&(o.libre||d>.5&&rnd()<.5);cortado=false;if(reent&&pr.s>=n.s-2&&ve.entra[g]&&!K.length){const q=ve.entra[g].filter(k=>pr.s===n.s+k||ve.va(pr.s,n.s+k));if(q.length&&rnd()<.92){P.push([x(x0-.03),cur()]);P.push([x(x0-.015),centsR(R,n.s+de(q))])}}
   if(reent)G=Math.max(G,Math.min(d*.6,rnd.r(.26,.48)));
   const antes=reent?0:pr?((n.r==='sam'||n.z&&n.r==='tihai')||n.r==='tihai'?.85:sitar&&!ligado&&!tir?.1:.5):0,ini=x0-G*antes;
   if(pr&&(n.r==='sam'||n.z&&n.r==='tihai')&&P[P.length-1][0]>x0-.03){const y=centsR(R,pr.s),l0=x0-Math.min(.09,pr.d*.3),l1=x0-pr.d*.8;while(P.length>1&&(P[P.length-1][0]>l0||Math.abs(P[P.length-1][1]-y)>40&&P[P.length-1][0]>l1))P.pop();if(Math.abs(cur()-y)>40)llega(P[P.length-1][0]+.002,.05,y,'')} // al sam se llega a tiempo: el adorno de la nota anterior se quita entero, no se retrasa la cita
   const puntos=K.concat([c]);puntos.forEach((q,k)=>{const ult=k===puntos.length-1,Gk=k===0?(ult?G:Math.min(Math.max(G,o.libre&&!sitar?.13:.05),o.libre&&!sitar?.26:.15)):n.an?.3+.12*rnd():roce?Math.min((o.desliza?rnd.r(DV.cae0,DV.cae1):rnd.r(.28,.62))*(R.meend>1.2?1.25:1)*(o.libre?1.6:1),d*(o.libre?.75:.6)):Math.min(.09,d*.2),st=k===0?ini:P[P.length-1][0]+(n.an&&!ult?.08:.02+.04*rnd());
    llega(st,Gk,q,q<cur()?(roce&&ult?'cae':n.an||ligado||Gk>.14?'para':''):vee&&tir?'posa':'sube')});
   if(!rap&&!roce&&!sitar&&!n.an&&d>.5&&rnd()<(MD.sube&&pr&&pr.s<n.s?MD.pasa:o.libre?GK.posada:o.desliza?DV.posa:.78)){const pa=pr&&(MD.sube&&pr.s<n.s||rnd()<MD.pasa),y=c+(pr&&pr.s>n.s?1:-1)*(pa?-rnd.r(26,48):rnd.r(12,34)),q=P[P.length-1];q[1]=y;llega(q[0]+.002,Math.min(rnd.r(.22,.55),d*.5),c,'cae')} // casi nunca se llega de golpe: queda corta y se asienta
  }else pon(.001,c)}
  let u=P[P.length-1][0];const libre=x0+d-u,QU=sitar?1:(o.sobrio?.15:1)*(MD.firme&&(g===0||g===7)?MD.firme:1)*(MD.quieto&&!o.libre?(o.ligero?.6:.9):1);
  // gamak: vaivén continuo entre la nota y su vecina, sin posarse. En Pandit Jasraj hay unos tres giros por segundo con tala y casi dos en el alap
  const gV=(ve.baja[g]||[]).filter(k=>ve.va(n.s,n.s+k)&&ve.va(n.s+k,n.s)),firme=o.libre&&(fin?d>1.4&&rnd()<GK.firme:d>.9&&rnd()<GK.posa);let gam=false;
  if(!rap&&!n.an&&!n.pul&&gV.length&&libre>.3&&!firme&&(n.gk||rnd()<(o.libre?GK.alap:o.desliza?DV.gala:GK.tala)*(vee?.25:sitar?.5:1)*QU*((n.r==='sam'||n.z&&n.r==='tihai')?.4:1))){gam=true;const fz=n.gk||0;const gB=(ve.sube[g]||[]).filter(k=>ve.va(n.s,n.s+k)&&ve.va(n.s+k,n.s)),k=gB.length&&rnd()<GK.baja?de(gB):de(gV),h=centsR(R,n.s+k)-centsR(R,n.s),q1=fz?x0+d-Math.min(.5,d*.15):o.libre?Math.min(x0+d-.12,u+rnd.r(.3,.8)):u+Math.min(libre*(fin?.5:.8),o.desliza?rnd.r(DV.du0,DV.du1):rnd.r(.35,.8));let q=u+.01;
   const otra=o.desliza&&!fz?(h>0?ve.sube:ve.baja)[g]||[]:[],gira=otra.filter(k=>ve.va(n.s,n.s+k)&&ve.va(n.s+k,n.s)); // khatka: del vecino de un lado al del otro de un tirón, sin parar en la nota. Los cuatro pasos están en el léxico del raga
   const vuelve=!o.libre&&!fz&&libre>1.5&&!(n.r==='sam'||n.z&&n.r==='tihai')?q1+rnd.r(.18,.5):0;const qi=q,lv=vee?rnd.r(.12,.15):rnd.r(.085,.105);while(q<q1-.14){const z=(q-qi)/(q1-qi),l=fz?lv*rnd.r(.94,1.06)*(1.12-.2*z):vee?rnd.r(.13,.24):o.desliza?rnd.r(DV.gl0,DV.gl1):rnd.r(.075,.13),am=fz?fz*(.72+.4*Math.sin(Math.PI*Math.min(1,.15+z))):o.desliza?rnd.r(DV.gh,1):rnd.r(.5,1);llega(q,l,c+h*hondo(n.s,k,Math.min(1.06,am)),'');if(gira.length&&rnd()<DV.khat*(R.meend>1.2?.5:1)){const kb=de(gira);llega(P[P.length-1][0]+.002,l*rnd.r(DV.kv0,DV.kv1),c+(centsR(R,n.s+kb)-centsR(R,n.s))*hondo(n.s,kb,rnd.r(DV.gh,1)),'')}llega(P[P.length-1][0]+.002,l*(fz?rnd.r(.95,1.08):rnd.r(.85,1.3)),c+rnd.r(-10,10),'');q=P[P.length-1][0]+(!fz&&rnd()<(o.desliza?DV.ap:.2)?(o.desliza?rnd.r(DV.ap0,DV.ap1):rnd.r(.03,.12)):.002)} // apoyo: sin él, la media de un vaivén ancho cae en una altura que no es del raga
   if(vuelve&&vuelve<x0+d-.6){pon(q,c);q=vuelve;const q2=Math.min(x0+d-.3,q+rnd.r(.35,.75));pon(q,c);while(q<q2-.14){const l=rnd.r(.075,.12);llega(q,l,c+h*hondo(n.s,k,rnd.r(.55,1)),'');llega(P[P.length-1][0]+.002,l*rnd.r(.9,1.2),c+rnd.r(-10,10),'');q=P[P.length-1][0]+.002}} // bajo el tala la nota larga vuelve a moverse
   if(q<x0+d)pon(q,c);u=P[P.length-1][0]}
  // toques dentro de la nota: breves, irregulares, y solo a notas desde las que el raga llega a esta. El último tramo de las largas queda quieto
  if(!rap&&!n.an&&!n.pul&&!firme&&!(gam&&!fin)&&libre>(o.libre?.55:.38)){const B=ve.sube[g]||[],V=(ve.baja[g]||[]).filter(k=>ve.va(n.s,n.s+k)),hasta=x0+d-(fin?Math.max(.4,libre*rnd.r(.14,.34)):o.libre?.25:.16);let q=u+(o.desliza?rnd.r(DV.esp0,DV.esp1):rnd.r(.08,.5));const dens=(o.quieto?.7:o.libre?.9:sitar?GK.toque:o.desliza?DV.toque:MD.toque)*(vee?.2:sitar?.6:1)*QU*((n.r==='sam'||n.z&&n.r==='tihai')?.6:1);
   while(q<hasta){if(rnd()<dens){const W=rnd()<(V.length&&B.length?(vee?.7:o.libre?GK.arribaA:.24):2)&&V.length?V:B; // en las voces medidas, la mitad de los toques van hacia arriba
    if(!W.length)break;
    const kW=o.desliza&&rnd()<DV.cerca?W.reduce((a,b)=>Math.abs(b)<Math.abs(a)?b:a):de(W),h=centsR(R,n.s+kW)-centsR(R,n.s),y=c+h*hondo(n.s,kW,rnd.r(.35,1)),l=o.desliza?rnd.r(DV.ida0,DV.ida1):rnd.r(.07,.15);pon(q,c);llega(q,l,y,'');if(rnd()<.35)pon(P[P.length-1][0]+.03,y);llega(P[P.length-1][0]+.002,l*(o.desliza?rnd.r(DV.vu0,DV.vu1):MD.sube&&!sitar&&y<c?rnd.r(.7,1.5):rnd.r(1.2,2.8)),c,'para');q=P[P.length-1][0]}q+=(rnd()<(o.libre?.5:o.desliza?DV.sig:.35)?rnd.r(.03,.1):o.libre?rnd.r(.6,1.5):rnd.r(.08,.34))}u=P[P.length-1][0]}
  if(n.an&&libre>.9){ // andolan: dos a cuatro ondas lentas y desiguales, que se apagan; al final un leve ascenso de despedida (Van der Meer y Rao)
   const am=MD.andolan||Math.min(46,Math.max(24,.4*Math.abs((K.length?K[0]:c+100)-c))),w=Math.min(4,Math.floor((libre-.3)/.62));u+=.1;for(let k=0;k<w;k++){const pe=rnd.r(.52,.8),y=am*(1-.2*k)*rnd.r(.8,1.15);for(let j=1;j<=6;j++)pon(u+pe*j/6,c+y*(.5-.5*Math.cos(2*Math.PI*j/6))-(MD.andolan?.58*y*Math.min(1,k+j/3):3));u+=pe;if(u>x0+d-.5)break}if(sg&&x0+d-u>.35){pon(x0+d-.3,c);pon(x0+d-.14,c+18)}}
  else if((flauta||arco)&&(fin?x0+d-u>.9:o.libre&&x0+d-u>1.2)&&rnd()<GK.onda){ // vibrato tardío e irregular; la mayoría de las notas largas se quedan quietas
   let q=u+(x0+d-u)*rnd.r(.25,.5),fz=rnd()*6.28,hz=rnd.r(4.6,6.1),am=rnd.r(9,24);const q0=q,q1=x0+d-.25;pon(q,c);while(q<q1){q+=.028;fz+=2*Math.PI*hz*.028*(1+.12*gz());pon(q,c+am*Math.min(1,(q-q0)/.9)*Math.sin(fz))}}
  const suelta=fin&&!sitar&&!rap&&!n.an&&MD.cae&&n.r!=='sam'&&n.r!=='tihai'&&d>.5&&rnd()<MD.cae?(ve.sube[g]||[]).filter(k=>ve.va(n.s,n.s+k)):[];
  if(suelta.length){while(P.length>2&&P[P.length-1][0]>x0+d-.37&&Math.abs(P[P.length-1][1]-c)<40)P.pop();const k=suelta.reduce((a,b)=>b>a?b:a);pon(x0+d-.36,c);llega(P[P.length-1][0]+.002,.26,centsR(R,n.s+k),'')} // al soltar la frase la voz resbala hacia la vecina grave que el raga sí recorre
  else if(fin)pon(Math.max(P[P.length-1][0]+.01,d+x0),c-(flauta&&rnd()<.6?rnd.r(4,16):0));
  // presión
  const z=N>1?i/(N-1):1,peso=(R.alpaG.includes(g)&&!fin?.72:R.vadiG.includes(g)?1:.88)*(d<.35&&!rap?.84:1),arch=(1-GK.arco+GK.arco*Math.sin(Math.PI*(.36+z*.56)))*ola,empuje=!flauta&&ins!=='voz'?1:10**(DBO*Math.max(-9,Math.min(14,n.s-5))/240),v=n.v*peso*arch*empuje,ax=(t,y)=>A.push([Math.max(t,A.length?A[A.length-1][0]+.002:-pre),y]);
  if(!sitar){if(!i){ax(-pre,flauta?.0:v*.15);if(pre>.12)ax(-pre+.05,v*rnd.r(.85,1.05))}else ax(x0,v*(rap?.8:flauta?rnd.r(.62,.85):.88)*(MD.hunde?rap?.8:MD.hunde:1));ax(x0+Math.min(d*.3,i?.07:flauta?.11:.16),v*(d>1.4?.82:1));if(n.gk&&!fin&&d<.62)ax(x0+d*.72,v*rnd.r(.5,.68));
   if(d>1.4&&o.libre&&!n.an&&rnd()<GK.suelta){const f=rnd.r(.75,1);A[A.length-1][1]=v*1.18;ax(x0+Math.min(d*.3,1.1),v*.86);ax(x0+Math.min(d*.55,2.6),v*.64*f);ax(x0+d*.8,v*.5*f)} // ataca y suelta: la fuerza cae mientras se gasta el aire
   else if(d>1.4){ax(x0+d*rnd.r(.28,.48),v*1.05);ax(x0+d*.72,v*(fin?.78:.9))}
   // En bada se liga más. Una sílaba separada en una nota sostenida deja tiempo para respirar.
   if(!o.libre&&!rap&&!n.an&&d>.85&&rnd()<(sitar?.75:o.respiraK ? .13 : MD.silaba)){const resp=o.respiraK&&fin&&d>1.25,hueco=resp?Math.min(.65,d*.36):0;const q=x0+(d-hueco)*rnd.r(.42,.6),h=resp?rnd.r(.42,hueco):rnd.r(.1,.2);if(d>1.4)A.splice(-2);ax(q,v*.9);ax(q+.035,v*.1);ax(q+.035+h,v*.1);ax(q+.07+h,v*rnd.r(.8,1));
    // la sílaba repetida vuelve a entrar desde una nota de abajo que el raga recorre
    const en=(ve.entra[g]||[]).filter(k=>ve.va(n.s+k,n.s));if(en.length&&!sitar&&rnd()<GK.silaba){const q0=q+.04,q1=q+.05+h,q2=Math.min(q1+rnd.r(.14,.3),x0+d-.1),val=z=>{let i=P.findIndex(w=>w[0]>=z);if(i<0)return P[P.length-1][1];if(!i)return P[0][1];const A0=P[i-1],B0=P[i];return A0[1]+(B0[1]-A0[1])*(z-A0[0])/(B0[0]-A0[0]||1)},kE=de(en),y0=c-(c-centsR(R,n.s+kE))*hondo(n.s,kE,rnd.r(.7,1)),y2=val(q2),a0=val(q0);
     if(q2>q1+.08){const antes=P.filter(w=>w[0]<q0),desp=P.filter(w=>w[0]>q2);P.length=0;P.push(...antes,[q0,a0],[q1-.01,y0],[q1,y0]);for(let j=1;j<=6;j++){const u1=j/6;P.push([q1+(q2-q1)*u1,y0+(y2-y0)*(1-(1-u1)**2.2)])}P.push(...desp)}}} // con tala, las notas largas se rearticulan como sílabas
   if(fin){const s=Math.min(d*.45,rnd.r(.22,.6));ax(x0+d-s,Math.min(v*(d>1.4?.55:.8),A[A.length-1][1]));ax(x0+d,0)}else if(!rap&&!n.gl&&!sg.gl&&!n.an&&d>.3&&rnd()<(o.ligaD?.08:o.libre?GK.corteP:sitar?.92:MD.corta)){const s=Math.min(o.libre?rnd.r(.08,GK.corte):rnd.r(.13,.27),d*.45);ax(x0+d-s-.035,v*.85);ax(x0+d-s*.7,v*.1);ax(x0+d-.012,v*.1);cortado=true} // corte breve de lengua o de sílaba; menos en el alap
   else ax(x0+d-Math.min(.03,d*.2),v*.86)}
  else{if(rap&&vee&&i%4===0)gr=rnd.de(LIGA);const golpe=rap&&vee?gr[i%4]||!i:!(pr&&(ligado||tir))||n.pu>0&&rnd()<.75,f=v*(rap?(vee?(i%4?.9:1.04):i%2?.78:1):n.pul?1:.95);if(golpe)pl.push([x0,f*(n.pu?1.28:1)*rnd.r(.86,1.04),rap?vee||!(i%2):rnd()<.7]);
   // jor y jhala: la mano derecha vuelve a pulsar en cada pulso, y el dedo apaga la cuerda un instante antes
   if(n.pu){const es=n.pu<.21?2:1;let q=x0;for(;;){const g=bol[bi++%bol.length]*es,l=g*n.pu;q+=l;const z=q+.02*gz();if(z>x0+d-.1)break;emp=emp*.7+.3*gz();pl.push([z,v*1.12*(g<es?.74:g>es?1.12:.97)*Math.exp(.35*emp)*rnd.r(.93,1.07),g>=es]);if(rnd()<(n.gk?.45:vee?.7:.55))mu.push([z,l*rnd.r(.25,vee?.5:.42)])}if(golpe&&pr&&rnd()<.6)mu.push([x0,Math.min(.07,pr.d*.3)])}
   else if(!n.pul&&d>(vee?2.4:2.1)&&!n.gk){let q=x0+(vee?rnd.r(1.5,2.4):rnd.r(1.3,2.1));const lim=x0+d-(fin?.9:.5);let k=vee?.6:.78;while(q<lim){pl.push([q,v*k*rnd.r(.85,1.05),true]);q+=rnd.r(1.2,2.3);k*=.86}}}
  volumen=Math.max(volumen,v)}
 // por dentro la nota se comba despacio: medido, 8–14 cents de desviación entre 0,3 y 1,5 s frente a 6–8 en Nāda con su temblor de mano
 if(MD.comba&&!sitar&&!corrida){const M=MD.comba*(ins==='voz'?.5:ins==='sarangi'?.8:1),B=[];for(const n of F){if(n.an||n.pul||n.d<.22)continue;const b=n.t-T0+n.d-.04;let a=n.t-T0+.04;while(b-a>.16){const l=b-a<1.3?b-a:rnd.r(.5,1.1);B.push([a,a+l,lim(M*gz()*(n.d<.8?1.4:n.d<1.5?1:.6),-28,28)]);a+=l}}
  if(B.length){const Q=[];let j=0;const y=t=>{while(j<B.length&&B[j][1]<=t)j++;const q=B[j];return q&&t>q[0]?q[2]*Math.sin(Math.PI*(t-q[0])/(q[1]-q[0])):0};for(let i=0;i<P.length;i++){const p=P[i],w=P[i+1];Q.push([p[0],p[1]+y(p[0])]);if(w&&w[0]-p[0]>.07){const n=Math.ceil((w[0]-p[0])/.05);for(let k=1;k<n;k++){const t=p[0]+(w[0]-p[0])*k/n;Q.push([t,p[1]+(w[1]-p[1])*k/n+y(t)])}}}P.length=0;P.push(...Q)}}
 {const u=P[P.length-1][0],x1=F[N-1].t-T0-.05;if(u>total&&total>x1)for(const q of P)if(q[0]>x1)q[0]=x1+(q[0]-x1)*(total-x1)/(u-x1)} // la curva nunca dura más que la frase
 // quien sopla o canta toma aire dentro de una frase larga, tras la nota donde el raga ya respira
 const aire=[];if((flauta||ins==='voz')&&total>8.5&&N>2){let ult=0;for(let i=0;i<N-1;i++){const f=F[i].t+F[i].d-T0,q=F[i+1].t+F[i+1].d-T0;if(q-ult>8.5&&F[i].d>.7&&f-ult>2){const a=f-.34,b=f+.01;for(let k=A.length-1;k>=0;k--)if(A[k][0]>a-.1&&A[k][0]<b+.03)A.splice(k,1);const k=A.findIndex(q=>q[0]>b);const nv=(k>=0?A[k][1]:volumen);A.splice(k<0?A.length:k,0,[a-.09,nv*.7],[a,0],[b,0],[b+.028,nv*.6]);aire.push([a+.02,.29]);ult=f}}}
 if(pre)for(const L of[P,A,pl,aire,mu])for(const q of L)q[0]+=pre;
 return{p:P,a:A,pl,aire,mu:mu.sort((a,b)=>a[0]-b[0]),total:total+pre}}

/* la veena toca alrededor del pulso: cada nota se adelanta o se atrasa un poco, salvo la primera y la que cae en el sam */
function respira(F,rnd,k){const J=F.map((n,i)=>{if(!i||n.r==='sam'||n.r==='tihai'||n.r==='mohra')return 0;const m=Math.min(n.d,F[i-1].d);return lim((rnd()+rnd()+rnd()-1.5)*k,-.3,.3)*Math.min(m,.45)});return F.map((n,i)=>({...n,t:n.t+J[i],d:n.d-J[i]+(i<F.length-1?J[i+1]:0)}))}
function interpretar(S,ins){
 const R=RAGAS[S.ses.raga],I={dur:S.dur,cama:S.cama,tan:ins==='veena'?tanLejos(S):S.tan,notas:[],perc:[],aire:[],sombra:[],ins},sem=S.ses.semilla,sitar=ins==='sitar'||ins==='veena';
 const G=[];for(const n of S.notas){const u=G[G.length-1];if(u&&u[0].f===n.f)u.push(n);else G.push([n])}
 const parte=t=>{let r='';for(const p of S.partes)if(p.t<=t)r=p.id;return r};
 // deriva lenta entre melodía y tabla: juntos en el sam, pero no como una máquina (dispersión medida en dúos: 28 ms; Clayton et al.)
 const fa=azar('d'+sem),f1=fa.r(.05,.09),f2=fa.r(.13,.21),f3=fa()*6,der=t=>.007*Math.sin(t*f1+f3)+.006*Math.sin(t*f2+f3*2);
 // Menos adornos adicionales. El gamak escrito se reserva para frases enteras
 // con un sorteo independiente. Se conservan kan, andolan y respiraciones.
 const vozD=S.ses.forma==='dhrupad'&&ins==='voz';
 G.forEach((F0,i)=>{const rnd=azar('i'+sem+F0[0].t.toFixed(3)+F0[0].s),id=parte(F0[0].t);
  const recta=vozD&&PF.gamakD&&azar('gamak'+sem+'|'+F0[0].f)()>.2;
  const F=recta?F0.map(n=>({...n,gk:0})):ins==='veena'&&(id==='jor'||id==='chautal')?respira(F0,rnd,id==='jor'?.3:.2):F0,tala=['vilambit','bada','madhya','drut','chautal'].includes(id),suelto=!tala&&!['jor','jhala','pulso'].includes(id);
  const hu=i?F[0].t-(I.notas[i-1].t+I.notas[i-1].d):2,pre=sitar||F[0].rap||F[0].pul?0:Math.max(0,Math.min(suelto?.42:.2,hu*.45)),q=pronuncia(F,R,ins,rnd,{respiraK:PF.respiraK&&id==='bada'&&ins==='voz',entradaK:PF.entradaK&&id==='bada'&&ins==='voz',desliza:PF.deslizaV&&id==='bada'&&ins==='voz',entradaV:PF.entradaV&&id==='bada'&&ins==='voz',ligaD:PF.ligaD&&vozD&&!tala,sobrio:PF.sobrio&&vozD,quieto:id==='alap'&&F[0].t<240,libre:suelto,ligero:id==='madhya'||id==='drut',pre}),des=(suelto?0:der(F[0].t)*.6+.005*(rnd()+rnd()-1)),t=Math.max(0,F[0].t+des-pre),sig=G[i+1]?G[i+1][0].t:S.dur-6,gap=sig-(F[0].t+q.total-pre);
  const nt={t,f:F[0].f,p:q.p,a:q.a,pl:q.pl,v:F[0].v,d:q.total,at:F[0].rap?.018:ins==='bansuri'?.055:.075,z:F[F.length-1].s};
  if(ins==='voz'&&PF.vocales)nt.vo=vocales(F,id,S,sem,pre,suelto);
  if(sitar){nt.d=q.total+Math.max(0,Math.min(gap-.02,7));nt.a=[[0,1]];let um=0;for(const[m,l]of q.mu){const a=Math.max(um+.03,m-l);if(m-a<.02||m>nt.d-.02)continue;nt.a.push([a-.004,1],[a,-1],[m-.003,-1],[m-.001,1]);um=m}nt.a.push([nt.d,1]);const u=q.p[q.p.length-1];nt.p.push([Math.max(nt.d,u[0]+.02),u[1]])}
  I.notas.push(nt);
  if(ins==='bansuri'||ins==='voz'){if(gap>.75&&G[i+1]&&i+1<G.length){}const g0=i?F[0].t-(G[i-1][0].t+(I.notas[i-1].d)):3;if(g0>.6){const l=Math.min(.62,g0*.45);I.aire.push({t:Math.max(0,t-l-.03),d:l,v:rnd.r(.5,1)})}for(const[a,l]of q.aire)I.aire.push({t:t+a,d:l,v:.9})}
  if(sitar&&suelto&&gap>1.3&&rnd()<.62){const k=F[0].t+q.total+rnd.r(.12,.4);I.perc.push({t:k,b:'chik',v:rnd.r(.15,.26)});if(gap>2.2&&rnd()<.6)I.perc.push({t:k+rnd.r(.32,.5),b:'chik',v:rnd.r(.12,.2)})}
  // sangat: el sarangi sigue a la voz con retraso y sostiene el final de la frase en el hueco
  if(ins==='voz'&&!PF.sangat&&!F[0].rap){const re=rnd.r(.18,.36),ex=Math.max(0,Math.min(1.8,gap-re-.25)),e=q.p[q.p.length-1],fr={t:t+re,f:F[0].f,d:q.total+ex,at:.12,v:.5,p:q.p.filter((_,k)=>k%2===0||k===q.p.length-1).map(([a,c])=>[a,c]),a:q.a.map(([a,y])=>[a,y*.62])};
   fr.a[fr.a.length-1][1]=.34;
   // La pendiente del sarangi no anticipa cuánto tardará la próxima frase.
   // Solo el apagado final depende del hueco que queda.
   if(PF.colaGat&&id==='vilambit'&&ex>.18)fr.a.push([q.total+ex-.18,.34*(1-(ex-.18)/1.8)]);
   fr.a.push([Math.max(q.total+ex,q.total+.02),0]);fr.p.push([Math.max(q.total+ex,e[0]+.02),e[1]]);const an=I.sombra[I.sombra.length-1];if(an&&an.t+an.d>fr.t)an.d=Math.max(.05,fr.t-an.t-.01);I.sombra.push(fr)}});
 if(ins==='voz'&&PF.sangat)sangat(G,I,sem);
 const rp=azar('m'+sem);S.perc.forEach(e=>{const libre=e.b==='chik'||e.b==='latido';I.perc.push({...e,t:Math.max(0,e.t+(libre?.6:-.4)*der(e.t)+.0045*(rp()+rp()-1))})});
 // swarmandal: las notas del raga en orden, como quien pasa la mano por el arpa. Solo en khayal, donde lo toca quien canta
 if(S.ses.forma==='khayal'){const n=swNotas(R).length,ras=(t,v,ba)=>{const r=azar('w'+sem+t.toFixed(2));let q=t;for(let i=0;i<n;i++){I.perc.push({t:q,b:'sw',v:v*r.r(.75,1.05),k:ba?n-1-i:i});q+=mez(.105,.06,i/n)*r.r(.85,1.2)}};
  ras(3.2,.6,false);S.partes.forEach((p,i)=>{if(i&&p.id!=='silencio'&&p.id!=='tanpura')ras(p.t+.3,.34,i%2)});S.caps.forEach((c,i)=>{if(['alap','bada','regreso'].includes(c.parte)&&i%2)ras(c.t+.2,.3,i%4===1)})}
 if(sitar)manoDerecha(S,I,sem);I.perc.sort((a,b)=>a.t-b.t);I.aire.sort((a,b)=>a.t-b.t);I.notas.sort((a,b)=>a.t-b.t);return I}
/* Vocales sin palabras. Cada frase lleva [segundo, sonido, transición]: a A(ʌ) e i o u, y los cierres suaves m n l r.
   El alap y las carreras van casi siempre en ākār; la frase que vuelve (mukhda) vuelve con sus mismas sílabas. No hay medidas publicadas de cada cuánto cambia la sílaba en el bada khayal:
   VO está ajustado a lo que cambia el color en los vídeos (tres-sonidos/color.py). Sorteo propio: no altera la melodía */
const VO={akar:{alap:.55,lento:.2,medio:.12,rap:.8},min:.38,cada:.55,tr:.1,nasal:.22,suave:.23,cierre:.35,color:.85};
const SIL={khayal:[['a',5],['e',3],['i',2.2],['o',2.2],['u',1.1],['A',2.5]],dhrupad:[['a',4],['e',3],['i',1.5],['o',2],['u',1],['A',2]]};
function vocales(F,id,S,sem,pre,suelto){const dh=S.ses.forma==='dhrupad',rap=!!F[0].rap,fija=!suelto&&!rap,r=azar('vo'+sem+(fija?F.map(n=>n.s).join():F[0].t.toFixed(3))),B=SIL[dh?'dhrupad':'khayal'],tot=B.reduce((a,b)=>a+b[1],0),
  saca=no=>{for(let k=0;k<9;k++){let x=r()*tot;for(const[v,w]of B)if((x-=w)<0){if(v!==no)return v;break}}return'a'},
  pa=VO.akar[rap?'rap':suelto?'alap':id==='bada'||id==='vilambit'?'lento':'medio']*(dh?.5:1),akar=r()<pa,V=[];let v=akar?'a':saca(),u=0;V.push([0,v,.03]);
 const pon=(x,q)=>{ // la consonante cierra un momento la boca y la vocal nueva se abre después
  const c=r(),k=c<VO.nasal?(r()<.5?'n':'m'):c<VO.nasal+VO.suave?(r()<.55?'l':'r'):'';if(k){const l=k==='r'?.03:rap?.05:.075*(.8+.5*r());V.push([Math.max(u+.05,x-l*.7),k,k==='r'?.014:.035]);V.push([x+l*.3,q,VO.tr*.6])}else V.push([Math.max(u+.05,x-VO.tr*.4),q,VO.tr*(.8+.6*r())]);u=x+.05};
 for(let i=1;i<F.length;i++){const x=F[i].t-F[0].t+pre,d=x-u;if(d<(rap?.3:VO.min))continue;
  if(akar){if(r()<VO.color*Math.min(1,d/2)){const q=v==='a'?(r()<.6?'A':'o'):'a';V.push([Math.max(u+.05,x-.06),q,.16+.12*r()]);v=q;u=x}continue}
  if(r()<1-Math.exp(-d/VO.cada)){v=saca(v);pon(x,v)}}
 const n=F[F.length-1],fin=n.t+n.d-F[0].t+pre;if(!rap&&n.d>.7&&r()<VO.cierre)V.push([fin-.22-.2*r(),r()<.6?'n':'m',.07]); // la nota final se cierra a veces en nasal
 return V}
/* cuando la veena se anima la tanpura queda detrás: si no, tapa los valles entre golpe y golpe (18 dB medidos en las reales, 9 en la app) */
function tanLejos(S){const j=S.partes.find(p=>p.id==='jor'),r=S.partes.find(p=>p.id==='regreso');return j?S.tan.map(e=>({...e,v:e.v*(1-.6*lim((e.t-j.t)/60,0,1)*(r?lim((r.t+40-e.t)/40,0,1):1))})):S.tan}
/* jor: la mano derecha no para. Entre nota y nota golpea la cuerda jod (Sa grave, la que da nombre al jor) y las chikari, con figuras y sin pisar a la melodía */
const FIG=[[1],[.5,.5],[.75,.25],[.5,.25,.25],[.25,.25,.5],[1]];
function manoDerecha(S,I,sem){const j=S.partes.find(p=>p.id==='jor'),h=S.partes.find(p=>p.id==='jhala');if(!j||!h)return;const a=j.t,b=h.t,r=azar('md'+sem),sep=.095;
 const G=[...new Set(I.perc.filter(e=>e.t>=a&&e.t<b&&(e.b==='chik'||e.b==='latido')).map(e=>+e.t.toFixed(3)))].sort((x,y)=>x-y),M=[];for(const n of I.notas)if(n.t<b&&n.t+n.d>a)for(const p of n.pl||[])M.push(n.t+p[0]);M.sort((x,y)=>x-y);
 I.perc=I.perc.filter(e=>!(e.t>=a&&e.t<b&&e.b==='chik'));
 const c0=S.partes.find(p=>p.id==='chautal');if(c0){const u=(S.partes[S.partes.indexOf(c0)+1]||{t:S.dur}).t;for(const p of S.pulsos)if(p.t>=c0.t&&p.t<u&&!p.fin)G.push(p.t,p.t+p.T/2);for(const n of I.notas)if(n.t<u&&n.t+n.d>c0.t)for(const p of n.pl||[])if(n.t+p[0]>=b)M.push(n.t+p[0]);G.sort((x,y)=>x-y);M.sort((x,y)=>x-y)}
 const fin=(S.partes[S.partes.indexOf(h)+1]||{t:S.dur}).t,H=[];for(const n of I.notas)if(n.t<fin&&n.t+n.d>b)for(const p of n.pl||[])H.push(n.t+p[0]);H.sort((x,y)=>x-y); // jhala: una sola mano; donde pulsa la melodía no hay chikari
 let z=0;I.perc=I.perc.filter(e=>{if(e.b!=='chik'||e.t<b||e.t>=fin)return true;while(z>0&&H[z]>e.t-.05)z--;while(z<H.length&&H[z]<e.t-.05)z++;return!(z<H.length&&H[z]<e.t+.05)});let k=0,peso=0,f=FIG[1],m=0,ult=-9;
 for(let i=0;i<G.length-1;i++){const t0=G[i],l=G[i+1]-t0;if(l<.12||l>2.2)continue;const n=Math.max(1,Math.round(l/.62)),L=l/n;
  for(let c=0;c<n;c++){if(k++%4===0||r()<.12)f=r.de(L<.3?[[1],[.5,.5],[1]]:FIG);let q=t0+c*L;const x=t0<b?lim((t0-a)/(S.dur*.18),0,1):.5;
   for(const w of f){const t=q+.012*(r()+r()-1);q+=w*L;peso=peso*.7+.3*(r()+r()-1);while(m<M.length&&M[m]<t-sep)m++;if(m<M.length&&Math.abs(M[m]-t)<sep||t-ult<.085||r()<.1)continue;ult=t;
    I.perc.push({t,b:c===0&&w===f[0]&&r()<.6||r()<.3?'jod':'chik',v:(.44+.36*x)*(w<.4?.75:1)*Math.exp(.9*peso)*r.r(.85,1.1)})}}}}
/* cuerdas del swarmandal: de Pa o Ma grave a Pa agudo, solo con notas del raga */
function swNotas(R){const o=[];for(let s=-7;s<=19;s++)if(R.grados.includes(grado(s))&&!(R.alpaG.includes(grado(s))&&R.nombre!=='Marwa'))o.push(s);return o}

/* sangat: el sarangi sigue a la voz, sostiene algún final y calla antes de que ella vuelva. Se decide con todas las frases ya cantadas, para saber cuánto hueco queda de verdad */
function sangat(G,I,sem){const z={sigue:.75,re0:.08,re1:.18,corto:.25,largo:.6};I.gs=PF.planos?.09:.23;
 I.notas.forEach((q,i)=>{if(G[i][0].rap)return;const r=azar('sg'+sem+'|'+q.t.toFixed(3)),sg=I.notas[i+1],re=r.r(z.re0,z.re1),hu=sg?sg.t-q.t-q.d:4,va=r(),u=r(),l=r();if(va>(q.d>1.5?z.sigue+.1:z.sigue-.2))return;
  let ex=hu<.6?0:hu<1.3?(u<z.corto?.1+.15*l:0):(u<z.largo?.3+.35*l+(hu>2.5?.6*l:0):0);ex=Math.max(0,Math.min(ex,hu-re-.4));
  const e=q.p[q.p.length-1],d=q.d+ex,fr={t:q.t+re,f:q.f,d,at:.12,v:.5,p:q.p.filter((_,k)=>k%2===0||k===q.p.length-1).map(x=>[...x]),a:q.a.map(([a,y])=>[a,y*.62])};
  if(ex){const y=Math.max(.2,(q.a.length>1?q.a[q.a.length-2][1]:.5)*.5);fr.a[fr.a.length-1]=[q.d,y];fr.a.push([d-.12,y*.7])}fr.a.push([Math.max(d,q.d+.02),0]);fr.p.push([Math.max(d,e[0]+.02),e[1]]);
  const an=I.sombra[I.sombra.length-1];if(an&&an.t+an.d>fr.t)an.d=Math.max(.05,fr.t-an.t-.01);I.sombra.push(fr)})}
