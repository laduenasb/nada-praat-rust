# Contraste de sys/praat_picture.cpp, Paul Boersma. GPL-3.0-or-later.
from pathlib import Path
import subprocess as sp,os,sys
root=Path.cwd().parents[3]
tmp=Path('D:/Nada-pruebas/astra-graficos')
os.environ.setdefault('CARGO_TARGET_DIR','D:/Rust/obra/nada-graficos')
part=sys.argv[1]
script=[]
count=0
cases=[]
def case(commands,row,queries):
    global count
    count+=len(queries)
    cases.append(row)
    script.extend(commands)
    for q in queries:
        script.extend(['v = '+q,'appendInfoLine: v'])
if part=='ejes':
    for s in [1,10,12.5,72,300]:
        for sel in ['outer','inner']:
            for v in [(0,6,0,4),(-1,0.01,2,3),(1,1.001,0,0.01),(0,60,0,60),(8,1,5,0)]:
                for w in [(0,1,0,1),(10,-2,90,-80),(-1e12,1e12,0,1e-8)]:
                    for t in [1,-2.75,1e-10,1e8]:
                        case([f'Font size: {s}',f'Select {sel} viewport: '+', '.join(map(str,v)),'Axes: '+', '.join(map(str,w))],
                            ' '.join(map(str,[s,*v,*w,t]))+'\t'+sel,
                            [f'{q}: {t}' for q in ['Horizontal mm to world coordinates','Vertical mm to world coordinates','Horizontal world coordinates to mm','Vertical world coordinates to mm']])
if part in ('texto','pantalla'):
    for font in ['Times','Helvetica','Courier','Palatino']:
        for size in [1,10,12.5,24,72,300]:
            for s in ['Hello world','%a.','#x^2 + y_1','##Bold# %%italic%','a/b','fi fl',r'\al\be\pi',r'\sw\sh\ng',r'\s{small}', 'éøü','x^^abc^__12_', '1234567890'*10,'漢字','%#W,','a"b"c', 'ɐəʃ',r'\zz','x_1^2','%i^2','...']:
                q='"'+s.replace('"','""')+'"'
                case([font,f'Font size: {size}'],f'{part}\t{font}\t{size}\t{s}',
                    [f'PostScript text width ({unit}): "{ipa}", {q}' for ipa in ['XIPA','SILIPA'] for unit in ['mm','world coordinates']] if part=='texto' else [f'Text width ({unit}): {q}' for unit in ['mm','world coordinates']])
if part=='polygon':
    for x,y in [([0,50,20],[0,10,80]),([1,1,1],[-1,0,1]),([-1e9,1e9,1],[5,5,5]),([1e-8,1e-9,0],[3,1e9,-4])]:
        for w in [(0,0,0,0),(10,-1,0,0),(0,0,5,-3),(-1,1,-5,5)]:
            for i,cmd in enumerate(['Draw','Draw closed','Paint','Draw circles','Paint circles']):
                vector=lambda v:'{'+', '.join(map(str,v))+'}'
                case([f'Create Polygon from values: "p", {vector(x)}, {vector(y)}',cmd+': '+('"red", ' if i==2 else '')+', '.join(map(str,w))+(', 3' if i>=3 else '')],
                     'poly\t'+' '.join(map(str,[i,*x,*y,*w])),[q+': 1' for q in ['Horizontal mm to world coordinates','Vertical mm to world coordinates','Horizontal world coordinates to mm','Vertical world coordinates to mm']])
if part in ('matrix','celdas'):
    for n in [2,5,51]:
        for k in [0,1,1e8]:
            for w in [(0,0,0,0),(1,n,1,n),(n,1,n,1),(0,n+3,1,n)]:
                for i,cmd in enumerate(['Draw one contour','Draw contours','Paint surface','Draw rows'] if part=='matrix' else ['Paint cells','Paint image'],0 if part=='matrix' else 4):
                    case([f'Create simple Matrix: "m", {n}, {n}, "{k} * (row - col)"',cmd+': '+', '.join(map(str,w))+(', 0.5' if i==0 else ', 0, 0')],
                         'matrix\t'+' '.join(map(str,[i,n,k,*w])),[q+': 1' for q in ['Horizontal mm to world coordinates','Vertical mm to world coordinates','Horizontal world coordinates to mm','Vertical world coordinates to mm']])
if part=='sound':
    for channels in [1,2,3]:
        for method in ['curve','bars','poles','speckles']:
            for garnish in [0,1]:
                for w in [(0,0,0,0),(0.75,0.25,0,0),(0.01,0.1,0,0),(0,1,-1,1),(2,3,0,0),(0,1,1,-1)]:
                    case(['Axes: 0, 1, 0, 1',f'Create Sound from formula: "s", {channels}, 0, 1, 16, "row * (col - 8)"',
                        'Draw: '+', '.join(map(str,w))+f', {garnish}, "{method}"'],
                        'sound\t'+method+'\t'+' '.join(map(str,[channels,garnish,*w])),[q+': 1' for q in ['Horizontal mm to world coordinates','Vertical mm to world coordinates','Horizontal world coordinates to mm','Vertical world coordinates to mm']])
if part=='tiers':
    for pitch in [0,1]:
        for empty in [0,1]:
            for garnish in [0,1]:
                for a,b in [(0,0),(0.5,0.75),(0.3,0.4),(1,0),(-1e6,1e6),(2,3),(0.25,0.2500001)]:
                    for method in (['lines','speckles','lines and speckles'] if pitch else ['lines']):
                        cmd=['Create PitchTier: "p", 0, 1' if pitch else 'Create empty PointProcess: "p", 0, 1']
                        if not empty:
                            cmd+=['Add point: 0.25'+(', 150' if pitch else ''),'Add point: 0.75'+(', 300' if pitch else '')]
                        cmd+=[f'Draw: {a}, {b}, '+(f'0, 500, {garnish}, "{method}"' if pitch else str(garnish))]
                        case(cmd,'tiers\t'+method+'\t'+' '.join(map(str,[pitch,empty,garnish,a,b])),[q+': 1' for q in ['Horizontal mm to world coordinates','Vertical mm to world coordinates','Horizontal world coordinates to mm','Vertical world coordinates to mm']])
if part=='vector':
    for k in [0,1,1e-9,100]:
        for method in ['curve','bars','poles','speckles','excitation']:
            ex=method=='excitation'
            for garnish in [0,1]:
                for w in [(0,0,0,0),(12,3,0,0),(5,5.1,0,0),(1,16,20,-10),(0,16,-1,1),(18,19,0,1)]:
                    case(['Axes: 0, 1, 0, 1',f'Create simple Matrix: "m", 1, 16, "{k} * (col - 8)"','To Excitation' if ex else 'To Ltas','Draw: '+', '.join(map(str,[*w,garnish]))+('' if ex else f', "{method}"')],
                         'vector\t'+method+'\t'+' '.join(map(str,[k,garnish,*w])),[q+': 1' for q in ['Horizontal mm to world coordinates','Vertical mm to world coordinates','Horizontal world coordinates to mm','Vertical world coordinates to mm']])
if part=='conexion':
    for arrow in [0,1]:
        for length in [1e-8,0.9,1,2,100]:
            for w in [(0,0,0,0),(10,-1,0,0),(0,0,5,-3),(-1,1,-5,5)]:
                case(['first = Create Polygon from values: "a", {0, 50, 20}, {0, 10, 80}','Create Polygon from values: "b", {1, 2, 3, 4}, {1, 1, 2, 2}','plusObject: first','Draw connection: '+', '.join(map(str,[*w,arrow,length]))],
                     'conexion\t'+' '.join(map(str,[*w,arrow,length])),[q+': 1' for q in ['Horizontal mm to world coordinates','Vertical mm to world coordinates','Horizontal world coordinates to mm','Vertical world coordinates to mm']])
if part=='patrones':
    for pattern in [1,2,4,5]:
        for k in [0,1,1e9]:
            for garnish in [0,1]:
                for w in [(0,0,0,0),(8,2,0,0),(1,8,5,-5),(3,3.01,0,0),(1,8,-1,1)]:
                    case(['Axes: 0, 1, 0, 1',f'Create simple Matrix: "m", 4, 8, "{k} * (row - col)"','To PatternList: 1','Draw: '+', '.join(map(str,[pattern,*w,garnish]))],
                         'patrones\t'+' '.join(map(str,[pattern,k,garnish,*w])),[q+': 1' for q in ['Horizontal mm to world coordinates','Vertical mm to world coordinates','Horizontal world coordinates to mm','Vertical world coordinates to mm']])
if part=='photo':
    for rows,cols in [(1,1),(3,6),(51,61)]:
        for w in [(0,0,0,0),(cols,1,rows,1),(0.5,1.5,0.5,1.5),(-1e8,1e8,-1e10,1e10),(1,1.00000001,1,1.00000001)]:
            for i,cmd in enumerate(['Paint image','Paint cells']):
                case([f'Create simple Photo: "p", {rows}, {cols}, "x/10", "y/10", "0.5"',cmd+': '+', '.join(map(str,w)),'r$ = Picture settings report'],
                     'photo\t'+' '.join(map(str,[i,rows,cols,*w])),
                     [f'extractNumber (r$, "Axis {k}: ")' for k in ['left','right','bottom','top']]+[q+': 1' for q in ['Horizontal mm to world coordinates','Vertical mm to world coordinates','Horizontal world coordinates to mm','Vertical world coordinates to mm']]+['Text width (mm): "xy"','Text width (world coordinates): "xy"','PostScript text width (mm): "XIPA", "xy"','PostScript text width (world coordinates): "SILIPA", "xy"'])
if part in ('picture','rotulos'):
    commands=['Draw line: 1, 2, 3, 4', 'Draw arrow: 1, 2, 3, 4', 'Draw two-way arrow: 1, 2, 3, 4', 'Draw rectangle: 1, 2, 3, 4', 'Paint rectangle: "red", 2, 3, 4, 5', 'Draw rounded rectangle: 1, 2, 3, 4, 5', 'Paint rounded rectangle: "red", 2, 3, 4, 5, 6', 'Draw arc: 1, 2, 3, 4, 5', 'Draw ellipse: 1, 2, 3, 4', 'Paint ellipse: "red", 2, 3, 4, 5', 'Draw circle: 1, 2, 3', 'Paint circle: "red", 2, 3, 4', 'Draw circle (mm): 1, 2, 3', 'Paint circle (mm): "red", 2, 3, 4', 'Draw inner box', 'Draw function: 0, 0, 40, "x*x"', 'Text: 1, "left", 1, "half", "xy"', 'Viewport text: "centre", "top", 45, "xy"', 'Text left: 1, "xy"', 'Marks left: 3, 1, 1, 1', 'Marks left every: 1, 2, 1, 1, 1', 'Logarithmic marks left: 9, 1, 1, 1', 'One mark left: 0, 1, 1, 1, "xy"', 'One logarithmic mark left: 1, 1, 1, 1, "xy"', 'Text right: 1, "xy"', 'Marks right: 3, 1, 1, 1', 'Marks right every: 1, 2, 1, 1, 1', 'Logarithmic marks right: 9, 1, 1, 1', 'One mark right: 0, 1, 1, 1, "xy"', 'One logarithmic mark right: 1, 1, 1, 1, "xy"', 'Text top: 1, "xy"', 'Marks top: 3, 1, 1, 1', 'Marks top every: 1, 2, 1, 1, 1', 'Logarithmic marks top: 9, 1, 1, 1', 'One mark top: 0, 1, 1, 1, "xy"', 'One logarithmic mark top: 1, 1, 1, 1, "xy"', 'Text bottom: 1, "xy"', 'Marks bottom: 3, 1, 1, 1', 'Marks bottom every: 1, 2, 1, 1, 1', 'Logarithmic marks bottom: 9, 1, 1, 1', 'One mark bottom: 0, 1, 1, 1, "xy"', 'One logarithmic mark bottom: 1, 1, 1, 1, "xy"']
    if part=='rotulos':
        commands=['Text special: 0, "left", 1, "half", "Courier", 9, "3;4", "xy"',
                  'Rectangle text (maximal fit): -1, 1, "centre", 0.1, 0.5, -1, 1, "top", 0.18, 0.25, "xy"',
                  'Rectangle text (wrap & truncate): -1, 1, "right", -1, 1, "bottom", "hello world"']
    for size in [1,10,12.5,300]:
        for w in [(-2,2,-3,3),(4,-1,2,-2),(-1e-9,1e-9,-1e-10,1e-10)]:
            for i,cmd in enumerate(commands):
                case(['Erase all',f'Font size: {size}','Select outer viewport: 0, 6, 0, 4','Axes: '+', '.join(map(str,w)),cmd,'r$ = Picture settings report'],
                     'picture\t'+' '.join(map(str,[i+(42 if part=='rotulos' else 0),size,*w])),
                     [f'extractNumber (r$, "{k}: ")' for k in ['Outer viewport '+d for d in ['left','right','top','bottom']]+['Font size']+['Inner viewport '+d for d in ['left','right','top','bottom']]+['Line width','Arrow size','Speckle size','Red','Green','Blue','Axis left','Axis right','Axis bottom','Axis top']]+[q+': 1' for q in ['Horizontal mm to world coordinates','Vertical mm to world coordinates','Horizontal world coordinates to mm','Vertical world coordinates to mm']]+['Text width (mm): "xy"','Text width (world coordinates): "xy"','PostScript text width (mm): "XIPA", "xy"','PostScript text width (world coordinates): "SILIPA", "xy"'])
assert cases
file=tmp/(part+'.praat')
file.write_text('\n'.join(script)+'\n',encoding='utf8')
def run(cmd,**kwargs):
    return sp.run(cmd,check=True,capture_output=False,stdout=sp.PIPE,encoding='utf8',timeout=60,**kwargs).stdout
expected=list(map(float,run([root/'Praat.exe','--run','--utf8','--no-pref-files',file]).split()))
actual=list(map(float,run(['cargo','run','--release','--offline','--example','consulta'],input='\n'.join(cases)+'\n').split()))
assert len(actual)==len(expected)==count and expected
n=len(actual)//len(cases)
diff=[(cases[i//n],i%n,a,b) for i,(a,b) in enumerate(zip(expected,actual)) if a.hex()!=b.hex()]
(tmp/(part+'.diff')).write_text('\n'.join(map(str,diff)),encoding='utf8')
print(part,len(actual)-len(diff),'/',len(actual),[sum(d[1]==j for d in diff) for j in range(n)])
for d in diff[:5]:print(d)
sys.exit(bool(diff))

