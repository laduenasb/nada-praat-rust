"""Cobertura de la traducción, leída del código de Praat. No se edita a mano: solo hecho.tsv.

hecho.tsv: clase(s) <tab> orden sin puntos suspensivos <tab> función de Rust <tab> prueba que la compara con Praat.
Escribe ordenes.tsv, archivos.tsv y RESUMEN.md. Falla si hecho.tsv nombra una orden que Praat no tiene.
"""
import collections, csv, pathlib, re
p = pathlib.Path(__file__).resolve().parent
src = p.parents[2] / 'Laboratorio/praat-fuente'
own = [d for d in 'melder sys dwsys stat fon foned dwtools LPC EEG gram FFNet artsynth sensors kar main'.split()]
code = {f: f.read_text(encoding='utf8', errors='replace') for d in own for f in sorted((src / d).rglob('*')) if f.suffix in ('.cpp', '.h', '.c', '.mm')}

literal = r'U"((?:[^"\\]|\\.)*)"'
clean = lambda s: re.sub(r'\.\.\.$', '', re.sub(r'^-+ *', '', s.split('||')[0].strip()))
orders = {}
for f, text in code.items():
    text = re.sub(r'/\*.*?\*/', '', re.sub(r'(?m)^\s*//.*$', '', text), flags=re.S)
    for m in re.finditer(r'praat_addAction([1-4])\s*\(((?:[^;"]|"(?:[^"\\]|\\.)*")*?)\);', text):
        args = m[2]
        head = args.split('U"')[0]
        classes = '+'.join(re.findall(r'\bclass(\w+)', head))
        names = re.findall(literal, args)
        if not names:
            continue
        call = re.search(r',\s*(\w+)\s*$', args)
        if call and call[1] != 'nullptr':
            orders[classes or '?', clean(names[0])] = (f.relative_to(src).as_posix(), call[1])
    for m in re.finditer(r'praat_addMenuCommand\s*\(((?:[^;"]|"(?:[^"\\]|\\.)*")*?)\);', text):
        names, call = re.findall(literal, m[1]), re.search(r',\s*(\w+)\s*$', m[1])
        if len(names) >= 3 and call and call[1] != 'nullptr':
            orders[f'[{names[0]}/{names[1]}]', clean(names[2])] = (f.relative_to(src).as_posix(), call[1])

orders = {k: v for k, v in orders.items() if v[1] != '0'}   # títulos y separadores de menú: no hacen nada

done = {}
for line in (p / 'hecho.tsv').read_text(encoding='utf8').splitlines():
    if line and line[0] != '#':
        a, b, rust, test = line.split('\t')
        key = a, b
        assert key in orders, f'Praat no tiene la orden {key}: ' + '; '.join(f'{k}' for k in orders if k[1] == b)[:300]
        assert (p.parent / test).exists(), test
        done[key] = rust, test
# La capa de órdenes escribe su propia lista, por función de Praat: solo las que dan lo mismo en todos sus casos.
leidas, avisos = set(), set()
trazos = {l.split('\t')[0]: [int(x) for x in l.split('\t')[1:4]] for l in (p.parent / 'crates/graficos/pruebas/trazos.tsv').read_text(encoding='utf8').splitlines()[1:]}
for line in (p.parent / 'crates/ordenes/hecho.tsv').read_text(encoding='utf8').splitlines()[1:]:
    funcion, original, test = line.split('\t')[:3]
    for key in (k for k, v in orders.items() if v[1] == funcion):
        if 'leído por Praat' in line: leidas.add(key)
        elif 'la página no se enseña' in line: avisos.add(key)   # la ayuda sin ventana solo da un aviso: no cuenta
        elif funcion in trazos: pass   # el dibujo lo deciden los trazos
        else: done.setdefault(key, ('crates/ordenes', test))
# Las de dibujo: solo si todas las grabaciones que Praat pudo guardar tienen las mismas operaciones gráficas (graficos/pruebas/trazos.py).
dibujo = set()
for funcion, (igual, casi, distinto) in trazos.items():
    if igual and not casi + distinto:
        for key in (k for k, v in orders.items() if v[1] == funcion):
            done[key] = 'crates/ordenes', 'crates/graficos/pruebas/trazos.py'; dibujo.add(key)
# Las órdenes de ayuda tienen una comprobación gráfica propia. Requerimos
# que coincidan la ruta del menú, la función y la imagen no vacía de la página.
ayudas = set()
informe = p.parent / 'crates/editores/pruebas/ayudas.tsv'
if informe.exists():
    with informe.open(encoding='utf8', newline='') as f:
        vistas = set()
        for fila in csv.DictReader(f, delimiter='\t'):
            key = fila['clases'], fila['orden']
            assert key not in vistas and key in orders, key
            vistas.add(key)
            funcion = orders[key][1]
            assert funcion.startswith('HELP_') and funcion == fila['función'], key
            if fila['resultado'] != 'igual':
                continue
            assert fila['Praat'] == fila['Rust'] and re.fullmatch(r'\d+x\d+ [a-f0-9]{64}', fila['Praat']), key
            ayudas.add(key)
            done[key] = ('crates/editores', 'crates/editores/pruebas/ayudas.py (primera vista)')
# Las pistas HINT no son páginas HELP. Se exige texto no vacío idéntico
# y para KlattGrid la comparación de la ventana y sus dos estados gráficos.
pruebas_gui = p.parent / 'crates/editores/pruebas'
for prueba in ('pistas', 'klatt', 'editores_combinados', 'aperturas', 'otros_editores', 'ajustes_audio', 'compatibilidad', 'documentos', 'articulacion', 'pelicula', 'experimento', 'aviso_eigen', 'retorno', 'propiedades', 'exportar_png', 'ver_manual', 'peliculas_matriz', 'intersecciones'):
    ruta = pruebas_gui / (prueba + '.tsv')
    if not ruta.exists():
        continue
    assert ruta.with_suffix('.py').exists()
    vistas = set()
    with ruta.open(encoding='utf8', newline='') as f:
        for fila in csv.DictReader(f, delimiter='\t'):
            key = fila['clases'], fila['orden']
            assert key in orders and key not in vistas, key
            vistas.add(key)
            funcion = orders[key][1]
            if prueba == 'pistas':
                assert funcion.startswith('HINT_') and fila['función'] == funcion, key
                assert re.fullmatch('[a-f0-9]{64}', fila['SHA256 del texto coincidente']), key
                modulo = 'crates/ordenes'
            elif prueba == 'compatibilidad':
                esperadas = {
                    'cpp': ('PREFS__PowerCepstrum_CPPcompatibilitySettings', '1'),
                    'cjk': ('SETTINGS__CjkFontStyleSettings', '8'),
                    'pista': ('INFO_PitchTier_Manipulation_replace', '1'),
                    'concatenar': ('INFO_NONE__LongSound_concatenate', '2'),
                }
                assert esperadas[fila['escena']] == (funcion, fila['comparaciones']), key
                modulo = 'crates/editores'
            elif prueba == 'documentos':
                esperadas = {
                    'guion': ('PRAAT__newScript', '5'),
                    'cuaderno': ('PRAAT__newNotebook', '5'),
                    'abre_guion': ('PRAAT__openScript', '5'),
                    'abre_cuaderno': ('PRAAT__openNotebook', '5'),
                    'botones': ('PRAAT__editButtons', '6'),
                }
                assert esperadas[fila['escena']] == (funcion, fila['comparaciones']), key
                modulo = 'crates/editores'
            elif prueba == 'articulacion':
                assert funcion == 'WINDOW_Art_viewAndEdit' and key == ('Art', 'View & Edit'), key
                assert fila['comparaciones'] == '16' and fila['prueba'] == 'articulacion.py', key
                modulo = 'crates/editores'
            elif prueba == 'pelicula':
                assert key == ('Movie', 'View & Edit') and funcion == 'EDITOR_ONE_Movie_viewAndEdit', key
                assert fila['comparaciones'] == '5' and fila['prueba'] == 'pelicula.py', key
                modulo = 'crates/editores'
            elif prueba == 'experimento':
                assert key == ('ExperimentMFC', 'Run') and funcion == 'WINDOW_ExperimentMFC_run', key
                assert fila['comparaciones'] == '6' and fila['prueba'] == 'experimento.py', key
                modulo = 'crates/editores'
            elif prueba == 'aviso_eigen':
                assert key[0] in ('?', 'Discriminant') and funcion == 'WARNING__Eigen_drawEigenvalues_scree', key
                assert fila['comparaciones'] == ('4' if key[0] == '?' else '2') and fila['prueba'] == 'aviso_eigen.py', key
                modulo = 'crates/ordenes'
            elif prueba == 'retorno':
                assert key == ('Sound+TextGrid', 'View & Edit with callback') and funcion == 'EDITOR_ONE_WITH_ONE_TextGrid_viewAndEditWithCallback', key
                assert fila['comparaciones'] == '5' and fila['prueba'] == 'retorno.py', key
                modulo = 'crates/editores'
            elif prueba == 'propiedades':
                assert fila['prueba'] == 'propiedades.py', key
                assert (funcion, fila['comparaciones']) in (('INFO_NONE__reportGraphicalProperties', '2'), ('GRAPHICS_PostScript_settings', '20')), key
                modulo = 'crates/ventanas'
            elif prueba == 'intersecciones':
                assert key == ('FFNet+Eigen', 'Draw hyperplane intersections')
                assert funcion == 'GRAPHICS_ONE_AND_ONE__FFNet_Eigen_drawIntersection'
                assert fila['comparaciones'] == '3' and fila['prueba'] == 'intersecciones.py'
                assert not sum(trazos[funcion][1:])
                modulo = 'crates/ventanas'
                dibujo.add(key)
            elif prueba in ('ver_manual', 'peliculas_matriz'):
                if prueba == 'ver_manual':
                    assert key == ('ManPages', 'View') and funcion == 'WINDOW_ManPages_view', key
                else:
                    assert key[0] in ('Matrix', 'Spectrogram', 'Cochleagram', 'Artword+Speaker') and key[1] == 'Play movie', key
                    assert funcion == 'MOVIE_' + key[0].replace('+', '_') + '_playMovie', key
                assert fila['comparaciones'] == '1' and fila['prueba'] == prueba + '.py', key
                modulo = 'crates/editores'
            elif prueba == 'exportar_png':
                assert key[0] == '[Picture/File]' and funcion in ('GRAPHICS_Picture_writeToPngFile_300', 'GRAPHICS_Picture_writeToPngFile_600'), key
                assert fila['comparaciones'] == '2' and fila['prueba'] == 'exportar_png.py', key
                modulo = 'crates/ventanas'
            elif prueba == 'ajustes_audio':
                assert key[0] == '[Objects/Settings]' and funcion in (
                    'SETTINGS__LongSoundSettings', 'SETTINGS__SoundPlayingSettings', 'SETTINGS__SoundRecordingSettings'), key
                assert fila['comparaciones'] == '12' and fila['prueba'] == ruta.with_suffix('.py').name, key
                modulo = 'crates/editores'
            elif prueba == 'otros_editores':
                esperadas = {
                    'Strings': 'EDITOR_ONE_Strings_viewAndEdit',
                    'Categories': 'EDITOR_ONE_Categories_edit',
                    'Corpus': 'EDITOR_ONE_Corpus_edit',
                    'Speakers': 'EDITOR_ONE_Corpus_editSpeakers',
                    'VowelEditor': 'CREATION_WINDOW__VowelEditor_create',
                }
                assert esperadas[fila['escena']] == funcion and fila['comparaciones'] == '5', key
                modulo = 'crates/editores'
            elif prueba in ('editores_combinados', 'aperturas'):
                if prueba == 'editores_combinados':
                    assert '+' in key[0] and key[1] == 'View & Edit', key
                else:
                    assert key[1] in ('View', 'View & Edit', 'View & Edit alone'), key
                assert funcion.startswith(('EDITOR_', 'WINDOW_')), key
                assert fila['comparaciones'] == '5' and fila['prueba'] == ruta.with_suffix('.py').name, key
                modulo = 'crates/editores'
            else:
                assert key[0] == 'KlattGrid' and funcion.startswith('EDITOR_'), key
                assert fila['comparaciones'] == '6' and re.fullmatch('klatt[1-5]', fila['escena']), key
                modulo = 'crates/editores'
            done[key] = (modulo, ruta.with_suffix('.py').relative_to(p.parent).as_posix())
# Lectura y escritura cruzadas, comparadas por bytes en procesos nuevos.
ruta = p.parent / 'crates/graficos/pruebas/archivos_picture.tsv'
if ruta.exists():
    assert ruta.with_suffix('.py').is_file()
    with ruta.open(encoding='utf8', newline='') as f:
        pendientes = {'Save as praat picture file': ('writeTo', '4'),
                      'Read from praat picture file': ('readFrom', '12')}
        for fila in csv.DictReader(f, delimiter='\t'):
            key = fila['clases'], fila['orden']
            accion, n = pendientes.pop(key[1])
            assert key[0] == '[Picture/File]' and orders[key][1] == 'GRAPHICS_Picture_' + accion + 'PraatPictureFile'
            assert fila['comparaciones'] == n and fila['prueba'] == ruta.with_suffix('.py').name
            done[key] = ('crates/ordenes', ruta.with_suffix('.py').relative_to(p.parent).as_posix())
ruta = p.parent / 'crates/graficos/pruebas/comparar_eps.tsv'
if ruta.exists():
    assert ruta.with_suffix('.py').is_file()
    pendientes = {'Save as EPS file': 'writeToEpsFile',
                  'Save as fontless EPS file (XIPA)': 'writeToFontlessEpsFile_xipa',
                  'Save as fontless EPS file (SILIPA)': 'writeToFontlessEpsFile_silipa'}
    with ruta.open(encoding='utf8', newline='') as f:
        for fila in csv.DictReader(f, delimiter='\t'):
            key = fila['clases'], fila['orden']
            assert key[0] == '[Picture/File]' and orders[key][1] == 'GRAPHICS_Picture_' + pendientes.pop(key[1])
            assert fila['comparaciones'] == '20' and fila['prueba'] == ruta.with_suffix('.py').name
            done[key] = ('crates/ordenes', ruta.with_suffix('.py').relative_to(p.parent).as_posix())
rows = ['clases\torden\tarchivo\tfunción de Praat\tRust\tprueba']
for k, v in sorted(orders.items()):
    rows.append('\t'.join((*k, *v, *done.get(k, ('', '')))))
(p / 'ordenes.tsv').write_text('\n'.join(rows) + '\n', encoding='utf8')

# Archivos citados en las cabeceras de Rust: traducidos entera o parcialmente.
cited = collections.defaultdict(set)
for f in [*(p.parent / 'src').rglob('*.rs'), *(p.parent / 'crates').glob('*/src/**/*.rs')]:
    for m in re.findall(r'\b(\w+/\w+\.(?:cpp|h))\b', '\n'.join(l for l in f.read_text(encoding='utf8').splitlines()[:40] if l.startswith('//'))):
        cited[m].add(f.relative_to(p.parent).as_posix())
rows, folder = ['archivo\tlíneas\tRust que lo cita (total o parcialmente)'], collections.defaultdict(lambda: [0, 0, 0, 0])
for f, text in code.items():
    name, n = f.relative_to(src).as_posix(), text.count('\n')
    rows.append(f'{name}\t{n}\t{", ".join(sorted(cited.get(name, [])))}')
    t = folder[name.split('/')[0]]
    t[0] += 1; t[1] += n; t[2] += name in cited; t[3] += n if name in cited else 0
(p / 'archivos.tsv').write_text('\n'.join(rows) + '\n', encoding='utf8')

out = ['# Cobertura de Praat 7.0.04 en Rust', '', 'Generado por `cobertura.py`; no editar.', '',
       f'**Órdenes de Praat traducidas y comparadas con el original: {len(done)} de {len(orders)} ({100 * len(done) / len(orders):.1f} %).**', '',
       f'De ellas, {len(dibujo)} de dibujo, comparadas por sus operaciones gráficas guardadas.', '',
       f'Aparte, {len(leidas)} órdenes de guardar archivos cuyo resultado Praat lee bien, sin comparar los bytes.', '',
       f'Se incluyen {len(ayudas)} órdenes de ayuda cuya primera vista coincide píxel a píxel con Praat en Windows. No se comprueban todos los enlaces ni el resto de la página.', '',
       f'Quedan {len(avisos - ayudas)} órdenes de ayuda con comprobación por lotes y sin coincidencia visual acreditada.', '',
       '| Carpeta | Archivos | Líneas | Archivos traducidos en parte o del todo |', '|---|---|---|---|']
for k in own:
    a = folder[k]; out.append(f'| {k} | {a[0]} | {a[1]} | {a[2]} |')
out += ['', 'Citar un archivo no implica que esté traducido entero. La cobertura mide órdenes. Abrir un editor y comparar sus controles y dibujos solo acredita la orden de apertura. Los objetos, el lenguaje de guiones y las demás funciones internas se siguen en ARQUITECTURA.md.', '']
(p / 'RESUMEN.md').write_text('\n'.join(out), encoding='utf8')
print('\n'.join(out))
