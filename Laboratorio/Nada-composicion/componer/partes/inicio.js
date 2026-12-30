{const u=leer('ultima',null),pide=new URLSearchParams(location.search).get('raga'),vale=valida(u)&&u.v===VERSION&&(u.suya||u.gestos.length);
 if(pide&&Object.hasOwn(RAGAS,pide)){if(vale)hist.push({s:JSON.stringify(limpia(u)),pos:0});suya=true;pieza(pide,'khayal',10);history.replaceState(null,'',location.pathname);decir(`Pieza nueva en ${pide}. Sigue las reglas del raga y no copia ninguna grabación.${vale?' Con «Deshacer» vuelves a tu última pieza.':''}`)}
 else if(vale){suya=true;poner(limpia(u),null,null,0);decir('He recuperado tu última pieza.')}else pieza(sug.nombre,'contemplativa',30)}
