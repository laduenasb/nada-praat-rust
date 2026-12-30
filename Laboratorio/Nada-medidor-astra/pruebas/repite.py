"""Desde la raíz con Python y NumPy. Usa la app compilada sin abrir la interfaz."""
from pathlib import Path
import os,sys,subprocess
root=Path(__file__).resolve().parents[1]
os.chdir(root)
os.environ.update(NADA_EXE=str(root/'target/release/nada-app.exe'),
                  NADA_SALIDA=str(root/'REPETICION_APP'),
                  NADA_BANCO=str(root.parent/'Nada-ragas/banco-sintetico'),
                  NADA_SEG='32,48,64,1250,0.84,0.25,0.006,5',
                  TMP=str(root/'tmp'),TEMP=str(root/'tmp'))
(root/'tmp').mkdir(exist_ok=True)
# Dos trabajadores en este proceso y como máximo dos procesos de medida.
from concurrent.futures import ThreadPoolExecutor
import banco_rs as banco
with ThreadPoolExecutor(2) as t:
    results=list(t.map(banco.uno,sorted(banco.glob.glob(banco.B+'*.json'))))
assert results
for i,n in [(3,'Sa dado'),(4,'Sa automático')]:
    banco.tabla(n,[(r[0],r[i],'') for r in results])
subprocess.run([sys.executable,'-B','pruebas/replay.py','BASE','ajuste','valida'],check=True)
