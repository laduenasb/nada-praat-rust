/* Una vez: coincidencias entre grabaciones reales (mismo raga y otro interprete; otro raga) y prueba positiva. -> cache/copia.json */
const K=require('./comun.cjs'),D=require('./copia.cjs'),{fs,path}=K,V=JSON.parse(fs.readFileSync(path.join(__dirname,'cache/real.json'))),W=D.pesos(V.map(v=>v.notas));
const corta=v=>v.notas.filter(n=>n[0]>=v.tramos[0][0]&&n[0]<v.tramos[0][0]+600),F=V.map(v=>D.ficha(v.notas)),FC=V.map(v=>D.ficha(corta(v)));
const mismo=[],otro=[],maximo=[];for(let i=0;i<V.length;i++){let m=0,mn=0;for(let j=0;j<V.length;j++){if(i===j||V[i].artista===V[j].artista)continue;const x=D.alinea(FC[i],F[j],W);if(V[i].raga===V[j].raga)mismo.push([x.bits,x.notas]);else otro.push([x.bits,x.notas]);if(x.bits>m){m=x.bits;mn=x.notas}}maximo.push([m,mn,V[i].id])}
fs.writeFileSync(path.join(__dirname,'cache/copia.json'),JSON.stringify({mismo,otro,maximo}));
const q=(v,p)=>K.cuan(v.map(x=>x[0]),p);for(const[k,v]of Object.entries({mismo,otro,maximo}))console.log(k,v.length,[.5,.9,.95,.99,1].map(p=>q(v,p)));
maximo.sort((a,b)=>b[0]-a[0]);console.log(maximo.slice(0,8));
