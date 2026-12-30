/* Nāda · compositor de la versión 6, congelado: no editar. Solo lo usan las recetas antiguas. */
const V6=(()=>{
/* Nāda · gramática de los ragas.
   Notación (la de Parrikar): S r R g G M m P d D n N. M = Ma natural, m = Ma tivra.
   .X octava grave · X^ octava aguda · (k)X nota de gracia · ~X andolan · X-Y meend · X, reposo.
   cel  = giros breves; el compositor solo los une cuando comparten la nota de unión.
   pak  = frases firma, siempre enteras.
   Todo lo que está bajo `aud` lo usa SOLO el auditor, nunca el compositor. */
const LT={S:0,r:1,R:2,g:3,G:4,M:5,m:6,P:7,d:8,D:9,n:10,N:11};
const NOMBRE=['Sa','re','Re','ga','Ga','Ma','Ḿa','Pa','dha','Dha','ni','Ni'];
const JI=[0,111.7,203.9,315.6,386.3,498,590.2,702,813.7,884.4,1017.6,1088.3];
/* Centros de altura propios del raga, en cents. Son centros, no rejas: la interpretación se mueve alrededor.
   Origen: Bhairav d 809, medido por Van der Meer y Rao; r 96 y D/N/G/m de Marwa y g/d/n de Malkauns, medidos por nosotros en las
   grabaciones NCERT de la carpeta Audios (una sola voz por raga; en Marwa se usa Puriya, que comparte notas). Ga de Deshkar, unos 10 cents
   sobre Bhoopali: Gupta y Rao, NCC 2015. Todi: medido en una grabación de rudra veena; coincide con Kaufmann (re, ga y dha algo bajos, Ma tivra muy alto). Lo que no figura aquí queda en proporción justa. */
const AFIN={Bhairav:{r:96,d:809},Marwa:{r:102,G:391,m:593,D:890,N:1100},Malkauns:{g:313,M:496,d:801,n:1006},Deshkar:{G:396},Todi:{r:100,g:302,m:607,d:800,N:1107}};
const _s=(a)=>a.trim().split(/\s*\|\s*/);
const RAGAS={
 Bhairav:{hora:[4,7],cuando:'al amanecer',animo:'grave, recogido',bg:'#93331f',deep:'#4f1a12',sa:138.6,tan:7,tanN:'Pa',meend:1,
  notas:'S r G M P d N',nyas:'S r M P d',alpa:'',vadi:'d r',
  metas:'S | .d | S | r | M | P | d | S^ | r^ | P',vuelta:'d | P | M | r | S',
  pak:'G M P G M (G)~r, S | S, (G)~r (G)~r S | G M (N)~d, ~d, P | (.N)~.d .N S | P G M P G M (G)~r, S | S^ N S^ (N)~d, ~d, P | G M (n)~d, (n)~d, P',
  cel:'S .N S | S (.N)~.d | (.N)~.d .N S | (.N)~.d .P | .P (.N)~.d | .M .P (.N)~.d | .N S | (G)~r S | S (G)~r S | S r G M | S G M | .N S G M | G M (G)~r | G M (G)~r S | M (G)~r S | G M P | M P | P G M | M P G M | G M P G M | P M G M | P M G M (G)~r | M G M | P (N)~d | (N)~d P | G M (N)~d | M P (N)~d | G M (n)~d P | P (N)~d P | d P M P | P d N S^ | (N)~d N S^ | N S^ | S^ N S^ | S^ N (N)~d | S^ (N)~d P | N (N)~d P | S^ (G^)~r^ S^ | (G^)~r^ S^ | S^ G^ M^ | G^ M^ (G^)~r^ | G^ M^ (G^)~r^ S^ | S^ N d P',
  mukhda:'G M P G M (G)~r S | G M (G)~r S | P G M (G)~r S',antara:'P d N S^ | G M P d N S^',tihai:'G M r S | M P G M r S',
  aud:{prohibe:'',peso:'',firma:'M r S|M d P|d N S|S r r S|N S d',kan:'n',fin:{}}},
 Deshkar:{hora:[7,9.5],cuando:'por la mañana',animo:'claro, afirmativo',bg:'#b9772a',deep:'#5e3511',sa:146.8,tan:7,tanN:'Pa',meend:.6,
  notas:'S R G P D',nyas:'P D S',fin:{P:'baja'},alpa:'R',vadi:'D G',
  metas:'S | D | P | D | S^ | D | P | S^ | D',vuelta:'D | P | D | P | S',
  pak:'P, P G P D, D, P | P D G P (S^)D, (S^)D, S^ | P D G P G R S | S G P D, D, P | D R^ S^, (S^)D, D, P | P D G P, D, P',
  cel:'S (S).D S | .P .D S | S .D .P | .D S | S G P | S G P D | G P | G P D | P G P D | D P | P D G P | D G P | P (S^)D | (S^)D P | P D P | P D P G P | D P G P | P G P | P G R S | P D G P G R S | D P D | P D S^ | D S^ | (S^)D S^ | S^ (S^)D | S^ D P | D S^ D P | S^ D S^ | D S^ R^ S^ | D R^ S^ | S^ R^ S^ | S^ P D | S^ G^ R^ S^ | S^ D P D | P S^',
  mukhda:'P D G P D | P G P D P | D P G P D',antara:'P D S^ | G P D S^',tihai:'G P D | P G P D | D G P D S^',
  aud:{prohibe:'',peso:'D>R P>R D>G',firma:'D G P|P G P D|G P D',kan:'',fin:{P:'baja'}}},
 Todi:{hora:[9.5,12.5],cuando:'a media mañana',animo:'inquieto, suplicante',bg:'#7a6420',deep:'#372c0c',sa:138.6,tan:7,tanN:'Pa',meend:1.2,
  notas:'S r g m P d N',nyas:'S g P d',alpa:'',vadi:'d g',
  metas:'S | .d | S | g | d | P | d | S^ | g^ | d',vuelta:'d | P | g | S',
  pak:'.d .N S r g, r g r S | S r g, r g r S | g m d, N d, d m g r g, r S | S r g m P, P m d, d N d, P | m P d m g, r g r S | S^ N d P, m d m g, r g r S | m d N S^, r^ g^ r^ S^ | d N S^ N d, P | S^ r^ g^, r^ g^ r^ S^ | S .N .d, .N S r g, r S',
  cel:'S r g | S r g r S | r g | g-r S | r g r S | g r g | r g r g | g r g r S | S .N .d | S .N S | .N S | .N S r S | .d .N S | .N S r g | .d .N S r g | .N .d | .d .N .d | .d .m .d | .N .d .P | .d .P | .P .m .d | .m .d .N S | S .N .d .P | .m .d | g m g | g m d | m g | m g r g | m g r g r S | g m P | m P | P m g | P m d | d P | m d | d m g | d m g r g | d m g r g r S | m P d P | m P d m g | P m d P | d N d | d N d P | N d P | N d m g | m d N d | m d N d P | m d N S^ | d N S^ | N S^ | S^ N d | S^ N d P | S^ N S^ | N d | S^ N d m g | S^ r^ S^ | N S^ r^ S^ | S^ r^ g^ | r^ g^ | r^ g^ r^ S^ | g^-r^ S^ | g^ r^ g^ | N S^ r^ g^ | g^ m^ g^ | g^ m^ g^ r^ S^ | m^ g^ r^ S^ | S^ N d m d | d N S^ N d',
  mukhda:'g m d m g r g r S | S r g m d m g | .N S r g r S',antara:'g m d N S^ | m d N S^',tihai:'g r g r S | m d N S^ | S r g',
  aud:{prohibe:'P/N P/S',peso:'d>N g>N',firma:'r g r S|d m g|m d N|N d P|g m d',kan:'',fin:{}}},
 Bhimpalasi:{hora:[13,16],cuando:'por la tarde',animo:'nostálgico, sereno',bg:'#a5562b',deep:'#532514',sa:138.6,tan:5,tanN:'Ma',meend:1,
  notas:'S R g M P D n',nyas:'S M P n g',alpa:'',vadi:'M S',
  metas:'S | .n | S | M | P | M | n | S^ | g^ | M',vuelta:'n | P | M | S | S',
  pak:'.n S M, M (M)g M, M g R S | .n S g R, S | g M P n D, P | S^ n D P, M P (M)g, M | M P (M)g M g R, S | P n S^ g^ R^ S^',
  cel:'.n S | .P .n S | S .n .D .P | .n .D .P | S .n | .M .P .n | .P .n | .n S g R S | .n S M | .n S g M | S g M | S M | S g R S | g R S | M (M)g M | M g R S | M (M)g R S | g M g R S | g M | M g M | M P | g M P | P M | P (M)g M | P M (M)g M | M P (M)g M | M P M | M P n | g M P n | P n | n D P | P n D P | M P n D P | D P M P | P M P | P n S^ | (S^)n S^ | n S^ | S^ n | S^ n D P | n S^ n | n S^ g^ R^ S^ | S^ g^ R^ S^ | S^ n S^ | n S^ g^ | g^ R^ S^ | S^ M^ g^ R^ S^',
  mukhda:'.n S g M P (M)g M | .n S M (M)g M | S g M P M',antara:'g M P n S^ | M P n S^',tihai:'.n S g M | g M P M | M P g M',
  aud:{prohibe:'S/R R/g R/M P/D D/n D/S S\\D',peso:'M>R M>D',firma:'n S M|n S g R|g M P n|M g R S|n D P M',kan:'',fin:{}}},
 Marwa:{hora:[17,18.5],cuando:'en el ocaso',animo:'tenso, desapegado',bg:'#8f3a3f',deep:'#431a2a',sa:130.8,tan:9,tanN:'Dha',meend:.35,
  notas:'S r G m D N',nyas:'r D S',alpa:'N',vadi:'r D',
  metas:'.D | r | .D | r | D | r | D | r^ | D | r',vuelta:'D | r | .D | r | S',
  pak:'.D .N r G r, .N .D | .m .D .N r, S | D, m G r G m D | D m G r | D N r^ N D | .N .D .N r',
  cel:'.D .N r | .N r | r .N .D | .N .D | .m .D .N r | .D .m .D | .N .D .m .D | .m .D | .D .N r G r | r G r | r G m D | r G m G r | G r | m G r | G m D | r G m D m G r | D m G r | D m D | m D | G m G r | m D m G r | D N D | m D N D | N D | N D m G r | D N D m D | D N r^ | m D N r^ | r^ N D | N r^ | r^ N D m D | r^ G^ r^ | N r^ G^ r^ | r^ G^ m^ G^ r^ | D S^ r^ | r^ N D m G r | r .N .D .N r',
  cierre:'.m .D .N r, S | .D .N r S',mukhda:'.D .N r G m D | D m G r | r G m G r',antara:'m D N r^ | G m D N r^',tihai:'D m G r | .D .N r',
  aud:{prohibe:'',peso:'r>G D>G D>N r>S',firma:'D N r|r G m D|D m G r|r N D',kan:'',fin:{}}},
 Yaman:{hora:[18.5,20.5],cuando:'al caer la noche',animo:'sereno, devoto',bg:'#6e2046',deep:'#35102a',sa:138.6,tan:7,tanN:'Pa',meend:1,
  notas:'S R G m P D N',nyas:'S R G P N',alpa:'',vadi:'G N',
  metas:'S | .N | R | G | P | G | N | S^ | R^ | G',vuelta:'N | P | G | R | S',
  pak:'S, .N .D .N R G, R S | .N R G, R, .N R S | G m P-(m G)R, S | m D N D P | S^ N D N D P | P (m)G P P N D S^ | m D N S^',
  cel:'S .N .D .N | .N R S | .N .D .N | .D .N R | .P .D .N | .m .D .N | .N .D .P | S .N .D .P | .P .D .N S | .D .N S | .N R G | .N R G R | R G | G R S | S R S | R G R S | G R G | R G m P | G m P | P-(m G)R | P-(m G)R S | m G R | G m G R | G m G | P m G | P m G R | P m G R S | m P | G m D N | m D N | N D P | m D N D P | P D P | N D P m G | P D N | N D N | N S^ | D N S^ | m D N S^ | N R^ S^ | S^ N D P | S^ N | S^ N D N | N R^ G^ | N D N R^ | N R^ | G^ R^ S^ | R^ S^ | R^ N D P | S^ R^ S^ | G^ R^ | N R^ G^ R^ S^ | S^ R^ G^ m^ G^ R^',
  mukhda:'.N R G m P-(m G)R S | N D P m G | .N R G R S',antara:'G m D N S^ | m D N S^',tihai:'.N R G | G m P m G | m D N S^',
  aud:{prohibe:'',peso:'G>D N>m',firma:'N R G|m G R|m D N|N D P',kan:'',fin:{}}},
 Bhoopali:{hora:[20.5,22],cuando:'a primera hora de la noche',animo:'amplio, apacible',bg:'#4b2a63',deep:'#241434',sa:138.6,tan:7,tanN:'Pa',meend:1,
  notas:'S R G P D',nyas:'S R G P',fin:{P:'sube'},alpa:'',vadi:'G D',
  metas:'S | R | G | S | G | P | G | S^ | R^ | G',vuelta:'S^ | P | G | R | S',
  pak:'S, (S).D S R G, G R S | G P R G, R, S R S (S).D S | S R G P G, R G R S | G P D P (P)G, G P R G | G P (S^)D S^, S^ R^ S^ | S R S (S).D S',
  cel:'S (S).D S | S R S | S R (S).D S | .P .D S | .D S R | .D S R G | S .D .P | .D .P | .P .D S R | .G .P .D S | S R G | S (G)R G | R G | R G R S | G R S | G R | R G R | G R G | G P G | G P R G | P R G | P G | G R G P | G P | R P G | G P D P | P D P G | P (P)G | P G R | P G R S | G P D S^ | P D S^ | P (S^)D S^ | S^ (S^)D S^ | S^ D P | S^ D P G | S^ R^ S^ | D S^ R^ | S^ R^ G^ | G^ R^ S^ | R^ S^ | G^ R^ | R^ S^ D P | S^ R^ G^ R^ S^ | S^ R^',
  mukhda:'S R G P R G | G R S (S).D S R G | G P G R S',antara:'G P D S^ | P D S^',tihai:'S R G | G P R G | P G R S',
  aud:{prohibe:'',peso:'G>D R>D',firma:'S R G|P R G|D S R|P G R|D P G',kan:'',fin:{P:'sube'}}},
 Kamod:{hora:[22,24],cuando:'entrada la noche',animo:'galante, juguetón',bg:'#1f5a57',deep:'#0e2d30',sa:146.8,tan:7,tanN:'Pa',meend:1,
  notas:'S R G M m P D N',nyas:'P S R',fin:{R:'baja'},alpa:'m N G',vadi:'P R',
  metas:'S | P | S | P | S^ | P | S^ | P',vuelta:'P | S | P | S',
  pak:'S, (M)R (M)R P, G M P G M (S)R, S | S M R R P | m P D P | G M D D P, G M P G M (S)R, S | P P S^ | S^ R^ (S^)D D, P',
  cel:'S (M)R P | (M)R P | S M R P | S (M)R (M)R P | G M P G M (S)R S | P G M P G M (S)R S | P G M (S)R S | (S)R S | S (S)R S | P m P | P D P | P m P D P | m P D P | P G M D D P | P G M P | P D P P S^ | P P S^ | P S^ | S^ R^ S^ | S^ (N)R^ S^ | S^ (S^)D P | S^ (S^)D D P | S^ R^ (S^)D D P | S^ N S^ | S^ N S^ D P',
  mukhda:'S (M)R P G M (S)R S | G M P G M (S)R S | (M)R (M)R P',antara:'P D P P S^ | P P S^',tihai:'G M R S | M R P | G M P G M R S',
  aud:{prohibe:'R/G G\\R G/m m\\G m\\R m\\M M/m',peso:'P>m P>N P>G',firma:'R P|G M R S|G M P G M|S R D|P D P P S|M D D P',kan:'',fin:{R:'baja'},junto:['m','P']}},
 Malkauns:{hora:[0,4],cuando:'en la noche profunda',animo:'hondo, introspectivo',bg:'#28345c',deep:'#10172f',sa:130.8,tan:5,tanN:'Ma',meend:1.35,
  notas:'S g M d n',nyas:'S g M d n',alpa:'',vadi:'M S',
  metas:'S | .d | .n | S | g | M | d | M | n | S^ | g^ | M',vuelta:'n | d | M | g | S',
  pak:'S, .d .n S | S g M g-S | M d M, S g M g-S | .n g-S, S g M g-S | M d n S^ d n d-M | g^ M^ g^, n g^-S^',
  cel:'S .n S | .d .n S | S .n .d | .n .d .M | .M .d .n S | .n S | .d .n | S .n .d .M | .M .d .n | .M .d | .d .n .d | .n S g-S | S g-S | g-S | .n g-S | S g M | S g | g M | M g-S | M g | M g M g-S | g M g-S | g M g | M d M | g M d M | d-M | M d | M d-M | d M g-S | d M g M | S M | .n S M | n d-M | M d n | g M d n | d n | n d | n d n | M d n S^ | d n S^ | n S^ | S^ n d-M | S^ n | S^ n S^ | S^ n d | n S^ g^-S^ | n g^-S^ | g^-S^ | S^ g^ | S^ g^ M^ g^-S^ | g^ M^ g^ | S^ n d n',
  mukhda:'.d .n S g M g-S | .n S g M | M d M g-S',antara:'g M d n S^ | M d n S^',tihai:'g M g S | M d n S^ | S g M',
  aud:{prohibe:'',peso:'M>n M>d',firma:'M g S|n d M|d n S|M d M',kan:'',fin:{}}}
};
function parse(t){const o=[];
 for(const x of t.matchAll(/(?:\(([^)]*)\))?(~?)(\.?)(~?)([SrRgGmMPdDnN])(\^?)|([,-])/g)){
  if(x[7]){const p=o[o.length-1];if(x[7]===',')p.br=true;else p.sl=true;continue}
  const q=o[o.length-1],alt=(l,b,a)=>LT[l]+(a?12:0)-(b?12:0);
  o.push({s:alt(x[5],x[3],x[6]),an:!!(x[2]||x[4]),gl:!!(q&&q.sl),br:false,sl:false,
   kan:x[1]?[...x[1].matchAll(/(\.?)([SrRgGmMPdDnN])(\^?)/g)].map(k=>alt(k[2],k[1],k[3])):null})}
 return o}
const grado=s=>((s%12)+12)%12;
const centsDe=s=>1200*Math.floor(s/12)+JI[grado(s)];
const centsR=(R,s)=>1200*Math.floor(s/12)+R.af[grado(s)];
const nota=s=>NOMBRE[grado(s)]+(s>=12?'’':s<0?'‚':'');
for(const [k,r] of Object.entries(RAGAS)){r.nombre=k;r.af=JI.slice();for(const q in AFIN[k]||{})r.af[LT[q]]=AFIN[k][q];const L=x=>x?x.split(' ').map(c=>LT[c]):[];
 r.grados=L(r.notas);r.nyasG=L(r.nyas);r.finG=Object.fromEntries(Object.entries(r.fin||{}).map(([c,d])=>[LT[c],d]));r.alpaG=L(r.alpa);r.vadiG=L(r.vadi);
 const fr=(t,id)=>{const n=parse(t);return{k:t,n,a:n[0].s,z:n[n.length-1].s,lo:Math.min(...n.map(x=>x.s)),hi:Math.max(...n.map(x=>x.s)),id}};
 for(const c of['pak','cel','cierre','mukhda','antara','tihai'])r[c]=(r[c]?_s(r[c]):[]).map(fr);
 for(const c of['metas','vuelta'])r[c]=_s(r[c]).map(t=>parse(t)[0].s)}
const TALAS={
 ektaal:{n:12,nombre:'Ektaal',mk:2,th:'dhin dhin dha-ge ti-ra-ki-ta tu na kat ta dha-ge ti-ra-ki-ta dhin na',tali:[0,4,8,10],khali:[2,6]},
 chautal:{n:12,nombre:'Chautal',mk:4,pak:true,th:'Dha Dha Din Ta Ki-Ta Dha Din Ta Tt-Ta Ka-Ta Ga-Di Ga-Na',tali:[0,4,8,10],khali:[2,6]},
 tintal:{n:16,nombre:'Tintal',mk:5,th:'dha dhin dhin dha dha dhin dhin dha dha tin tin ta ta dhin dhin dha',tali:[0,4,12],khali:[8],mudo:[8,9,10,11,12],seco:[9,10,11,12]},
 jhaptal:{n:10,nombre:'Jhaptal',mk:3,th:'dhin na dhin dhin na tin na dhin dhin na',tali:[0,2,7],khali:[5],mudo:[5,6],seco:[5,6]}};
for(const t of Object.values(TALAS))t.b=t.th.split(' ').map(x=>x.split('-'));

/* Nāda · compositor. Función pura: sesión -> partitura.
   sesión = {raga,forma,inst,min,semilla,gestos:[{t,tipo}]}. Aquí solo hay gramática y forma; la pronunciación está en interprete.js. Los gestos solo cambian decisiones posteriores a su instante,
   así que recomponer entera la pieza deja intacto lo ya oído. */
const VERSION=6;
const MARGEN=1.1; // segundos que un gesto tarda en actuar: la entrada de la frase (0,42) y la toma de aire (0,65) ya pueden estar sonando
function azar(seed){let a=2166136261;for(const c of String(seed)){a^=c.charCodeAt(0);a=Math.imul(a,16777619)}
 const f=()=>{a=a+0x6D2B79F5|0;let t=Math.imul(a^a>>>15,1|a);t=t+Math.imul(t^t>>>7,61|t)^t;return((t^t>>>14)>>>0)/4294967296};
 f.r=(x,y)=>x+(y-x)*f();f.de=v=>v[Math.floor(f()*v.length)];return f}
const mez=(a,b,x)=>a+(b-a)*x,lim=(x,a,b)=>Math.min(b,Math.max(a,x));
const FORMAS={
 contemplativa:{nombre:'Contemplativa',desc:'Alap extenso, sin percusión. Todo ocurre alrededor del silencio.',inst:'bansuri',
  plan:[['tanpura',.022],['alap',.69],['pulso',.12],['regreso',.14],['silencio',.028]]},
 instrumental:{nombre:'Instrumental',desc:'Alap, jor y jhala; después la tabla, hasta el tihai final.',inst:'sitar',
  plan:[['tanpura',.012],['alap',.29],['jor',.13],['jhala',.06],['vilambit',.2],['madhya',.13],['drut',.09],['regreso',.065],['silencio',.023]]},
 dhrupad:{nombre:'Dhrupad',desc:'Alap, jor y jhala a solas; después el pakhawaj y una composición en chautal: la forma de la rudra veena.',inst:'veena',
  plan:[['tanpura',.012],['alap',.42],['jor',.18],['jhala',.07],['chautal',.215],['regreso',.08],['silencio',.023]]},
 khayal:{nombre:'Khayal',desc:'Una composición lenta que vuelve siempre al sam, y otra rápida con taans.',inst:'bansuri',
  plan:[['tanpura',.012],['alap',.09],['bada',.47],['madhya',.16],['drut',.17],['regreso',.075],['silencio',.023]]}};
const PARTES={
 tanpura:['Tanpura','Solo el bordón. El oído encuentra Sa.'],alap:['Alap','Sin pulso. Las notas del raga se presentan de una en una.'],
 pulso:['Pulso insinuado','Aparece un latido suave, todavía sin tala.'],jor:['Jor','El alap encuentra un pulso y empieza a caminar.'],
 jhala:['Jhala','Cada nota queda envuelta en el repique agudo de Sa.'],vilambit:['Gat lento','Entra la tabla. La frase principal siempre cae en el sam.'],
 bada:['Bada khayal','Composición lenta: improvisar, y volver juntos al sam.'],madhya:['Laya media','El mismo raga camina más ligero y juega con el ritmo.'],
 chautal:['Dhrupad en chautal','Entra el pakhawaj, con doce tiempos.'],
 drut:['Drut','Composición rápida. Aparecen los taans, carreras de notas.'],regreso:['Regreso','La música desciende hacia Sa y se va vaciando.'],
 silencio:['Hacia el silencio','Queda la tanpura. Después, lo que haya cuando cesa.']};

/* registro que cada instrumento alcanza, contado en semitonos desde su Sa medio */
const PISO={bansuri:-8,sitar:-12,veena:-14,sarangi:-10,voz:-9};
function componer(ses,R=RAGAS[ses.raga]){
 const F=FORMAS[ses.forma],piso=PISO[ses.inst]||-12,rnd=azar(VERSION+ses.raga+ses.forma+ses.min+'·'+ses.semilla),total=ses.min*60;
 const S={v:VERSION,ses,dur:total,notas:[],perc:[],tan:[],cama:[],partes:[],caps:[],pulsos:[],sams:[],tihais:[]};
 const gest=(ses.gestos||[]).slice().sort((a,b)=>a.t-b.t);let gi=0;
 let t=0,ult=0,bias=0,pedir=null,callar=false,eco=false,fid=0,parte='';
 const recientes=[],corridos=[],usados={};let uf=0;
 function escuchar(en=t){while(gi<gest.length&&gest[gi].t+MARGEN<=en){const g=gest[gi++].tipo;
  if(g==='calma')bias=lim(bias-.16,-.48,.48);else if(g==='fuego')bias=lim(bias+.16,-.48,.48);else if(g==='silencio')callar=true;else if(g==='eco')eco=true;else if(g==='ecofin')eco=false;else pedir=g}}
 const E=e=>lim(e+bias,.02,1);
 const lar=ses.inst==='veena'?1.12:1; // la cuerda grave del dhrupad se deja sonar más

 const degOk=(q)=>{const z=q[q.length-1];let i=q.length-2;while(i>=0&&q[i].s===z.s)i--;const p=q[i];if(!R.nyasG.includes(grado(z.s)))return false;const f=R.finG[grado(z.s)];return!f||!p||(f==='baja'?p.s>=z.s:p.s<=z.s)};
 const unir=L=>{let o=[];for(const f of L){const n=f.n.map(x=>({...x}));if(o.length&&o[o.length-1].s===n[0].s){const a=o[o.length-1],b=n.shift();a.sl=b.sl;a.br=a.br||b.br;a.an=a.an||b.an;a.kan=a.kan||b.kan}o.push(...n)}return o};
 /* en la cuerda pulsada, que no gasta aire, la cima de la frase llega tarde. En las voces no hace falta pedir nada: el arco sale solo */
 const cuerda=ses.inst==='veena'||ses.inst==='sitar',CIMA=2.6;
 const arcoDe=q=>{if(!cuerda||q.length<3)return 0;const v=q.map(x=>x.s),m=v.reduce((a,x)=>a+x,0)/v.length,hi=Math.max(...v);return hi-Math.min(...v)<2?0:CIMA*v.lastIndexOf(hi)/(v.length-1)+.3*lim(v[v.length-1]-m,-2,2)};
 /* cadena: une giros que comparten nota y termina en la meta */
 function cadena(meta,{min=2,max=4,lo=-9,hi=24,idea=null,desde=ult,libre=false}={}){
  const C=R.cel.filter(c=>c.lo>=lo&&c.hi<=hi);let mejor=null,mp=-1e9;
  for(let k=0;k<70;k++){
   const ini=C.filter(c=>Math.abs(c.a-desde)<=(k<45?2:7));if(!ini.length)continue;
   const L=[(idea&&rnd()<.35&&Math.abs(idea.a-desde)<=7&&idea.lo>=lo&&idea.hi<=hi)?idea:rnd.de(ini)];const n=min+Math.floor(rnd()*(max-min+1));
   for(let i=1;i<max+3;i++){const z=L[L.length-1].z;if(L.length>=n&&z===meta)break;
    const sig=C.filter(c=>c.a===z&&!L.includes(c));if(!sig.length)break;
    const cerca=L.length>=n-1?sig.filter(c=>c.z===meta):[];L.push(cerca.length?rnd.de(cerca):rnd.de(sig))}
   const q=unir(L);if(q.length<2||!degOk(q))continue;
   const key=L.map(c=>c.k).join('+'),z=L[L.length-1].z;
   const p=(z===meta?5:libre?1:0)+(idea&&L.includes(idea)?1.3:0)-(recientes.includes(key)?6:0)-L.reduce((a,c)=>a+(usados[c.k]||0),0)/L.length*.6-Math.abs(L.length-n)*.3+arcoDe(q)+1.8*q.filter(x=>x.s===meta).length/q.length+rnd()*1.6;
   if(p>mp){mp=p;mejor={k:key,n:q,L}}}
  if(!mejor){const p=rnd.de(R.pak);mejor={k:p.k,n:p.n.map(x=>({...x})),L:[]}}
  anotar(mejor);return mejor}
 /* crecer: repetir la frase anterior y llevarla un giro más allá, como hacen los cantantes al desarrollar una idea */
 function crece(p,lo,hi){if(!p.L||!p.L.length||p.n.length>8)return null;const z=p.n[p.n.length-1].s,C=R.cel.filter(c=>c.a===z&&c.lo>=lo&&c.hi<=hi&&!p.L.includes(c)&&degOk(unir([...p.L,c])));if(!C.length)return null;
  const c=rnd.de(C),L=[...p.L,c],f={k:L.map(x=>x.k).join('+'),n:unir(L),L};if(recientes.includes(f.k))return null;anotar(f);return f}
 function anotar(f){recientes.push(f.k);if(recientes.length>40)recientes.shift();for(const k in usados)usados[k]*=.93;(f.L||[]).forEach(c=>usados[c.k]=(usados[c.k]||0)+1)}
 function firma(lo,hi){let P=R.pak.filter(p=>p.lo>=lo&&p.hi<=hi);if(!P.length)P=[R.pak[0]];
  const nue=P.filter(p=>!recientes.slice(-9).includes(p.k));const p=rnd.de(nue.length?nue:P),f={k:p.k,n:p.n.map(x=>({...x})),L:[]};anotar(f);uf=t;return f}
 /* duraciones libres: se alarga lo que reposa, lo débil pasa */
 function libre(q,e,fin=1,foco=null){return q.map((x,i)=>{const z=i===q.length-1,g=grado(x.s);
   let d=z?mez(4.6,2.1,e)*fin:(x.br||x.sl||x.an)?mez(2.3,1.1,e):mez(.42,.24,e)*(rnd()<.2?2.9:1); // las notas de paso son breves; de vez en cuando una se demora
   if(!z&&foco!=null)d*=x.s===foco?1.6:.85;
   if(!i&&!z&&R.nyasG.includes(g)&&rnd()<.55)d*=2.4; // a menudo la frase se posa ya en su primera nota
   if(R.alpaG.includes(g)&&!z)d*=.6;else if(R.vadiG.includes(g)&&!z)d*=1.25;else if(!R.nyasG.includes(g))d*=.7;
   // las duraciones reales de los reposos tienen cola larga: mediana 1,5 s, media 2,5 s, máximo 16,7 s (Gulati et al., ICMC 2014)
   const az=Math.exp((z?.5:.62)*(rnd()+rnd()+rnd()-1.5));if(z&&e<.34&&R.vadiG.includes(g)&&rnd()<.22)d*=1.9;return Math.max(.16,d*az*(z&&ses.inst==='veena'?.75:lar))})}
 let PU=0; // en el dhrupad la nota larga se vuelve a pulsar: la mano derecha no se detiene
 function emitir(q,D,o={}){const id=++fid;q.forEach((x,i)=>{const z=i===q.length-1;if(z&&o.cae!=null)t=o.cae;const paso=D[i],d=z?paso-Math.min(.12,paso*.2):paso;
   S.notas.push({t,d,s:x.s,v:Math.min(1.08,(o.v||.8)*(z?.95:rnd.r(.86,1))*(o.oleada?.84+.3*Math.sin(Math.PI*Math.min(1,(i+1)/q.length*1.15)):1)),f:id,z,r:z&&o.cae!=null&&o.rol==='mukhda'?'sam':o.rol||'',rap:!!o.rap,gk:o.gk?(typeof o.gk==='number'?o.gk:o.gk[i]||0):0,kan:x.kan,an:x.an,gl:x.gl,br:x.br||x.sl,pul:!!o.pul,pu:o.pu||(o.rap?0:PU)});ult=x.s;t+=paso})}
 const pausa=d=>{t+=d};
 /* carrera: un taan sigue los giros del léxico, sube hacia una cima y cae hasta una nota de reposo. El centro viaja; no gira en el sitio */
 function carrera(n,lo,hi,pico,idea,fuerza=.4,desde=ult){const C=R.cel.filter(c=>c.lo>=lo&&c.hi<=hi);const doble=n>7&&rnd()<.5;let mejor=null,mp=-1e9; // en muchos taans cada nota se dice dos veces
  for(let k=0;k<60;k++){const ini=C.filter(c=>Math.abs(c.a-desde)<=(k<40&&fuerza<.6?3:9));if(!ini.length)continue;const olas=n>22?2+Math.floor(rnd()*2):n>11?1+Math.floor(rnd()*2):1,giro=rnd.r(.4,.68),L=[idea&&rnd()<(k<40?fuerza:.3)&&ini.includes(idea)?idea:rnd.de(ini)];let len=L[0].n.length;
   while(len<n+3){const z=L[L.length-1].z,fz=len/n*olas,ol=Math.floor(fz),sube=fz-ol<giro&&z<pico-1-(ol<olas-1?2:0),sig=C.filter(c=>c.a===z&&c!==L[L.length-1]&&!(L.length>1&&c===L[L.length-2]));if(!sig.length)break;
    const bue=sig.filter(c=>sube?c.z>z||c.hi>=z+3:c.z<z||c.lo<=z-3),c=rnd.de(bue.length&&rnd()<.82?bue:sig);L.push(c);len+=c.n.length-1}
   let q=unir(L);if(doble)q=q.flatMap((x,i)=>i&&rnd()<.5&&!R.alpaG.includes(((x.s%12)+12)%12)&&(R.nombre!=='Marwa'||R.vadiG.includes(((x.s%12)+12)%12))?[x,{...x}]:[x]);q=q.slice(0,n);while(q.length>n*.6&&q.length>3&&!degOk(q))q.pop();if(q.length<Math.min(4,n)||!degOk(q))continue;
   const top=Math.max(...q.map(x=>x.s)),salto=q.reduce((a,x,i)=>a+(i?Math.max(0,Math.abs(x.s-q[i-1].s)-3):0),0),key='t'+q.map(x=>x.s).join(' ');if(corridos.includes(key))continue; // el parentesco es el arranque, no la copia: ningún taan repite entero a uno de los últimos
  
   const p=-Math.abs(top-pico)*.5-salto*.35/q.length*6-(n-q.length)*.25-(recientes.includes(key)?5:0)-(L.length-new Set(L).size)*.8+q.filter(x=>R.vadiG.includes(((x.s%12)+12)%12)).length/q.length*(R.nombre==='Marwa'?6:2)+rnd()*2; // también corriendo, la vadi y la samvadi mandan
   if(p>mp){mp=p;mejor={k:key,n:q.map(x=>({...x,an:false,br:false,sl:false,gl:false,kan:null})),L}}}
  if(mejor){anotar(mejor);corridos.push(mejor.k);if(corridos.length>5)corridos.shift()}return mejor}
 /* un quiebro dura 0,16 s en las voces medidas y 0,22 en las veenas; se busca la división del pulso más cercana */
 const RAPIDO={veena:.205,sitar:.145}[ses.inst]||.148;
 const paso=(T,x)=>{const o=RAPIDO*mez(1.14,.88,x)*rnd.r(.93,1.07);let b=T,m=9;for(const k of[1,2,3,4,6,8,12,16,20,24,32]){const v=Math.abs(Math.log(T/k/o));if(v<m){m=v;b=T/k}}return b};
 /* cómo se pronuncia un taan: con gamak en parte o en todo, o recto. Marwa pide movimiento directo (Parrikar) */
 const aire=(n,x)=>{const m=R.nombre==='Marwa'?.35:1,u=rnd(),a=u<.7?1:u<.9?.55:0,g=[],c=rnd.r(.2,.8);for(let i=0;i<n;i++)g.push(a===0?(rnd()<.12?.6:0):rnd()<(a===1?.93:Math.abs(i/n-c)<.35?.9:.15)*m?rnd.r(.75,1.05)*(.85+.25*Math.sin(Math.PI*i/n)):0);return g};
 /* serie de taans emparentados: cada uno más largo y más alto que el anterior. Devuelve si hubo sitio */
 function serie(T,tope,x,meta,idea,o={}){let hecho=false;const av=tope-t,d=paso(T,x),r=T<1?(av>5.4?3:av>3.2?2:1):av>9?3:av>4.5?2:1,fm=o.fam,peso=[[1],[.38,.62],[.24,.32,.44]][r-1],[lo,hi]=zona(meta,Math.max(piso,suelo(meta)-3),Math.min(24,techo(meta)+(o.alto??3))),t0=t;
  for(let i=0;i<r;i++){const fin=i===r-1?tope:t0+Math.round((peso.slice(0,i+1).reduce((a,b)=>a+b,0)*av)/T)*T,cab=fin-t,reposo=Math.max(d*2,Math.min(cab*.35,Math.max(.42,T*(T<1?1:.35)))),n=Math.min(38,Math.floor((cab-reposo)/d));if(n<5)continue;
   const f=carrera(n,lo,hi,Math.min(hi,meta+mez(2.5,7,(i+1)/r*(.5+.5*x))+(fm?Math.min(3,fm.k):0)),fm?fm.idea:idea,fm||i?.85:.4);if(!f)continue;const q=f.n,k=q.length-1,D=q.map((_,j)=>j===k?Math.min(Math.max(reposo,cab-k*d-(i<r-1?T*.25:.02)),T<1?T*2.5:2.2):d);
   if(D.reduce((a,b)=>a+b,0)>cab+1e-6)continue;emitir(q,D,{v:mez(.86,1.04,x)*(.92+.08*(i+1)/r),rap:true,gk:(()=>{const g=aire(q.length,x);g[k]=D[k]>.55&&rnd()<.65*(R.nombre==='Marwa'?.4:1)?rnd.r(.8,1.05):0;return g})(),oleada:true});hecho=true;if(fm&&!fm.idea&&f.L.length)fm.idea=f.L[0];if(i<r-1&&t<fin)t=fin}
  return hecho}
 const parteNueva=(id,x)=>{parte=id;S.partes.push({t,id,nombre:PARTES[id][0],texto:PARTES[id][1],...x})};
 const cap=(meta,idea)=>S.caps.push({t,meta,idea:idea?idea.k.replace(/~/g,''):'',parte});
 /* forma grande (badhat): el territorio se conquista nota a nota. Una frase asoma como mucho dos grados por encima de lo ya presentado,
    y el agudo, una vez ganado, queda disponible. Es lo que miden Widdess (2011) y Ganguli y Rao (2018), y lo que medimos en cinco grabaciones. */
 let cima=0;const sobre=(m,k)=>{for(let s=m+1;;s++)if(R.grados.includes(grado(s))&&!(--k))return s};
 const techo=m=>{if(m>cima)cima=m;return Math.min(21,Math.max(5,sobre(cima,2),m>=12?19:0))},suelo=m=>Math.max(piso,m<0?-14:m<5?(cima<5?-9:-5):m<12?-3:4);
 /* zona: conquistado el agudo, no todo suena a la vez. En las cinco grabaciones largas el registro se mueve por bloques de minutos: la mayoría de las frases
    y carreras viven cerca de la meta; algunas recorren todo lo ganado */
 const ZONA=.8,SURTIDO=16,bajo=(m,k)=>{for(let s=m-1;s>-20;s--)if(R.grados.includes(grado(s))&&!(--k))return s};
 const zona=(meta,lo,hi)=>{if(rnd()>=ZONA)return[lo,hi];for(let k=3;k<6;k++){const a=Math.max(lo,bajo(meta,k)),b=Math.min(hi,sobre(meta,k));const C=R.cel.filter(c=>c.lo>=a&&c.hi<=b);if(C.length>=SURTIDO&&C.some(c=>c.z===meta)&&C.some(c=>Math.abs(c.a-ult)<=4))return[a,b]}return[lo,hi]}; // si caben pocos giros, o no se llega a ellos desde la última nota, se abre
 const frase=(meta,o)=>{const[lo,hi]=zona(meta,o.lo,o.hi);return{...cadena(meta,{...o,lo,hi}),foco:meta}}; // foco: la nota que se alarga dentro de la frase
 /* antes de subir se trabaja el registro grave: las notas de reposo por debajo de Sa que el léxico del raga alcanza */
 const graves=(()=>{const v=[];for(let s=-1;s>=Math.max(piso,-12);s--){const f=R.finG[grado(s)];if(R.nyasG.includes(grado(s))&&s!==-12&&R.cel.some(c=>c.z===s&&c.a>s)&&(!f||f==='baja'))v.push(s)}return v.slice(0,2)})();
 const camino=M=>{let i=1;while(i<M.length&&M[i]<=0)i++;return[M[0],...graves,...(graves.length?[0]:[]),...M.slice(i)].filter((x,k,v)=>!k||x!==v[k-1])};
 /* el Sa agudo, una vez conquistado, se habita: en las cuatro voces medidas manda entre 3 y 7 minutos seguidos */
 const peso=m=>m<0?(ses.inst==='veena'?1.7:1.1):m===12||m===13?(ses.forma==='khayal'?2.4:1.6):1;
 /* con tala ligero caben pocas moradas: la laya media rehace el camino y el drut va de lo más alto a lo grave y otra vez arriba, como en las dos grabaciones largas */
 const moradas=(M,alto)=>{const c=Math.max(...M.filter(m=>m<=13)),a=M.filter(m=>m>3&&m<c&&R.nyasG.includes(grado(m))),d=Math.max(...M);return(alto?[d,a.length?a[0]:M[0],c]:[a.length>1?a[0]:M[0],a.length?a[a.length-1]:c,c]).filter((x,i,v)=>!i||x!==v[i-1])};
 const cama=(v,d)=>S.cama.push({t,d,v:R.nombre==='Marwa'?v*.55:v});
 const ideas=[];
 const nuevaIdea=meta=>{const C=R.cel.filter(c=>c.z===meta&&c.n.length>2&&!ideas.includes(c)),D=C.length?C:R.cel.filter(c=>c.z===meta||c.a===meta);const c=D.length?rnd.de(D):rnd.de(R.cel);ideas.push(c);return c};
 const ARCOS=[['enuncia','sostiene','rodea','enuncia','silencio','sube','firma'],['firma','enuncia','rodea','sostiene','sube','enuncia'],['sostiene','silencio','enuncia','eco','sube','rodea','firma'],['enuncia','eco','sube','silencio','firma','sostiene','rodea'],['rodea','sostiene','firma','enuncia','sube','silencio']];
 let arcoPrev=-1;
 /* desarrollo sin pulso, por capítulos con una nota-meta y una idea propia */
 function alap(fin,metas,e0,e1,o={}){const t0=t;
  for(let m=0;m<metas.length&&t<fin-9;m++){
   const meta=metas[m];let hasta=t+(fin-t)*peso(meta)/metas.slice(m).reduce((a,x)=>a+peso(x),0);
   const idea=o.memoria&&ideas.length>m?ideas[m]:nuevaIdea(meta);cap(meta,idea);cama(.5,rnd.r(14,24));
   let ai;do ai=Math.floor(rnd()*ARCOS.length);while(ai===arcoPrev);arcoPrev=ai;const arco=ARCOS[ai];let previa=null,lon=0;
   const ola=rnd.r(-.09,.09),c0=t;
   if(!o.memoria&&m&&meta>=12&&cima<12&&hasta-t>55&&t+50<fin&&rnd()<.85)llamada(meta,idea);
   for(let i=0;t<Math.min(hasta,fin)-5;i++){escuchar();
    if(pedir==='quedate'){hasta=Math.min(fin,Math.max(hasta,t)+55);pedir=null}
    if(pedir==='abre'){pedir=null;if(m<metas.length-1)break}
    if(callar){callar=false;pausa(rnd.r(9,12));continue}
    const e=E(mez(e0,e1,(t-t0)/Math.max(1,fin-t0))+ola+(o.memoria?0:.24*Math.sin(Math.PI*lim((t-c0)/Math.max(30,hasta-c0),0,1)**1.4)-.07)),paso=t-uf>95?'firma':arco[i%arco.length],lo=suelo(meta),hi=techo(meta),mas=n=>Math.round(n*lim(e*1.9-.15,0,1));let f,k=1; // al principio, muy pocas notas por frase; la melodía se puebla poco a poco
    if(paso==='silencio'&&S.notas.length){if(meta<12&&t-promesa>150&&rnd()<.6&&Math.min(hasta,fin)-t>24&&prometer(lo,hi,e))continue;pausa(mez(6.5,3,e));continue}
    if(e>.27&&S.notas.length&&t-arranque>38&&Math.min(hasta,fin)-t>9&&rnd()<(e-.2)*1.6){const n=5+Math.floor(rnd()*mez(4,10,e)),q=carrera(n,lo,hi,Math.min(hi,meta+4),idea);if(q){arranque=t;const d=RAPIDO*rnd.r(1,1.25),k=q.n.length-1,D=q.n.map((_,j)=>j===k?rnd.r(1.6,3.2):d*(j<2?1.3:1));emitir(q.n,D,{v:mez(.7,.95,e),rap:true,gk:aire(q.n.length,.3)});pausa(rnd.r(1.2,2.6));continue}}
    if(!S.notas.length){const p=R.pak[0];f={k:p.k,n:p.n.map(x=>({...x})),L:[]};anotar(f);uf=t} // quien escucha reconoce el raga desde la primera frase
    else if(paso==='eco'&&previa&&lon<9)f=previa;
    else if(paso==='rodea'&&previa&&rnd()<.6&&(f=crece(previa,lo,hi))){}
    else if(paso==='firma')f=firma(lo,hi);
    else if(paso==='sostiene'){f=frase(meta,{min:1,max:1+mas(1),lo,hi,idea});k=1.7}
    else if(paso==='sube')f=frase(meta,{min:2+mas(1),max:3+mas(3),lo,hi,idea});
    else if(paso==='rodea')f=frase(meta,{min:1+mas(1),max:2+mas(2),lo,hi,idea,desde:meta});
    else f=frase(meta,{min:1,max:2+mas(2),lo,hi,idea});
    let D=libre(f.n,e,k,f.foco),s=D.reduce((a,b)=>a+b,0);const cab=fin-t-.5;if(s>cab){if(cab<4)break;D=D.map(x=>x*cab/s)}
    lon=f.n.length;emitir(f.n,D,{v:mez(.6,.92,e),gk:o.memoria?0:f.n.map((q,i)=>D[i]<.62&&i<f.n.length-1&&rnd()<mez(.25,.6,e*1.6)*(R.nombre==='Marwa'?.5:1)?rnd.r(.75,1.05):0)});previa=paso==='eco'?null:f;
    const pa=mez(2.6,1,e)*rnd.r(.45,1.75)/(ses.inst==='veena'?3:1);pausa(eco?Math.max(pa,1.2+.95*(t-S.notas[S.notas.length-f.n.length].t)):pa)}}
  }
 /* llamada (pukar): el agudo se pide antes de alcanzarlo. Una nota de debajo insiste, cada vez con más fuerza; al fin se llega y se sostiene */
 function llamada(meta,idea,tope=1e9){const corta=tope<1e9;if(corta&&tope-t<13)return false;const cerca=R.cel.filter(c=>c.z===meta&&c.hi<=meta&&c.lo>=2&&c.n.length<=5),antes=R.cel.filter(c=>c.z<meta&&c.z>=meta-5&&c.lo>=2&&c.hi<meta&&c.n.length<=4&&degOk(c.n));if(!cerca.length||!antes.length)return false;
  const a=rnd.de(antes),veces=corta||rnd()<.6?1:2;for(let i=0;i<veces;i++){const q=a.n.map(x=>({...x})),k=q.length-1;emitir(q,q.map((_,j)=>j===k?1.5+.9*i+rnd()*.6:rnd.r(.3,.7)),{v:.74+.1*i});pausa(rnd.r(.7,1.5))}
  const S1=cerca.filter(c=>c.a===a.z),f=(S1.length?rnd.de(S1):rnd.de(cerca)).n.map(x=>({...x})),k=f.length-1;emitir(f,f.map((_,j)=>j===k?(corta?Math.min(5.5,tope-t-4.5):rnd.r(6.2,8.5)):rnd.r(.35,.9)),{v:1.02,rol:'llamada'});techo(meta);if(corta){pausa(Math.max(0,Math.min(1.6,tope-t-.3)));return true}pausa(rnd.r(1.6,3));
  const b=cadena(R.nyasG.includes(7)?7:5,{min:2,max:3,lo:3,hi:16});emitir(b.n,libre(b.n,.22),{v:.72});pausa(rnd.r(4.5,8));return true}
 /* promesa: la seña de la pieza se interrumpe en una nota de reposo; tras el silencio vuelve y se completa */
 let promesa=0,arranque=0;const senas=R.cel.filter(c=>c.n.length>3&&degOk(c.n)&&c.lo>=-5&&c.hi<=12&&[1,2,3].some(k=>k<c.n.length-1&&degOk(c.n.slice(0,k+1)))),sena=senas.length?rnd.de(senas):null;
 function prometer(lo,hi,e){if(!sena||sena.lo<lo||sena.hi>hi)return false;const n=sena.n.map(x=>({...x}));let c=0;for(let k=1;k<n.length-1;k++)if(degOk(n.slice(0,k+1)))c=k+1;const p=n.slice(0,c).map(x=>({...x,sl:false}));promesa=t;
  emitir(p,libre(p,e).map((d,i)=>i===p.length-1?rnd.r(1.1,1.8):Math.min(d,1.8)),{v:mez(.62,.85,e),rol:'sena'});pausa(rnd.r(2.6,4.6));emitir(n,libre(n,e,1.5),{v:mez(.68,.95,e),rol:'sena'});pausa(rnd.r(2.5,4.5));return true}
 const golpe=(tt,b,v,k)=>S.perc.push(k==null?{t:tt,b,v}:{t:tt,b,v,k});
 /* mohra: figura rítmica sobre Sa que cierra cada tramo del alap instrumental y avisa al oyente */
 function mohra(T){const Sa={s:0,kan:null},pat=[1,1,2,1,1,2,3];let u=t;pausa(.0);const n=pat.map(()=>({...Sa}));emitir(n,pat.map(x=>x*T),{v:.8,rol:'mohra',pul:true});pat.forEach(p=>{for(let k=1;k<p;k++)golpe(u+k*T,'chik',.4+.12*(k===1));u+=p*T});pausa(1.6)}
 /* jor y jhala: pulso sin tala */
 function conPulso(fin,metas,T0,T1,modo){const t0=t;let base=t;
  for(let m=0;m<metas.length&&t<fin-6;m++){const meta=metas[m],hasta=t+(fin-t)/(metas.length-m),idea=nuevaIdea(meta);cap(meta,idea);let j=0;
   while(t<Math.min(hasta,fin)-4){escuchar();if(pedir==='abre'){pedir=null;break}pedir=null;
    const x=(t-t0)/(fin-t0),T=mez(T0,T1,x)*(1-bias*.35),jh=modo==='jhala',u=jh?T:T/2;
    if(callar){callar=false;pausa(8);continue}
    if(modo!=='pulso'&&x>.12&&(j%3===1||jh)&&rnd()<mez(.35,.8,x)&&Math.min(hasta,fin)-t>7){j++; // carreras del jor y del jhala, sobre el mismo pulso
     const p=jh?u*4:T,t1=t,q=t+Math.ceil(rnd.r(3,mez(5,9,x))/p)*p;if(q<fin-3&&serie(p,q,x,meta,idea,{alto:3})){if(t<q)t=q;for(let i=0;i*p<t-t1-1e-6;i++)golpe(t1+i*p,i%2?'chik':'latido',.3);if(jh)for(let i=0;t1+i*u*2<t-1e-6;i++)if(i%4!==2)golpe(t1+i*u*2,'chik',.55+.3*x);if(!jh)pausa(p*rnd.de([1,2]));continue}}
    const f=(++j%5===0)?firma(suelo(meta),techo(meta)):frase(meta,{min:2,max:jh?4:5,lo:suelo(meta),hi:techo(meta),idea});
    const D=f.n.map((q,i)=>{const z=i===f.n.length-1;return u*(jh?(z?16:(q.br||q.an||q.sl)?8:4):(z?rnd.de(modo==='jor'&&x>.3?(x>.65?[2,3,4]:[3,4,5]):[4,6]):(q.br||q.sl||q.an)?rnd.de([2,3]):R.alpaG.includes(grado(q.s))?1:rnd.de([1,1,2])))});
    const gs=f.n.map((q,i)=>modo!=='pulso'&&D[i]>(jh?.9:.55)&&!q.an&&rnd()<(jh?mez(.15,.62,x):mez(.4,.85,x))*(i===f.n.length-1?.75:1)?rnd.r(.85,1.05):0);const ini=t,s=D.reduce((a,b)=>a+b,0);emitir(f.n,D,{v:mez(.78,1,x),gk:gs,pu:modo==='pulso'?0:jh?u*(rnd()<.6?1:2):T>.72?(rnd()<.55?T/2:rnd()<.6?T/3:T/4):rnd()<.55?T/4:rnd()<.6?T/3:T/2});
    if(jh){for(let i=0;i*u<s-1e-6;i++)if(i%4)golpe(ini+i*u,'chik',(.62+.25*(i%4===1)+.35*x)*rnd.r(.85,1.1))}
    else if(modo==='pulso')for(let i=0;i*T<s-1e-6;i++)golpe(ini+i*T,'latido',.4*mez(.6,1,x));
    else for(let i=0;i*T/2<s-1e-6;i++){if(i%2)golpe(ini+i*T/2,'chik',mez(.55,1.25,x)*rnd.r(.8,1.1));else golpe(ini+i*T/2,'latido',.36*mez(.6,1,x));if(x>.55&&rnd()<(x-.4)*.8)golpe(ini+(i+.5)*T/2,'chik',mez(.4,.9,x)*rnd.r(.7,1))} // cuerdas de chikari entre las notas
    if(!jh){for(let i=0;i<2;i++)golpe(t+i*T,modo==='pulso'?'latido':'chik',.22);pausa(modo==='jor'&&x>.5?T:T*2)}}}}
 /* laya de la frase en el dhrupad: sencilla, doblada, a tres y a cuatro por tiempo */
 const LAYA=[[[1,.5,.5],[.5,.5,1],[1]],[[.5],[.5,.25,.25],[.75,.25]],[[1/3],[.5,.25,.25],[.25,.25,.5]],[[.25],[1/3],[.25,.25,.5],[.5,.25,.25]]];
 /* tala: improvisar y volver al sam */
 function tala(id,fin,T0,T1,modo,metas,o={}){
  const K=TALAS[id],t0=t,lento=modo==='lento';const dhr=modo==='dhrupad';let T=T0,mk=rnd.de(R.mukhda),mi=0;const an=dhr?rnd.de(R.antara):null,vuelta=()=>(meta>=12||mi>=metas.length*.62)&&rnd()<.5?an||rnd.de(R.antara):mk;
  const ritmo=()=>mez(T0,T1,lim((t-t0)/(fin-t0),0,1))*(1-bias*.4);T=ritmo();
  S.partes[S.partes.length-1].tala=K.nombre;
  const caer=(f,sam,ancho)=>{ // la última nota de f empieza exactamente en sam
   const n=f.n,b=n.slice(0,-1),w=b.map(q=>(q.an||q.sl||q.br)?2:1),W=w.reduce((a,x)=>a+x,0),ini=sam-ancho;if(t<ini)pausa(ini-t);
   const D=w.map(x=>x*(sam-t)/W);const hold=Math.min(lento?4.2:2.4,T*(lento?1.4:2));
   emitir(n,[...D,hold],{v:.93,rol:'mukhda',cae:sam,gk:[...D.map(y=>y<.62&&rnd()<(lento?.5:.8)*(R.nombre==='Marwa'?.4:1)?rnd.r(.8,1.05):0),!lento&&rnd()<.6&&R.nombre!=='Marwa'?.95:0]});S.sams.push(sam)};
  const fase=rnd()*6.28;let fam={idea:null,k:0,m:1},pt3=4+Math.floor(rnd()*4),rem=2+Math.floor(rnd()*3); // los taans de ciclos seguidos nacen del mismo giro y crecen
  let sam=t+K.mk*T+.4;caer(mk,sam,K.mk*T);
  /* la mukhda es la entrada al sam, no el cuerpo de la pieza. En el bada khayal vuelve cada ciclo, pero cabe en sus últimos tiempos;
     con tala ligero se improvisa durante varios ciclos antes de volver */
  const lejos=()=>lento||dhr&&c<2?1:rnd.de(modo==='rapido'?[1,2,2,3,4]:[1,1,2,2,3]);let c=0,vuelve=lejos();
  let hastaMeta=t0,idea=null,meta=metas[0];const pesos=metas.reduce((a,m)=>a+peso(m),0),dm=()=>(fin-t0)*peso(meta)/pesos;
  /* dejar sitio: la melodía calla unos tiempos y la tabla llena el hueco. Las voces medidas suenan entre el 50 y el 75 % del tiempo, menos hacia el final */
  const descanso=(tope,x)=>{const lib=tope-t;if(lib<(lento?7:6*T)||rnd()>mez(.45,.85,x))return;const d=lento?Math.min(lib*.65,rnd.r(3.5,8.5)):T*Math.min(Math.floor(lib/T*.6),3+Math.floor(rnd()*mez(5,9,x))),h=t+d,q=lento?T/8:T/4;
   if(d<=0)return;if(dhr){relevo(h,sam,T);t=h;return}let u=sam+Math.ceil((t+q-sam)/q-1e-6)*q;const L=dhr?['Dhu','Ma','Ki','Tt','Ta','Ka','Ga','Di']:['na','ti','ra','ti','tin','ti','ra','ki'];for(let i=0;u<h-.05;u+=q,i++)if(rnd()<.62)golpe(u,L[i%8],(.2+.14*(i%4===0))*rnd.r(.8,1.15));t=h};
  for(;;c++){
   escuchar(sam);const x=lim((sam-t0)/(fin-t0),0,1),e=E(mez(o.e0,o.e1,x)+.17*Math.sin((sam-t0)/(lento?230:42)*Math.PI));T=ritmo();PU=dhr?T/2:0;const L=K.n*T,sig=sam+L,ultimo=sig+L*.6>fin;
   if(pedir==='quedate'){hastaMeta+=Math.min(60,L*2);pedir=null}
   if(!idea||sam>=hastaMeta||pedir==='abre'){if(idea&&mi<metas.length-1)mi++;pedir=null;meta=metas[mi];idea=nuevaIdea(meta);hastaMeta=Math.max(hastaMeta,sam)+dm();S.caps.push({t:sam,meta,idea:idea.k.replace(/~/g,''),parte})}
   const re=c>=rem;if(re)rem=c+3+Math.floor(rnd()*4);(dhr?pakhawaj:percusion)(K,sam,T,e,lento,re,c,x);
   const cae=ultimo||--vuelve<=0;let tope=cae?sig-K.mk*T:sig,tih=null;const u=dhr?T/4:T/Math.max(1,Math.round(T/(lento?.3:.24)));
   if(ultimo||(!lento&&cae&&c>=pt3)){pt3=c+4+Math.floor(rnd()*6);const C=R.tihai.filter(q=>degOk(q.n)),f0=rnd.de(C);for(const f of[f0,...C.filter(q=>q!==f0)]){const k=f.n.length-1;for(const[g,v]of[[3,1],[2,1],[3,2],[2,2],[1,2],[2,3],[1,4]]){const w=u/v,ini=sig-(3*k+2*g)*w;if(!tih&&w>.1&&ini>t+.1){tih={f,k,g,u:w};tope=ini}}}}
   let taan=0;if(!lento&&!ultimo&&c&&rnd()<mez(.4,.65,x))descanso(tope,Math.max(x,.5)); // tras caer juntos en el sam, a menudo habla la tabla
   while(t<tope-1){escuchar();
    if(callar){callar=false;const d=Math.min(9,tope-t);pausa(d);continue}
    if(lento&&meta>=12&&cima<12&&llamada(meta,idea,tope))continue;
    let av=tope-t;if(!lento){const gr=T/2,al=sam+Math.ceil((t-sam)/gr-1e-6)*gr;if(al>t)t=al;av=tope-t}
    if(av<(lento?4:cae?4*T:2*T))break;
    let f,D,rap=false;
    // layakari: la melodía fija se dice al doble, al triple y al cuádruple sin que el pulso se mueva
    if(dhr&&c>1&&rnd()<mez(.18,.42,x)){const b=vuelta().n,k=b.length-1,L=x<.35?[2]:x<.7?[2,3]:[2,3,4],D0=L.map(l=>b.map((q,i)=>i===k?Math.ceil((k/l+.45)*2)/2*T-k*T/l:T/l));let s=0,m=0;while(m<L.length&&s+D0[m].reduce((a,y)=>a+y,0)<av-.05)s+=D0[m++].reduce((a,y)=>a+y,0);if(m){for(let j=0;j<m;j++)emitir(b,D0[j],{v:mez(.8,1,(j+1)/L.length),rol:'laya',gk:b.map((_,i)=>D0[j][i]>.3&&i<k&&rnd()<.4?rnd.r(.7,.95):0)});descanso(tope,x);continue}}
    // la intensidad crece, pero en oleadas: sube, se retira y vuelve más lejos, como en las seis grabaciones
    const ole=.5+.5*Math.sin((sam-t0)/(lento?95:27)+fase),pt=lento?(x>.22?mez(.16,.85,(x-.22)/.78)*mez(.45,1.15,ole):0):mez(.62,1.05,modo==='rapido'?.4+.6*x:x*.7)*mez(.66,1.1,ole)*(dhr?(c<3?0:.3):1);
    if(rnd()<pt*(1+bias*.8)&&taan<(lento?2+Math.round(x):4)&&av>(lento?3.2:3*T+.6)){taan++; // la carrera puede ocupar el hueco entero hasta la frase principal, o solo una parte
     const q=lento?t+Math.min(av-.05,rnd.r(3.2,mez(7,15,x))):rnd()<mez(.35,.75,x)?tope:Math.min(tope,t+T*rnd.de([4,6,8]));if(serie(T,q,x,meta,idea,{alto:lento?mez(2,5,x):4,fam})){if(++fam.k>3+fam.m)fam={idea:null,k:0,m:Math.floor(rnd()*3)};if(t<tope-(lento?3:3*T))pausa(lento?rnd.r(.5,1.8):T*rnd.de([.5,1,2]));if(lento||rnd()<.4)descanso(tope,x);continue}}
    if(lento){f=rnd()<.18||t-uf>95?firma(suelo(meta),techo(meta)):frase(meta,{min:av>9?2:1,max:av>18?3:2,lo:suelo(meta),hi:techo(meta),idea});D=libre(f.n,lim(e+.04,0,1),1,f.foco)}
    else{f=rnd()<.22||t-uf>95?firma(suelo(meta),techo(meta)):frase(meta,{min:2,max:4,lo:suelo(meta),hi:techo(meta),idea});
     const g=rnd.de(dhr?LAYA[Math.min(3,Math.floor(x*4))]:x<.3?[[.5],[1,.5,.5],[.5,.5,1]]:[[.5],[.75,.75,.5],[.25,.25,.5],[.75,.25],[.5,.25,.25]]);D=f.n.map((q,i)=>i===f.n.length-1?T*rnd.de([1,1.5,2]):q.an?T:T*g[i%g.length]*(T<.36&&g.length>1?2:1))}
    const mw=R.nombre==='Marwa'?.4:1,gs=f.n.map((q,i)=>(D[i]<.62&&i<f.n.length-1?rnd()<(lento?.3+.4*x:mez(.7,.92,x))*mw:!lento&&!q.an&&rnd()<mez(.5,.8,x)*mw)?rnd.r(.8,1.05):0);
    let s=D.reduce((a,b)=>a+b,0);if(s>av-.05){if(lento&&s<av*1.3){D=D.map(y=>y*(av-.05)/s)}else{t+=lento?1:T/2;continue}}
    emitir(f.n,D,{v:mez(.72,.95,e),rap,gk:gs,pu:dhr&&x>.2?T/4:0});pausa(lento?mez(2.4,.9,e)*rnd.r(.6,1.3):T*rnd.de([.5,1]));descanso(tope,x)}
   if(tih){if(t<tope)pausa(tope-t);const gt=tih.f.n.map(()=>tih.u<.62&&rnd()<.7*(R.nombre==='Marwa'?.4:1)?rnd.r(.8,1.05):0),rep=[];for(let r=0;r<3;r++){t=tope+r*(tih.k+tih.g)*tih.u;rep.push(t);const fin3=r===2,D=tih.f.n.map((_,i)=>i===tih.k?(fin3?Math.min(3.5,T*3):tih.u*(tih.g-.4)):tih.u);
     if(fin3){emitir(tih.f.n,D,{v:1.02,rol:'tihai',cae:sig,gk:gt});S.sams.push(sig)}else emitir(tih.f.n,D,{v:.9+.05*r,rol:'tihai',gk:gt})}
    S.tihais.push({rep,sam:sig,k:tih.k,u:tih.u})}
   else if(cae)caer(vuelta(),sig,K.mk*T);
   if(cae)vuelve=lejos();else t=Math.max(t,sig); // sin llegada, el reloj de la melodía tampoco se queda atrás: un gesto no puede tocar lo ya sonado
   sam=sig;if(ultimo){golpe(sig,dhr?'Dha':'dha',1);golpe(sig,'sub',.8);S.pulsos.push({t:sig,m:0,n:K.n,T,c:c+1,fin:true});PU=0;pausa(1.5);break}}}
 /* dos manos, no tres: si esa mano acaba de golpear, el relleno se calla (el theka se escribe antes y manda) */
 const LADO={Dha:3,Dhu:3,Ga:1,Ka:1,Ki:1},palma=(tt,b,v)=>{const l=LADO[b]||2;for(let i=S.perc.length-1,n=0;i>=0&&n<90;i--,n++){const e=S.perc[i];if(e.b[0]<'a'&&Math.abs(e.t-tt)<.07&&(LADO[e.b]||2)&l)return}golpe(tt,b,v)};
 /* pakhawaj: el theka de chautal y, entre medias, cadenas dhumakita-takadhuma-kitataka-gadigana a cuatro por tiempo; de vez en cuando un tihai propio que cae en el sam.
    El pulso no se acelera: lo que se dobla es la subdivisión (layakari) */
 function pakhawaj(K,sam,T,e,lento,remate,c,x){const q=T/4,CAD=[['Dhu','Ma','Ki','Tt'],['Ta','Ka','Dhu','Ma'],['Ki','Tt','Ta','Ka'],['Ga','Di','Ga','Na']],ORD=[0,0,1,2,0,1,2,3,0,1,2,3],paran=c>0&&rnd()>mez(.8,.35,x),aire=rnd.r(-.05,.12); // la mano mece un poco las cuatro sílabas
  for(let m=0;m<K.n;m++){const b0=sam+m*T,h=K.b[m],mudo=K.khali.includes(m),corre=(L,v,todo)=>L.forEach((b,i)=>{if(i&&!todo&&rnd()<.1)return;palma(b0+(i?(i+aire+rnd.r(-.09,.09))*q:0),b,v*(i?.62+.1*(i===2):.85)*rnd.r(.85,1.1))});S.pulsos.push({t:b0,m,n:K.n,T,c});
   if(remate&&m>=4){const k=(m-4)%3;if(k<2)corre(CAD[2+k],.62+.03*m,true);else palma(b0,'Dha',.8+.02*m)}
   else if(paran){if(m===0)palma(b0,'Dha',1);corre(m?CAD[ORD[m]]:['Di','Ma','Ki','Tt'].map((b,i)=>i?b:'Ta'),mez(.5,.72,e))}
   else{h.forEach((b,i)=>palma(b0+i*T/h.length,b,(m===0?1:K.tali.includes(m)?.82:.72)*(i?.7:.9)*rnd.r(.88,1.06)));
    if(rnd()<.35+.55*e){const tr=rnd()<.3,w=tr?T/3:q;palma(b0+(tr?1:2)*w+q*rnd.r(-.08,.1),h.length>1?'Tt':'Ki',.32*rnd.r(.8,1.2));if(rnd()<.6)palma(b0+(tr?2:3)*w+q*rnd.r(-.08,.1),rnd()<.5?'Ka':'Tt',.3*rnd.r(.8,1.2))}}
   if(K.tali.includes(m)&&!mudo)golpe(b0,'kick',.35+.45*e);if(m===0)golpe(b0,'sub',.35+.4*e)}}
 /* relevo: la veena calla y el tambor habla. Su acompañamiento se retira y entra una cadena que crece hasta devolver la palabra */
 function relevo(h,sam,T){const q=T/4,i0=Math.ceil((t+q*.5-sam)/T-1e-6),i1=Math.floor((h-sam)/T+1e-6);if(i1<=i0)return;const a=sam+i0*T-.02,b=sam+i1*T-.02;S.perc=S.perc.filter(e=>!(e.b[0]<'a'&&e.t>=a&&e.t<b));
  const CAD=[['Dhu','Ma','Ki','Tt'],['Ta','Ka','Dhu','Ma'],['Ki','Tt','Ta','Ka'],['Ga','Di','Ga','Na']],k0=Math.floor(rnd()*3);for(let i=i0;i<i1;i++){const z=(i-i0+1)/(i1-i0),L=i===i1-1?CAD[3]:CAD[(k0+i-i0)%3];L.forEach((s,j)=>palma(sam+i*T+(j?(j+rnd.r(-.08,.08))*q:0),s,mez(.5,.85,z)*(j?.72:.95)*rnd.r(.9,1.08)))}}
 /* theka con vida: el esqueleto no cambia; varían los rellenos, el peso y la llegada al sam */
 function percusion(K,sam,T,e,lento,remate,c){const dens=rnd.r(.45,.9),n=K.n;
  for(let m=0;m<n;m++){const b0=sam+m*T,h=K.b[m];S.pulsos.push({t:b0,m,n,T,c});
   h.forEach((b,i)=>golpe(b0+i*T/h.length,b,(m===0?1:K.tali.includes(m)?.8:.7)*(h.length>2?.55:.88)*rnd.r(.88,1.06)));
   const mudo=(K.mudo||K.khali).includes(m)||K.khali.includes(m),ge=(x,v,k)=>{if(!mudo)golpe(b0+x*T,'ge',v,k)};
   if(lento){
    if(m===n-1||(m===n-2&&remate)){ // tirakita que conduce al sam; cada cuatro ciclos, un remate más largo
     const L=T>1.6&&remate?['ti','ra','kat','na','ti','ra','ki','ti']:['ti','ra','ki','ti'],q=L.length*2;for(let i=0;i<L.length;i++)golpe(b0+T*(.5+i/q),L[i],(.3+.3*i/L.length)*rnd.r(.85,1.1))}
    else if(h.length<3){if(rnd()<dens)golpe(b0+T*.5,rnd()<.6?'na':'tin',.24*rnd.r(.7,1.2));if(rnd()<dens*.8)golpe(b0+T*.25,'ti',.2);if(rnd()<dens*.9){golpe(b0+T*.75,'ti',.24);if(rnd()<.5)golpe(b0+T*.875,'ra',.2)}
     if(rnd()<.45)ge(.5+.25*(rnd()<.5),.34,1+Math.floor(rnd()*3))}}
   else{if(h.length<2&&rnd()<.22+e*.3){golpe(b0+T/2,rnd()<.5?'ti':'na',.3);if(rnd()<.35)golpe(b0+T*.75,'ra',.24)}if(!mudo&&rnd()<.16)ge(.5,.4,1+Math.floor(rnd()*3));
    if(remate&&m>=n-2)['ti','ra','ki','ti'].forEach((b,i)=>i&&golpe(b0+i*T/4,b,.34+.05*i))}
   // capa electrónica: solo se oye en la escucha Electrónica
   if(K.tali.includes(m)&&!mudo)golpe(b0,'kick',.35+.55*e);if(!mudo&&!lento&&e>.55&&K.tali.includes(m))golpe(b0+T*.75,'kick',.3*e);
   if(e>.3)for(let i=0;i<(lento?4:2);i++)if(i||lento)golpe(b0+i*T/(lento?4:2),'hat',e*(mudo?.16:.3)*(i%2?1:.6));
   if(m===0)golpe(b0,'sub',.35+.4*e)}}

 const suma=F.plan.reduce((a,p)=>a+p[1],0);let ac=0;
 for(const [id,fr] of F.plan){ac+=fr/suma;const fin=id==='tanpura'?11:ac*total;escuchar();parteNueva(id);
  const M=R.metas,alto=M.slice(Math.floor(M.length/2)),med=M.slice(2);
  if(id==='tanpura'){cama(.4,18);pausa(Math.max(1,fin-t))}
  else if(id==='alap'){if(ses.forma==='khayal')alap(fin,camino(M).slice(0,4),.2,.34);else alap(fin,camino(M),ses.forma==='contemplativa'?.1:.16,ses.forma==='contemplativa'?.36:.44)}
  else if(id==='pulso')conPulso(fin,[...alto].slice(0,5),1.7,1.15,'pulso');
  else if(id==='jor'){mohra(.42);conPulso(fin,[...M.slice(1)],1.05,.56,'jor')}
  else if(id==='jhala'){mohra(.26);conPulso(fin,alto,.2,.125,'jhala')}
  else if(id==='vilambit')tala('tintal',fin,1.55,1.2,'lento',med,{e0:.3,e1:.55});
  else if(id==='bada')tala('ektaal',fin,4,2.8,'lento',camino(M),{e0:.27,e1:.6});
  else if(id==='madhya')tala(ses.forma==='instrumental'?'jhaptal':'tintal',fin,.82,.58,'medio',ses.forma==='khayal'?moradas(M):med,{e0:.4,e1:.66});
  else if(id==='drut')tala('tintal',fin,.42,.28,'rapido',ses.forma==='khayal'?moradas(M,true):alto,{e0:.66,e1:.96});
  else if(id==='chautal')tala('chautal',fin,1.18,1.06,'dhrupad',moradas(M),{e0:.4,e1:.8});
  else if(id==='regreso'){alap(fin-16,R.vuelta,.3,.04,{memoria:true});
   const c=(R.cierre.length?R.cierre:R.pak.filter(p=>p.z===0)),q=rnd.de(c),D=libre(q.n,.1);D[D.length-1]=6.5;const s=D.reduce((a,b)=>a+b,0),cab=total-t-14;emitir(q.n,s>cab?D.map(x=>x*cab/s):D,{v:.62,rol:'cierre'})}
  else if(id==='silencio'){cama(.35,16)}}
 // dos tanpuras, cada una con su paso; ninguna atiende al tala
 for(const w of[0,1]){const rt=azar('tan'+w+ses.semilla);let q=.1+w*2.3,i=0;while(q<total-3){S.tan.push({t:q,i:i%4,v:rt.r(.86,1),k:Math.floor(rt()*2),w});q+=[1.32,.8,.8,1.34][i%4]*(1+.07*w)*rt.r(.96,1.04);i++}}S.tan.sort((a,b)=>a.t-b.t);
 S.perc.sort((a,b)=>a.t-b.t);S.caps.sort((a,b)=>a.t-b.t);return S}
const nuevaSesion=(raga,forma,min,semilla,inst)=>({app:'nada',v:VERSION,raga,forma,inst:inst||FORMAS[forma].inst,min,semilla:semilla||Math.random().toString(36).slice(2,8),gestos:[]});

/* Nāda · auditor. Lee solo la partitura y las reglas `aud`, notas y nyas del raga.
   No conoce ni usa el léxico del compositor. Errores = regla rota. Avisos = conviene escuchar. */
function auditar(S,como){
 const R=RAGAS[como||S.ses.raga],A=R.aud,N=S.notas,out=[],gr=grado,G=c=>LT[c];
 const pon=(id,nombre,error,ok,detalle)=>out.push({id,nombre,tipo:error?'error':'aviso',ok,detalle});
 const min=t=>Math.floor(t/60)+':'+String(Math.floor(t%60)).padStart(2,'0');
 const fuera=N.filter(n=>!R.grados.includes(gr(n.s))||(n.kan||[]).some(k=>!R.grados.includes(gr(k))&&!(A.kan||'').split('').some(c=>G(c)===gr(k))));
 pon('grados','Solo suenan notas del raga',true,!fuera.length,fuera.length?`${fuera.length} notas ajenas`:`${N.length} notas revisadas`);
 const pro=(A.prohibe||'').split(' ').filter(Boolean).map(x=>[G(x[0]),x[1]==='/'?1:-1,G(x[2]),x]);const malos=[];
 for(let i=1;i<N.length;i++){const a=N[i-1],b=N[i];if(b.t-a.t-a.d>.03)continue;const dir=Math.sign(b.s-a.s);
  for(const p of pro)if(gr(a.s)===p[0]&&gr(b.s)===p[2]&&dir===p[1])malos.push(p[3]+' '+min(b.t));
  }
 if(A.junto){const [x,y]=A.junto.map(G);N.forEach((n,i)=>{if(gr(n.s)===x){const p=N[i-1],q=N[i+1];if(!((p&&p.f===n.f&&gr(p.s)===y)||(q&&q.f===n.f&&gr(q.s)===y)))malos.push('m sin P '+min(n.t))}})}
 pon('enlaces','No hay giros prohibidos',true,!malos.length,malos.length?malos.slice(0,4).join(', '):pro.length?`${pro.length} giros vetados, ninguno aparece`:'Este raga no tiene giros vetados en las fuentes usadas');
 const fines=N.filter(n=>n.z),noNy=fines.filter(n=>{if(!R.nyasG.includes(gr(n.s)))return true;const reg=Object.entries(A.fin||{}).find(([c])=>G(c)===gr(n.s));if(!reg)return false;let i=N.indexOf(n)-1;while(N[i]&&N[i].f===n.f&&N[i].s===n.s)i--;const p=N[i];return p&&p.f===n.f&&(reg[1]==='baja'?p.s<n.s:p.s>n.s)});
 pon('nyas','Las frases reposan donde el raga lo permite',true,!noNy.length,`${fines.length-noNy.length} de ${fines.length} reposos`);
 const w={};N.forEach(n=>w[gr(n.s)]=(w[gr(n.s)]||0)+n.d);
 const pes=(A.peso||'').split(' ').filter(Boolean).filter(x=>!((w[G(x[0])]||0)>(w[G(x[2])]||0)));
 pon('peso','Cada nota pesa lo que le toca',true,!pes.length,pes.length?'Al revés: '+pes.join(', '):A.peso?A.peso.split(' ').map(x=>nota(G(x[0]))+' más que '+nota(G(x[2]))).join(', '):'Sin orden de peso en las fuentes usadas');
 const sg=A.firma.split('|').map(x=>x.split(' ').map(G)),hit=[];
 for(let i=0;i<N.length;i++)for(const s of sg)if(s.every((g,k)=>N[i+k]&&N[i+k].f===N[i].f&&gr(N[i+k].s)===g)){hit.push(N[i].t);break}
 let hueco=0,hu=0;const marc=[N[0].t,...hit,N[N.length-1].t];for(let i=1;i<marc.length;i++)if(marc[i]-marc[i-1]>hueco){hueco=marc[i]-marc[i-1];hu=marc[i-1]}
 pon('firma','El raga se reconoce en todo momento',true,hueco<=240,`${hit.length} giros firma; la espera más larga es de ${min(hueco)}`);
 const on=N.map(n=>n.t),des=S.sams.map(s=>{let b=1e9,l=0,r=on.length-1;while(l<=r){const m=l+r>>1;b=Math.min(b,Math.abs(on[m]-s));on[m]<s?l=m+1:r=m-1}return b}),dmax=Math.max(0,...des);
 pon('sam','La melodía está escrita justo en el sam',true,dmax<=1/48000,S.sams.length?`${S.sams.length} llegadas`:'Esta forma no lleva tala');
 let tm='';const P=S.pulsos;for(let i=1;i<P.length;i++){const a=P[i-1],b=P[i];if(b.c===a.c&&b.m!==a.m+1)tm=min(b.t);if(b.c===a.c+1&&(a.m!==a.n-1||b.m!==0))tm=min(b.t);if(b.c===a.c&&Math.abs(b.t-a.t-a.T)>1e-6)tm=min(b.t)}
 const kh=[],golpes=S.perc.filter(d=>['dha','dhin','ge','kick','sub'].includes(d.b));for(const p of P){if(p.fin)continue;const K=Object.values(TALAS).find(k=>k.n===p.n);const veto=[...((K.seco||[]).includes(p.m)?['dha','dhin','ge']:[]),...(K.khali.includes(p.m)?['kick','sub']:[])];if(!veto.length)continue;if(golpes.some(d=>Math.abs(d.t-p.t)<1e-6&&veto.includes(d.b)))kh.push(min(p.t))}
 pon('tala','Ciclos completos y khali sin graves',true,!tm&&!kh.length,tm?'Ciclo roto en '+tm:kh.length?'Grave en khali '+kh[0]:P.length?`${new Set(P.map(p=>p.n+'/'+p.c+'/'+Math.floor(p.t/1e4))).size&&P.filter(p=>p.m===0&&!p.fin).length} ciclos`:'Esta forma no lleva tala');
 const igual=h=>{const v=h.rep.map(r=>N.filter(n=>n.r==='tihai'&&n.t>=r-1e-6&&n.t<=r+h.k*h.u+1e-6).map(n=>n.s+'@'+(n.t-r).toFixed(4)).join());return v[0]===v[1]&&v[1]===v[2]};
 const th=S.tihais.filter(h=>!igual(h)||Math.abs((h.rep[1]-h.rep[0])-(h.rep[2]-h.rep[1]))>1e-6||Math.abs(h.rep[2]+h.k*h.u-h.sam)>1e-6||N.filter(n=>n.r==='tihai'&&n.t>=h.rep[0]-1e-6&&n.t<=h.sam+1e-6).length!==3*(h.k+1));
 pon('tihai','Los tihais son tres veces iguales y resuelven',true,!th.length,S.tihais.length?`${S.tihais.length} tihais`:'Esta forma no lleva tihai');
 {const u=N[N.length-1];pon('dura','Dura lo que se pidió',true,S.dur===S.ses.min*60&&u.t+u.d<=S.dur,min(S.dur))}
 // avisos de escucha: umbrales nuestros, no de la tradición
 const fr=new Map();N.forEach(n=>{if(['mukhda','sam','tihai','mohra','laya'].includes(n.r))return;const f=fr.get(n.f)||{t:n.t,k:''};f.k+=n.s+' ';fr.set(n.f,f)});const F=[...fr.values()];
 let rep=0,peor=0,seg=1;for(let i=1;i<F.length;i++){seg=F[i].k===F[i-1].k?seg+1:1;rep=Math.max(rep,seg)}
 for(let a=0;a<S.dur;a+=60){const v=F.filter(f=>f.t>=a&&f.t<a+300);if(v.length<8)continue;const c={};v.forEach(f=>c[f.k]=(c[f.k]||0)+1);peor=Math.max(peor,Math.max(...Object.values(c))/v.length)}
 pon('repite','No suena a bucle',false,rep<3&&peor<=.25,`${new Set(F.map(f=>f.k)).size} frases distintas de ${F.length}; la más insistente ocupa ${Math.round(peor*100)} % de cinco minutos`);
 const bl=[],al=[];for(let a=0;a+120<=S.dur*.94;a+=120){const v=N.filter(n=>n.t>=a&&n.t<a+120),w=v.reduce((x,n)=>x+n.d,0);bl.push(v.length/2);al.push(v.reduce((x,n)=>x+n.s*n.d,0)/(w||1))}let pl=0;for(let i=2;i<bl.length;i++){const v=bl.slice(i-2,i+1),m=Math.max(...v),n=Math.min(...v);const h=al.slice(i-2,i+1);if(m&&(m-n)/m<.08&&Math.max(...h)-Math.min(...h)<1.5)pl++}
 const alt=[0,1,2,3].map(q=>Math.max(...N.filter(n=>n.t>=S.dur*q/4&&n.t<S.dur*(q+1)/4).map(n=>n.s)));
 pon('evoluciona','La música avanza',false,!pl,pl?`${pl} tramos de seis minutos sin cambio de densidad ni de registro`:`De ${Math.round(Math.min(...bl.slice(1)))} a ${Math.round(Math.max(...bl))} notas por minuto; techo por cuartos: ${alt.map(nota).join(', ')}`);
 return{ok:out.every(x=>x.ok||x.tipo==='aviso'),pruebas:out}}

/* Nāda · intérprete. Partitura -> gestos de un instrumento: curva de altura, presión, pulsaciones, aire y manos.
   La gramática (compositor) ya está decidida y auditada; aquí solo se pronuncia. Todo depende de la semilla y del instante de cada frase,
   de modo que recomponer tras un gesto no altera lo ya oído. */
const INSTR={bansuri:{nombre:'Bansuri',nota:'Flauta de bambú. Respira.',oct:2},sitar:{nombre:'Sitar',nota:'Cuerda pulsada con jivari.',oct:1},veena:{nombre:'Rudra veena',nota:'Cuerda grave del dhrupad. Cada nota se estira y tarda en apagarse.',oct:1},sarangi:{nombre:'Sarangi (en pruebas)',nota:'Arco; el que más se acerca a la voz.',oct:1},voz:{nombre:'Voz sintética (experimental)',nota:'Sin palabras. Es la menos creíble.',oct:1}};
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
const suave=z=>z*z*(3-2*z);
/* curva y presión de una frase entera; los tiempos son relativos a su inicio */
/* figuras de la mano derecha, en pulsos: da ra da ra; da diri da ra; dar-da ra... Una por frase: la mano no es un metrónomo */
const BOL=[[1,1,1,1],[1,.5,.5,1,1],[1.5,.5,1,1],[1,1,2],[1.5,1.5,1],[2,.5,.5,1],[1,.5,.5,1,.5,.5],[3,1]];
const LIGA=[[1,1,1,1],[1,1,1,0],[1,0,1,1],[1,0,1,0],[1,0,0,1]]; // en las carreras de veena un golpe puede llevar dos o tres notas
function pronuncia(F,R,ins,rnd,o={}){const bol=rnd.de(BOL);let bi=0,emp=0,gr=LIGA[0];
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
  let c=centsR(R,n.s)+(sitar?1.2:g===0||g===7?2.5:5)*gz();if(pr&&!rap&&g!==0&&g!==7)c+=pr.s<n.s?-3:3;
  // pronunciación medida en las voces NCERT: se toca la vecina de arriba y se cae en curva a la nota
  let ar=ve.baja[g];if(ar&&pr)ar=ar.filter(k=>ve.va(pr.s,n.s+k));if(ar&&!ar.length)ar=null;if(!rap&&!K.length&&!n.an&&!n.pul&&!n.gl&&ar&&d>.34&&!(n.r==='sam'||n.z&&n.r==='tihai')&&(!pr||pr.s<n.s)&&rnd()<(sitar?.4:o.libre?(pr&&!cortado?GK.roce:0):pr?.8:.5)*(R.meend<.5?.55:R.meend<.7?.75:1)){const k=de(ar);K.push(c+(centsR(R,n.s+k)-centsR(R,n.s))*hondo(n.s,k,rnd.r(.62,1)));roce=true}
  // entrada: en Jasraj y Joshi la voz sube a la primera nota desde 1 a 3 semitonos por debajo y tarda medio segundo en posarse. Solo desde notas que el raga lleva hasta ella
  if(!pr){const de0=!sitar&&!rap&&!K.length&&!n.pul&&(ve.entra[g]||[]);if(de0&&de0.length&&rnd()<(o.libre?GK.entra:GK.entraT)){let k0=rnd()<.75?Math.min(...de0):de(de0),km=0;const L2=(ve.entra[grado(n.s+k0)]||[]).filter(k=>k0+k>=-7);if(L2.length&&rnd()<(k0>-3?.8:.45)*(o.libre?1:.5)){const k1=k0;k0+=de(L2);if(!ve.va(n.s+k0,n.s))km=k1}
   const h=centsR(R,n.s)-centsR(R,n.s+k0),h0=h*hondo(n.s,k0,rnd.r(.8,1.03)),G=Math.min(pre+d*.7,rnd.r(.3,.6)*(.8+h/900));P.push([-pre,c-h0]);if(rnd()<.75)pon(-pre+rnd.r(.05,.14),c-h0-rnd.r(0,25));if(km){const y=centsR(R,n.s+km);llega(P[P.length-1][0]+.002,G*.35,y,'');pon(P[P.length-1][0]+.06,y)} // dos pasos: la voz se apoya en la nota de en medio, no la salta
   llega(P[P.length-1][0]+.002,G,c,'posa')}
   else{const eR=rap&&!sitar&&ve.entra[g]&&rnd()<.75?centsR(R,n.s)-centsR(R,n.s+de(ve.entra[g])):0,k=K.length?K[0]:sitar?c:c-(eR||(rap?20:rnd.r(15,45)));P.push([-pre,k])}}
  const ligado=n.gl&&!K.length;let tir=false;
  if(n.gk&&d>.07&&(rap||d<.62&&!fin&&!n.an&&!ligado&&!K.length)){ // taan: cada nota es un ciclo; la voz la toca y se quiebra hacia una vecina que el raga recorre, mientras el centro viaja
   const jit=rnd.r(-.05,.05)*d;llega(Math.max(x0-d*.22,P[P.length-1][0]+.002),d*.48,c,'');const w=(ve.sube[g]||[]).filter(k=>ve.va(n.s,n.s+k)&&ve.va(n.s+k,n.s)),W=(ve.baja[g]||[]).filter(k=>ve.va(n.s,n.s+k)&&ve.va(n.s+k,n.s)),
    pasa=k=>!sg||sg.s===n.s+k||ve.va(n.s+k,sg.s)||(sg.s-n.s)*k<0&&(d>.3||Math.abs(sg.s-n.s)<3),directo=k=>!sg||sg.s===n.s+k||ve.va(n.s+k,sg.s),a0=w.filter(directo),b0=W.filter(directo),a=a0.length?a0:w.filter(pasa),b=b0.length?b0:W.filter(pasa),baja=sg&&sg.s<n.s,k=vee||sitar||baja?(b.length?de(b):a.length?de(a):0):a.length&&(rnd()<.8||!b.length)?de(a):b.length?de(b):0; // al bajar, el quiebro va hacia arriba: si fuera hacia la nota siguiente, sería un escalón
   if(k&&!fin){const y=c+(centsR(R,n.s+k)-centsR(R,n.s))*hondo(n.s,k,Math.min(1.05,n.gk));if(directo(k))llega(x0+d*.3+jit,d*.4,y,'');else{llega(P[P.length-1][0]+.002,Math.max(.03,d*.19),y,'');llega(P[P.length-1][0]+.002,Math.max(.03,d*.18),c,'');pon(Math.min(x0+d*.76,P[P.length-1][0]+.03),c)}} // si la vecina no lleva a la nota siguiente, la voz vuelve antes a la suya y se apoya en ella; antes de un salto grande y en una nota muy breve no da tiempo: se dice recta
   else if(!fin)pon(x0+d*.6,c)}
  else{const D=Math.abs((K.length?K[0]:c)-cur()),hueco=pr?Math.min(pr.d,d):d;
  if(pr||K.length||!sitar){
   let G;if(rap)G=Math.min(sitar?.022:.055,hueco*.55);
   else if(ligado)G=Math.min((.34+.0011*D)*Math.exp(.25*gz()),pr?pr.d*.5+d*.45:d*.5);
   else if(sitar){tir=!!pr&&D<=(vee?520:420)&&(vee||n.br||fin||n.an)&&!n.pul&&rnd()<(vee?(n.s>pr.s?.42:.26):.42);G=tir?Math.min(vee?.17+.0003*D:.13+.0004*D,hueco*(vee?.75:.5)):.012}
   else G=Math.min((.13+.00052*D)*Math.exp(.35*gz())*(R.meend>1.2?1.35:R.meend<.7?.75:1)*(o.libre?GK.liga:GK.ligaT),hueco*(o.libre?GK.tope:GK.topeT));
   const reent=cortado&&!rap&&!(n.r==='sam'||n.z&&n.r==='tihai')&&n.r!=='tihai'&&(o.libre||d>.5&&rnd()<.5);cortado=false;if(reent&&pr.s>=n.s-2&&ve.entra[g]&&!K.length){const q=ve.entra[g].filter(k=>pr.s===n.s+k||ve.va(pr.s,n.s+k));if(q.length&&rnd()<.92){P.push([x(x0-.03),cur()]);P.push([x(x0-.015),centsR(R,n.s+de(q))])}}
   if(reent)G=Math.max(G,Math.min(d*.6,rnd.r(.26,.48)));
   const antes=reent?0:pr?((n.r==='sam'||n.z&&n.r==='tihai')||n.r==='tihai'?.85:sitar&&!ligado&&!tir?.1:.5):0,ini=x0-G*antes;
   if(pr&&(n.r==='sam'||n.z&&n.r==='tihai')&&P[P.length-1][0]>x0-.03){const y=centsR(R,pr.s),l0=x0-Math.min(.09,pr.d*.3),l1=x0-pr.d*.8;while(P.length>1&&(P[P.length-1][0]>l0||Math.abs(P[P.length-1][1]-y)>40&&P[P.length-1][0]>l1))P.pop();if(Math.abs(cur()-y)>40)llega(P[P.length-1][0]+.002,.05,y,'')} // al sam se llega a tiempo: el adorno de la nota anterior se quita entero, no se retrasa la cita
   const puntos=K.concat([c]);puntos.forEach((q,k)=>{const ult=k===puntos.length-1,Gk=k===0?(ult?G:Math.min(Math.max(G,o.libre&&!sitar?.13:.05),o.libre&&!sitar?.26:.15)):n.an?.3+.12*rnd():roce?Math.min(rnd.r(.28,.62)*(R.meend>1.2?1.25:1)*(o.libre?1.6:1),d*(o.libre?.75:.6)):Math.min(.09,d*.2),st=k===0?ini:P[P.length-1][0]+(n.an&&!ult?.08:.02+.04*rnd());
    llega(st,Gk,q,q<cur()?(roce&&ult?'cae':n.an||ligado||Gk>.14?'para':''):vee&&tir?'posa':'sube')});
   if(!rap&&!roce&&!sitar&&!n.an&&d>.5&&rnd()<(o.libre?GK.posada:.78)){const y=c+(pr&&pr.s>n.s?1:-1)*rnd.r(12,34),q=P[P.length-1];q[1]=y;llega(q[0]+.002,Math.min(rnd.r(.22,.55),d*.5),c,'cae')} // casi nunca se llega de golpe: queda corta y se asienta
  }else pon(.001,c)}
  let u=P[P.length-1][0];const libre=x0+d-u;
  // gamak: vaivén continuo entre la nota y su vecina, sin posarse. En Pandit Jasraj hay unos tres giros por segundo con tala y casi dos en el alap
  const gV=(ve.baja[g]||[]).filter(k=>ve.va(n.s,n.s+k)&&ve.va(n.s+k,n.s)),firme=o.libre&&(fin?d>1.4&&rnd()<GK.firme:d>.9&&rnd()<GK.posa);let gam=false;
  if(!rap&&!n.an&&!n.pul&&gV.length&&libre>.3&&!firme&&(n.gk||rnd()<(o.libre?GK.alap:GK.tala)*(vee?.25:sitar?.5:1)*((n.r==='sam'||n.z&&n.r==='tihai')?.4:1))){gam=true;const fz=n.gk||0;const gB=(ve.sube[g]||[]).filter(k=>ve.va(n.s,n.s+k)&&ve.va(n.s+k,n.s)),k=gB.length&&rnd()<GK.baja?de(gB):de(gV),h=centsR(R,n.s+k)-centsR(R,n.s),q1=fz?x0+d-Math.min(.5,d*.15):o.libre?Math.min(x0+d-.12,u+rnd.r(.3,.8)):u+Math.min(libre*(fin?.5:.8),rnd.r(.35,.8));let q=u+.01;
   const vuelve=!o.libre&&!fz&&libre>1.5&&!(n.r==='sam'||n.z&&n.r==='tihai')?q1+rnd.r(.18,.5):0;const qi=q,lv=vee?rnd.r(.12,.15):rnd.r(.085,.105);while(q<q1-.14){const z=(q-qi)/(q1-qi),l=fz?lv*rnd.r(.94,1.06)*(1.12-.2*z):vee?rnd.r(.13,.24):rnd.r(.075,.13),am=fz?fz*(.72+.4*Math.sin(Math.PI*Math.min(1,.15+z))):rnd.r(.5,1);llega(q,l,c+h*hondo(n.s,k,Math.min(1.06,am)),'');llega(P[P.length-1][0]+.002,l*(fz?rnd.r(.95,1.08):rnd.r(.85,1.3)),c+rnd.r(-10,10),'');q=P[P.length-1][0]+(!fz&&rnd()<.2?rnd.r(.03,.12):.002)}
   if(vuelve&&vuelve<x0+d-.6){pon(q,c);q=vuelve;const q2=Math.min(x0+d-.3,q+rnd.r(.35,.75));pon(q,c);while(q<q2-.14){const l=rnd.r(.075,.12);llega(q,l,c+h*hondo(n.s,k,rnd.r(.55,1)),'');llega(P[P.length-1][0]+.002,l*rnd.r(.9,1.2),c+rnd.r(-10,10),'');q=P[P.length-1][0]+.002}} // bajo el tala la nota larga vuelve a moverse
   if(q<x0+d)pon(q,c);u=P[P.length-1][0]}
  // toques dentro de la nota: breves, irregulares, y solo a notas desde las que el raga llega a esta. El último tramo de las largas queda quieto
  if(!rap&&!n.an&&!n.pul&&!firme&&!(gam&&!fin)&&libre>(o.libre?.55:.38)){const B=ve.sube[g]||[],V=(ve.baja[g]||[]).filter(k=>ve.va(n.s,n.s+k)),hasta=x0+d-(fin?Math.max(.4,libre*rnd.r(.14,.34)):o.libre?.25:.16);let q=u+rnd.r(.08,.5);const dens=(o.quieto?.7:o.libre?.9:GK.toque)*(vee?.2:sitar?.6:1)*((n.r==='sam'||n.z&&n.r==='tihai')?.6:1);
   while(q<hasta){if(rnd()<dens){const W=rnd()<(V.length&&B.length?(vee?.7:o.libre?GK.arribaA:.24):2)&&V.length?V:B; // en las voces medidas, la mitad de los toques van hacia arriba
    if(!W.length)break;const kW=de(W),h=centsR(R,n.s+kW)-centsR(R,n.s),y=c+h*hondo(n.s,kW,rnd.r(.35,1)),l=rnd.r(.07,.15);pon(q,c);llega(q,l,y,'');if(rnd()<.35)pon(P[P.length-1][0]+.03,y);llega(P[P.length-1][0]+.002,l*rnd.r(1.2,2.8),c,'para');q=P[P.length-1][0]}q+=(rnd()<(o.libre?.5:.35)?rnd.r(.03,.1):o.libre?rnd.r(.6,1.5):rnd.r(.08,.34))}u=P[P.length-1][0]}
  if(n.an&&libre>.9){ // andolan: dos a cuatro ondas lentas y desiguales, que se apagan; al final un leve ascenso de despedida (Van der Meer y Rao)
   const am=Math.min(46,Math.max(24,.4*Math.abs((K.length?K[0]:c+100)-c))),w=Math.min(4,Math.floor((libre-.3)/.62));u+=.1;for(let k=0;k<w;k++){const pe=rnd.r(.52,.8),y=am*(1-.2*k)*rnd.r(.8,1.15);for(let j=1;j<=6;j++)pon(u+pe*j/6,c+y*(.5-.5*Math.cos(2*Math.PI*j/6))-3);u+=pe;if(u>x0+d-.5)break}if(sg&&x0+d-u>.35){pon(x0+d-.3,c);pon(x0+d-.14,c+18)}}
  else if((flauta||arco)&&(fin?x0+d-u>.9:o.libre&&x0+d-u>1.2)&&rnd()<GK.onda){ // vibrato tardío e irregular; la mayoría de las notas largas se quedan quietas
   let q=u+(x0+d-u)*rnd.r(.25,.5),fz=rnd()*6.28,hz=rnd.r(4.6,6.1),am=rnd.r(9,24);const q0=q,q1=x0+d-.25;pon(q,c);while(q<q1){q+=.028;fz+=2*Math.PI*hz*.028*(1+.12*gz());pon(q,c+am*Math.min(1,(q-q0)/.9)*Math.sin(fz))}}
  if(fin)pon(Math.max(P[P.length-1][0]+.01,d+x0),c-(flauta&&rnd()<.6?rnd.r(4,16):0));
  // presión
  const z=N>1?i/(N-1):1,peso=(R.alpaG.includes(g)&&!fin?.72:R.vadiG.includes(g)?1:.88)*(d<.35&&!rap?.84:1),arch=(1-GK.arco+GK.arco*Math.sin(Math.PI*(.36+z*.56)))*ola,empuje=!flauta&&ins!=='voz'?1:10**(DBO*Math.max(-9,Math.min(14,n.s-5))/240),v=n.v*peso*arch*empuje,ax=(t,y)=>A.push([Math.max(t,A.length?A[A.length-1][0]+.002:-pre),y]);
  if(!sitar){if(!i){ax(-pre,flauta?.0:v*.15);if(pre>.12)ax(-pre+.05,v*rnd.r(.85,1.05))}else ax(x0,v*(rap?.8:flauta?rnd.r(.62,.85):.88));ax(x0+Math.min(d*.3,i?.07:flauta?.11:.16),v*(d>1.4?.82:1));if(n.gk&&!fin&&d<.62)ax(x0+d*.72,v*rnd.r(.5,.68));
   if(d>1.4&&o.libre&&!n.an&&rnd()<GK.suelta){const f=rnd.r(.75,1);A[A.length-1][1]=v*1.18;ax(x0+Math.min(d*.3,1.1),v*.86);ax(x0+Math.min(d*.55,2.6),v*.64*f);ax(x0+d*.8,v*.5*f)} // ataca y suelta: la fuerza cae mientras se gasta el aire
   else if(d>1.4){ax(x0+d*rnd.r(.28,.48),v*1.05);ax(x0+d*.72,v*(fin?.78:.9))}
   if(!o.libre&&!rap&&!n.an&&d>.85&&rnd()<.75){const q=x0+d*rnd.r(.42,.6),h=rnd.r(.1,.2);if(d>1.4)A.splice(-2);ax(q,v*.9);ax(q+.035,v*.1);ax(q+.035+h,v*.1);ax(q+.07+h,v*rnd.r(.8,1));
    // la sílaba repetida vuelve a entrar desde una nota de abajo que el raga recorre
    const en=(ve.entra[g]||[]).filter(k=>ve.va(n.s+k,n.s));if(en.length&&!sitar&&rnd()<GK.silaba){const q0=q+.04,q1=q+.05+h,q2=Math.min(q1+rnd.r(.14,.3),x0+d-.1),val=z=>{let i=P.findIndex(w=>w[0]>=z);if(i<0)return P[P.length-1][1];if(!i)return P[0][1];const A0=P[i-1],B0=P[i];return A0[1]+(B0[1]-A0[1])*(z-A0[0])/(B0[0]-A0[0]||1)},kE=de(en),y0=c-(c-centsR(R,n.s+kE))*hondo(n.s,kE,rnd.r(.7,1)),y2=val(q2),a0=val(q0);
     if(q2>q1+.08){const antes=P.filter(w=>w[0]<q0),desp=P.filter(w=>w[0]>q2);P.length=0;P.push(...antes,[q0,a0],[q1-.01,y0],[q1,y0]);for(let j=1;j<=6;j++){const u1=j/6;P.push([q1+(q2-q1)*u1,y0+(y2-y0)*(1-(1-u1)**2.2)])}P.push(...desp)}}} // con tala, las notas largas se rearticulan como sílabas
   if(fin){const s=Math.min(d*.45,rnd.r(.22,.6));ax(x0+d-s,Math.min(v*(d>1.4?.55:.8),A[A.length-1][1]));ax(x0+d,0)}else if(!rap&&!n.gl&&!sg.gl&&!n.an&&d>.3&&rnd()<(o.libre?GK.corteP:.92)){const s=Math.min(o.libre?rnd.r(.08,GK.corte):rnd.r(.13,.27),d*.45);ax(x0+d-s-.035,v*.85);ax(x0+d-s*.7,v*.1);ax(x0+d-.012,v*.1);cortado=true} // corte breve de lengua o de sílaba; menos en el alap
   else ax(x0+d-Math.min(.03,d*.2),v*.86)}
  else{if(rap&&vee&&i%4===0)gr=rnd.de(LIGA);const golpe=rap&&vee?gr[i%4]||!i:!(pr&&(ligado||tir))||n.pu>0&&rnd()<.75,f=v*(rap?(vee?(i%4?.9:1.04):i%2?.78:1):n.pul?1:.95);if(golpe)pl.push([x0,f*(n.pu?1.28:1)*rnd.r(.86,1.04),rap?vee||!(i%2):rnd()<.7]);
   // jor y jhala: la mano derecha vuelve a pulsar en cada pulso, y el dedo apaga la cuerda un instante antes
   if(n.pu){const es=n.pu<.21?2:1;let q=x0;for(;;){const g=bol[bi++%bol.length]*es,l=g*n.pu;q+=l;const z=q+.02*gz();if(z>x0+d-.1)break;emp=emp*.7+.3*gz();pl.push([z,v*1.12*(g<es?.74:g>es?1.12:.97)*Math.exp(.35*emp)*rnd.r(.93,1.07),g>=es]);if(rnd()<(n.gk?.45:vee?.7:.55))mu.push([z,l*rnd.r(.25,vee?.5:.42)])}if(golpe&&pr&&rnd()<.6)mu.push([x0,Math.min(.07,pr.d*.3)])}
   else if(!n.pul&&d>(vee?2.4:2.1)&&!n.gk){let q=x0+(vee?rnd.r(1.5,2.4):rnd.r(1.3,2.1));const lim=x0+d-(fin?.9:.5);let k=vee?.6:.78;while(q<lim){pl.push([q,v*k*rnd.r(.85,1.05),true]);q+=rnd.r(1.2,2.3);k*=.86}}}
  volumen=Math.max(volumen,v)}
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
 G.forEach((F0,i)=>{const rnd=azar('i'+sem+F0[0].t.toFixed(3)+F0[0].s),id=parte(F0[0].t),F=ins==='veena'&&(id==='jor'||id==='chautal')?respira(F0,rnd,id==='jor'?.3:.2):F0,tala=['vilambit','bada','madhya','drut','chautal'].includes(id),suelto=!tala&&!['jor','jhala','pulso'].includes(id);
  const hu=i?F[0].t-(I.notas[i-1].t+I.notas[i-1].d):2,pre=sitar||F[0].rap||F[0].pul?0:Math.max(0,Math.min(suelto?.42:.2,hu*.45)),q=pronuncia(F,R,ins,rnd,{quieto:id==='alap'&&F[0].t<240,libre:suelto,pre}),des=(suelto?0:der(F[0].t)*.6+.005*(rnd()+rnd()-1)),t=Math.max(0,F[0].t+des-pre),sig=G[i+1]?G[i+1][0].t:S.dur-6,gap=sig-(F[0].t+q.total-pre);
  const nt={t,f:F[0].f,p:q.p,a:q.a,pl:q.pl,v:F[0].v,d:q.total,at:F[0].rap?.018:ins==='bansuri'?.055:.075,z:F[F.length-1].s};
  if(sitar){nt.d=q.total+Math.max(0,Math.min(gap-.02,7));nt.a=[[0,1]];let um=0;for(const[m,l]of q.mu){const a=Math.max(um+.03,m-l);if(m-a<.02||m>nt.d-.02)continue;nt.a.push([a-.004,1],[a,-1],[m-.003,-1],[m-.001,1]);um=m}nt.a.push([nt.d,1]);const u=q.p[q.p.length-1];nt.p.push([Math.max(nt.d,u[0]+.02),u[1]])}
  I.notas.push(nt);
  if(ins==='bansuri'||ins==='voz'){if(gap>.75&&G[i+1]&&i+1<G.length){}const g0=i?F[0].t-(G[i-1][0].t+(I.notas[i-1].d)):3;if(g0>.6){const l=Math.min(.62,g0*.45);I.aire.push({t:Math.max(0,t-l-.03),d:l,v:rnd.r(.5,1)})}for(const[a,l]of q.aire)I.aire.push({t:t+a,d:l,v:.9})}
  if(sitar&&suelto&&gap>1.3&&rnd()<.62){const k=F[0].t+q.total+rnd.r(.12,.4);I.perc.push({t:k,b:'chik',v:rnd.r(.15,.26)});if(gap>2.2&&rnd()<.6)I.perc.push({t:k+rnd.r(.32,.5),b:'chik',v:rnd.r(.12,.2)})}
  // sangat: el sarangi sigue a la voz con retraso y sostiene el final de la frase en el hueco
  if(ins==='voz'&&!F[0].rap){const re=rnd.r(.18,.36),ex=Math.max(0,Math.min(1.8,gap-re-.25)),e=q.p[q.p.length-1],fr={t:t+re,f:F[0].f,d:q.total+ex,at:.12,v:.5,p:q.p.filter((_,k)=>k%2===0||k===q.p.length-1).map(([a,c])=>[a,c]),a:q.a.map(([a,y])=>[a,y*.62])};
   fr.a[fr.a.length-1][1]=.34;fr.a.push([Math.max(q.total+ex,q.total+.02),0]);fr.p.push([Math.max(q.total+ex,e[0]+.02),e[1]]);const an=I.sombra[I.sombra.length-1];if(an&&an.t+an.d>fr.t)an.d=Math.max(.05,fr.t-an.t-.01);I.sombra.push(fr)}});
 const rp=azar('m'+sem);S.perc.forEach(e=>{const libre=e.b==='chik'||e.b==='latido';I.perc.push({...e,t:Math.max(0,e.t+(libre?.6:-.4)*der(e.t)+.0045*(rp()+rp()-1))})});
 // swarmandal: las notas del raga en orden, como quien pasa la mano por el arpa. Solo en khayal, donde lo toca quien canta
 if(S.ses.forma==='khayal'){const n=swNotas(R).length,ras=(t,v,ba)=>{const r=azar('w'+sem+t.toFixed(2));let q=t;for(let i=0;i<n;i++){I.perc.push({t:q,b:'sw',v:v*r.r(.75,1.05),k:ba?n-1-i:i});q+=mez(.105,.06,i/n)*r.r(.85,1.2)}};
  ras(3.2,.6,false);S.partes.forEach((p,i)=>{if(i&&p.id!=='silencio'&&p.id!=='tanpura')ras(p.t+.3,.34,i%2)});S.caps.forEach((c,i)=>{if(['alap','bada','regreso'].includes(c.parte)&&i%2)ras(c.t+.2,.3,i%4===1)})}
 if(sitar)manoDerecha(S,I,sem);I.perc.sort((a,b)=>a.t-b.t);I.aire.sort((a,b)=>a.t-b.t);I.notas.sort((a,b)=>a.t-b.t);return I}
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

/* De raga e instrumento a afinación del sintetizador. */
function ajustes(raga,ins){const R=RAGAS[raga],q=g=>Math.pow(2,R.af[g]/1200),K=INSTR[ins];
 // cuerdas simpáticas: más fuertes las notas de reposo, casi mudas las débiles
 const taraf=[];for(const o of ins==='sarangi'?[1,2,4]:[1,2])for(const g of R.grados)taraf.push({r:q(g)*o,g:(R.alpaG.includes(g)?.12:R.nyasG.includes(g)?.8:.35)*(raga==='Marwa'&&g===0?.3:1)/Math.sqrt(o)});
 const arm=[];for(let n=2;n<=16;n++){const g=Math.round(12*Math.log2(n))%12;if([7,11,13,14].includes(n))continue;if(R.grados.includes(g)&&!R.alpaG.includes(g))arm.push(n)}
 return{sa:R.sa*(ins==='veena'?.8:1),tan:q(R.tan),taraf,arm,inst:ins,oct:K.oct,gan:{bansuri:.95,sitar:3.3,veena:2.9,sarangi:1.9,voz:9}[ins],sim:{bansuri:.12,sitar:1,veena:.1,sarangi:1.1,voz:.25}[ins],sombra:ins==='voz'?'sarangi':null,sw:swNotas(R).map(s=>Math.pow(2,centsR(R,s)/1200))}}
/* MIDI: una nota sostenida por frase y toda la melodía en el pitch bend, rango ±24, como en tu Kit MIDI. */
function midi(S){const R=RAGAS[S.ses.raga],PP=480,tk=t=>Math.round(t*PP*2),ev=[];const v=n=>{const b=[n&127];while(n>>=7)b.unshift(n&127|128);return b};
 const tx=(t,ty,s)=>{const b=[...new TextEncoder().encode(s)];ev.push([tk(t),0,[255,ty,...v(b.length),...b]])};
 for(const p of S.partes)tx(p.t,6,p.nombre);
 const fr=new Map();S.I.notas.forEach(n=>fr.set(n.f,[n]));
 const bend=c=>{const x=Math.max(0,Math.min(16383,Math.round(8192+c/2400*8192)));return[224,x&127,x>>7]};
 for(const [c,d]of[[101,0],[100,0],[6,24],[38,0]])ev.push([0,ev.length,[176,c,d]]);
 for(const f of fr.values()){const a=f[0],z=f[f.length-1];let u=null;for(const n of f){let pt=-1;for(let i=0;i<n.p.length;i++){const[p,c]=n.p[i],nx=n.p[i+1];if(p>n.d)break;const paso=nx?Math.max(1,Math.ceil((nx[0]-p)/.02)):1;for(let j=0;j<paso;j++){const x=nx?j/paso:0,b=bend(c+(nx?nx[1]-c:0)*x),k=b.join();if(k!==u){ev.push([tk(n.t+p+(nx?(nx[0]-p)*x:0)),2,b]);u=k}}}}
  ev.push([tk(a.t),3,[144,60,Math.round(a.v*110)]]);ev.push([tk(z.t+z.p[z.p.length-1][0])-2,1,[128,60,0]])}
 ev.sort((a,b)=>a[0]-b[0]||a[1]-b[1]);const d=[0,255,81,3,7,161,32];let l=0;for(const[t,,b]of ev){d.push(...v(Math.max(0,t-l)),...b);l=Math.max(l,t)}d.push(0,255,47,0);
 const u32=n=>[n>>>24,n>>16&255,n>>8&255,n&255];return new Uint8Array([77,84,104,100,0,0,0,6,0,0,0,1,PP>>8,PP&255,77,84,114,107,...u32(d.length),...d])}

return{RAGAS,componer,interpretar,auditar,ajustes,midi}})();
