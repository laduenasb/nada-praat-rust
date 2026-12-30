# SPDX-License-Identifier: GPL-3.0-or-later
"""Campos comparables de Report memory use. No acredita el informe entero."""
import re
from ventanas_editores import Sesion, guion, praat, rust


def observa(programa):
    with programa('memoria-' + programa.__name__) as p:
        s = Sesion(p, 'memoria')
        resultados = []
        for esperados, script in [(0, ''), (2, 'Create simple Matrix: "m", 2, 2, "0"\n'
                                             'Create simple Matrix: "n", 2, 2, "1"\n'), (1, 'Remove\n')]:
            if script:
                guion(s, script)
            s.objeto('Praat', 'Technical', 'Report memory use')
            informe = s.info() or ''
            assert f'(objects in list: {esperados})' in informe, (s.r, informe[:400])
            menus = re.findall(r'Number of (?:fixed|dynamic) menu commands: ([^\r\n]+)', informe)
            assert len(menus) == 2, informe[-300:]
            resultados.append(menus)
        assert resultados[0] == resultados[1] == resultados[2]
        print(programa.__name__, '0, 2, 1 objetos. Menús:', resultados[0])
        return resultados[0]


if __name__ == '__main__':
    a, b = [observa(programa) for programa in (praat, rust)]
    assert a == b, (a, b)
    print('Coinciden ambos recuentos de menús')
