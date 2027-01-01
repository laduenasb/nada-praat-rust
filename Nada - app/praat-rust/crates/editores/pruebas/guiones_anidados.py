# SPDX-License-Identifier: GPL-3.0-or-later
"""Compara runScript anidado con dos editores abiertos en un escritorio oculto."""

from pathlib import Path
from tempfile import TemporaryDirectory

from ventanas_editores import Sesion, compara, guion, praat, rust


def prueba(programa, hijo, hijo_con_error):
    with programa(f"guiones-anidados-{programa.__name__}") as p:
        s = Sesion(p, "guiones anidados")
        guion(s, '''Create Sound as pure tone: "uno", 1, 0, 0.6, 8000, 220, 0.2, 0.01, 0.01
Create Sound as pure tone: "dos", 1, 0, 0.7, 8000, 330, 0.2, 0.01, 0.01
''')
        s.elige(1)
        primero = s.editor()
        s.elige(2)
        s.editor()
        guion(s, '''editor Sound uno
Select: 0.1, 0.3
endeditor
editor Sound dos
Select: 0.4, 0.5
endeditor
''')
        for nombre, propietario, entrada in [
            ("desde Objetos", None, "editor Sound uno\n"),
            ("desde el editor", primero, ""),
        ]:
            guion(s, entrada + f'''antes = Get start of selection
writeInfoLine: "padre ", antes
runScript: "{hijo.as_posix()}"
despues = Get start of selection
appendInfoLine: "vuelta al padre ", despues
endeditor
duracion = Get total duration
appendInfoLine: "objetos ", duracion
''', propietario)
            salida = (s.info() or "").strip().splitlines()
            esperado = [
                "padre 0.1", "hijo 0.1", "nieto 0.4",
                "vuelta al hijo 0.5", "vuelta al padre 0.1", "objetos 0.7",
            ]
            assert salida == esperado, (programa.__name__, nombre, salida, s.r.get("avisos"))
            s.r[nombre] = salida
        guion(s, f'''editor Sound uno
asserterror Unknown variable
runScript: "{hijo_con_error.as_posix()}"
inicio = Get start of selection
fin = Get end of selection
appendInfoLine: "recuperado A ", inicio, "|", fin
endeditor
duracion = Get total duration
appendInfoLine: "objetos ", duracion
''')
        salida = (s.info() or "").strip().splitlines()
        assert salida == ["nieto en B 0.4", "recuperado A 0.1|0.3", "objetos 0.7"], (
            programa.__name__, salida, s.r.get("avisos"),
        )
        s.r["error en el nieto"] = salida
        return {k: s.r[k] for k in ("desde Objetos", "desde el editor", "error en el nieto")}


if __name__ == "__main__":
    with TemporaryDirectory(prefix="nada-guiones-") as carpeta:
        nieto = Path(carpeta, "nieto.praat")
        nieto.write_text('''valor = Get start of selection
appendInfoLine: "nieto ", valor
''', encoding="ascii")
        hijo = Path(carpeta, "hijo.praat")
        hijo.write_text(f'''inicio = Get start of selection
appendInfoLine: "hijo ", inicio
editor Sound dos
runScript: "{nieto.as_posix()}"
actual = Get end of selection
appendInfoLine: "vuelta al hijo ", actual
endeditor
''', encoding="ascii")
        nieto_con_error = Path(carpeta, "nieto_con_error.praat")
        nieto_con_error.write_text('''inicio = Get start of selection
writeInfoLine: "nieto en B ", inicio
valor = variable_inexistente
''', encoding="ascii")
        hijo_con_error = Path(carpeta, "hijo_con_error.praat")
        hijo_con_error.write_text(f'''editor Sound dos
runScript: "{nieto_con_error.as_posix()}"
endeditor
''', encoding="ascii")
        original = prueba(praat, hijo, hijo_con_error)
        traduccion = prueba(rust, hijo, hijo_con_error)
    raise SystemExit(int(bool(compara(original, traduccion))))
