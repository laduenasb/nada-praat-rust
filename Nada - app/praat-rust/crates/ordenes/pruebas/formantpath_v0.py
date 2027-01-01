# SPDX-License-Identifier: GPL-3.0-or-later
"""Coteja la lectura de FormantPath v0 con Praat y el límite de memoria de hilos.py."""
from pathlib import Path
from struct import pack
import subprocess
from tempfile import TemporaryDirectory

from hilos import PRAAT, RUST

NOMBRE = b'FormantPath'
TRAYECTORIAS = ((1, 1, 2, 2, 1, 2), (2,))
CIERRES = (3300.0, 3500.0)
FRECUENCIAS = (620.0, 740.0)


def escribe_fixtures(carpeta, candidatos):
    n = len(candidatos)
    dominio = (0.0, n / 4.0, n, 0.25, 0.125)
    datos = [*dominio, len(CIERRES)]
    cuerpo = pack('>ddiddi', *datos)
    for frecuencia in FRECUENCIAS:
        datos.extend([*dominio, 1])
        cuerpo += pack('>ddiddh', *dominio, 1)
        for _ in candidatos:
            datos.extend((0.1, 1, frecuencia, 60.0))
            cuerpo += pack('>dhdd', 0.1, 1, frecuencia, 60.0)
    datos.extend((*CIERRES, *candidatos))
    cuerpo += pack(f'>dd{n}i', *CIERRES, *candidatos)
    texto = carpeta / 'antiguo.FormantPath'
    texto.write_text('File type = "ooTextFile"\nObject class = "FormantPath"\n\n'
                     + '\n'.join(map(str, datos)) + '\n', encoding='ascii')
    binario = carpeta / 'antiguo.FormantPathBin'
    binario.write_bytes(b'ooBinaryFile' + bytes([len(NOMBRE)]) + NOMBRE + cuerpo)
    return texto, binario


def corre(exe, guion):
    p = subprocess.run([exe, '--run', '--utf8', '--no-pref-files', '--no-plugins', guion],
                       cwd=guion.parent, capture_output=True, timeout=20, check=False)
    assert p.returncode == 0, (exe.name, p.stderr.decode('utf8', 'replace'))
    return p.stdout.decode('utf-8-sig').splitlines()


def main():
    with TemporaryDirectory(prefix='nada-formantpath-v0-') as tmp:
        carpeta = Path(tmp)
        guion = carpeta / 'extrae.praat'
        for trayectoria in TRAYECTORIAS:
            esperado = ['2', str(len(trayectoria)), *(f'{FRECUENCIAS[i - 1]:.3f}' for i in trayectoria)]
            for fixture in escribe_fixtures(carpeta, trayectoria):
                guion.write_text(f'''Read from file: "{fixture.name}"
n = Get number of candidates
writeInfoLine: n
Extract Formant
n = Get number of frames
appendInfoLine: n
for i to n
    t = Get time from frame number: i
    valor = Get value at time: 1, t, "Hertz", "Linear"
    appendInfoLine: fixed$ (valor, 3)
endfor
''', encoding='ascii')
                for exe in (PRAAT, RUST):
                    salida = corre(exe, guion)
                    assert salida == esperado, (exe.name, fixture.name, esperado, salida)
                print(f'{fixture.suffix}: {len(trayectoria)} frecuencias esperadas en ambos programas')
        fixture, _ = escribe_fixtures(carpeta, TRAYECTORIAS[0])
        guion.write_text(f'''Read from file: "{fixture.name}"
Path finder: 1, 1, 0, 1, 5, 0.035, {{ 1 }}, 1.25
Extract Formant
v = Get value at time: 1, 0.625, "Hertz", "Linear"
writeInfoLine: fixed$ (v, 3)
''', encoding='ascii')
        for exe in (PRAAT, RUST):
            assert corre(exe, guion) == ['620.000'], exe.name
        print('Path finder: 620 Hz en ambos programas después de recalcular la ruta')


if __name__ == '__main__':
    main()
