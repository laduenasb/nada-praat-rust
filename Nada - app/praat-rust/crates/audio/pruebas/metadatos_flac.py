# SPDX-License-Identifier: GPL-3.0-or-later
"""Comprueba las muestras leídas por la ruta normal, sin activar la suma opcional."""
import os
from pathlib import Path
import struct
import sys
from tempfile import TemporaryDirectory

sys.path.insert(0, str(Path(__file__).resolve().parents[3]))
import tope
tope.pon()
os.environ['NADA_SIN_AUDIO'] = '1'
from compara import compare, frame, raw, stream


def main():
    blocks = [
        (1, bytes(16)),
        (2, b'testNADA'),
        (3, struct.pack('>QQH', 0, 0, 16)),
        (4, struct.pack('<I1sII3s', 1, b'v', 1, 3, b'A=B')),
        (6, struct.pack('>8I', 0, 0, 0, 1, 1, 8, 0, 1) + b'x'),
    ]
    with TemporaryDirectory(prefix='nada-flac-') as tmp:
        for kind, body in blocks:
            extra = bytes([128 + kind]) + len(body).to_bytes(3, 'big') + body
            data = stream([frame(raw(16))], extra=extra)
            for check in (False, True):
                if check:
                    data = data[:26] + bytes([1]) * 16 + data[42:]
                result = compare(Path(tmp), f'block-{kind}-{check}', data)
                assert result[:2] == ('igual', 16), (kind, check, result)
        print('10 archivos, 160 muestras iguales con y sin suma declarada')


if __name__ == '__main__':
    main()
