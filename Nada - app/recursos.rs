// Icono, versión y manifiesto de los programas, escritos a mano en formato .res: así no hace falta el compilador de recursos de Visual Studio.
include!("src/icono.rs");
fn u16s(s: &str) -> Vec<u8> { s.encode_utf16().chain([0]).flat_map(|c| c.to_le_bytes()).collect() }
fn al4(v: &mut Vec<u8>) { while v.len() % 4 != 0 { v.push(0) } }
fn trozo(o: &mut Vec<u8>, tipo: u16, id: u16, d: &[u8]) {
    al4(o); o.extend((d.len() as u32).to_le_bytes()); o.extend(32u32.to_le_bytes()); for x in [0xFFFF, tipo, 0xFFFF, id] { o.extend((x as u16).to_le_bytes()) }
    o.extend(0u32.to_le_bytes()); o.extend(0x1030u16.to_le_bytes()); o.extend(0x0C0Au16.to_le_bytes()); o.extend([0; 8]); o.extend(d); al4(o);
}
/// bloque de VERSIONINFO: longitud, longitud del valor, tipo, clave, valor, hijos
fn bloque(k: &str, valor: &[u8], lv: u16, texto: bool, hijos: &[Vec<u8>]) -> Vec<u8> { let mut b = vec![0, 0]; b.extend(lv.to_le_bytes()); b.extend((texto as u16).to_le_bytes()); b.extend(u16s(k)); al4(&mut b); b.extend(valor); for h in hijos { al4(&mut b); b.extend(h) } let n = b.len() as u16; b[..2].copy_from_slice(&n.to_le_bytes()); b }
fn recursos(nombre: &str, v: [u16; 3]) -> Vec<u8> {
    let mut o = vec![0, 0, 0, 0, 32, 0, 0, 0, 0xFF, 0xFF, 0, 0, 0xFF, 0xFF, 0, 0]; o.extend([0; 16]);
    let tam = [16u32, 24, 32, 48, 64, 128, 256]; let mut g = vec![0, 0, 1, 0, tam.len() as u8, 0];
    for (k, n) in tam.into_iter().enumerate() {
        let p = dibuja_icono(n); let mut d = vec![]; d.extend(40u32.to_le_bytes()); d.extend(n.to_le_bytes()); d.extend((n * 2).to_le_bytes()); d.extend(1u16.to_le_bytes()); d.extend(32u16.to_le_bytes()); d.extend([0; 24]);
        for y in (0..n).rev() { for x in 0..n { let i = ((y * n + x) * 4) as usize; d.extend([p[i + 2], p[i + 1], p[i], p[i + 3]]) } } d.resize(d.len() + (n.div_ceil(32) * 4 * n) as usize, 0);
        let b = if n == 256 { 0 } else { n as u8 }; g.extend([b, b, 0, 0, 1, 0, 32, 0]); g.extend((d.len() as u32).to_le_bytes()); g.extend((k as u16 + 1).to_le_bytes()); trozo(&mut o, 3, k as u16 + 1, &d);
    }
    trozo(&mut o, 14, 1, &g);
    let hi = ((v[0] as u32) << 16) | v[1] as u32; let lo = (v[2] as u32) << 16; let mut f = vec![]; for x in [0xFEEF04BDu32, 0x10000, hi, lo, hi, lo, 0x3F, 0, 0x40004, 1, 0, 0, 0] { f.extend(x.to_le_bytes()) }
    let ver = format!("{}.{}.{}", v[0], v[1], v[2]); let t: Vec<Vec<u8>> = [("FileDescription", nombre), ("ProductName", "Nāda"), ("FileVersion", &ver), ("ProductVersion", &ver)].iter().map(|(k, s)| bloque(k, &u16s(s), s.encode_utf16().count() as u16 + 1, true, &[])).collect();
    let mut tr = vec![]; tr.extend(0x0C0Au16.to_le_bytes()); tr.extend(1200u16.to_le_bytes());
    let vi = bloque("VS_VERSION_INFO", &f, 52, false, &[bloque("StringFileInfo", &[], 0, true, &[bloque("0C0A04B0", &[], 0, true, &t)]), bloque("VarFileInfo", &[], 0, true, &[bloque("Translation", &tr, 4, false, &[])])]); trozo(&mut o, 16, 1, &vi);
    trozo(&mut o, 24, 1, br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0"><trustInfo xmlns="urn:schemas-microsoft-com:asm.v3"><security><requestedPrivileges><requestedExecutionLevel level="asInvoker" uiAccess="false"/></requestedPrivileges></security></trustInfo><dependency><dependentAssembly><assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0" processorArchitecture="*" publicKeyToken="6595b64144ccf1df" language="*"/></dependentAssembly></dependency><compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1"><application><supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"/></application></compatibility><application xmlns="urn:schemas-microsoft-com:asm.v3"><windowsSettings><dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2</dpiAwareness></windowsSettings></application></assembly>"#); o
}
