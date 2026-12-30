/* node transcribe.cjs <salida.json>
   Paso 1. Curva -> notas con notas.js, de tres maneras: N = medida de Nāda (e>0), F = solo cuadros firmes (e==1), A = curva dibujada por AUTRIM.
   La salida es material intermedio (transcripción): va a una carpeta temporal, no se entrega.
   Nota = [inicio, duración, semitono, cents, toque, dudosa] */
const fs=require('fs'),path=require('path'),R=path.join(__dirname,'../../..'),L=path.join(R,'Laboratorio/Nada-ragas');
const Notas=require(path.join(R,'Nada - app/ui/notas.js'));
const j=f=>JSON.parse(fs.readFileSync(f,'utf8'));
const cat=j(path.join(L,'catalogo.json')).videos,aut=j(path.join(R,'Nada - app/ui/autrim.json'));
const out=[];
/* silencios de verdad (nada suena), de 0,2 s o más */
const sil=(e,n)=>{const o=[];for(let i=0;i<n;i++)if(!e[i]){const a=i;while(i<n&&!e[i])i++;if(i-a>=20)o.push([a/100,i/100])}return o};
const corta=n=>n.map(q=>[q.t,q.d,q.s,q.ce,q.k,q.du]);
for(const v of cat){const a=aut[v.archivo];if(!a||a.duplicate)continue;
 const D=Notas.abre(j(path.join(L,'medidas-eje',v.resultado))),o={id:v.resultado.slice(0,3),raga:v.archivo.split('/')[0],artista:a.artist,forma:a.form,tala:a.tal,escala:a.scale};
 Notas.aplica(D,[]);
 // tiempo sonado por semitono (de -24 a 35), quieto o no, en centésimas
 o.tot=new Array(60).fill(0);for(let i=0;i<D.n;i++)if(D.e[i]>0){const s=Math.round(D.c[i]/100);if(s>=-24&&s<36)o.tot[s+24]++}
 o.cues=(a.cues||[]).filter(q=>q[2].includes('antara')||q[2].includes('sthayi'));o.dur=D.n/100;o.N=corta(Notas.saca(D));o.silN=sil(D.e,D.n);
 const e=D.e;D.e=e.map(x=>x===1?1:0);o.F=corta(Notas.saca(D));o.silF=o.silN;D.e=e;
 const fT=path.join(L,'traza-autrim',v.resultado);
 if(fs.existsSync(fT)){const T=j(fT),t=Notas.traza(D,{sa:T.sa,v:Notas.cents(T.c)});
  o.valido=T.valido;const c=new Float32Array(D.n),e2=new Uint8Array(D.n);
  for(let i=0;i<D.n;i++)if(!isNaN(t[i])){c[i]=t[i];e2[i]=1}
  const D2={...D,c,e:e2,o:null};o.A=corta(Notas.saca(D2));o.silA=sil(D2.e,D2.n)}
 out.push(o)}
fs.writeFileSync(process.argv[2],JSON.stringify(out));
console.log(out.length,'vídeos;',new Set(out.map(o=>o.raga)).size,'ragas; notas N/F/A',['N','F','A'].map(k=>out.reduce((s,o)=>s+(o[k]?o[k].length:0),0)).join(' / '),'; sin traza',out.filter(o=>!o.A).map(o=>o.id).join())
