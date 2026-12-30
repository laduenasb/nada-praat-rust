# SPDX-License-Identifier: GPL-3.0-or-later
"""Compara las páginas visibles de las órdenes HELP de Praat y Rust.

Desde crates/editores ejecutar python -B pruebas/ayudas.py [filtro]
No guarda imágenes. Un filtro no sustituye el informe completo.
"""
import csv
import hashlib
import tempfile
import wave
from pathlib import Path
from ventanas_editores import (Sesion, arbol, captura, clase, elige, envia, menus,
                               pon, praat, pulsa, re, rust, sys, time, WM_CLOSE)

RAIZ = Path(__file__).resolve().parents[3]
DATOS = RAIZ / 'crates/ordenes/pruebas/datos'
sys.path.insert(0, str(DATOS.parent))
from objetos import CREA, PROPIO


def casos():
    with (RAIZ / 'cobertura/ordenes.tsv').open(encoding='utf8') as f:
        for fila in csv.DictReader(f, delimiter='\t'):
            fn = fila['función de Praat']
            if fn.startswith('HELP_') and fn != 'HELP_SaveManualToHtmlFolder':
                yield fila['clases'], fila['orden'], fn


def guion_para(k, orden, tmp):
    if k == 'LongSound':
        archivo = tmp / 'silencio.wav'
        if not archivo.exists():
            with wave.open(str(archivo), 'wb') as w:
                w.setparams((1, 2, 8000, 0, 'NONE', 'NONE'))
                w.writeframes(bytes(16000))
        return f'Open long sound file: "{archivo}"\n{orden}\n'
    if k in ('SpeechRecognizer', 'Index'):
        archivo = tmp / (k + '.txt')
        datos = '"tiny"\n"en"' if k == 'SpeechRecognizer' else '<exists>\n0\n0'
        archivo.write_text(f'File type = "ooTextFile"\nObject class = "{k}"\n\n{datos}\n', encoding='utf8')
        return f'Read from file: "{archivo}"\nassert numberOfSelected("{k}") = 1\n{orden}\n'
    if k not in CREA:
        return None
    def ruta(m):
        archivo = (DATOS / m[1]).resolve()
        assert archivo.is_relative_to(DATOS) and archivo.is_file(), archivo
        return f'Read from file: "{archivo}"'
    ejemplo = CREA[k][0]
    if k == 'Procrustes':
        # La muestra común supone que los identificadores vuelven a empezar en 1.
        ejemplo = PROPIO['CONVERT_ONE_AND_ONE_TO_ONE__Configuration_Procrustes_to_Configuration'][k][0]
    crea = re.sub(r'Read from file: "([^"]+)"', ruta, ejemplo)
    return crea + '\n' + orden + '\n'


def pagina(s, editor, campo, caso, tmp):
    k, orden, fn = caso
    # fon/praat_uvafon_init.cpp, #ifdef macintosh. Evita probar dos veces
    # la misma entrada de ApplicationHelp al resolver el título «Praat Intro».
    if k == '[Objects/Help]' and orden in ('Objects window help', 'Praat Intro', 'Search Praat manual'):
        return 'solo macOS'
    if fn == 'HELP_SearchManual_Picture':
        s.orden(s.p.ventana('Praat Picture'), 'Search Praat manual...', c={'Search for strings': 'pitch'})
    elif k.startswith('['):
        h = s.p.ventana('Praat Picture') if k.startswith('[Picture/') else s.h
        titulo = next((t.split('\t')[0].strip() for _, t, _, i in menus(h)
                       if i and t.split('\t')[0].strip().rstrip('.') == orden.rstrip('.')), None)
        if not titulo:
            return 'sin menú'
        elige(s.p, h, titulo)
    else:
        guion = guion_para(k, '' if k == 'HMM' else orden, tmp)
        if not guion:
            return 'sin objeto'
        pon(campo, guion.replace('\n', '\r\n'))
        elige(s.p, editor, 'Run')
        if k == 'HMM':
            # El nombre en praat_HMM_init.cpp termina en un espacio.
            s.p.calma(editor)
            pulsa(s.p, s.h, 'HMM help ')
    limite = time.monotonic() + 4
    while time.monotonic() < limite:
        for nombre, h in s.p.tapa():
            if clase(h) == '#32770':
                error = ' '.join(x[2] for x in arbol(h) if x[1] == 'Static')
                envia(h, WM_CLOSE)
                return 'aviso ' + ' '.join(error.split())[:140]
            if nombre != 'Praat Manual':
                continue
            try:
                s.p.calma(h)
                area = next(x[5] for x in arbol(h) if 'DrawingArea' in x[1])
                envia(area, 0xF)
                s.p.calma(h)
                w, alto, rgb = captura(area)
                if len(set(rgb)) < 2 or rgb.count(b'\xff\xff\xff') > w * alto - 100:
                    return 'sin contenido'
                return f'{w}x{alto} ' + hashlib.sha256(rgb).hexdigest()
            finally:
                envia(h, WM_CLOSE)
                s.p.calma(s.h)
        time.sleep(.05)
    return 'sin página'


def lote(programa, grupo):
    with tempfile.TemporaryDirectory(dir='D:/Nada-pruebas', prefix='ayudas-') as tmp, programa('ayudas-' + programa.__name__) as p:
        s = Sesion(p, 'ayudas')
        antes = {h for _, h in p.tapa()}
        elige(p, s.h, 'Praat', 'New Praat script')
        editor = s.nueva(antes, 'guion')
        campo = next(x[5] for x in arbol(editor) if 'edit' in x[1].lower())
        for caso in grupo:
            try:
                yield pagina(s, editor, campo, caso, Path(tmp))
            except (AssertionError, StopIteration, SystemExit) as e:
                yield 'fallo ' + repr(e)


def compara(grupo):
    # No mezclar los escritorios de los dos procesos en el mismo hilo.
    a = list(lote(praat, grupo))
    b = list(lote(rust, grupo))
    for caso, original, nuevo in zip(grupo, a, b, strict=True):
        estado = 'revisar'
        if original == nuevo:
            if re.fullmatch(r'\d+x\d+ [0-9a-f]{64}', original):
                estado = 'igual'
            elif original == 'solo macOS':
                estado = 'otra plataforma'
            elif original.startswith('aviso Page ') and 'not found.' in original:
                estado = 'página ausente en ambos'
        yield (*caso, estado, original, nuevo)


if __name__ == '__main__':
    filtro = sys.argv[1] if len(sys.argv) > 1 else ''
    pendientes = [c for c in casos() if re.search(filtro, '\t'.join(c))]
    if not pendientes:
        sys.exit('Sin casos')
    filas = []
    for inicio in range(0, len(pendientes), 10):
        for fila in compara(pendientes[inicio:inicio + 10]):
            filas.append(fila)
            print(*fila[:2], fila[3], *(fila[4:] if fila[3] != 'igual' else ()), flush=True)
    if not filtro:
        with Path(__file__).with_suffix('.tsv').open('w', encoding='utf8', newline='') as f:
            w = csv.writer(f, delimiter='\t', lineterminator='\n')
            w.writerow(['clases', 'orden', 'función', 'resultado', 'Praat', 'Rust'])
            w.writerows(filas)
    bien = sum(r[3] == 'igual' for r in filas)
    print(bien, 'de', len(filas), 'iguales')
    sys.exit(int(bien != len(filas)))
