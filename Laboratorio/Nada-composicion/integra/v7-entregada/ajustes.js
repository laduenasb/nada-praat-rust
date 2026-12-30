/* De raga e instrumento a afinación del sintetizador. */
function ajustes(raga,ins){const R=RAGAS[raga],q=g=>Math.pow(2,R.af[g]/1200),K=INSTR[ins];
 // cuerdas simpáticas: más fuertes las notas de reposo, casi mudas las débiles
 const taraf=[];for(const o of ins==='sarangi'?[1,2,4]:[1,2])for(const g of R.grados)taraf.push({r:q(g)*o,g:(R.alpaG.includes(g)?.12:R.nyasG.includes(g)?.8:.35)*(raga==='Marwa'&&g===0?.3:1)/Math.sqrt(o)});
 const arm=[];for(let n=2;n<=16;n++){const g=Math.round(12*Math.log2(n))%12;if([7,11,13,14].includes(n))continue;if(R.grados.includes(g)&&!R.alpaG.includes(g))arm.push(n)}
 return{sa:R.sa*(ins==='veena'?.8:1),tan:q(R.tan),taraf,arm,inst:ins,oct:K.oct,gan:{bansuri:.95,sitar:3.3,veena:2.9,sarangi:1.9,voz:9}[ins],sim:{bansuri:.12,sitar:1,veena:.1,sarangi:1.1,voz:.25}[ins],sombra:ins==='voz'?'sarangi':null,sw:swNotas(R).map(s=>Math.pow(2,centsR(R,s)/1200))}}
/* MIDI: una nota sostenida por frase y toda la melodía en el pitch bend, rango ±24, como en tu Kit MIDI. */
function midi(S){const R=RAGAS[S.ses.raga],PP=480,tk=t=>Math.round(t*PP*2),ev=[];const v=n=>{const b=[n&127];while(n>>=7)b.unshift(n&127|128);return b};
 const tx=(t,ty,s)=>{const b=[...new TextEncoder().encode(s)];ev.push([tk(t),0,[255,ty,...v(b.length),...b]])};
 for(const p of S.partes)tx(p.t,6,p.nombre);
 const fr=new Map();S.I.notas.forEach(n=>fr.set(n.f,[n]));
 const bend=c=>{const x=Math.max(0,Math.min(16383,Math.round(8192+c/2400*8192)));return[224,x&127,x>>7]};
 for(const [c,d]of[[101,0],[100,0],[6,24],[38,0]])ev.push([0,ev.length,[176,c,d]]);
 for(const f of fr.values()){const a=f[0],z=f[f.length-1];let u=null;for(const n of f){let pt=-1;for(let i=0;i<n.p.length;i++){const[p,c]=n.p[i],nx=n.p[i+1];if(p>n.d)break;const paso=nx?Math.max(1,Math.ceil((nx[0]-p)/.02)):1;for(let j=0;j<paso;j++){const x=nx?j/paso:0,b=bend(c+(nx?nx[1]-c:0)*x),k=b.join();if(k!==u){ev.push([tk(n.t+p+(nx?(nx[0]-p)*x:0)),2,b]);u=k}}}}
  ev.push([tk(a.t),3,[144,60,Math.round(a.v*110)]]);ev.push([tk(z.t+z.p[z.p.length-1][0])-2,1,[128,60,0]])}
 ev.sort((a,b)=>a[0]-b[0]||a[1]-b[1]);const d=[0,255,81,3,7,161,32];let l=0;for(const[t,,b]of ev){d.push(...v(Math.max(0,t-l)),...b);l=Math.max(l,t)}d.push(0,255,47,0);
 const u32=n=>[n>>>24,n>>16&255,n>>8&255,n&255];return new Uint8Array([77,84,104,100,0,0,0,6,0,0,0,1,PP>>8,PP&255,77,84,114,107,...u32(d.length),...d])}
