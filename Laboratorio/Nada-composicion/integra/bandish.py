"""Bandish persistente en el khayal con tala. Uso: python bandish.py <compositor entrada> <salida> [variante]
La composición (estribillo, dos frases del sthayi con su ritmo y antara) se fija una vez por parte y la improvisación bebe de ella.
Fuente: AUTRIM, Elements of performance (bandish) y Genres (khayal). Idea acordada con Astra."""
import sys
t=open(sys.argv[1],encoding='utf8').read(); v=sys.argv[3] if len(sys.argv)>3 else 'todo'
def r(a,b):
    global t
    assert t.count(a)==1,(t.count(a),a[:80]); t=t.replace(a,b)
r("const nuevaIdea=meta=>{","""/* bandish: la improvisación toma sus ideas del material de la composición cuando lo hay (AUTRIM, Elements of performance) */
 let ban=null;const deBan=c=>ban&&ban.giros.includes(c);
 const nuevaIdea=meta=>{if(ban&&rnd()<.6){const B=ban.giros.filter(c=>(c.z===meta||c.a===meta)&&!ideas.slice(-1).includes(c));if(B.length){const c=rnd.de(B);ideas.push(c);return c}}""")
r("vuelta=()=>(meta>=12||mi>=metas.length*.62)&&rnd()<.5?an||rnd.de(R.antara):mk;",
  "vuelta=()=>(meta>=12||mi>=metas.length*.62)&&rnd()<.5?an||(ban?ban.an:rnd.de(R.antara)):mk;\n  ban=null;")
r("const fase=rnd()*6.28;","""if(PF.bandish&&ses.forma==='khayal'){const L=[];let d=ult;const Z=[...new Set(metas.filter(m=>m>=0&&m<12))].slice(0,2);if(Z.length<2)Z.push(0);
   for(const z of Z){const f=cadena(z,{min:lento?1:2,max:lento?2:3,lo:suelo(z),hi:tch(z),desde:d});if(f.L.length&&f.n.length<13){f.D=lento?libre(f.n,.45,.6).map(y=>y/T):f.n.map((q,i)=>i===f.n.length-1?(lento?1:2.5):(q.an||q.sl||q.br)?(lento?.5:1):(lento?.25:rnd.de([.5,.5,1])));L.push(f);d=f.n[f.n.length-1].s}}
   if(L.length)ban={frases:L,an:rnd.de(R.antara),giros:[...new Set(L.flatMap(f=>f.L))],k:0}}
  const fase=rnd()*6.28;""")
r("    let f,D,rap=false;\n","""    let f,D,rap=false;
    // el sthayi se expone entero al empezar y vuelve de vez en cuando, con su mismo ritmo
    if(ban&&(ban.k<ban.frases.length||rnd()<(lento?.1:.12))){const b=ban.frases[ban.k++%ban.frases.length],z=b.n.length-1,D0=b.D.map(y=>y*T*(lento?1:T<.55?2:1)),s0=D0.reduce((a,y)=>a+y,0);if(s0<av-.05&&b.n.every(q=>q.s>=piso)&&Math.abs(b.n[0].s-ult)<=9){emitir(b.n,D0,{v:mez(.75,.95,e),rol:'sthayi',gk:b.n.map((_,i)=>D0[i]<.62&&i<z&&rnd()<.5?rnd.r(.75,1):0)});pausa(lento?rnd.r(.5,1.1):T/2);descanso(tope,x);continue}else if(ban.k<=ban.frases.length)ban.k--}
""")
if v=='expone': r("if(ban&&rnd()<.6)","if(ban&&rnd()<0)")
i=t.index('PF='); j=t.index('{',i); t=t[:j+1]+'bandish:true,'+t[j+1:]
open(sys.argv[2],'w',encoding='utf8',newline='\n').write(t)
