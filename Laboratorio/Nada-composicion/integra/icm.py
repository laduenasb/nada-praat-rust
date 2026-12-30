"""Cambios de ragas a partir de indianclassicalmusic.com (icm/PROPUESTAS.md 2, 3, 4 y 6). python icm.py <src/ragas.js> <src/interprete.js> <carpeta salida> <ragas a cambiar>"""
import sys,re
from pathlib import Path
t=open(sys.argv[1],encoding='utf8').read(); p=open(sys.argv[2],encoding='utf8').read(); O=Path(sys.argv[3]); Q=sys.argv[4].split(',')
def raga(k,f):
    global t
    i=t.index('\n '+k+':{'); j=t.index('aud:{',i); b=t[i:j]; n=f(b); assert n!=b,k; t=t[:i]+n+t[j:]
def lista(b,campo,f):
    m=re.search(r"\b"+campo+r":'([^']*)'",b); L=[x.strip() for x in m[1].split('|')]; return b.replace(m[0],campo+":'"+' | '.join(f(L))+"'")
def cambia(D): 
    def g(L):
        for a in D: assert a in L,a
        return list(dict.fromkeys(D.get(x,x) for x in L))
    return g
if 'Yaman' in Q: raga('Yaman',lambda b:lista(b,'cel',cambia({'.P .D .N':'.P .m .D .N','.P .D .N S':'.P .m .D .N S','P D N':'P m D N','S^ R^ G^ m^ G^ R^':'N R^ G^ m^ G^ R^'})))
if 'Kamod' in Q: raga('Kamod',lambda b:lista(b,'cel',lambda L:L+['G M P G M (S)R']))
if 'Multani' in Q:
    # al bajar, re se roza desde Sa; parte de las llegadas a ga, desde Ma tivra (Parrikar, Tanarang, icm)
    f=lambda L:[x.replace('g^ r^ S^','g^ (S^)r^ S^').replace('g r S','g (S)r S') for x in L]
    raga('Multani',lambda b:lista(lista(lista(b,'cel',lambda L:[{'.N S g':'.N S (m)g','S g':'S (m)g','P g':'P (m)g','N S^ g^':'N S^ (m^)g^'}.get(x,x) for x in f(L)]),'pak',f),'mukhda',f))
if 'Jaunpuri' in Q:
    raga('Jaunpuri',lambda b:lista(b,'cel',lambda L:[x.replace(' n d P',' (n)~d P') if x in('M P n d P','P n d P','S^ n d P','R^ n d P') else x for x in L]).replace("meend:1,","meend:1,leve:.5,",1))
# la hondura del andolan pasa a depender del raga: leve en Jaunpuri, plena en los demás
a="const am=MD.andolan||Math.min(46,Math.max(24,.4*Math.abs((K.length?K[0]:c+100)-c))),"; assert p.count(a)==1
p=p.replace(a,"const am=(MD.andolan||Math.min(46,Math.max(24,.4*Math.abs((K.length?K[0]:c+100)-c))))*(R.leve||1),")
O.mkdir(parents=True,exist_ok=True); (O/'ragas.js').write_text(t,encoding='utf8',newline='\n')
(O/'interprete.js').write_text(p,encoding='utf8',newline='\n')
