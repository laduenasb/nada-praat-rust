# Praat 7.0.04 foned/SoundAnalysisArea.cpp y SoundArea.cpp
# Copyright (C) 1992-2026 Paul Boersma, Erez Volk, yjzxkxdn. GPL-3.0-or-later.
from pathlib import Path
import math
import os
import subprocess
import sys

base = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(base.parents[1])); import tope; tope.pon()  # tope de memoria para esta prueba y los programas que lanza
praat = base.parents[3] / 'Praat.exe'
rust = Path(os.environ.get('CARGO_TARGET_DIR','D:/Rust/obra/nada-editores')) / 'release/examples/compara.exe'  # Uso: compara.exe [el nombre de la prueba] argumentos
partes = [
    [(1,60,.25,.12,.38), (.125,101,.137,.05,.43), (2,30,.33,.25,.45)],
    [(1,60,0,0,.5), (1,60,.5,.249999,.250001), (1e-9,16,.01,0,.03),
     (1e5,180,.48,.46,.5), (0,60,.25,.12,.38)]
]
etiquetas = ['cruce','F0','media F0','min F0','max F0','I','media I','min I','max I']
for i in range(1,6):
    etiquetas.extend([f'F{i}',f'media F{i}',f'B{i}'])

def ejecutar(cmd):
    p = subprocess.run(cmd,capture_output=True,encoding='utf8',timeout=120)
    if p.returncode:
        raise ValueError(p.stderr or p.stdout)
    valores = [float('nan') if s == '--undefined--' else float(s) for s in p.stdout.split()]
    if len(valores) != len(etiquetas):
        raise ValueError(p.stdout)
    return valores

def parte(n):
    iguales = indefinidos = diferencias = errores = 0
    for caso in partes[n-1]:
        args = list(map(str,caso))
        try:
            ref = ejecutar([praat,'--run','--utf8','--no-pref-files',base/'pruebas/objetos.praat',*args])
            # El editor no mueve el cursor si no hay cruce.
            if math.isnan(ref[0]):
                ref[0] = caso[2]
            res = ejecutar([rust,'compara',*args])
        except (ValueError,subprocess.TimeoutExpired) as exc:
            errores += 1
            print(caso,exc)
            continue
        for nombre,x,y in zip(etiquetas,ref,res):
            if math.isnan(x) and math.isnan(y):
                indefinidos += 1
            elif x.hex() == y.hex():
                iguales += 1
            else:
                print(caso,nombre,x,y)
                diferencias += 1
    print(n,iguales,'exactos',indefinidos,'indefinidos coincidentes',diferencias,'diferencias',errores,'casos con error')
    return diferencias+errores

if __name__ == '__main__':
    sys.exit(bool(sum(parte(int(n)) for n in sys.argv[1:] or [1,2])))
