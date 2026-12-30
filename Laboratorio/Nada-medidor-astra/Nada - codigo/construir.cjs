// node construir.cjs -> ../Nada - Raga electronico.html (un solo archivo, sin red ni dependencias)
const fs=require('fs'),p=require('path'),s=f=>fs.readFileSync(p.join(__dirname,'src',f),'utf8');
const g=['ragas','compositor','auditor','interprete','fisica','solista','sinte','ajustes','v6','motor','edicion','pares','app'].map(n=>`<script id="g-${n}">\n${s(n+'.js')}</script>`).join('\n');
const o=p.join(__dirname,'..','Nada - Raga electronico.html');fs.writeFileSync(o,s('pagina.html').replace('<!--GUIONES-->',()=>g));console.log(o,fs.statSync(o).size);
