"""Comprueba el modelo de replay.py contra las funciones Rust reales, sin leer audio."""
import os,subprocess
from replay import *
src=Path('app/src/medidor.rs').read_text('utf8')
rust='\n'.join(line for line in src.splitlines() if line.startswith(('fn rango(', 'pub fn tramos(')))
rust+='\n'+src[src.index('fn huecos_breves'):src.index('/* ---- Sa')]
rust+="""
fn main() {
    use std::io::{Read, Write};
    let mut stdin=std::io::stdin().lock();
    let mut stdout=std::io::stdout().lock();
    let mut size=[0;4];
    while stdin.read_exact(&mut size).is_ok(){
        let n=u32::from_le_bytes(size) as usize;
        let mut raw=vec![0;9*n];
        stdin.read_exact(&mut raw).unwrap();
        let floats=|v:&[u8]| v.chunks_exact(4).map(|q| f32::from_le_bytes(q.try_into().unwrap())).collect::<Vec<_>>();
        let mut c=floats(&raw[..4*n]);
        let p=floats(&raw[4*n..8*n]);
        let e=&mut raw[8*n..];
        huecos_breves(&c,&p,e);
        stdout.write_all(e).unwrap();
        octavas_breves(&mut c,&p,e);
        stdout.write_all(e).unwrap();
        stdout.write_all(&c.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>()).unwrap();
        stdout.flush().unwrap();
    }
}
"""
Path('tmp/replay.rs').write_text(rust,'utf8')
subprocess.run(['rustc','--edition=2021','-O','-Clinker='+os.environ['NADA_LD'],'-Clinker-flavor=ld','-Clink-self-contained=yes','tmp/replay.rs','-o','tmp/replay.exe'],check=True)
with subprocess.Popen([Path('tmp/replay.exe').resolve()],stdin=subprocess.PIPE,stdout=subprocess.PIPE) as proc:
    for group in ['BASE','ajuste','valida']:
        count=0
        for k,m,v,ok in data(group):
            c,e,p=[dec(m,x) for x in ('c','e','praat_cents10')]
            n=len(e)
            proc.stdin.write(n.to_bytes(4,'little')+c.astype('<f4').tobytes()+p.astype('<f4').tobytes()+e.tobytes())
            proc.stdin.flush()
            for _ in ensayo(c,e,p):
                assert proc.stdout.read(n)==e.tobytes(),(group,k)
            np.testing.assert_allclose(np.frombuffer(proc.stdout.read(n*4),'<f4'),c,atol=.001)
            count+=1
        print(group,count)
    proc.stdin.close()
    assert proc.wait()==0

