import subprocess as s,sys
for f in dict.fromkeys(x for x in s.run(['git','ls-files','-mo','--exclude-standard','-z',*sys.argv[1:]],capture_output=True).stdout.decode('utf8').split('\0') if x):
    try: b=open(f,'rb').read()
    except OSError: continue
    if b'\r\n' in b and b'\0' not in b and not f.endswith('.bin'):
        h=s.run(['git','show','HEAD:'+f],capture_output=True)
        if not(h.returncode==0 and b'\r\n' in h.stdout): open(f,'wb').write(b.replace(b'\r\n',b'\n')); print('LF',f)
