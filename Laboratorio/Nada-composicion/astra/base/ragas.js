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
   Origen: Bhairav d 809, medido por Van der Meer y Rao; r 96 y g/d/n de Malkauns, medidos por nosotros en las
   grabaciones NCERT de la carpeta Audios (una sola voz por raga). Marwa ya no lleva valores propios: salían de una grabación de Puriya. Ga de Deshkar, unos 10 cents
   sobre Bhoopali: Gupta y Rao, NCC 2015. Todi: medido en una grabación de rudra veena; coincide con Kaufmann (re, ga y dha algo bajos, Ma tivra muy alto). Lo que no figura aquí queda en proporción justa. */
const AFIN={Bhairav:{r:96,d:801},Malkauns:{g:313,M:496,d:801,n:1006},Deshkar:{G:396},Todi:{r:100,g:302,m:607,d:800,N:1107}};
/* Centro común de cada nota en 88 vídeos de canto (8 intérpretes, notas quietas de 0,2 s o más, referidas a su propio Sa y Pa). Predice a un intérprete no visto con 5,8 cents de error;
   la proporción justa, con 11,6; el temperamento igual, con 6,2. Sa, Re, Ma y Pa se quedan como estaban: difieren menos que el margen (unos 5 cents) y afinan la tanpura. */
const CEN=[0,96,203.9,302,395,498,605,702,800,899,999,1104];
const _s=(a)=>a.trim().split(/\s*\|\s*/);
const RAGAS={
 Bhairav:{hora:[4,7],cuando:'al amanecer',animo:'grave, recogido',bg:'#93331f',deep:'#4f1a12',sa:138.6,tan:7,tanN:'Pa',meend:1,
  notas:'S r G M P d N',nyas:'S r M P d',alpa:'',vadi:'d r',
  metas:'S | .d | S | r | M | P | d | S^ | r^ | P',vuelta:'d | P | M | r | S',
  pak:'G M P G M (G)~r, S | S, (G)~r (G)~r S | G M (N)~d, ~d, P | (.N)~.d .N S | P G M P G M (G)~r, S | S^ N S^ (N)~d, ~d, P | G M (n)~d, (n)~d, P | S G, M (G)~r, S | P M G, M (G)~r, S',
  cel:'S .N S | S (.N)~.d | (.N)~.d .N S | (.N)~.d .P | .P (.N)~.d | .M .P (.N)~.d | .N S | (G)~r S | S (G)~r S | .N S G M | G M (G)~r | G M (G)~r S | M (G)~r S | M P | P G M | P M G M (G)~r | P (N)~d | (N)~d P | G M (N)~d | M P (N)~d | G M (n)~d P | P (N)~d P | d P M P | P d N S^ | (N)~d N S^ | N S^ | S^ N S^ | S^ N (N)~d | S^ (N)~d P | N (N)~d P | S^ (G^)~r^ S^ | (G^)~r^ S^ | S^ G^ M^ | G^ M^ (G^)~r^ | G^ M^ (G^)~r^ S^ | S^ N d P | G, M P | M P G, M | G, M P G, M | P M G, M | M G, M | S r G, M | S G, M | P G, M | G, M (G)~r S | P G, M (G)~r',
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
  notas:'S r G m D N',nyas:'r D S',alpa:'',vadi:'r D',
  metas:'.D | r | .D | r | D | r | D | r^ | D | r',vuelta:'D | r | .D | r | S',
  pak:'.D .N r G r, .N .D | .m .D .N r, S | D, m G r G m D | D m G r | D N r^ N D | .N .D .N r',
  cel:'.D .N r | .N r | r .N .D | .N .D | .m .D .N r | .D .m .D | .N .D .m .D | .m .D | .D .N r G r | r G r | r G m D | r G m G r | G r | m G r | G m D | r G m D m G r | D m G r | D m D | m D | G m G r | m D m G r | D N D | m D N D | N D | N D m G r | D N D m D | D N r^ | m D N r^ | r^ N D | N r^ | r^ N D m D | r^ G^ r^ | N r^ G^ r^ | r^ G^ m^ G^ r^ | D S^ r^ | r^ N D m G r | r .N .D .N r | r S .N .D | S .N .D | .N S .N | S .N r | D N S^ | S^ N D | S^ N r^ | r^ S^ N D',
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
 Kamod:{hora:[19,21],cuando:'a primera hora de la noche',animo:'galante, juguetón',bg:'#1f5a57',deep:'#0e2d30',sa:146.8,tan:7,tanN:'Pa',meend:1,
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
  aud:{prohibe:'',peso:'M>n M>d',firma:'M g S|n d M|d n S|M d M',kan:'',fin:{}}},
 /* --- doce ragas añadidos el 25-12-2026: esqueleto de fuentes publicadas, contrastado con las medidas; giros escritos a mano --- */
 // https://en.wikipedia.org/wiki/Durga_(raga) — Pa no reposa al bajar; la vadi publicada es Ma (medido: Ma es, en promedio, la que menos pesa y la que menos cierra frase; aquí se alarga sin exigirle dominio)
 Durga:{real:'Durga',hora:[21,24],cuando:'entrada la noche',animo:'abierto, sencillo',bg:'#2f6b52',deep:'#123026',sa:146.8,tan:5,tanN:'Ma',meend:1,
  notas:'S R M P D',nyas:'S R M P D',fin:{P:'sube'},alpa:'',vadi:'M S',
  metas:'S | .D | S | R | M | P | D | S^ | R^ | D',vuelta:'D | M | R | S',
  pak:'S R .D S | R M P D, M R | S R M P D, M R .D S | M P D M, R .D S | S^ D M, P D M R, S | D S^ R^, D S^ | S, .D .P .D S | S R M R .D S',
  cel:'S .D S | .D S | S .D | S R | .D S R | S R .D S | R .D S | .P .D S | S .D .P .D | .P .D | .D .P .D S | S .D .M .P .D | .M .P .D S | S R M R | S R P | S R M | S R M P | R M P | R P | R P M P | R M | M R | M R S | M R .D S | M R P | M R M | M P | M P D | R M P D | P D | P D M | D M | D M R | D M P D | M P D M | M P D M R | P D M R | P D M R S | D P D | D M P | P M P | P M R | P M P D | P D S^ | M P D S^ | D S^ | D S^ D | S^ D | S^ D M | S^ D M R | S^ D P D | S^ D S^ | S^ R^ S^ | S^ R^ | D S^ R^ | R^ D S^ | R^ S^ | R^ S^ D | R^ S^ D M | S^ R^ M^ R^ | R^ M^ R^ S^ | M^ R^ S^ | R^ M^ R^',
  mukhda:'R M P D M R S | S R P M P D | M P D M R',antara:'M P D S^ | R M P D S^',tihai:'R M P D | D M R S | M P D S^',
  aud:{prohibe:'',peso:'S>M',firma:'P D M|M R D|M P D|D M R|R P M|S R P|R M P|R D S',kan:'',fin:{P:'sube'}}},
 // https://www.parrikar.org/hindustani/kanada/ y https://tanarang.com/raag-darbari-kanada/ — ga y dha oscilan y nunca se bajan rectas: g M R y d n P. Vadi Re, samvadi Pa
 Darbari:{real:'Darbari kanada',hora:[0,3],cuando:'pasada la medianoche',animo:'grave, de pasos lentos',bg:'#2b2f55',deep:'#101226',sa:130.8,tan:7,tanN:'Pa',meend:1.4,
  notas:'S R g M P d n',nyas:'S R P',alpa:'',vadi:'R P',
  metas:'S | .P | S | R | P | R | S^ | R^ | P',vuelta:'P | R | S',
  pak:'S R, (M)~g, M R, S | .n S R, S | (.n)~.d .n S, R S | S (.n)~.d, .n .P, .n S | .M .P (.n)~.d, .n S | M P (n)~d, n P, (M)~g M R S | S^ (n)~d, n P, (M)~g, M R | R M P, (M)~g, M R S | R^ (M^)~g^, M^ R^ S^',
  cel:'S .n S | .n S | .n S R | S R S | R S | S R | (.n)~.d .n S | (.n)~.d .n R S | S (.n)~.d .n S | S (.n)~.d .n .P | (.n)~.d .n .P | .P (.n)~.d .n S | .P (.n)~.d .n .P | .M .P (.n)~.d .n S | .n .P .M .P | .M .P .n .P | .P .M .P | .P .n S | R .n S | R S .n .P | .n R S | R (M)~g M R | R (M)~g M R S | (M)~g M R S | (M)~g M R | S R (M)~g M R | M R S | M R | .n S R (M)~g | R M P | S R M P | M P | R M P (M)~g M R | P (M)~g M R | P (M)~g M R S | M P (M)~g M R | M P (n)~d n P | (n)~d n P | P (n)~d n P | P M P | M P n P | n P | n P M P | n P (M)~g M R | P n P | M P (n)~d n S^ | (n)~d n S^ | P (n)~d n S^ | S^ (n)~d n P | S^ n S^ | n S^ | n S^ R^ | S^ R^ S^ | S^ R^ | R^ S^ | R^ S^ (n)~d n P | S^ (n)~d n S^ | S^ n P | S^ n P M P | n R^ S^ | (n)~d n R^ S^ | R^ (M^)~g^ M^ R^ | R^ (M^)~g^ M^ R^ S^ | (M^)~g^ M^ R^ S^ | S^ R^ (M^)~g^ | M^ R^ S^',
  mukhda:'M P (M)~g M R S | (n)~d n P (M)~g M R S | .n S R (M)~g M R',antara:'M P (n)~d n S^ | P (n)~d n S^',tihai:'g M R S | M P d n S^ | .d .n R S',
  aud:{prohibe:'g\\R g\\S d\\P d\\M M\\g',peso:'R>M S>d P>M',firma:'g M R|d n P|d n S|n S R|P g M|M P d',kan:'',fin:{}}},
 // https://www.parrikar.org/hindustani/kedar/ y https://tanarang.com/raag-kedar/ — salto S M, Ga escondida entre Ma y Pa, desliz D-M, Ma tivra solo junto a Pa; vadi Ma, samvadi Sa. `G M R S` queda fuera: Bhatkhande y Darbar lo admiten, Parrikar lo ve en retroceso
 Kedar:{real:'Kedar',hora:[18,21],cuando:'al anochecer',animo:'sereno, de saltos amplios',bg:'#2d6478',deep:'#112a33',sa:138.6,tan:7,tanN:'Pa',meend:1.2,
  notas:'S R G M m P D N',nyas:'S M P',alpa:'G R N',vadi:'M S',
  metas:'S | .P | S | M | P | M | S^ | P | S^',vuelta:'P | M | S',
  pak:'S M, G P, m P D P, M | S R S, M | S .D .P, .P S | S M, M R S | M G P, D-M, M R S | m P D P M, S R S | P S^, D P M | S^ N D P, m P D P, M | S^ M^ R^ S^, D P',
  cel:'S M | S R S | R S | .N S | S .N S | S .N .D .P | S .D .P | .D .P | .P S | .P .D .P | .P .D .P S | .m .P .D .P | .P .D .P .M | .M .P S | .M .P | .M .G .P | .P .N S | S M G P | S M P | S M R S | S R S M | M G P | M P | M P M | M G P D P | M G P M | P M | P D P M | D P M | D-M | P D-M | m P D P | P m P D P | m P D-M | M P m P | M P D P M | P m P | m P | P m P M | M R S | M S R S | P M R S | D P M R S | P D P M R S | D P | P D P | D P m P | m P S^ | M P S^ | P S^ | m P D N S^ | m P D S^ | P D S^ | P D N S^ | N S^ | S^ N S^ | S^ N D P | S^ D P | N D P | S^ N D P M | S^ D P M | S^ D-M | S^ N D P m P | S^ R^ S^ | P S^ R^ S^ | S^ M^ | S^ M^ R^ S^ | M^ R^ S^ | R^ S^ | R^ S^ D P | S^ M^ G^ P^ | P^ M^ R^ S^',
  mukhda:'S M G P m P D P M | m P D P M R S | M G P D P M',antara:'m P D N S^ | P D P S^',tihai:'S M G P | D P M R S | m P D S^',
  aud:{prohibe:'R/G G\\R M/m m\\G m\\R G/m R/P',peso:'M>G M>R P>N',firma:'S M G P|D P M|m P D P|M G P|M R S|S M P|P D M',kan:'',fin:{},junto:['m','P']}},
 // https://tanarang.com/raag-hansdhwani/ y https://ragajunglism.org/ragas/hansadhwani/ — vadi: Tanarang Sa/Pa, AUTRIM Re, otra ficha Ga. Se toma S R porque AUTRIM y ragajunglism destacan Re (medido, un solo intérprete sin la reserva: Re es el reposo más frecuente, 37 %)
 Hansadhwani:{real:'Hansadhvani',hora:[18,24],cuando:'por la noche',animo:'luminoso, ligero',bg:'#a8842c',deep:'#453610',sa:146.8,tan:7,tanN:'Pa',meend:.9,
  notas:'S R G P N',nyas:'S R G P N',alpa:'',vadi:'S R',
  metas:'S | .N | S | R | G | P | R | N | S^ | R^ | G',vuelta:'N | G | R | S',
  pak:'.N R G P G R, S | G P N P G, R | R G P N S^, N P G R | N P G R, .N R S | S^ N P, G P G R, S | P N S^, R^ N S^ | .N R G R, S | S .N .P, .N R S | S R G R, .N S',
  cel:'S .N S | .N S | .N R S | S .N R | .N R | S .N | R S .N | R .N | S .N .P | .P .N S | .P .N R | .N .P | .P .N | .N .P .N S | .N .P .N R | S R | S R G | S R G R | R G | R G R S | G R S | G R | G R .N S | R .N S | R S | .N R G | R G P | G P | G P G | G P G R | R G P G R | P G R | P G R S | P G | G P N | P N | P N P | G P N P | N P | N P G | N P G R | N P G R S | P N P G R | P N S^ | G P N S^ | N S^ | S^ N | S^ N P | S^ N P G | S^ N P G R | S^ N S^ | N S^ N | N R^ S^ | P N R^ S^ | S^ N R^ | N R^ | P N R^ | R^ N P | R^ N P G R | R^ N S^ | S^ R^ S^ | S^ R^ | S^ R^ G^ R^ | R^ G^ R^ S^ | R^ S^ | G^ R^ S^ | G^ R^ N | R^ G^ | N R^ G^ R^ | R^ G^ P^ G^ R^',
  mukhda:'.N R G P G R S | G P N P G R | R G P G R',antara:'G P N S^ | P N R^ S^',tihai:'G P G R S | N P G R | G P N S^',
  aud:{prohibe:'',peso:'R>P',firma:'N P G|P G R|P N S|G P N|R G P|N R G|N R S',kan:'',fin:{}}},
 // https://en.wikipedia.org/wiki/Hindol — vadi Dha, samvadi Ga; Ni muy débil y solo al bajar (medido: Ni 1,3 %; al subir, los dos intérpretes no reservados la sobrepasan 56 veces y nunca pasan por ella posándose). La hora difiere según la fuente
 Hindol:{real:'Hindol',hora:[5,8],cuando:'al empezar el día',animo:'vigoroso, de grandes saltos',bg:'#b0572f',deep:'#4a2110',sa:138.6,tan:9,tanN:'Dha',meend:.7,
  notas:'S G m D N',nyas:'S G D',alpa:'N',vadi:'D G',
  metas:'S | .D | S | G | D | G | S^ | D | G^ | S^',vuelta:'D | G | D | S',
  pak:'S G m D, m G, S | G m D S^, D m G | S^ N D, m G, S | .D S G, m G S | D m G m D, S^ | S^ G^ S^, N D, m D S^ | S .D .m .D, S | S G S, .D S',
  cel:'S .D S | .D S | S .D | .m .D S | .D .m .D | .D .m .D S | S .N .D | S .D .m .D | S G S | G S | S G | .D S G | S G m G | G m G | G m G S | m G S | m G | G m D | S G m D | m D | m G m D | D m G | D m D | D m G S | D m G m D | m D m G | m G m G | m D S^ | G m D S^ | D S^ | D S^ D | S^ D | S^ D m G | S^ D m D | S^ N D | S^ N D m G | S^ N D m D | D m D S^ | S^ D S^ | S^ G^ S^ | S^ G^ | D S^ G^ | G^ S^ | G^ S^ D | G^ m^ G^ S^ | G^ m^ G^ | m^ G^ S^ | S^ G^ m^ G^',
  mukhda:'S G m D m G | G m D S^ N D | D m G m G S',antara:'G m D S^ | m D S^',tihai:'G m D S^ | D m G S | S G m D',
  aud:{prohibe:'m/N',peso:'S>N G>N D>N',firma:'G m D|D m G|m D S|N D m|m G S',kan:'',fin:{}}},
 // https://artiumacademy.com/music-theory/hindustani-classical/ragas/gurjari-todi y https://tanarang.com/raag-todi/ — Todi sin Pa; vadi Dha komal, samvadi Re (otras: Ga)
 Gujari:{real:'Gujari todi',hora:[9,12],cuando:'a media mañana',animo:'intenso, sin el descanso de Pa',bg:'#5f5a2a',deep:'#28260f',sa:138.6,tan:9,tanN:'Dha',meend:1.2,
  notas:'S r g m d N',nyas:'S r g d',alpa:'',vadi:'d r',
  metas:'S | .d | S | r | g | d | S^ | r^ | g^ | d',vuelta:'d | g | r | S',
  pak:'S r g, r g r S | .d .N S r, g r S | g m d, N d, m g r, S | m d N S^, N d | S^ N d, m d m g, r g r S | d N S^ r^, g^ r^ S^ | S .N .d, .N S r S | .d .N S, r S',
  cel:'S r g | S r g r S | S r | r g | r g r S | g-r S | g r | r S | S .N .d | .N S | .d .N S | .d .N S r | .N .d | .d .N .d | S .N S | .m .d .N S | .d .m .d | .N r S | .N S r | S r S | r g m g | g m g | g m d | r g m d | S r g m d | m d | m d m g | m g | m g r | m g r g | m g r S | g m g r | g r g | d m g | d m g r | d m g r S | d m d | d N d | m d N d | g m d N d | N d | N d m g | N d m g r | d N S^ | m d N S^ | N S^ | S^ N S^ | S^ N d | S^ N d m g | S^ r^ S^ | N S^ r^ | N r^ S^ | S^ r^ | r^ S^ | r^ N d | S^ r^ g^ r^ | S^ r^ g^ | N S^ r^ g^ | r^ g^ | r^ g^ r^ S^ | g^ r^ S^ | g^ r^ | r^ S^ N d | g^ m^ g^ r^ | d m g m d',
  mukhda:'g m d m g r S | S r g m d | m d N d m g r',antara:'g m d N S^ | m d N S^',tihai:'m g r S | m d N S^ | r g m d',
  aud:{prohibe:'',peso:'S>m r>m d>m',firma:'g m d|d m g|N d m|S r g|m g r',kan:'',fin:{}}},
 // https://en.wikipedia.org/wiki/Multani_(raga) — subida N S g m P N S, re y dha solo al bajar; vadi Pa, samvadi Sa (medido: los dos intérpretes sobrepasan re y dha al subir)
 Multani:{real:'Multani',hora:[15,18],cuando:'a media tarde',animo:'tenso, de subidas largas',bg:'#9a4a24',deep:'#40200f',sa:138.6,tan:7,tanN:'Pa',meend:1.2,
  notas:'S r g m P d N',nyas:'S g P N',alpa:'r d',vadi:'P S',
  metas:'S | .N | S | g | P | g | N | S^ | g^ | P',vuelta:'N | P | g | S',
  pak:'.N S m g, m g r S | .N S g m P, m g | m P N, d P, m g | P m g, m g r S | g m P N S^, N d P | S^ g^ r^ S^, N S^ | .N S g, r S | S .N .d .P, .N S | .P .N S g r S',
  cel:'.N S | .P .N S | S .N S | S .N | S .N .d .P | .N .d .P | .P .N | .m .P .N | .m .P .N S | .P .m .P | .N S g | S g | S m g | .N S m g | S g m P | .N S g m P | g m g | g m P | g m g r S | g r S | m g r S | m g m g r S | m g | m g m P | m P | P m g | P m P | P m g m P | P g | m P g | P g m P | P m g r S | P m g m g | m P m g | g m P m g | P N | m P N | g m P N | P N d P | N d P | d P | N d P m g | d P m g | d P m P | m P N d P | P N S^ | m P N S^ | g m P N S^ | N S^ | S^ N S^ | S^ N | N S^ N | S^ N d P | S^ N d P m g | N S^ g^ | N S^ g^ r^ S^ | S^ g^ | g^ r^ S^ | S^ g^ r^ S^ | S^ m^ g^ | S^ m^ g^ r^ S^ | g^ m^ g^ | g^ m^ g^ r^ S^',
  mukhda:'.N S m g m P | m P m g r S | .N S g m P m g',antara:'g m P N S^ | m P N S^',tihai:'m g r S | m P N S^ | .N S g',
  aud:{prohibe:'r/g r/m d/N d/S',peso:'P>r P>d N>d g>r',firma:'N S g|N S m g|m g r S|P m g|m P N|N d P',kan:'',fin:{}}},
 // https://en.wikipedia.org/wiki/Madhuvanti y https://ragajunglism.org/ragas/madhuvanti/ — subida N S g m P N S; Re y Dha al bajar; Dha no reposa. El ni komal que rotula AUTRIM suma 1,1 % y falta en una de las dos grabaciones: no se incluye
 Madhuvanti:{real:'Madhuvanti',hora:[16,19],cuando:'al caer la tarde',animo:'dulce y tirante a la vez',bg:'#a1475a',deep:'#451b26',sa:138.6,tan:7,tanN:'Pa',meend:1.1,
  notas:'S R g m P D N',nyas:'S g m P N',alpa:'',vadi:'P S',
  metas:'S | .N | S | g | P | m | N | S^ | g^ | P',vuelta:'N | P | g | S',
  pak:'.N S g m P, m g R S | g m P, D P, m g | P m g m P, N S^ | S^ N D P, m g R S | .N S g R S, .N S | N S^ g^, R^ S^ | .N S g, R S | S .N .D .P, .N S | .P .N S g R S',
  cel:'.N S | .P .N S | S .N S | S .N | R S .N | g R S .N | S .N .D .P | .N .D .P | .P .N | .m .P .N S | .P .m .P | .N S g | S g | S g m | .N S g R S | S g R S | S g m P | .N S g m P | g m g | g m | g m P | g m g R S | g R S | m g R S | m g | m g m | m g m P | m P | m P m | P m | P m g | P m P | P m g m P | P g | P g m P | P m g R S | m P m g | g m P m g | P N | m P N | g m P N | P N D P | N D P | D P | D P m | N D P m g | N D P m | D P m g | D P m P | m P D P | g m P D P | m P N D P | P N S^ | m P N S^ | g m P N S^ | N S^ | S^ N S^ | S^ N | N S^ N | S^ N D P | S^ N D P m g | N S^ g^ | N S^ g^ R^ S^ | S^ g^ | g^ R^ S^ | S^ g^ R^ S^ | S^ g^ m^ g^ | g^ m^ g^ | g^ m^ g^ R^ S^',
  mukhda:'.N S g m P m g | m P D P m g | g m P m g R S',antara:'g m P N S^ | m P N S^',tihai:'m g R S | m P N S^ | S g m P',
  aud:{prohibe:'R/g R/m D/N D/S',peso:'P>D P>R S>R',firma:'N S g|m g R S|P m g|m P N|N D P|m P D P',kan:'',fin:{}}},
 // https://tanarang.com/raag-patdeep/ y https://ragajunglism.org/ragas/patdeep/ — subida N S g M P N S; al bajar Ni puede saltarse (S D P); vadi Pa, samvadi Sa (medido, un solo intérprete sin la reserva: S^ D 10 veces; al subir sobrepasa Dha 16 veces y no se posa en ella)
 Patdeep:{real:'Patdip',hora:[13,16],cuando:'por la tarde',animo:'anhelante, de Ni sostenido',bg:'#7b5230',deep:'#352313',sa:138.6,tan:7,tanN:'Pa',meend:1,
  notas:'S R g M P D N',nyas:'S g M P N',alpa:'',vadi:'P S',
  metas:'S | .N | S | g | P | M | N | S^ | g^ | P',vuelta:'N | P | g | S',
  pak:'.N S g M P, M g R S | M P N, S^ D P | g M P N, N S^ | S^ N D P, M g R S, .N S | P N S^, D P, M P g | S^ g^ R^ S^, N S^ | .N S g, R S | S .D .P, .N S | S .N .D .P, .N S g R S',
  cel:'.N S | .P .N S | S .N S | S .N | R S .N | g R S .N | S .D .P | S .N .D .P | .N .D .P | .P .N | .M .P .N S | .P .M .P | .N S g | S g | S g M | .N S g R S | S g R S | S g M P | .N S g M P | g M g | g M | g M P | g M g R S | g R S | M g R S | M g | M g M | M g M P | M P | P M | P M g | P M P | P M g M P | P g | M P g | P g M P | P M g R S | M P M | M P M g | g M P M g | P N | M P N | g M P N | N D P | P N D P | D P | D P M | N D P M | N D P M g | D P M g | D P M P | M P N D P | P N S^ | M P N S^ | g M P N S^ | N S^ | S^ N S^ | S^ N | N S^ N | S^ D P | N S^ D P | S^ D P M g | S^ N D P | S^ D P M P | N S^ g^ | N S^ g^ R^ S^ | S^ g^ | g^ R^ S^ | S^ g^ R^ S^ | S^ g^ M^ g^ | g^ M^ g^ R^ S^ | g^ M^ g^',
  mukhda:'.N S g M P | M P N S^ D P | g M P M g R S',antara:'g M P N S^ | M P N S^',tihai:'M g R S | M P N S^ | S g M P',
  aud:{prohibe:'R/g R/M D/N D/S',peso:'P>D P>R N>D',firma:'N S g|M g R S|M P N|S D P|N D P',kan:'',fin:{}}},
 // https://en.wikipedia.org/wiki/Jaunpuri_(raga) — subida S R M P d n S (sin ga); vadi dha, samvadi ga (Tanarang, Darbar). Me aparto en la segunda: Parrikar da más peso a Pa que a dha, y en los dos intérpretes ga es la nota con menos tiempo quieto y Pa el reposo más frecuente. ga no se toma al subir; las 7 veces que Re-ga aparece en las grabaciones quedan fuera
 Jaunpuri:{real:'Jaunpuri',hora:[9,12],cuando:'por la mañana',animo:'tierno, serio',bg:'#46617a',deep:'#1c2833',sa:138.6,tan:7,tanN:'Pa',meend:1,
  notas:'S R g M P d n',nyas:'S R P d',alpa:'',vadi:'d P',
  metas:'S | .d | S | R | P | d | S^ | R^ | P',vuelta:'d | P | R | S',
  pak:'S R M P, d P | M P n d P, M P g R S | R M P, d M P | M P d n S^, R^ S^ | S^ n d P, M P g, R M P | R^ n d, P, M g R S | .d .n S, R S | S .n .d .P, .d .n S | S R M g R S',
  cel:'S R S | S R | S .n S | .n S | .n S R | S .n .d | S .n .d .P | .d .n S | .P .d .n S | .n .d | .n .d .P | .d .P | .P .d | .P .d .P | S .d .P | R S | R S .n S | R M P | S R M P | R M g R | M P | M g R S | M g R | g R S | g R | P M P | P d P | P d | M P d P | M P d | R M P d P | d P | d M P | d P M P | d P d | d P M g R S | P M g R | P M g R S | P g R S | P g R | M P g R S | d M P g R | P n d P | n d P | M P n d P | n d | d n S^ | P d n S^ | M P d n S^ | M P S^ | P S^ | n S^ | S^ n S^ | S^ d P | S^ n d P | S^ d | S^ n d | R^ n d P | R^ n d | S^ R^ S^ | S^ R^ | n S^ R^ | R^ S^ | R^ n S^ | R^ S^ n d P | S^ R^ M^ g^ R^ | g^ R^ S^ | M^ g^ R^ S^ | R^ M^ g^ R^ S^',
  mukhda:'M P n d P M P g R S | R M P d M P | M P d P',antara:'M P d n S^ | P d n S^',tihai:'R M P d P | M g R S | P d n S^',
  aud:{prohibe:'S/g R/g g/M g/P',peso:'P>g S>g',firma:'R M P|M P d|n d P|d M P|g R S',kan:'',fin:{}}},
 // https://en.wikipedia.org/wiki/Puriya — mismas notas que Marwa; mandan Ga y Ni, no re y Dha; registro grave y medio (medido, un solo intérprete: Ni 34 %, Ga 20 %, re 4 %, Dha 2 %)
 Puriya:{real:'Puriya',hora:[18,19.5],cuando:'justo tras el ocaso',animo:'grave, recogido en el registro bajo',bg:'#6a3350',deep:'#2d1522',sa:130.8,tan:11,tanN:'Ni',meend:1.2,
  notas:'S r G m D N',nyas:'S G N',alpa:'r D',vadi:'G N',
  metas:'S | .N | S | G | .N | G | N | S^ | G^ | N',vuelta:'N | G | .N | S',
  pak:'.N r S, .N .D .N | G, .N r S | .N r G, m G, r S | G m D N, N m G | m D G m G, r S | N r^ S^, N m, G | S .N .m, .D .N | .N r G, r S',
  cel:'.N S | .N r S | .N r G | S .N | .D .N | .N .D .N | .m .D .N | .N .m .D .N | .m .D .N r S | .N .m .N | .m .N | S .N .D .N | S .N .m .D .N | S .N r S | S .N r G | r S | .N r G m G | r G | r G m G | r G r S | G r S | G .N r S | G .N | G r S .N | G m G | G m G r S | m G | m G r S | m G m G | G m D N | m D N | G m N | m N | N m G | N m | N m D N | N D N | N m G r S | m D G m G | D G m G | G m D G m G | N D m G | N D G m G | m D N m G | N r^ S^ | m D N r^ S^ | N r^ N | N S^ | S^ N | S^ N D N | S^ N m G | r^ N m G | r^ S^ | r^ N D N | N r^ G^ | r^ G^ | N S^ r^ G^ | N r^ G^ r^ S^ | S^ N r^ S^ | G^ r^ S^ | G^ m^ G^ | G^ N r^ S^ | G^ r^ S^ N',
  cierre:'G .N r S | .N .D .N r S',mukhda:'.N r G m G r S | G m D N m G | m D G m G r S',antara:'m D N r^ S^ | G m D N S^',tihai:'m G r S | .N r G | G m D N',
  aud:{prohibe:'',peso:'G>r N>D N>r G>D',firma:'N r G|G r S|G N r|N m G|D G m|m D N|N r S|N D N',kan:'',fin:{}}},
 // https://en.wikipedia.org/wiki/Bageshri — subida S g M D n S, sin Re ni Pa; vadi Ma, samvadi Sa en las cuatro fuentes. En la única grabación manda Dha (26 %), pero un vídeo no basta para apartarse
 Bageshri:{real:'Bageshri',hora:[22,24],cuando:'cerca de la medianoche',animo:'íntimo, de espera',bg:'#3b4a86',deep:'#171d38',sa:138.6,tan:5,tanN:'Ma',meend:1.1,
  notas:'S R g M P D n',nyas:'S g M D',alpa:'P',vadi:'M S',
  metas:'S | .D | S | M | g | D | M | S^ | g^ | D',vuelta:'D | M | g | S',
  pak:'.D .n S M, M g R S | M D n D, M g, R S | g M D, n D M | M P D M g, R S | M D n S^, n D | S^ g^ R^ S^, n D M | .D .n S, g R S | S .n .D, .n S | .n S M g R S',
  cel:'.n S | .D .n S | S .n .D | S .n S | .D .n .D | .n .D | .M .D .n S | .M .D | S .n .D .M .D | S g M | .D .n S M | S M | .n S g M | .n S M | S g | S g R S | g M | g M g | M g | M g M | M g R S | g R S | .n S g R S | g M D | M D | S g M D | M g M D | D M | D M g | D M g R S | M D M | M D M g | M P D M | M P D M g | D P D M | D g M | D g M D | n D M | n D | n D M g | D n D | M D n D | g M D n D | M D n D M | D n S^ | M D n S^ | g M D n S^ | n S^ | S^ n S^ | S^ n D | S^ n D M | S^ n D M g | S^ n D n S^ | n S^ g^ R^ S^ | S^ g^ R^ S^ | g^ R^ S^ | S^ M^ g^ R^ S^ | n S^ g^ | S^ g^ | g^ R^ S^ n D | S^ g^ M^ g^ | g^ M^ g^ R^ S^',
  mukhda:'M D n D M g R S | S g M D n D M | .D .n S M',antara:'g M D n S^ | M D n S^',tihai:'M g R S | M D n S^ | .n S g M',
  aud:{prohibe:'R/g R/M P/n P/S',peso:'D>P M>P n>P',firma:'M D n|n D M|M g R S|D n S|n S M|P D M',kan:'',fin:{}}}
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
