const fs=require('fs'),path=require('path');
module.exports=(files,dir=path.join(__dirname,'../src'),ex='')=>new Function(files.map(f=>fs.readFileSync(path.join(dir,f),'utf8')).join('\n')+`\nreturn{RAGAS,FORMAS,VERSION,componer,auditar,nuevaSesion,interpretar,azar,nota,midi:typeof midi!=="undefined"&&midi${ex}}`)();
module.exports.todo=()=>module.exports(['ragas.js','compositor.js','auditor.js','interprete.js','ajustes.js','v6.js','motor.js','edicion.js'],undefined,',obra,busca,aplica,trozos,conCambio,cuenta,mira,finParte,sinPisar,validaCambio,errores,cumple');
