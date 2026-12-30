import re,sys
for f in sys.argv[1:]:
    c=open('../../../Laboratorio/praat-fuente/external/lame/'+f,encoding='latin1').read(); c=re.sub(r'/\*.*?\*/','',c,flags=re.S); c=re.sub(r'[ \t]+\n','\n',c); c=re.sub(r'\n\n+','\n',c); print('=====',f); print(re.sub(r'^( +)',lambda m:' '*(len(m[1])//2),c,flags=re.M))
