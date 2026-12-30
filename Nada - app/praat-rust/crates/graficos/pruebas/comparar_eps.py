# SPDX-License-Identifier: GPL-3.0-or-later
"""Prueba de dibujos sintéticos. La importación instala el tope de memoria."""
from archivos_picture import CARPETA, PRAAT, RUST, CASOS, TemporaryDirectory, Path, subprocess
import csv
import os
import re
import sys

os.environ["NADA_SIN_AUDIO"] = "1"
ORDENES = ("Save as EPS file", "Save as fontless EPS file (XIPA)",
           "Save as fontless EPS file (SILIPA)")
DIBUJOS = {"vacio": "", **CASOS, "ascii": 'Text top: "yes", "Nada"',
           "circulo": "Draw circle: 0.5, 0.5, 0.25",
           "ipa": r'Text top: "yes", "\sw \sh \ng"',
           "fonetica": r'Text top: "yes", "a\sr\l~\sw"',
           "ligaduras": 'Text top: "no", "fi fl fi"',
           "elipse": 'Draw ellipse: 0.1, 0.9, 0.2, 0.8',
           "relleno": 'Paint ellipse: "green", 0.1, 0.9, 0.2, 0.8',
           "arco": 'Draw arc: 0.5, 0.5, 0.25, 20, 75',
           "flecha": 'Draw arrow: 0.1, 0.2, 0.8, 0.7',
           "doble": 'Draw two-way arrow: 0.1, 0.2, 0.8, 0.7',
           "funcion": 'Draw function: 0, 1, 40, "x^2"',
           "redondo": 'Draw rounded rectangle: 0.1, 0.9, 0.2, 0.8, 3',
           "redondo_color": 'Paint rounded rectangle: "red", 0.1, 0.9, 0.2, 0.8, 3',
           "estilos": 'Text top: "no", "%%Italic% ##Bold# (abc)"',
           "punteado": 'Dotted line\nLine width: 2\nDraw line: 0.1, 0.1, 0.9, 0.9'}


def exporta(exe, carpeta, dibujo, orden):
    guion = carpeta / "dibujo.praat"
    destino = carpeta / "dibujo.eps"
    if destino.exists():
        raise FileExistsError(destino)
    guion.write_text(dibujo + '\n' + orden + ': "dibujo.eps"\n', encoding="utf8")
    p = subprocess.run([exe, "--run", "--utf8", "--no-pref-files", "--no-plugins",
                        "--FULL-TRUST", guion], cwd=carpeta, capture_output=True, timeout=20)
    if p.returncode:
        raise RuntimeError(p.stderr.decode("utf8", "replace")[:300])
    datos = destino.read_bytes()
    destino.unlink()
    if not datos.startswith(b"%!PS-Adobe-"):
        raise ValueError("Cabecera EPS ausente")
    # ctime cambia entre procesos. Exigir el formato y conservar los saltos.
    normalizado, n = re.subn(
        rb"(?m)^%%CreationDate: [A-Z][a-z]{2} [A-Z][a-z]{2} [ 0-9]\d \d\d:\d\d:\d\d \d{4}(?=\r?$)",
        b"%%CreationDate: <ctime>", datos)
    if n != 1:
        raise ValueError(f"{exe.name}: fecha EPS inesperada {datos[130:205]!r}")
    return normalizado


def compara(dibujos, registro=None):
    fallos = 0
    if registro is not None:
        registro.write_bytes(b"clases\torden\tprueba\tcomparaciones\n")
    with TemporaryDirectory(dir=CARPETA, prefix="nada-eps-") as tmp:
        for orden in ORDENES:
            previos = fallos
            for nombre, dibujo in dibujos.items():
                try:
                    a, b = (exporta(exe, Path(tmp), dibujo, orden) for exe in (PRAAT, RUST))
                    if a == b:
                        print(orden, nombre, "igual salvo fecha")
                        continue
                    i = next((i for i, (x, y) in enumerate(zip(a, b)) if x != y), min(len(a), len(b)))
                    print(orden, nombre, "diferencia", i, len(a), len(b), a[i:i+65], b[i:i+65])
                except (OSError, RuntimeError, ValueError, subprocess.TimeoutExpired) as error:
                    print(orden, nombre, error)
                fallos += 1
            if registro is not None and fallos == previos:
                with registro.open("a", encoding="utf8", newline="") as f:
                    csv.writer(f, delimiter="\t", lineterminator="\n").writerow(
                        ["[Picture/File]", orden, Path(__file__).name, len(dibujos)])
    print(f"{len(ORDENES) * len(dibujos) - fallos} dibujos iguales salvo fecha, {fallos} diferencias")
    return int(bool(fallos))


if __name__ == "__main__":
    sys.exit(compara(DIBUJOS, Path(__file__).with_suffix(".tsv")))
