// SPDX-License-Identifier: GPL-3.0-or-later
//! Data_readFromFile (sys/Data.cpp, Paul Boersma) con los reconocedores de archivos de Praat, en el orden en que los instala.
use crate::contexto::Ctx;
use praat_interprete::anfitrion::Anfitrion;
use praat_melder::{throw, Context, R};
use praat_objetos::{data::{read_from_binary, read_from_text}, thing::{directory_being_read, set_directory_being_read, Data}};
use std::path::Path;

fn busca(h: &[u8], x: &[u8]) -> Option<usize> { h.windows(x.len()).position(|w| w == x) }
type Reconoce = fn(&mut Ctx, &str, &[u8]) -> R<Option<Box<dyn Data>>>;
/// `None`: archivo reconocido, pero sin datos (un dibujo de Praat).
pub fn Data_readFromFile(c: &mut Ctx, f: &str) -> R<Option<Box<dyn Data>>> {
    let data = c.h.lee_archivo(f)?;
    let antes = directory_being_read();
    set_directory_being_read(Path::new(f).parent().unwrap_or(Path::new("")));
    let r = reconoce(c, f, &data);
    set_directory_being_read(&antes);
    r
}
fn reconoce(c: &mut Ctx, f: &str, data: &[u8]) -> R<Option<Box<dyn Data>>> {
    let texto = |d: &[u8]| read_from_text(d).context(|| format!("Data not read from text file “{f}”.")).map(Some);
    let h = &data[..data.len().min(512)];
    let n = h.len();
    if n > 9 && h.starts_with(&[0x1f, 0x8b]) { return texto(data); }
    if data.starts_with(b"ManPagesTextFile") { return crate::manual::lee_paginas(f).context(|| format!("Data not read from text file “{f}”.")).map(Some); }
    let cerca = |x: &[u8]| n > 11 && busca(h, x).is_some_and(|p| p + x.len() < n && p < 40);
    if data.contains(&0) && (cerca(b"TextFile") || cerca(b"Text2File")) { c.p.avisa_nulos(f, data) }
    if cerca(b"TextFile") || cerca(b"Text2File") { return texto(data); }
    if n > 22 && busca(&h[..n.min(100)], b"T\0e\0x\0t\0F\0i\0l\0e").is_some_and(|p| p + 15 < n && p < 80) { return texto(data); }
    if n > 13 && (cerca(b"BinaryFile") || cerca(b"Binary2File")) { return read_from_binary(data).map_err(|e| if e.0 == "Not a Data binary file." { praat_melder::MelderError(format!("File “{f}” is not a Data binary file.")) } else { e }).context(|| format!("Data not read from binary file “{f}”.")).map(Some); }
    use crate::{etiquetas::*, otros_lectores::*};
    // pictureRecognizer (sys/praat_picture.cpp)
    if h.starts_with(b"PraatPicture") { return crate::dibujo::dibujo(c).GRAPHICS_Picture_readFromPraatPictureFile(data).map(|_| None); }
    let lista: &[Reconoce] = &[guiones, cgnSyntaxFileRecognizer, cronologico, IDXFormattedMatrixFileRecognizer, self::sonido, movieFileRecognizer, crate::audio::especial, TextGrid_TIMITLabelFileRecognizer, TextGrid_KielLabelFileRecognizer, imagen,
        bdfFileRecognizer, cmuAudioFileRecognizer, crate::audio::oggFileRecognizer, xlsxFileRecognizer, CarstensEMA50xV3PosFileRecognizer, CarstensEMA50xV3AmpFileRecognizer, HTKParameterFileRecognizer, separada_por_tabuladores];
    for g in lista { if let Some(x) = g(c, f, data)? { return Ok(Some(x)); } }
    if h.iter().all(|b| (32..=126).contains(b)) { return texto(data); }
    throw(format!("File “{f}” not recognized."))
}
// Los reconocedores de praat_Sound.cpp y praat_uvafon_init.cpp ya traducidos, en su orden (registro.txt).
fn sonido(c: &mut Ctx, f: &str, d: &[u8]) -> R<Option<Box<dyn Data>>> {
    if d.len() < 16 { return Ok(None); }
    let si = d.starts_with(b"FORM") && &d[8..11] == b"AIF" || d.starts_with(b"RIFF") && (&d[8..12] == b"WAVE" || &d[8..12] == b"CDDA") || d.starts_with(b".snd") || d.starts_with(b"NIST_1A") || d.starts_with(b"fLaC") || f.to_lowercase().ends_with(".mp3") && praat_audio::mp3::recognize(d);
    if si { Ok(Some(Box::new(crate::audio::Sound_readFromSoundFile(c.p, f, d)?))) } else { Ok(None) }
}
/// movieFileRecognizer (fon/praat_Sound.cpp)
fn movieFileRecognizer(_: &mut Ctx, f: &str, d: &[u8]) -> R<Option<Box<dyn Data>>> {
    let n = f.to_lowercase();
    if d.len() < 512 || !n.ends_with(".mov") && !n.ends_with(".avi") { return Ok(None); }
    throw("This Praat version cannot open movie files.")
}
/// scriptRecognizer y notebookRecognizer (sys/praat_objectMenus.cpp): dan un Script o un Notebook, que solo sirven para abrir su editor. Por lotes, Praat se cierra («No sequential unique ID for class Script»).
fn guiones(_: &mut Ctx, f: &str, d: &[u8]) -> R<Option<Box<dyn Data>>> {
    let n = f.to_lowercase();
    if d.len() < 2 { return Ok(None); }
    if d.starts_with(b"#!") || n.ends_with(".praat") || n.ends_with(".html") { return throw("Pendiente de traducir: abrir un guion en su editor."); }
    if n.ends_with(".praatnb") || n.ends_with(".cpp") { return throw("Pendiente de traducir: abrir un cuaderno en su editor."); }
    Ok(None)
}
/// imageFileRecognizer (fon/praat_Matrix.cpp)
fn imagen(_: &mut Ctx, f: &str, _: &[u8]) -> R<Option<Box<dyn Data>>> {
    let n = f.to_lowercase();
    if ![".jpg", ".jpeg", ".png", ".tiff", ".tif"].iter().any(|x| n.ends_with(x)) { return Ok(None); }
    Ok(Some(Box::new(crate::fon::Photo_readFromImageFile(f)?)))
}
/// tabSeparatedFileRecognizer. Las marcas de UTF-16 están mal escritas en Praat (EF FF, FF EF), así que solo cuenta la rama de 8 bits.
fn separada_por_tabuladores(c: &mut Ctx, f: &str, d: &[u8]) -> R<Option<Box<dyn Data>>> {
    if d[..d.len().min(512)].iter().find(|b| matches!(b, b'\t' | b'\n' | b'\r')) != Some(&b'\t') { return Ok(None); }
    Ok(Some(Box::new(crate::lectores::Table_readFromCharacterSeparatedTextFile(c.p, f, '\t', false)?)))
}
/// fon/praat_uvafon_init.cpp y fon/TextGrid_files.cpp (Paul Boersma, David Weenink).
fn cronologico(_: &mut Ctx, f: &str, data: &[u8]) -> R<Option<Box<dyn Data>>> {
    const TAG: &str = "Praat chronological TextGrid text file";
    if data.len() < 100 { return Ok(None) }
    let firma = format!("\"{TAG}\"");
    if !data.starts_with(firma.as_bytes()) {
        let mut h = [0; 100];
        h.copy_from_slice(&data[..100]);
        h.iter_mut().filter(|b| **b == 0).for_each(|b| *b = 1);
        let wide: Vec<_> = firma.bytes().flat_map(|b| [b, 1]).collect();
        if busca(&h, &wide[..wide.len()-1]).is_none() { return Ok(None) }
    }
    TextGrid_readFromChronologicalTextFile(data).map(|x| Some(Box::new(x) as Box<dyn Data>))
        .context(|| format!("TextGrid not read from chronological text file \u{201c}{f}\u{201d}."))
}
fn TextGrid_readFromChronologicalTextFile(data: &[u8]) -> R<praat_objetos::clases::TextGrid> {
    use praat_objetos::clases::*;
    let mut t = praat_melder::readtext::MelderReadText::from_bytes(data)?;
    if t.string()?.as_deref() != Some("Praat chronological TextGrid text file") {
        return throw("This is not a chronological TextGrid text file.")
    }
    let mut grid = crate::fon::TextGrid_createWithoutTiers(0.0, 0.0)?;
    grid.base.v1_read_text(&mut t, 0, &TextGrid_class)?;
    for _ in 0..t.i32()? {
        let clase = t.string()?.unwrap_or_default();
        let mut tier: Box<dyn Data> = match clase.as_str() {
            "IntervalTier" => Box::<IntervalTier>::default(),
            "TextTier" => Box::<TextTier>::default(),
            _ => return throw(format!("Unknown tier class \"{clase}\".")),
        };
        tier.thing_mut().name = t.string()?;
        let ci = tier.class_info();
        use crate::clases::Clase;
        Function::de_mut(&mut *tier).unwrap().v1_read_text(&mut t, 0, ci)?;
        grid.tiers.as_mut().unwrap().items.push(tier);
    }
    loop {
        let n = match t.i32() {
            Err(e) if e.0.contains("Early end of text") => break,
            x => x?,
        };
        crate::fon::TextGrid_checkSpecifiedTierNumberWithinRange(&grid, n)?;
        let tier = grid.tiers.as_mut().unwrap().items[n as usize - 1].as_any_mut();
        if let Some(tier) = tier.downcast_mut::<IntervalTier>() {
            let mut x = TextInterval::default();
            x.v1_read_text(&mut t, 0, &TextInterval_class)?;
            tier.intervals.add_to_sorted_set(x, |x| x.xmin);
        } else {
            let mut x = TextPoint::default();
            x.v1_read_text(&mut t, 0, &TextPoint_class)?;
            tier.downcast_mut::<TextTier>().unwrap().points.add_to_sorted_set(x, |x| x.number);
        }
    }
    Ok(grid)
}
