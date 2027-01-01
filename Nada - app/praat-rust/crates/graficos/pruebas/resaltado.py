# SPDX-License-Identifier: GPL-3.0-or-later
"""Coteja los píxeles RGB de archivos de dibujo sintéticos en Windows."""
from ctypes import (Structure, WinDLL, byref, c_int, c_uint, c_void_p, c_wchar_p,
                    string_at)
from struct import pack
from comparar_eps import CARPETA, PRAAT, RUST, Path, TemporaryDirectory, exporta, subprocess


class Startup(Structure):
    _fields_ = [('version', c_uint), ('debug', c_void_p), ('thread', c_int), ('codec', c_int)]


class BitmapData(Structure):
    _fields_ = [('width', c_uint), ('height', c_uint), ('stride', c_int),
                ('format', c_int), ('scan', c_void_p), ('reserved', c_void_p)]


def check(code):
    if code:
        raise RuntimeError(f'GDI+ status {code}')


def pixels(gdi, path):
    image = c_void_p()
    check(gdi.GdipLoadImageFromFile(c_wchar_p(str(path)), byref(image)))
    try:
        data = BitmapData()
        check(gdi.GdipBitmapLockBits(image, None, 1, 0x21808, byref(data)))
        try:
            return [string_at(data.scan + i * data.stride, 3 * data.width)
                    for i in range(data.height)]
        finally:
            check(gdi.GdipBitmapUnlockBits(image, byref(data)))
    finally:
        check(gdi.GdipDisposeImage(image))


def draw(gdi, exe, folder, script):
    path = folder / 'test.png'
    job = folder / 'test.praat'
    job.write_text(script + '\nSave as 300-dpi PNG file: "test.png"\n', encoding='ascii')
    subprocess.run([exe, '--run', '--utf8', '--no-pref-files', '--no-plugins',
                    '--FULL-TRUST', job], cwd=folder, timeout=20, check=True)
    result = pixels(gdi, path)
    path.unlink()
    return result


def main():
    gdi = WinDLL('gdiplus')
    token = c_void_p()
    check(gdi.GdiplusStartup(byref(token), byref(Startup(1)), None))
    differences = []
    try:
        with TemporaryDirectory(dir=CARPETA, prefix='nada-highlight-') as tmp:
            folder = Path(tmp)
            script = 'Select outer viewport: 0, 1, 0, 1\nRead from praat picture file: "test.prapic"'
            rect = [0.25, 0.75, 0.25, 0.75]
            ring = rect + [0.375, 0.625, 0.375, 0.625]
            for op, args in [(117, rect), (155, ring), (134, rect), (156, ring), (167, []),
                             (148, rect), (135, [1, 0, 0]), (136, [])]:
                ops = [101, 4, 0, 1, 59, 60, 104, 4, 0, 1, 0, 1]
                if op == 167:
                    ops += [117, 4, *rect]
                if op == 136:
                    ops += [135, 3, 1, 0, 0]
                ops += [op, len(args), *args]
                if op in (135, 136):
                    ops += [112, 4, 0, 1, 0, 1]
                (folder / 'test.prapic').write_bytes(
                    b'PraatPicture0060' + pack(f'>i{len(ops)}f', len(ops), *ops))
                a, b = [draw(gdi, exe, folder, script) for exe in (PRAAT, RUST)]
                assert len(a) == 300 and len(a[0]) == 900
                count = sum(row.count(b'\xd2\xd2\xff') for row in a)
                assert (count > 0) == (op in (117, 155)), (op, count)
                if op in (135, 136, 148):
                    center = {135: b'\x00\x00\xff', 136: b'\xff\xff\x00', 148: b'\xa5\xbf\xbf'}
                    assert a[150][450:453] == center[op], (op, a[150][450:453])
                eps = [exporta(exe, folder, script, 'Save as EPS file') for exe in (PRAAT, RUST)]
                if a != b or eps[0] != eps[1]:
                    differences.append((op, sum(x != y for x, y in zip(a, b)), eps[0] == eps[1]))
                    continue
                print(op, count, 'píxeles resaltados, PNG RGB y EPS salvo fecha iguales')
            assert not differences, ('operación, filas distintas, EPS iguales', differences)
            bounds = [
                [0.1, 0.5, 0.25, 0.6], [-0.25, 0.6, 0.125, 0.6],
                [0.75, 0.25, 0.25, 0.75], [0.25, 0.75, 0.75, 0.25],
                [0.5] * 4, [0.499, 0.501, 0.499, 0.501], [0.01, 0.99, 0.11, 0.89],
            ]
            for op in (117, 148):
                for args in bounds:
                    ops = [101, 4, 0, 1, 59, 60, 104, 4, 0, 1, 0, 1, op, 4, *args]
                    (folder / 'test.prapic').write_bytes(
                        b'PraatPicture0060' + pack(f'>i{len(ops)}f', len(ops), *ops))
                    a, b = [draw(gdi, exe, folder, script) for exe in (PRAAT, RUST)]
                    if a != b:
                        differences.append((op, args, sum(x != y for x, y in zip(a, b))))
            assert not differences, ('operación, límites, filas distintas', differences)
            print('14 PNG adicionales con recortes, inversión y tamaños mínimos iguales')
    finally:
        gdi.GdiplusShutdown(token)


if __name__ == '__main__':
    main()
