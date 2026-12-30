// node real.cjs [eje|traza] : mide las grabaciones y guarda sucesos en datos/real-*.json
const fs=require('fs'),path=require('path'),{mide,Notas,med,pct,SW,RAIZ}=require('./mide.cjs');const modo=process.argv[2]||'eje',L=path.join(RAIZ,'Laboratorio/Nada-ragas/'),J=f=>JSON.parse(fs.readFileSync(f,'utf8'));
const cat=J(L+'catalogo.json').videos.filter(v=>!/mevundi|mashkoor|veena|sahas?rabuddhe|saharabuddhe/i.test(v.archivo)), // reservados por el juez: ni ajuste ni validación
 au=J(path.join(RAIZ,'Nada - app/ui/autrim.json')),out=[];
const N={ek:12,tint:16,tinal:16,jhum:14,jhap:10,rup:7,til:16,sit:16,add:16,dham:14,sul:10,chau:12,dip:14,mat:9};
for(const v of cat){const a=au[v.archivo]||{};if(a.duplicate||!a.scale)continue;const id=v.resultado.slice(0,3),m=J(L+'medidas-eje/'+v.resultado);if(!m.c){console.log('sin medida',id);continue}const D=Notas.aplica(Notas.abre(m),[]);let T=null;try{T=J(L+'traza-autrim/'+v.resultado)}catch(e){}
 if(modo==='traza'){if(!T||!T.c)continue;const t=Notas.traza(D,{sa:T.sa,v:Notas.cents(T.c)});for(let i=0;i<D.n;i++){if(isNaN(t[i]))D.e[i]=0;else{D.c[i]=t[i];D.e[i]=1}}}
 const sam=(T&&T.sam||[]).slice().sort((x,y)=>x-y),q=sam.slice(1).map((x,i)=>x-sam[i]),ci=med(q),k=Object.keys(N).find(k=>(a.tal||'').toLowerCase().replace(/^medium: /,'').startsWith(k)),mt=k?ci/N[k]:NaN;
 let cl=/slow/i.test(a.tal||'')?'lento':/fast/i.test(a.tal||'')&&!/medium/i.test(a.tal)?'rapido':'medio';if(mt>.85)cl='lento';else if(mt>.42)cl='medio';else if(mt>0)cl='rapido';
 const ini=sam.length?sam[0]-Math.min(ci||0,12):a.form==='alap'?1e9:0,fin=sam.length?sam[sam.length-1]+(ci||5):1e9,zona=t=>t<ini?(sam.length||a.form==='alap'?'alap':null):t>fin?null:cl;
 const G=[...a.scale].map(x=>SW.indexOf(x)),o=mide(D,G,zona);out.push({id,raga:v.archivo.split('/')[0],int:a.artist,forma:a.form,tal:a.tal,sa:m.sa,sa_auto:m.sa_auto,mt:+mt.toFixed(3),cl,G,...o})}
fs.mkdirSync(__dirname+'/datos',{recursive:true});fs.writeFileSync(__dirname+`/datos/real-${modo}.json`,JSON.stringify(out));
for(const r of out)console.log(r.id,r.raga,'|',r.int,'|',r.cl,r.mt,Object.entries(r.tot).map(([z,q])=>z+' '+q.suena.toFixed(0)+'s').join(' '),r.notas.length,r.pasos.length);
