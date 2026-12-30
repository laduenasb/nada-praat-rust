# Praat 7.0.04, Paul Boersma y colaboradores. GPL-3.0-or-later.
from pathlib import Path
import re
f=Path.cwd().parents[3]/'Laboratorio/praat-fuente'
src='\n'.join(a.read_text('utf8') for a in Path('src').rglob('*.rs'))
funciones=set(re.findall(r'\bfn (\w+)',src))
picture_tests=set(re.findall(r'p\.(GRAPHICS_\w+)\(',Path('examples/consulta.rs').read_text('utf8').split('strip_prefix("vector')[0]))
# Órdenes de dibujo comparadas con pruebas/dibuja.py: las funciones que llama cada orden.
ordenes={}
R={l.split('\t')[0]:l.split('\t') for l in Path('pruebas/resultados.tsv').read_text('utf8').splitlines()[1:]}
todas=set()
for a in ('dibujos_generados','dibujo'):
    texto=Path(f'../ordenes/src/{a}.rs').read_text('utf8')
    patron=r'pub fn o_(\w+)\((.*?)(?=pub fn o_|\Z)' if 'pub fn o_' in texto else r't\.insert\("(\w+)"(.*?)(?=t\.insert\("|\Z)'
    for m in re.finditer(patron,texto,re.S):
        o,c=m.groups();todas.add(o);r=R.get(o)
        if not r:continue
        bien=int(r[1])>0 and int(r[4])==0
        for n in set(re.findall(r'\b([A-Za-z]\w*_\w+)\(',c))|{o}:
            ordenes.setdefault(n,[]).append(bien)
PRUEBA='órdenes (estado, ejes y conversiones a mm tras el dibujo)'
rows=['función C++\tarchivo\tfunción Rust\tcomprobación']
missing=[]
for folder in 'sys fon dwtools dwsys LPC stat gram artsynth EEG FFNet sensors'.split():
 for file in sorted((f/folder).glob('*.cpp')):
    if folder=='sys' and not file.stem.startswith(('Graphics','Picture','praat_picture')):continue
    cpp=file.read_text('utf8',errors='replace');cpp=re.sub(r'(?ms)^/\*.*?\*/','',cpp)
    names=re.findall(r'^(?:static\s+)?(?:inline\s+)?(?:[\w:*]+[ \t]+)+(?:\*\s*)?((?:\w+\s*::\s*)?\w+)\s*\([^;{}]*\)\s*(?:const\s*)?(?:noexcept\s*)?\{',cpp,re.M)
    names+=re.findall(r'^(?:FORM|DIRECT|QUERY\w*)\s*\((\w+)',cpp,re.M)
    pending=[]
    for n in sorted(set(names)):
        if folder!='sys' and not re.search('_(draw|paint|speckle|illustrate|scatter|plot)',n):continue
        if n in ['if','while','switch','for']:continue
        rust={'GRAPHICS_SelectOuterViewport':'select','GRAPHICS_SelectInnerViewport':'select','GRAPHICS_Axes':'Graphics_setWindow','Graphics_init':'Graphics_create'}.get(n,n)
        if rust not in funciones and n not in todas:
            pending.append(n)
            continue
        test='sin comparar'
        if n in 'Graphics_setWindow Graphics_setInner Graphics_setViewport Graphics_setWsViewport Graphics_setWsWindow Graphics_setFontSize Graphics_dxMMtoWC Graphics_dyMMtoWC Graphics_dxWCtoMM Graphics_dyWCtoMM computeTrafo Picture_create GRAPHICS_SelectInnerViewport GRAPHICS_SelectOuterViewport GRAPHICS_Axes'.split():test='ejes (efecto en conversiones)'
        if n in 'Graphics_setFont Graphics_textWidth_ps Graphics_textWidth_ps_mm psTextWidth parseTextIntoCellsLinesRuns'.split():test='texto (anchos PS, parcial)'
        if n in 'Graphics_textWidth charSize'.split():test='pantalla (anchos GDI, parcial)'
        if file.stem=='Polygon' and n.startswith('Polygon_'):test='polygon (solo escalas)'
        if file.stem=='Matrix' and n in ('Matrix_drawOneContour','Matrix_drawContours','Matrix_drawRows','Matrix_paintSurface'):test='matrix (solo escalas)'
        if n in ('Matrix_paintCells','Matrix_paintImage'):test='celdas (solo escalas)'
        if n in ('PitchTier_draw','RealTier_draw','PointProcess_draw'):test='tiers (solo escalas)'
        if n in ('Vector_draw','Ltas_draw','Excitation_draw'):test='vector (solo escalas)'
        if n=='Polygons_drawConnection':test='conexion (solo escalas)'
        if n=='PatternList_draw':test='patrones (solo escalas)'
        if n=='Sound_draw':test='sound (solo escalas)'
        if file.stem=='praat_picture' and rust in picture_tests:test='picture (estado y anchos)'
        if n in ('GRAPHICS_TextSpecial','GRAPHICS_RectangleText_MaximalFit','GRAPHICS_RectangleText_WrapAndTruncate','Graphics_rectangleText_maximalFit','Graphics_rectangleText_wrapAndTruncate'):test='rotulos (estado y anchos)'
        if n in ('Photo_paintCells','Photo_paintImage','Graphics_image_colour','Graphics_cellArray_colour'):test='photo (estado y anchos)'
        if file.stem=='Graphics_utils' and n.endswith('Logarithmic'):test='picture (estado y anchos)'
        if test=='sin comparar' and ordenes.get(n) and any(ordenes[n]):test=PRUEBA+('' if all(ordenes[n]) else ', con alguna diferencia en '+str(ordenes[n].count(False)))
        if file.stem=='Graphics_grey' and False and n in ('empty','note'):pending.append(n);continue
        rows.append('\t'.join([n,str(file.relative_to(f).as_posix()),rust,test]))
    if pending:missing.append('- '+file.relative_to(f).as_posix()+' — '+', '.join(pending))
for out,ls in [('traducido',rows),('hecho',[r for r in rows if not r.endswith('sin comparar')])]:
 Path(out+'.tsv').write_text('\n'.join(ls)+'\n','utf8',newline='\n')
p=Path('PENDIENTE.md')
p.write_text(p.read_text('utf8').split('## Inventario')[0].rstrip()+'\n\n## Inventario automático parcial por función pendiente\n\n'+'\n'.join(missing)+'\n','utf8',newline='\n')
