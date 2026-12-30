// node pruebas/causal-curva.cjs: tras un gesto, la CURVA ya sonada (hasta t+0,6 s) tiene que ser idéntica
const M=require('./cargar.cjs')(['ragas.js','compositor.js','interprete.js']);let n=0,mal=0;
for(const r of['Yaman','Bhairav','Marwa'])for(const ins of['bansuri','voz','veena']){const f=ins==='veena'?'dhrupad':'khayal',s=M.nuevaSesion(r,f,30,'g',ins),A=M.interpretar(M.componer(s),ins);for(const t of[100,333,700.5,1111,1500])for(const g of['silencio','fuego']){const B=M.interpretar(M.componer({...s,gestos:[{t,tipo:g}]}),ins),k=I=>JSON.stringify(I.notas.filter(q=>q.t<t+.6).map(q=>[q.t,q.p.filter(p=>q.t+p[0]<t+.6)]));n++;if(k(A)!==k(B))mal++}}
console.log(n,'gestos;',mal,'cambian la curva ya sonada');process.exit(mal?1:0)
