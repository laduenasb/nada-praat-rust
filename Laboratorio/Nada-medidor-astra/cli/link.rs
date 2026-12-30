use std::{env,fs,process::Command};
fn main(){
 let long=env::var("NADA_LONG").unwrap();
 let short=env::var("NADA_SHORT").unwrap();
 let fix=|s:&str|s.replace("\\ "," ").replace(&long.replace("\\","\\\\"),&short.replace("\\","/")).replace(&long,&short).replace(&long.replace('\\',"/"),&short);
 let mut cmd=Command::new(env::var("NADA_LD").unwrap());
 for arg in env::args().skip(1){
    if let Some(f)=arg.strip_prefix('@'){
        let bytes=fs::read(f).unwrap();
        if bytes.starts_with(&[255,254]){
            let v:Vec<_>=bytes.chunks_exact(2).map(|x|u16::from_le_bytes([x[0],x[1]])).collect();
            let out:Vec<u8>=fix(&String::from_utf16(&v).unwrap()).encode_utf16().flat_map(u16::to_le_bytes).collect();
            fs::write(f,out).unwrap();
        }else{fs::write(f,fix(&String::from_utf8(bytes).unwrap())).unwrap()}
    }
    cmd.arg(fix(&arg));
 }
 std::process::exit(cmd.status().unwrap().code().unwrap_or(1));
}



