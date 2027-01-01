# SPDX-License-Identifier: GPL-3.0-or-later
"""Compara el dibujo de los dos aprendizajes de OTGrammar y prueba Escape.

Desde editores: python -B pruebas/monitor_gramaticas.py [completo limitado multinivel]
CARGO_TARGET_DIR puede indicar dónde está compilada la interfaz de Rust.
"""

import sys
import time
from pathlib import Path
from tempfile import TemporaryDirectory

from ventanas_editores import C, Sesion, arbol, captura, compara, elige, praat, rust, u

TOTAL = 10_000_000
ANCHO = 48
GRISES = tuple(bytes([int(i * 255 / 14)] * 3) for i in (1, 2))


def guion(nombre, distribucion):
    if nombre == "multinivel":
        return (
            f'gramatica = Read from file: "{distribucion.with_suffix(".OTMulti").as_posix()}"\n'
            f'pares = Read from file: "{distribucion.with_suffix(".PairDistribution").as_posix()}"\n'
            'selectObject: gramatica, pares\n'
            f'Learn: 0, "Symmetric all", "forward", 1, {TOTAL}, 0.1, 1, 0, 100000\n'
            'assert numberOfSelected("Table") = 1\n'
            'writeInfoLine: "Aprendizaje interrumpido"\n'
        )
    inicio = "gramatica = Create NoCoda grammar\n"
    if nombre == "completo":
        aprendizaje = (
            "pares = To PairDistribution: 1, 0\n"
            "selectObject: gramatica, pares\n"
            "asserterror Interrupted!\n"
            f'Learn: 0, "Symmetric all", 1, {TOTAL}, 0.1, 1, 0, 1, 1\n'
        )
    else:
        aprendizaje = (
            f'salidas = Read from file: "{distribucion.as_posix()}"\n'
            "selectObject: gramatica, salidas\n"
            f'Learn from partial outputs: 1, 0, "Symmetric all", 1, {TOTAL}, 0.1, 1, 0, 1, 1, 10000\n'
            'assert numberOfSelected("OTHistory") = 1\n'
            "filas = Get number of rows\n"
            "final = Get value: filas, 1\n"
            "assert final = 0\n"
        )
    return inicio + aprendizaje + 'writeInfoLine: "Aprendizaje interrumpido"\n'


def inicia(sesion, texto):
    antes = {h for _, h in sesion.p.tapa()}
    elige(sesion.p, sesion.h, "Praat", "New Praat script")
    editor = sesion.nueva(antes, "guion")
    campo = next(x[5] for x in arbol(editor) if "edit" in x[1].lower())
    pon = C.WINFUNCTYPE(C.c_ssize_t, C.c_void_p, C.c_uint, C.c_void_p, C.c_wchar_p)(("SendMessageW", u))
    pon(campo, 12, None, texto.replace("\n", "\r\n"))
    elige(sesion.p, editor, "Run")


def registra_prefijo(programa, monitor, grises=GRISES):
    """Espera a que el dibujo cubra un prefijo comparable a cualquier ritmo."""
    limite = time.monotonic() + 15
    while time.monotonic() < limite:
        assert programa.vivo() and monitor in {h for _, h in programa.tapa()}, "El monitor se cerró antes de capturar"
        areas = [h for _, clase, _, _, _, h in arbol(monitor) if "DrawingArea" in clase]
        if areas:
            assert len(areas) == 1, areas
            ancho, alto, rgb = captura(areas[0])
            derecha = [0, 0]
            tintas = [0, 0]
            for j in range(0, len(rgb), 3):
                gris = rgb[j:j + 3]
                if gris in grises:
                    i = grises.index(gris)
                    x = (j // 3) % ancho
                    derecha[i] = max(derecha[i], x)
                    tintas[i] += x < ANCHO
            if min(derecha) >= ANCHO and min(tintas) > 10:
                filas = [rgb[y * ancho * 3 : (y * ancho + ANCHO) * 3] for y in range(alto)]
                return ANCHO, alto, b"".join(filas)
        time.sleep(0.04)
    raise AssertionError("El monitor no dibujó los dos rankings dentro del plazo")


def termina(sesion, monitor):
    assert u.PostMessageW(monitor, 0x100, 0x1b, 0), "No se pudo pulsar Escape"
    limite = time.monotonic() + 15
    while time.monotonic() < limite:
        assert sesion.p.vivo(), "El programa se cerró tras Escape"
        ventanas = sesion.p.tapa()
        if any(titulo == "Praat Info" for titulo, _ in ventanas):
            assert (sesion.info() or "").strip() == "Aprendizaje interrumpido"
            assert all(h != monitor for _, h in ventanas), "El monitor sigue visible"
            return
        for titulo, h in ventanas:
            if titulo == "Message" or titulo == "Praat error":
                controles = arbol(h)
                assert any("interrupt" in x[2].lower() for x in controles), controles
                boton = next(x[5] for x in controles if x[1] == "Button" and x[2] == "OK")
                u.PostMessageW(boton, 0xf5, 0, 0)  # BM_CLICK del aviso que conserva la historia.
        time.sleep(0.04)
    raise AssertionError(f"El guion no terminó después de Escape: {[titulo for titulo, _ in sesion.p.tapa()]}")


def recoge(programa, nombre, distribucion):
    with programa(f"otgrammar-{nombre}-{programa.__name__}") as p:
        sesion = Sesion(p, "monitor de OTGrammar")
        inicia(sesion, guion(nombre, distribucion))
        try:
            monitor = p.ventana("Work in progress", 15)
        except SystemExit as e:
            avisos = [x[2] for titulo, h in p.tapa() if titulo == "Message" for x in arbol(h) if x[2]]
            raise AssertionError(f"{programa.__name__} {nombre}: {e}; {avisos}") from e
        grises = tuple(bytes([gris] * 3) for gris in (85, 170)) if nombre == "multinivel" else GRISES
        foto = registra_prefijo(p, monitor, grises)
        termina(sesion, monitor)
        print(programa.__name__, nombre, "dos rankings y cancelación comprobados", flush=True)
        return foto


if __name__ == "__main__":
    casos = sys.argv[1:] or ["completo", "limitado", "multinivel"]
    if set(casos) - {"completo", "limitado", "multinivel"}:
        raise SystemExit("Los casos son completo, limitado y multinivel")
    diferencias = 0
    with TemporaryDirectory(prefix="nada-monitor-") as carpeta:
        distribucion = Path(carpeta, "salidas.Distributions")
        distribucion.write_text(
            'File type = "ooTextFile"\nObject class = "Distributions"\n\n1\n"peso"\n1\n"pa"\n1\n',
            encoding="ascii",
        )
        if "multinivel" in casos:
            distribucion.with_suffix(".OTMulti").write_text(
                'File type = "ooTextFile"\nObject class = "OTMulti 2"\n\n<OptimalityTheory>\n0\n3\n'
                '"C1" 100 100 1\n"C2" 95 95 1\n"C3" 90 90 1\n1\n"a b" 0 0 0\n', encoding="ascii",
            )
            distribucion.with_suffix(".PairDistribution").write_text(
                'File type = "ooTextFile"\nObject class = "PairDistribution"\n\n1\n"a"\n"b"\n1\n', encoding="ascii",
            )
        for nombre in casos:
            a, b = (recoge(programa, nombre, distribucion) for programa in (praat, rust))
            diferencias += compara({f"foto {nombre}": a}, {f"foto {nombre}": b})
    raise SystemExit(int(bool(diferencias)))
