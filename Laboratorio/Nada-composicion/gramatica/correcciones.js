/* Nāda · correcciones propuestas a cuatro ragas de ragas.js. Se carga después de ragas.js; para integrarlas, cambiar las cadenas y borrar esto.
   Una coma tras una nota la alarga (br). quita/pon = giros de `cel`; pak = se añaden. Ningún giro nuevo pasa de cinco notas ni sale de una grabación.
   Bhairav: Ga pasa siempre de largo (4 % del tiempo quieto; en la grabación 22 %), y sin Ga oído es Gunakri. UN intérprete: se alarga Ga, no se le da reposo final.
   Marwa: Ni no es nota de paso y Sa se toca camino de Ni (dos intérpretes; Sa-Ni 9 % de los enlaces, Nāda 0,2 %).
   Yaman: Ma tivra se sostiene (14 y 13 %; Nāda 3 %); Sa-Re y Pa-Dha ascendentes casi no aparecen (2 y 2 de 675 enlaces).
   Todi: re se sostiene (19 y 18 %; Nāda 5 %). */
const CORRIGE={
 Bhairav:{quita:'G M P | M P G M | G M P G M | P M G M | M G M | S r G M | S G M',pon:'G, M P | M P G, M | G, M P G, M | P M G, M | M G, M | S r G, M | S G, M | P G, M | G, M (G)~r S | P G, M (G)~r',pak:'S G, M (G)~r, S | P M G, M (G)~r, S'},
 Marwa:{alpa:'',pon:'r S .N .D | S .N .D | .N S .N | S .N r | D N S^ | S^ N D | S^ N r^ | r^ S^ N D'},
 Yaman:{quita:'P D P | S R S | .P .D .N | G m P | G m D N | P m G | G m G | m D N',pon:'.P .m .D .N | G m, P | G m, D N | P m, G | G m, G | m, D N | P m, D N | m, G R'},
 Todi:{quita:'S r g | r g r S | g r g r S | m g r g r S',pon:'S r, g | r g r, S | g r g r, S | m g r g r, S | .N r, g | g r, g | g r, S'}};
for(const[k,c]of Object.entries(CORRIGE)){const r=RAGAS[k],fr=t=>{const n=parse(t);return{k:t,n,a:n[0].s,z:n[n.length-1].s,lo:Math.min(...n.map(x=>x.s)),hi:Math.max(...n.map(x=>x.s))}},q=c.quita?_s(c.quita):[];
 for(const x of q)if(!r.cel.some(y=>y.k===x))throw Error(k+': no existe '+x);
 r.cel=r.cel.filter(x=>!q.includes(x.k)).concat(_s(c.pon).map(fr));if(c.pak)r.pak=r.pak.concat(_s(c.pak).map(fr));if(c.alpa!=null)r.alpaG=c.alpa?c.alpa.split(' ').map(x=>LT[x]):[]}
