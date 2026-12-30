# python saca.py etiqueta sa archivo ini fin : curva completa (10 ms) en bloques de 60 s con 1 s de solape
import sys,os,numpy as np
sys.path.insert(0,'C:/Users/Usuario/Documents/Codex/Indian Classic Music/Nada - codigo/prueba ciega')
from extraer import curva,carga,H,SR
et,sa,f,a,b=sys.argv[1],float(sys.argv[2]),sys.argv[3],float(sys.argv[4]),float(sys.argv[5]);x=carga(f,a,b-a);C=[];E=[];V=[]
for i in range(0,int(b-a),60):
    y=x[i*SR:(i+61)*SR]
    if len(y)<8*SR:break
    c,e,v,_=curva(y,sa);n=min(6000,len(c));C.append(c[:n]);E.append(e[:n]);V.append(v[:n])
np.savez(os.path.join(os.path.dirname(os.path.abspath(__file__)),'c',et),c=np.concatenate(C),e=np.concatenate(E),v=np.concatenate(V),sa=sa);print(et,round(np.concatenate(V).mean(),2),len(np.concatenate(C))/100)
