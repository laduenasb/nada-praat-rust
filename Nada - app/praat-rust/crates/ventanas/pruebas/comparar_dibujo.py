# SPDX-License-Identifier: GPL-3.0-or-later
"""Dibuja lo mismo en la ventana Picture de Praat.exe y en la de Rust y compara los píxeles. Las capturas quedan en D:/Nada-pruebas/lead-ventanas."""
import sys
from ventanas import *
from comparar import selecciona, mira
def pon(h, v): b = C.create_unicode_buffer(v); u.SendMessageTimeoutW(h, 12, 0, C.addressof(b), 2, 5000, C.byref(C.c_size_t()))
def rellena(p, d, campos):
    """campos: {parte de la etiqueta: valor}. El control es el que va justo a la derecha de la etiqueta."""
    a = [x for x in arbol(d)]
    for n, v in campos.items():
        e = next(x for x in a if x[1] == 'Static' and x[2].startswith(n)); y = e[3][1]
        if v is None: continue
        if isinstance(v, tuple):   # un intervalo: dos casillas en la misma línea
            for c, w in zip(sorted((x for x in a if x[1] == 'Edit' and abs(x[3][1] - y) < 6), key=lambda x: x[3][0]), v): pon(c[5], w)
            continue
        pon(min((x for x in a if x[1] in ('Edit', 'Button') and x[0] == e[0] and x[3][1] >= y - 3), key=lambda x: x[3][1])[5], v)
def marca(p, d, titulo):
    x = next(x for x in arbol(d) if x[1] == 'Button' and x[2] == titulo); u.PostMessageW(x[5], 0xF5, 0, 0); time.sleep(.1)
def orden(p, v, h, camino, campos=None, desde=None):
    if desde: elige_boton(p, v, desde, camino[-1])
    else: elige(p, v, *camino)
    if campos is not None:
        t = time.time()
        while time.time() - t < 10:
            q = [(a, x) for a, x in p.tapa() if a not in ('Praat Objects', 'Praat Picture', '') and not a.startswith('UAC') and clase(x) != '#32768']
            if q: break
            time.sleep(.03)
        else: raise SystemExit(f'no sale el formulario de {camino}')
        d = q[0][1]; p.calma(d)
        for k in campos.pop('marca', []): marca(p, d, k)
        rellena(p, d, campos); pulsa(p, d, 'OK')
    p.calma(h); time.sleep(.1)
    m = [(a, [x[2] for x in arbol(x)]) for a, x in p.tapa() if a not in ('Praat Objects', 'Praat Picture', '') and not a.startswith('UAC')]
    if m: raise SystemExit(f'{camino}: ha quedado {m}')
def escenas(p, h, d):
    P = lambda *c, **k: orden(p, d, h, c, k.get('c'), k.get('desde'))
    O = lambda *c, **k: orden(p, h, h, c, k.get('c'), k.get('desde'))
    limpia = lambda: P('Edit', 'Erase all')
    ejes = lambda: P('Margins', 'Axes...', c={'Left and right': ('0', '1'), 'Bottom and top': ('0', '1')})
    O('New', 'Create Sound as pure tone...', c={'End time': '0.05'})
    selecciona(p, h, [1]); O('Draw...', desde='Draw', c={}); yield 'onda'
    limpia()
    P('Margins', 'Draw inner box'); P('Margins', 'Text top...', c={'Text': 'Hola \\sw\\ng\\ae a_1 b^2 %%cur% ##neg# αβγ'}); P('Margins', 'Marks left every...', c={}); P('Margins', 'Marks bottom...', c={'Number of marks': '5'}); yield 'texto y marcas'
    limpia(); ejes()
    for t in ('Solid line', 'Dotted line', 'Dashed line', 'Dashed-dotted line'):
        P('Pen', t); n = {'Solid line': .1, 'Dotted line': .3, 'Dashed line': .5, 'Dashed-dotted line': .7}[t]
        P('World', 'Draw line...', c={'From x': '0', 'From y': str(n), 'To x': '1', 'To y': str(n + .15)})
    P('Pen', 'Solid line'); yield 'rayas'
    limpia(); ejes()
    P('World', 'Paint rounded rectangle...', c={'Colour': '{0.9, 0.7, 0.2}', 'From x': '0.05', 'To x': '0.45', 'From y': '0.55', 'To y': '0.95'}); P('World', 'Paint circle...', c={'Colour': 'Lime', 'Centre x': '0.7', 'Centre y': '0.7', 'Radius': '0.13'})
    P('World', 'Paint ellipse...', c={'Colour': 'Teal', 'From x': '0.6', 'To x': '0.97', 'From y': '0.03', 'To y': '0.31'}); P('World', 'Paint rectangle...', c={'Colour': '0.8', 'From x': '0.031', 'To x': '0.317', 'From y': '0.043', 'To y': '0.379'})
    P('Pen', 'Line width...', c={'Line width': '3'}); P('World', 'Draw rectangle...', c={'From x': '0.1', 'To x': '0.4', 'From y': '0.1', 'To y': '0.4'}); P('World', 'Draw ellipse...', c={'From x': '0.35', 'To x': '0.93', 'From y': '0.27', 'To y': '0.77'}); P('World', 'Draw circle...', c={'Centre x': '0.5', 'Centre y': '0.5', 'Radius': '0.19'})
    P('Pen', 'Line width...', c={'Line width': '1'}); P('World', 'Draw arrow...', c={'From x': '0.13', 'From y': '0.9', 'To x': '0.87', 'To y': '0.17'}); P('World', 'Draw two-way arrow...', c={'From x': '0.03', 'From y': '0.47', 'To x': '0.97', 'To y': '0.53'}); P('World', 'Draw arc...', c={'Centre x': '0.5', 'Centre y': '0.5', 'Radius': '0.31'}); P('World', 'Draw rounded rectangle...', c={'From x': '0.71', 'To x': '0.99', 'From y': '0.81', 'To y': '0.99'}); yield 'figuras'
    limpia(); ejes()
    for f, y in (('Times', .8), ('Helvetica', .6), ('Palatino', .4), ('Courier', .2)): P('Font', f); P('World', 'Text...', c={'Horizontal position': '0.5', 'Vertical position': str(y), 'Text': 'Àç \\tf\\ct\\ep \\al\\be \\^h ##Negra# %Itálica 漢字'})
    P('Font', 'Times'); yield 'letras'
    limpia()
    O('New', 'Create simple Matrix...', c={}); selecciona(p, h, [2]); O('Paint cells...', desde='Draw', c={}); yield 'grises'
    limpia(); O('Paint image...', desde='Draw', c={}); yield 'imagen'
    selecciona(p, h, [1]); limpia(); O('To Spectrogram...', desde='Analyse spectrum', c={}); selecciona(p, h, [3]); O('Paint...', desde='Draw', c={}); yield 'espectrograma'
def recorta(c, a, b):
    """La hoja mide 6000 x 6000 y solo se pinta lo que se ve."""
    w, h, z = c; a, b = min(a, w), min(b, h); return a, b, b''.join(z[i * w * 3:(i * w + a) * 3] for i in range(b))
def capturas(f, nombre):
    r = {}
    with f() as p:
        h, d = p.ventana('Praat Objects'), p.ventana('Praat Picture'); time.sleep(1); p.calma(h)
        for e in escenas(p, h, d):
            p.calma(d); time.sleep(.2)
            a = next(x[5] for x in arbol(d) if x[2] == 'drawingArea'); envia(a, 0xF, 0, 0)
            r[e] = recorta(captura(a), 640, 640); png(f'{PRUEBAS}/{nombre}-{e}.png', r[e]); print(nombre, e, file=sys.stderr, flush=True)
    return r
def difiere(x, y):
    if x[:2] != y[:2]: return f'tamaños {x[:2]} {y[:2]}'
    n = m = 0; t = 0
    for i in range(0, len(x[2]), 3):
        if x[2][i:i + 3] != y[2][i:i + 3]:
            n += 1; m = max(m, *(abs(x[2][i + k] - y[2][i + k]) for k in range(3)))
        t += x[2][i:i + 3] != b'\xff\xff\xff'
    return f'{n} píxeles distintos de {len(x[2]) // 3} ({t} con tinta), diferencia mayor {m}' if n else ''
if __name__ == '__main__':
    a, b = capturas(praat, 'praat'), capturas(rust, 'rust'); mal = 0
    for e in a:
        q = difiere(a[e], b[e]) if e in b else 'no está'; mal += bool(q); print(e, ':', q or f'igual, {sum(a[e][2][i:i + 3] != b"\xff\xff\xff" for i in range(0, len(a[e][2]), 3))} píxeles con tinta')
    print(len(a) - mal, 'de', len(a), 'iguales')
