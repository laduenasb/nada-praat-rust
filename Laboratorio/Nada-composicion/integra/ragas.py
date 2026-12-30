"""Une ragas.js + ragas nuevos + correcciones aceptadas -> integra/src/ragas.js"""
import re,shutil,sys
from pathlib import Path
L=Path(__file__).resolve().parents[1]; R=L.parents[1]; O=L/'integra/src'; O.mkdir(exist_ok=True)
t=(R/'Nada - codigo/src/ragas.js').read_text(encoding='utf8')
def r(a,b,n=1):
    global t
    assert t.count(a)==n,(a[:60],t.count(a)); t=t.replace(a,b)
# correcciones aceptadas: Marwa y Bhairav (ver gramatica/correcciones.js)
c=(L/'gramatica/correcciones.js').read_text(encoding='utf8')
def giros(k):
    m=re.search(r"\n "+k+r":\{(.*?)\},?\n",c,re.S)[1]; g=lambda f:(re.search(f+r":'([^']*)'",m) or [0,''])[1]
    return [x.strip() for x in g('quita').split('|') if x.strip()],g('pon'),g('pak'),g('alpa') if "alpa:'" in m else None
for k in ('Marwa','Bhairav'):
    q,pon,pak,alpa=giros(k); i=t.index('\n '+k+':{'); j=t.index('\n ',t.index('aud:{',i)); b=t[i:j]
    f=lambda n:re.search(r"\b"+n+r":'([^']*)'",b)
    cel=[x.strip() for x in f('cel')[1].split('|')]; assert all(x in cel for x in q),(k,[x for x in q if x not in cel])
    n=b.replace(f('cel')[0],"cel:'"+' | '.join([x for x in cel if x not in q]+[pon])+"'")
    if pak: n=n.replace(f('pak')[0],"pak:'"+f('pak')[1]+' | '+pak+"'")
    if alpa is not None: n=n.replace(f('alpa')[0],"alpa:'"+alpa+"'")
    t=t[:i]+n+t[j:]
# Marwa: su afinación salía de una grabación de Puriya, y la teoría las opone
t,n=re.subn(r"Marwa:\{r:102,G:391,m:593,D:890,N:1100\},",'',t); assert n==1
t=t.replace("r 96 y D/N/G/m de Marwa y g/d/n de Malkauns, medidos por nosotros en las\n   grabaciones NCERT de la carpeta Audios (una sola voz por raga; en Marwa se usa Puriya, que comparte notas).","r 96 y g/d/n de Malkauns, medidos por nosotros en las\n   grabaciones NCERT de la carpeta Audios (una sola voz por raga). Marwa ya no lleva valores propios: salían de una grabación de Puriya.")
# Kamod: primera noche según las fuentes
i=t.index('\n Kamod:{'); print(t[i:i+90]); t=t[:i]+re.sub(r"hora:\[[^\]]*\]","hora:[19,21]",t[i:],count=1)
t=t[:i]+re.sub(r"cuando:'[^']*'","cuando:'a primera hora de la noche'",t[i:],count=1)
v=(L/'gramatica/ragas_nuevos.js').read_text(encoding='utf8'); v=v[v.index('const RAGAS_NUEVOS={')+len('const RAGAS_NUEVOS={'):v.index('\n};\nObject.assign')]
# Hansadhwani: Re pesa más que Pa (medido 25 % frente a 8 %); dos metas en Pa lo invertían en dhrupad
a="metas:'S | .N | S | R | G | P | R | N | S^ | R^ | P',vuelta:'N | P | R | S'"; assert v.count(a)==1; v=v.replace(a,"metas:'S | .N | S | R | G | P | R | N | S^ | R^ | G',vuelta:'N | G | R | S'")
k=t.index('\n};\nfunction parse'); t=t[:k].rstrip().rstrip(',')+",\n /* --- doce ragas añadidos el 25-12-2026: esqueleto de fuentes publicadas, contrastado con las medidas; giros escritos a mano --- */"+v+t[k:]
# afinación común medida (pronunciacion/parchear_ragas.py)
r("const _s=(a)=>","""/* Centro común de cada nota en 88 vídeos de canto (8 intérpretes, notas quietas de 0,2 s o más, referidas a su propio Sa y Pa). Predice a un intérprete no visto con 5,8 cents de error;
   la proporción justa, con 11,6; el temperamento igual, con 6,2. Sa, Re, Ma y Pa se quedan como estaban: difieren menos que el margen (unos 5 cents) y afinan la tanpura. */
const CEN=[0,96,203.9,302,395,498,605,702,800,899,999,1104];
const _s=(a)=>"""); r("r.af=JI.slice()","r.af=CEN.slice()"); r("Bhairav:{r:96,d:809}","Bhairav:{r:96,d:801}")
(O/'ragas.js').write_text(t,encoding='utf8',newline='\n')
