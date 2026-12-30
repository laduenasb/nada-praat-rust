import re,sys
L='../../../Laboratorio/praat-fuente/external/lame/'
for m in sys.argv[1:]:
    c=open(L+m+'.c',encoding='latin1').read(); c=re.sub(r'/\*.*?\*/','',c,flags=re.S)
    f=set(re.findall(r'^(?:[\w\*]+[ \t\*\n]+)*?(\w+)\s*\([^;{}]*\)\s*\{',c,re.M))-{'if','for','while','switch','defined'}
    r=open(f'audio/src/lame/{m}.rs',encoding='utf8').read(); g=set(re.findall(r'fn (\w+)',r))
    print(m,len(f),'faltan:',sorted(f-g),'de más:',sorted(g-f))
