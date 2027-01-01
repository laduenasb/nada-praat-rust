# SPDX-License-Identifier: GPL-3.0-or-later
"""Prueba reparación de nombres cargados, con objetos sintéticos hechos a mano.

Uso: python -B pruebas/voz_lectura.py [--solo-praat]
"""
from argparse import ArgumentParser
from pathlib import Path
from struct import pack
import subprocess
from tempfile import TemporaryDirectory

from hilos import PRAAT, RUST

EN = "English (Great Britain)"
ES = "Spanish (Spain)"
CASOS = [
    ("antiguo", 0, "English", "default", None, (EN, "Male1", EN)),
    ("antiguo-codigo", 0, "en", "f4", None, (EN, "Female4", EN)),
    ("mayusculas", 1, "english (Great Britain)", "male1", "english (Great Britain)", (EN, "Male1", EN)),
    ("fonemas", 1, "Default", "f2", "roa/es", (EN, "Female2", ES)),
    ("codigo-completo", 1, "gmw/en", "Female5", "es", (EN, "Female5", ES)),
    ("idioma-invalido", 1, "idioma_inexistente", "Male1", EN, "Unknown language “idioma_inexistente”"),
    ("voz-invalida", 0, EN, "voz_inexistente", None, "Unknown voice “voz_inexistente”"),
    ("fonemas-invalidos", 1, EN, "Male1", "fonemas_inexistentes", "Unknown language “fonemas_inexistentes”"),
]


def cadena(valor, largo):
    datos = valor.encode("ascii")
    return len(datos).to_bytes(largo, "big") + datos


def escribe(carpeta, caso, coleccion, binario):
    nombre, version, idioma, voz, fonemas, _ = caso
    clase = "SpeechSynthesizer 1" if version else "SpeechSynthesizer"
    archivo = carpeta / f"{nombre}-{int(coleccion)}-{int(binario)}.objeto"
    nombres = ("1", idioma, voz, fonemas) if version else (idioma, voz)
    if binario:
        datos = b"".join(cadena(s, 2) for s in nombres)
        datos += pack(">d" if version else ">i", 175)
        datos += pack(">hhddddhB", 3, 1, 44100, 0.01, 1, 1, 2, 1)
        if coleccion:
            datos = pack(">i", 1) + cadena(clase, 1) + cadena("sonda", 2) + datos
        archivo.write_bytes(b"ooBinaryFile" + cadena("Collection" if coleccion else clase, 1) + datos)
    else:
        datos = [*(f'"{s}"' for s in nombres), "175", "3", "1", "44100", "0.01", "1", "1", "2",
                 "<yes>" if version else "1"]
        if coleccion:
            datos[:0] = ["1", f'"{clase}"', '"sonda"']
        archivo.write_text(f'File type = "ooTextFile"\nObject class = "{ "Collection" if coleccion else clase }"\n\n'
                           + "\n".join(datos) + "\n", encoding="ascii")
    return archivo.name


def coteja(exe, guion, esperado):
    p = subprocess.run([exe, "--run", "--utf8", "--no-pref-files", "--no-plugins", guion],
                       cwd=guion.parent, capture_output=True, timeout=25, check=False)
    salida = p.stdout.decode("utf-8-sig").splitlines()
    assert p.returncode == 0 and salida == esperado, (exe.name, p.stderr.decode("utf-8", "replace"), salida, esperado)


def principal():
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("--solo-praat", action="store_true")
    args = parser.parse_args()
    with TemporaryDirectory(prefix="nada-voz-lectura-") as tmp:
        carpeta = Path(tmp)
        guion = carpeta / "comprueba.praat"
        lineas, esperado = [], []
        for caso in CASOS:
            for coleccion in (False, True):
                for binario in (False, True):
                    archivo = escribe(carpeta, caso, coleccion, binario)
                    lectura = f'Read from file: "{archivo}"'
                    resultado = caso[-1]
                    if isinstance(resultado, str):
                        lineas.extend([f"asserterror {resultado}", lectura])
                        continue
                    lineas.extend([
                        lectura,
                        "idioma$ = Get language name",
                        "voz$ = Get voice name",
                        "fonemas$ = Get phoneme set name",
                        'appendInfoLine: idioma$, "|", voz$, "|", fonemas$',
                        "Remove",
                    ])
                    esperado.append("|".join(resultado))
        lineas.append('appendInfoLine: "Lecturas comprobadas"')
        esperado.append("Lecturas comprobadas")
        guion.write_text("\n".join(lineas) + "\n", encoding="utf-8-sig")
        for exe in ((PRAAT,) if args.solo_praat else (PRAAT, RUST)):
            coteja(exe, guion, esperado)
            print(f"{exe.name}: {len(CASOS) * 4} lecturas comprobadas")


if __name__ == "__main__":
    principal()
