// node resintesis.cjs curvas.json prefijo : toca cada curva con la misma flauta, la misma tanpura y la misma sala
const M=require('./guia.cjs'),fs=require('fs'),[,,ent,pre]=process.argv,FO=process.env.FONDO||'Malkauns',C=JSON.parse(fs.readFileSync(ent)),S=M.componer(M.nuevaSesion(FO,'contemplativa',30,'fondo','bansuri')),B=M.interpretar(S,'bansuri');let bk=null;
C.forEach((c,k)=>{const I={...B,notas:[],perc:[],aire:[],sombra:[],cama:[]},t0=200+k*20,n=c.c.length;let i=0;
 while(i<n){if(!c.v[i]){i++;continue}let j=i;while(j<n&&c.v[j])j++;const p=[],a=[[0,0]];for(let x=i;x<j;x+=2)p.push([(x-i)*.01,c.c[x]]);for(let x=i+2;x<j-4;x+=3)a.push([(x-i)*.01,.72*Math.min(1.15,c.e[x])]);a.push([(j-i)*.01,0]);I.notas.push({t:t0+i*.01,f:i+1,p,a,pl:[],v:.7,d:(j-i)*.01,at:.03,z:0});i=j}
 const o=M.toca(FO,'bansuri',I,t0-.8,n*.01+1.9,bk);bk=o.b;M.wav(pre+k+'.wav',o.L,o.R)});
