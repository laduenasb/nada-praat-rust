# SPDX-License-Identifier: GPL-3.0-or-later
"""Contrasta el formulario de hilos en sesiones aisladas, sin perfiles."""
from ventanas_editores import Sesion, arbol, elige, envia, marca, pon, praat, pulsa, rust, u


def observa(programa):
    pasos = []
    with programa('hilos-' + programa.__name__) as p:
        s = Sesion(p, 'hilos')
        for boton in ('OK', 'Cancel', 'Cancel'):
            antes = {h for _, h in p.tapa()}
            elige(p, s.h, 'Technical', 'Debug multi-threading...')
            d = s.nueva(antes, 'Debug multi-threading')
            controles = sorted(arbol(d), key=lambda x: x[3][1])
            campos = [x for x in controles if x[1] == 'Edit']
            marcas = [x for x in controles if x[1] == 'Button' and 'thread' in x[2].lower()]
            assert len(campos) == len(marcas) == 2
            pasos.append(([x[2] for x in campos], [(x[2], envia(x[5], 0xf0)) for x in marcas]))
            if boton == 'OK':
                for x, v in zip(campos, ('3', '1')):
                    pon(x[5], v)
                marca(p, d, marcas[1][2])
            else:
                pon(campos[0][5], '7')
                marca(p, d, marcas[0][2])
            pulsa(p, d, boton)
            p.calma(s.h)
            assert not u.IsWindowVisible(d)
    print(programa.__name__, pasos)
    return pasos


if __name__ == '__main__':
    a, b = [observa(programa) for programa in (praat, rust)]
    assert a == b
