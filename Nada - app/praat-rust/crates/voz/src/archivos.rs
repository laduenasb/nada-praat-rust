// Praat dwsys/FileInMemory.cpp y external/espeak/espeak_praat_FileInMemorySet_add*.cpp
// Copyright (C) 2005-2014 Jonathan Duddington, 2015-2023 Reese Dunn,
// 2012-2024 David Weenink, 2017,2024-2026 Paul Boersma. GPL-3.0-or-later.
use std::sync::LazyLock;
pub struct FileInMemory {pub ruta:&'static str,pub datos:&'static [u8]}
pub static FICHEROS:LazyLock<Vec<FileInMemory>>=LazyLock::new(||{
    include_str!("../datos/indice.tsv").lines().map(|linea|{
        let mut campos=linea.split('\t');
        let ruta=campos.next().unwrap();
        let bloque:&[u8]=match campos.next().unwrap(){
            "Languages"=>include_bytes!("../datos/Languages.bin"),
            "Voices"=>include_bytes!("../datos/Voices.bin"),
            "Dicts"=>include_bytes!("../datos/Dicts.bin"),
            "Phon"=>include_bytes!("../datos/Phon.bin"),
            _=>unreachable!()
        };
        let inicio:usize=campos.next().unwrap().parse().unwrap();
        let n:usize=campos.next().unwrap().parse().unwrap();
        assert_eq!(bloque[inicio+n],0);
        FileInMemory{ruta,datos:&bloque[inicio..inicio+n]}
    }).collect()
});
pub fn buscar(ruta:&str)->Option<&'static FileInMemory>{
    FICHEROS.binary_search_by(|f|f.ruta.cmp(ruta)).ok().map(|i|&FICHEROS[i])
}
