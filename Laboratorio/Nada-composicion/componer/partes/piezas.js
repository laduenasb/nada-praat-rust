/* cada pieza guardada es una versión: el mismo raga con otros cambios no borra la anterior */
const mismas=s=>JSON.stringify([s.raga,s.forma,s.inst,s.min,s.semilla,s.gestos,s.cambios||[]]);
function archivar(){const l=leer('piezas',[]).filter(x=>x&&x.s&&mismas(x.s)!==mismas(ses)),t=new Date();l.unshift({s:conSonido(),d:t.toLocaleDateString('es')+', '+t.toLocaleTimeString('es',{hour:'2-digit',minute:'2-digit'})});
 if(l.length>100)return decir('Ya hay 100 piezas guardadas. Quita alguna en «Mis piezas».');decir(guardar('piezas',l)?'Versión guardada en «Mis piezas».':'No se ha podido guardar: este equipo no lo permite. Guarda la receta en un archivo.')}
function listar(){const l=leer('piezas',[]).filter(x=>x&&valida(x.s)),ul=$('lista');ul.replaceChildren();
 if(!l.length){const q=document.createElement('li');q.textContent='Todavía no has guardado ninguna. Usa «Guardar esta versión».';ul.append(q);return}
 l.forEach((x,i)=>{const li=document.createElement('li'),d=document.createElement('div'),n=document.createElement('input'),m=document.createElement('small'),nc=(x.s.cambios||[]).length,k=x.s.raga+', '+FORMAS[x.s.forma].nombre.toLowerCase();
  n.value=x.n||k;n.maxLength=80;n.setAttribute('aria-label','Nombre de la pieza');n.onchange=()=>{x.n=n.value.trim();guardar('piezas',l)};m.textContent=[k,x.s.min+' min',nc?nc+(nc>1?' cambios':' cambio'):'',x.d].filter(Boolean).join(' · ');d.append(n,m);
  const b=(t,f)=>{const q=document.createElement('button');q.className='lk';q.textContent=t;q.setAttribute('aria-label',t+': '+n.value);q.onclick=f;return q};
  li.append(d,b('Abrir',()=>{$('dPiezas').close();abrirS(x.s)}),b('Quitar',()=>{l.splice(i,1);guardar('piezas',l);listar();($('lista').querySelector('button')||$('dPiezas').querySelector('.c')).focus()}));ul.append(li)})}
