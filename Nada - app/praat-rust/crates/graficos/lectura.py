# Contraste de lectura de sys/Picture.cpp, Paul Boersma, Stefan de Konink,
# Franz Brauße. GPL-3.0-or-later.
from pathlib import Path
import subprocess as sp
tmp=Path('D:/Nada-pruebas/astra-graficos')
root=Path.cwd().parents[3]
names=['poligono','contornos','superficie','imagen','tier','flechas']
f=tmp/'leer.praat'
f.write_text(''.join(f'Read from praat picture file: "{tmp.as_posix()}/{name}.prapic"\nappendInfoLine: "{name}"\n' for name in names),'utf8')
result=sp.run([root/'Praat.exe','--run','--utf8','--no-pref-files',f],stdout=sp.PIPE,encoding='utf8',timeout=60,check=True)
assert result.stdout.split()==names,result.stdout
print('Lectura completada',names)

