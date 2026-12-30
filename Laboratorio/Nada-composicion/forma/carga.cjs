/* Carga con el mismo formato una grabación medida o una pieza de Nāda: curva de 10 ms, notas (notas.js), sams y nº de matras. */
const fs=require('fs'),path=require('path'),R=path.join(__dirname,'../../../'),LAB=R+'Laboratorio/Nada-ragas/';
const Notas=require(R+'Nada - app/ui/notas.js');
const lee=f=>JSON.parse(fs.readFileSync(f,'utf8'));
const AUT=lee(R+'Nada - app/ui/autrim.json'),CAT=lee(LAB+'catalogo.json');
const MAT={tintal:16,tinal:16,tilvada:16,sitarkhani:16,addha:16,ektal:12,chautal:12,jhumra:14,dhamar:14,dipchandi:14,rupak:7,jhaptal:10,sultal:10,mattatal:9};
const matras=t=>{t=(t||'').toLowerCase();for(const k in MAT)if(t.includes(k))return MAT[k];return 0};
/* tres intérpretes están reservados para la decisión final (acuerdo con el juez): nunca se leen aquí */
const RESERVA=/Jayateerth|Mashkoor|Veena S/i;
const lista=()=>(Array.isArray(CAT)?CAT:CAT.videos||Object.values(CAT)).filter(v=>AUT[v.archivo]&&!AUT[v.archivo].duplicate).map(v=>({id:v.resultado.slice(0,3),...AUT[v.archivo],raga:v.archivo.split('/')[0]})).filter(v=>!RESERVA.test(v.artist));
/* la marca de sam de AUTRIM va unos 50 ms detrás del golpe de la tabla (audio_sam.py: -30 a -90 ms en casi todos los vídeos); se descuenta */
/* familia por estilo y por duración de matra, no por el rótulo solo */
const familia=o=>/dhrupad|dhamar|alap/.test(o.forma)?'dhrupad':o.matra>=1.5?'lento':o.matra>=.5?'medio':'rapido';
const med=v=>{v=v.filter(isFinite).sort((a,b)=>a-b);return v.length?(v[(v.length-1)>>1]+v[v.length>>1])/2:NaN};
const cua=(v,q)=>{v=v.filter(isFinite).sort((a,b)=>a-b);if(!v.length)return NaN;const x=(v.length-1)*q,i=Math.floor(x);return v[i]+(v[Math.min(i+1,v.length-1)]-v[i])*(x-i)};
function ciclos(sam,n){ // ciclos seguidos y regulares: fuera los cortes de montaje
 const L=[];for(let i=1;i<sam.length;i++)L.push(sam[i]-sam[i-1]);return L.map((d,i)=>{const w=med(L.slice(Math.max(0,i-3),i+4));return{a:sam[i],b:sam[i+1],d,n,T:d/n,ok:d>.75*w&&d<1.3*w}})}
function real(v,firme=false){const m=lee(LAB+'medidas-eje/'+v.id+'.json'),t=lee(LAB+'traza-autrim/'+v.id+'.json'),D=Notas.aplica(Notas.abre(m),[]);if(firme)for(let i=0;i<D.n;i++)if(D.e[i]!==1)D.e[i]=0;
 const n=matras(v.tal),o={id:v.id,archivo:v.archivo,raga:v.raga,artista:v.artist,forma:v.form||'khayal',tal:v.tal,n,C:D.c,E:D.e,N:D.n,notas:Notas.saca(D),trozos:Notas.trozos(D),sam:(t.sam||[]).map(x=>x-.05),khali:t.khali||[],vibhag:t.vibhag||[],escala:v.scale,cues:v.cues,a:0,b:D.n/100};
 o.cic=n?ciclos(o.sam,n):[];o.matra=med(o.cic.filter(c=>c.ok).map(c=>c.T));o.fam=familia(o);return o}
const M0=src=>{const f=['ragas.js','compositor.js','auditor.js','interprete.js'].map(x=>fs.readFileSync(x==='compositor.js'&&src?src:x==='interprete.js'&&process.env.INT?process.env.INT:R+'Nada - codigo/src/'+x,'utf8')).join('\n');return new Function(f+'\nreturn{RAGAS,FORMAS,PISO,TALAS,componer,interpretar,nuevaSesion,auditar,grado}')()};
/* el dhrupad se compone para veena, como en la app, pero se pronuncia con la voz para compararlo con un cantante */
/* una pieza de Nāda pintada como curva de 10 ms; `partes` = secciones que se miden */
function nada(M,ses,partes){const S=M.componer(ses),I=M.interpretar(S,ses.forma==='dhrupad'?'voz':S.ses.inst),n=Math.ceil(S.dur*100),C=new Float32Array(n),E=new Uint8Array(n),f=new Uint8Array(n);
 for(const q of I.notas){const val=(L,x,k)=>{while(k.i<L.length-2&&L[k.i+1][0]<=x)k.i++;const p=L[k.i],r=L[k.i+1]||p;return x>=r[0]?r[1]:x<=p[0]?p[1]:p[1]+(r[1]-p[1])*(x-p[0])/((r[0]-p[0])||1)},kp={i:0},ka={i:0};
  for(let k=Math.max(0,Math.ceil(q.t*100));k<Math.min(n,(q.t+q.d)*100);k++){const x=k/100-q.t,a=val(q.a,x,ka);C[k]=val(q.p,x,kp);if(a>.12*q.v){E[k]=1;f[k]=Math.min(255,a*230)}}}
 const D={n,c:C,e:E,f,o:new Uint8Array(n)},N=Notas.saca(D),T=Notas.trozos(D),out=[];
 for(const id of partes){const k=S.partes.findIndex(p=>p.id===id);if(k<0)continue;const a=S.partes[k].t,b=(S.partes[k+1]||{t:S.dur}).t,P=S.pulsos.filter(p=>p.t>=a-1&&p.t<=b+1),sam=P.filter(p=>p.m===0).map(p=>p.t),o={id:ses.raga+'·'+ses.semilla+'·'+id,raga:ses.raga,artista:'Nāda',forma:id,tal:id,n:P.length?P[0].n:0,C,E,N:n,notas:N.filter(x=>x.t>=a&&x.t<b),trozos:T.filter(x=>x[0]>=a*100&&x[0]<b*100),sam,khali:[],vibhag:[],escala:'',cues:[],a,b,S,llega:S.sams};
  o.cic=o.n?ciclos(sam,o.n):[];o.matra=med(o.cic.filter(c=>c.ok).map(c=>c.T));o.fam=id==='bada'?'lento':id==='madhya'?'medio':id==='drut'?'rapido':'dhrupad';out.push(o)}
 return out}
module.exports={lista,real,nada,M0,med,cua,Notas,R,familia};
