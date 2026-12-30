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
