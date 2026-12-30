/* Nāda · motor. Las recetas de la versión 6 siguen sonando con el compositor 6 (V6, en v6.js); lo nuevo usa el actual.
   Se reasignan las funciones globales para que edicion.js y app.js no tengan que saber de versiones. */
const esV6=v=>v!=null&&v<=6,ragasDe=s=>esV6(s.v)?V6.RAGAS:RAGAS;
{const N={componer,interpretar,auditar,ajustes,midi};
 componer=(ses,R)=>esV6(ses.v)?V6.componer(ses,R):N.componer(ses,R);
 interpretar=(S,ins)=>esV6(S.v)?V6.interpretar(S,ins):N.interpretar(S,ins);
 auditar=(S,como)=>esV6(S.v)?V6.auditar(S,como):N.auditar(S,como);
 ajustes=(raga,ins,v)=>esV6(v)?V6.ajustes(raga,ins):N.ajustes(raga,ins);
 midi=S=>esV6(S.v)?V6.midi(S):N.midi(S)}
