"""Pantalla del agente «componer» + conmutador de versiones -> integra/src"""
import shutil
from pathlib import Path
L=Path(__file__).resolve().parents[1]; C=L.parents[1]/'Nada - codigo/src'; O=L/'integra/src'
lee=lambda p:p.read_text(encoding='utf8')
def ed(t,l):
    for a,b in l:
        assert t.count(a)==1,(t.count(a),a[:90]); t=t.replace(a,b)
    return t
GAN=[("function componer(ses){\n const R=RAGAS[ses.raga],F=","function componer(ses,R=RAGAS[ses.raga]){\n const F=")]
DUR=[("pon('dura','Dura al menos 30 minutos',true,S.dur>=1800,min(S.dur));","{const u=N[N.length-1];pon('dura','Dura lo que se pidió',true,S.dur===S.ses.min*60&&u.t+u.d<=S.dur,min(S.dur))}")]
if __name__=='__main__':
    # motor antiguo, congelado
    v6=[lee(C/'ragas.js'),ed(lee(C/'compositor.js'),GAN),ed(lee(C/'auditor.js'),DUR),lee(C/'interprete.js'),lee(C/'ajustes.js')]
    if not (O/'v6.js').exists(): (O/'v6.js').write_text("/* Nāda · compositor de la versión 6, congelado: no editar. Solo lo usan las recetas antiguas. */\nconst V6=(()=>{\n"+'\n'.join(v6)+"\nreturn{RAGAS,componer,interpretar,auditar,ajustes,midi}})();\n",encoding='utf8',newline='\n')
    shutil.copy(L/'integra/motor.js',O); None  # pagina.html se edita ya en integra/src
    for f in('fisica','solista','sinte','ajustes'): shutil.copy(C/(f+'.js'),O)
    (O/'auditor.js').write_text(ed(lee(C/'auditor.js'),DUR),encoding='utf8',newline='\n')
    (O/'edicion.js').write_text(ed(lee(L/'componer/src/edicion.js'),[
      ("function otraPieza(ses,c){const k=[ses.raga,","function otraPieza(ses,c){const k=[ses.v,ses.raga,"),
      ("const s={app:'nada',v:VERSION,raga:ses.raga,forma","const s={app:'nada',v:ses.v,raga:ses.raga,forma"),
      ("ragaCon(RAGAS[ses.raga],c.reg||0)","ragaCon(ragasDe(ses)[ses.raga],c.reg||0)"),
      ("k=JSON.stringify([ses.raga,ses.forma","k=JSON.stringify([ses.v,ses.raga,ses.forma")]),encoding='utf8',newline='\n')
    a=lee(L/'componer/src/app.js')
    a=ed(a,[("function banco(raga,ins){const o=ajustes(raga,ins)","function banco(raga,ins,v){const o=ajustes(raga,ins,v)"),
      ("await banco(ses.raga,ses.inst);if(yo","await banco(ses.raga,ses.inst,ses.v);if(yo"),
      ("R=RAGAS[s.raga];if(sel","R=ragasDe(s)[s.raga];if(sel"),
      ("const limpia=s=>({app:'nada',v:VERSION,","const limpia=s=>({app:'nada',v:esV6(s.v)?6:VERSION,"),
      ("const mismas=s=>JSON.stringify([s.raga","const mismas=s=>JSON.stringify([esV6(s.v)?6:VERSION,s.raga"),
      ("decir(s.v!==VERSION?","decir(s.v!==6&&s.v!==VERSION?"),
      ("vale=valida(u)&&u.v===VERSION&&","vale=valida(u)&&(u.v===6||u.v===VERSION)&&")]).replace("ajustes(ses.raga,ses.inst)","ajustes(ses.raga,ses.inst,ses.v)").replace("banco(s.raga,s.inst)","banco(s.raga,s.inst,s.v)").replace("banco(ses.raga,ses.inst)","banco(ses.raga,ses.inst,ses.v)")
    (O/'app.js').write_text(a,encoding='utf8',newline='\n')
    # compositor: el elegido (por defecto el actual) + raga inyectable + versión 7
    import sys
    comp=Path(sys.argv[1]) if len(sys.argv)>1 else C/'compositor.js'; inte=Path(sys.argv[2]) if len(sys.argv)>2 else C/'interprete.js'
    k=lee(comp); k=k if 'R=RAGAS[ses.raga]){' in k else ed(k,GAN) if GAN[0][0] in k else ed(k,[("function componer(ses){","function componer(ses,R=RAGAS[ses.raga]){"),("const R=RAGAS[ses.raga],","const ")])
    (O/'compositor.js').write_text(k.replace('VERSION=6','VERSION=7'),encoding='utf8',newline='\n')
    shutil.copy(inte,O/'interprete.js')
    # enlaces de Maestros a Componer: los nombres salen de `real` en ragas_nuevos.js
    import re
    v=lee(L/'gramatica/ragas_nuevos.js'); M=re.findall(r"\n ([A-Z]\w+):\{real:'([^']+)'",v); assert len(M)==12,M
    m=lee(L/'componer/app/ui/maestros.js'); a="Malkauns:'Malkauns'}"; assert m.count(a)==1
    (L/'integra/app/ui/maestros.js').write_text(m.replace(a,a[:-1]+','+','.join(f"'{r}':'{n}'" for n,r in M)+'}'),encoding='utf8',newline='\n')
