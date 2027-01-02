"""Deja correr como mucho dos tareas pesadas a la vez entre todos los agentes.

    python -B herramientas/turno.py orden argumentos…

Espera un hueco, lanza la orden y devuelve su código. El hueco se suelta solo si el proceso muere.
"""
import msvcrt, pathlib, subprocess, sys, tempfile, time
def turno():
    while True:
        for i in range(2):
            f = open(pathlib.Path(tempfile.gettempdir()) / f'nada-turno-{i}', 'a+')
            try:
                f.seek(0); msvcrt.locking(f.fileno(), msvcrt.LK_NBLCK, 1); return f
            except OSError: f.close()
        time.sleep(1)
if __name__ == '__main__':
    hueco = turno()
    sys.exit(subprocess.call(sys.argv[1:]))
