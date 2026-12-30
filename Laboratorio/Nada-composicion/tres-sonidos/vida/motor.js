/* Nāda · motor. Las recetas de la versión 6 siguen sonando con el compositor 6 (V6, en v6.js); lo nuevo usa el actual.
   Se reasignan las funciones globales para que edicion.js y app.js no tengan que saber de versiones. */
const esV6=v=>v!=null&&v<=6,ragasDe=s=>esV6(s.v)?V6.RAGAS:RAGAS,verDe=s=>esV6(s.v)?6:s.v===7?7:VERSION;
// La versión 7 es esta misma sin los cambios de dhrupad cantado y de gat lento: se apagan mientras se compone y se interpreta.
const NUEVO8=['sobrio','gamakD','ligaD','aireGat','cicloGat','colaGat'];
function como7(v,f){if(v!==7)return f();const a=NUEVO8.map(k=>PF[k]);NUEVO8.forEach(k=>PF[k]=0);try{const S=f();if(S&&S.partes)S.v=7;return S}finally{NUEVO8.forEach((k,i)=>PF[k]=a[i])}}
{const N={componer,interpretar,auditar,ajustes,midi};
 componer=(ses,R)=>esV6(ses.v)?V6.componer(ses,R):como7(ses.v,()=>N.componer(ses,R));
 interpretar=(S,ins)=>esV6(S.v)?V6.interpretar(S,ins):como7(S.v,()=>N.interpretar(S,ins));
 auditar=(S,como)=>esV6(S.v)?V6.auditar(S,como):N.auditar(S,como);
 ajustes=(raga,ins,v)=>esV6(v)?V6.ajustes(raga,ins):N.ajustes(raga,ins);
 midi=S=>esV6(S.v)?V6.midi(S):N.midi(S)}
