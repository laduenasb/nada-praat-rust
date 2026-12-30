s=open('../../../Nada - codigo/src/ragas.js',encoding='utf8').read()
def r(a,b):
    global s
    assert s.count(a)==1,a; s=s.replace(a,b)
r("const _s=(a)=>","""/* Centro común de cada nota en 88 vídeos de canto (8 intérpretes, notas quietas de 0,2 s o más, referidas a su propio Sa y Pa). Predice a un intérprete no visto con 5,8 cents de error;
   la proporción justa, con 11,6. Sa, Re, Ma y Pa se quedan como estaban: difieren menos que el margen (unos 5 cents) y afinan la tanpura. */
const CEN=[0,96,203.9,302,395,498,605,702,800,899,999,1104];
const _s=(a)=>""")
r("r.af=JI.slice()","r.af=CEN.slice()"); r("Bhairav:{r:96,d:809}","Bhairav:{r:96,d:801}")
open('ragas.js','w',encoding='utf8').write(s)
