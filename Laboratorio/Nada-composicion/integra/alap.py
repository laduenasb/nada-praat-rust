"""Alap: la nota-meta manda menos y las frases no se salen del registro ganado. python alap.py <entrada> <salida> <lista: escapes,foco,finales,paso>"""
import sys
t=open(sys.argv[1],encoding='utf8').read(); Q=sys.argv[3].split(',')
def r(a,b,n=1):
    global t
    assert t.count(a)==n,(t.count(a),a[:80]); t=t.replace(a,b)
r(" /* cadena: une giros"," const SUELTA=()=>parte==='alap'||parte==='regreso'; // sin pulso ni tala\n /* cadena: une giros")
if 'escapes' in Q: # si no cabe ninguna frase propia, la menos alejada del registro, no una al azar
    r("if(!mejor){const p=rnd.de(R.pak);","if(!mejor){const p=cabe(lo,hi);")
    r("if(!P.length)P=[R.pak[0]];","if(!P.length)P=[cabe(lo,hi)];")
    r(" /* cadena: une giros"," const cabe=(lo,hi)=>{const fu=p=>Math.max(0,lo-p.lo)+Math.max(0,p.hi-hi),m=Math.min(...R.pak.map(fu));return rnd.de(R.pak.filter(p=>fu(p)===m))};\n /* cadena: une giros")
if 'finales' in Q: # todas las formas: parte de las frases reposa en otra nota
    r("if(PF.finales&&(ses.forma==='khayal'||ses.forma==='dhrupad')&&rnd()<OTRO)","if(PF.finales&&(ses.forma==='khayal'||ses.forma==='dhrupad'||SUELTA())&&rnd()<OTRO)")
if 'foco' in Q:
    r("d*=x.s===foco?(PF.finales&&(ses.forma==='khayal'||ses.forma==='dhrupad')?1.2:1.6):.85","d*=x.s===foco?(SUELTA()?1.15:PF.finales&&(ses.forma==='khayal'||ses.forma==='dhrupad')?1.2:1.6):SUELTA()?1:.85")
    r("+1.8*q.filter(x=>x.s===meta).length/q.length","+(SUELTA()?.6:1.8)*q.filter(x=>x.s===meta).length/q.length")
if 'paso' in Q: # menos repetir la nota: una nota de paso larga más a menudo
    r("mez(.42,.24,e)*(rnd()<.2?2.9:1)","(SUELTA()?mez(.5,.28,e)*(rnd()<.28?2.9:1):mez(.42,.24,e)*(rnd()<.2?2.9:1))")
open(sys.argv[2],'w',encoding='utf8',newline='\n').write(t)
