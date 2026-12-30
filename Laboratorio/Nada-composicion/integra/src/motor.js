/* Nāda · motor. Las recetas de la versión 6 siguen sonando con el compositor 6 (V6, en v6.js); lo nuevo usa el actual.
   Se reasignan las funciones globales para que edicion.js y app.js no tengan que saber de versiones. */
const esV6=v=>v!=null&&v<=6,ragasDe=s=>esV6(s.v)?V6.RAGAS:RAGAS,verDe=s=>esV6(s.v)?6:s.v>=7&&s.v<=10?s.v:VERSION;
// Las versiones 7 y 8 son esta misma con los cambios posteriores apagados mientras se compone y se interpreta.
const NUEVO8=['sobrio','gamakD','ligaD','aireGat','cicloGat','colaGat'],NUEVO9=['entradaV','sangat'],NUEVO10=['deslizaV'],NUEVO11=['vocales','planos'];
function comoV(v,f){const L=v===7?[...NUEVO8,...NUEVO9,...NUEVO10,...NUEVO11]:v===8?[...NUEVO9,...NUEVO10,...NUEVO11]:v===9?[...NUEVO10,...NUEVO11]:v===10?NUEVO11:null;if(!L)return f();const a=L.map(k=>PF[k]);L.forEach(k=>PF[k]=0);try{const S=f();if(S&&S.partes)S.v=v;return S}finally{L.forEach((k,i)=>PF[k]=a[i])}}
{const N={componer,interpretar,auditar,ajustes,midi};
 componer=(ses,R)=>esV6(ses.v)?V6.componer(ses,R):comoV(ses.v,()=>N.componer(ses,R));
 interpretar=(S,ins)=>esV6(S.v)?V6.interpretar(S,ins):comoV(S.v,()=>N.interpretar(S,ins));
 auditar=(S,como)=>esV6(S.v)?V6.auditar(S,como):N.auditar(S,como);
 ajustes=(raga,ins,v)=>esV6(v)?V6.ajustes(raga,ins):N.ajustes(raga,ins);
 midi=S=>esV6(S.v)?V6.midi(S):N.midi(S)}
