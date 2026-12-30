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
const AFIN={Bhairav:{r:96,d:801},Marwa:{r:102,G:391,m:593,D:890,N:1100},Malkauns:{g:313,M:496,d:801,n:1006},Deshkar:{G:396},Todi:{r:100,g:302,m:607,d:800,N:1107}};
/* Centro común de cada nota en 88 vídeos de canto (8 intérpretes, notas quietas de 0,2 s o más, referidas a su propio Sa y Pa). Predice a un intérprete no visto con 5,8 cents de error;
   la proporción justa, con 11,6. Sa, Re, Ma y Pa se quedan como estaban: difieren menos que el margen (unos 5 cents) y afinan la tanpura. */
const CEN=[0,96,203.9,302,395,498,605,702,800,899,999,1104];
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
for(const [k,r] of Object.entries(RAGAS)){r.nombre=k;r.af=CEN.slice();for(const q in AFIN[k]||{})r.af[LT[q]]=AFIN[k][q];const L=x=>x?x.split(' ').map(c=>LT[c]):[];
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
