// avisos.cjs src n semilla [formas]: cuenta pruebas fallidas por tipo y forma
const fs=require('fs');const[,,src,n,sem,fo]=process.argv;const M=new Function(['ragas','compositor','auditor'].map(f=>fs.readFileSync(src+'/'+f+'.js','utf8')).join('\n')+'\nreturn{componer,nuevaSesion,auditar,RAGAS,FORMAS}')();
const o={};let T=0;for(const f of fo?fo.split(','):Object.keys(M.FORMAS))for(const r in M.RAGAS)for(let i=0;i<n;i++){const A=M.auditar(M.componer(M.nuevaSesion(r,f,30,sem+i)));T++;for(const p of A.pruebas)if(!p.ok){const k=f+' '+p.id;(o[k]??=[]).push(r.slice(0,5)+':'+(p.detalle.match(/\d+ (?:%|tramos)/)||[''])[0])}}
console.log(src.split('/').pop(),T,'piezas');for(const k in o)console.log('  ',k,o[k].length,o[k].slice(0,9).join(' '));
