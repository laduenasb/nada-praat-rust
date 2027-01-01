# SPDX-License-Identifier: GPL-3.0-or-later
"""Reproduce grabaciones sintéticas con opcodes históricos de Graphics_record.cpp."""
from struct import pack
from comparar_eps import CARPETA, PRAAT, RUST, Path, TemporaryDirectory, exporta


def main():
    with TemporaryDirectory(dir=CARPETA, prefix='nada-palette-') as tmp:
        folder = Path(tmp)
        for index in [*range(16), -1, 16, 2.75, -0.5]:
            ops = [126, 1, index, 107, 4, 0, 0, 1, 1, 167, 0]
            (folder / 'legacy.prapic').write_bytes(
                b'PraatPicture0060' + pack(f'>i{len(ops)}f', len(ops), *ops))
            script = 'Read from praat picture file: "legacy.prapic"'
            a, b = [exporta(program, folder, script, 'Save as EPS file')
                    for program in (PRAAT, RUST)]
            assert a == b, (index, len(a), len(b))
            assert b'setrgbcolor' in b
        print('20 grabaciones, EPS iguales salvo fecha')


if __name__ == '__main__':
    main()
