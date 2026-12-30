// SPDX-License-Identifier: GPL-3.0-or-later
//! Las figuras (PICTURE) del manual: fon/manual_Picture.cpp, manual_glossary.cpp, manual_spectrum.cpp y manual_exampleSound.cpp, gram/manual_gram.cpp, FFNet/manual_FFNet.cpp
//! (Paul Boersma), dwtools/manual_dwtools.cpp, manual_MDS.cpp y drawMDSClassRelations de MDS.cpp (David Weenink). Copyright (C) 1992-2026 los autores de Praat.
use crate::{alg, fon};
use praat_graficos::{comun::*, sensors::*, Font, Graphics};
use praat_objetos::{clases::*, enums::*};

fn drawOneIpaSymbol(g: &mut Graphics, x: f64, y: f64, symbol: &str) {
    let fontSize = g.Graphics_inqFontSize();
    g.Graphics_rectangle(x - 0.5, x + 0.5, y - 0.5, y + 0.5);
    g.Graphics_setTextAlignment(H::Centre, V::Half);
    g.Graphics_setFont(Font::Times);
    g.Graphics_setFontSize(fontSize * 3.0 / 2.0);
    g.Graphics_text(x, y + 0.25, symbol);
    let buffer: String = symbol.chars().map(|c| if c == '\\' { "\\bs".into() } else { format!("\\{c} ") }).collect();
    g.Graphics_setFont(Font::Helvetica);
    g.Graphics_setFontSize(fontSize * 5.0 / 6.0);
    g.Graphics_text(x, y - 0.25, &buffer);
    g.Graphics_setFontSize(fontSize);
}
fn draw_IPA_consonant_chart(g: &mut Graphics) -> R<()> {
    g.Graphics_setWindow(-0.8, 20.0, 6.0, 19.5)?;
    g.Graphics_setFontStyle(2);
    g.Graphics_setTextRotation(60.0);
    g.Graphics_setTextAlignment(H::Left, V::Half);
    g.Graphics_text(4.0, 17.6, "bilabial");
    g.Graphics_text(5.0, 17.6, "labiodental");
    g.Graphics_text(6.0, 17.6, "dental");
    g.Graphics_text(7.0, 17.6, "alveolar");
    g.Graphics_text(8.0, 17.6, "alv. lateral");
    g.Graphics_text(9.0, 17.6, "postalveolar");
    g.Graphics_text(10.0, 17.6, "retroflex");
    g.Graphics_text(11.0, 17.6, "alveolo-palatal");
    g.Graphics_text(12.0, 17.6, "palatal");
    g.Graphics_text(13.0, 17.6, "labial-palatal");
    g.Graphics_text(14.0, 17.6, "labial-velar");
    g.Graphics_text(15.0, 17.6, "velar");
    g.Graphics_text(16.0, 17.6, "uvular");
    g.Graphics_text(17.0, 17.6, "pharyngeal");
    g.Graphics_text(18.0, 17.6, "epiglottal");
    g.Graphics_text(19.0, 17.6, "glottal");
    g.Graphics_setTextRotation(0.0);
    g.Graphics_setTextAlignment(H::Right, V::Half);
    g.Graphics_text(3.3, 17.0, "voiceless plosive");
    g.Graphics_text(3.3, 16.0, "voiced plosive");
    g.Graphics_text(3.3, 15.0, "nasal");
    g.Graphics_text(3.3, 14.0, "voiceless fricative");
    g.Graphics_text(3.3, 13.0, "voiced fricative");
    g.Graphics_text(3.3, 12.0, "approximant");
    g.Graphics_text(3.3, 11.0, "trill");
    g.Graphics_text(3.3, 10.0, "tap or flap");
    g.Graphics_text(3.3, 9.0, "lateral approx.");
    g.Graphics_text(3.3, 8.0, "implosive");
    g.Graphics_text(3.3, 7.0, "click");
    g.Graphics_setFontStyle(0);
    for (x, y, s) in [(4.0, 17.0, "p"), (4.0, 16.0, "b"), (4.0, 15.0, "m"), (4.0, 14.0, "\\ff"), (4.0, 13.0, "\\bf"), (4.0, 11.0, "\\bc"), (4.0, 8.0, "\\b^"), (4.0, 7.0, "\\O."), (5.0, 15.0, "\\mj"), (5.0, 14.0, "f"), (5.0, 13.0, "v"), (5.0, 12.0, "\\vs"), (5.0, 10.0, "\\V^"), (6.0, 14.0, "\\tf"), (6.0, 13.0, "\\dh"), (6.0, 7.0, "\\|1"), (7.0, 17.0, "t"), (7.0, 16.0, "d"), (7.0, 15.0, "n"), (7.0, 14.0, "s"), (7.0, 13.0, "z"), (7.0, 12.0, "\\rt"), (7.0, 11.0, "r"), (7.0, 10.0, "\\fh"), (7.0, 9.0, "l"), (7.0, 8.0, "\\d^"), (8.0, 17.0, "t^l"), (8.0, 16.0, "d^l"), (8.0, 14.0, "\\l-"), (8.0, 13.0, "\\lz"), (8.0, 12.0, "l"), (8.0, 10.0, "\\rl"), (8.0, 9.0, "l"), (8.0, 7.0, "\\|2"), (9.0, 14.0, "\\sh"), (9.0, 13.0, "\\zh"), (9.0, 7.0, "\\|-"), (10.0, 17.0, "\\t."), (10.0, 16.0, "\\d."), (10.0, 15.0, "\\n."), (10.0, 14.0, "\\s."), (10.0, 13.0, "\\z."), (10.0, 12.0, "\\r."), (10.0, 10.0, "\\f."), (10.0, 9.0, "\\l."), (10.0, 7.0, "!"), (11.0, 14.0, "\\cc"), (11.0, 13.0, "\\zc"), (12.0, 17.0, "c"), (12.0, 16.0, "\\j-"), (12.0, 15.0, "\\nj"), (12.0, 14.0, "\\c,"), (12.0, 13.0, "\\jc"), (12.0, 12.0, "j"), (12.0, 9.0, "\\yt"), (12.0, 8.0, "\\j^"), (13.0, 12.0, "\\ht"), (14.0, 14.0, "\\wt"), (14.0, 12.0, "w"), (15.0, 17.0, "k"), (15.0, 16.0, "\\gs"), (15.0, 15.0, "\\ng"), (15.0, 14.0, "x"), (15.0, 13.0, "\\gf"), (15.0, 12.0, "\\ml"), (15.0, 9.0, "\\lc"), (15.0, 8.0, "\\g^"), (16.0, 17.0, "q"), (16.0, 16.0, "\\gc"), (16.0, 15.0, "\\nc"), (16.0, 14.0, "\\cf"), (16.0, 13.0, "\\ri"), (16.0, 11.0, "\\rc"), (16.0, 8.0, "\\G^"), (17.0, 14.0, "\\h-"), (17.0, 13.0, "\\9e"), (18.0, 17.0, "\\?-"), (18.0, 14.0, "\\hc"), (18.0, 13.0, "\\9-"), (19.0, 17.0, "\\?g"), (19.0, 14.0, "h"), (19.0, 13.0, "\\h^")] { drawOneIpaSymbol(g, x, y, s) }
    Ok(())
}
fn draw_IPA_vowel_chart(g: &mut Graphics) -> R<()> {
    g.Graphics_setWindow(-0.7, 19.0, -0.5, 7.5)?;
    g.Graphics_setFontStyle(2);
    g.Graphics_setTextRotation(60.0);
    g.Graphics_setTextAlignment(H::Left, V::Half);
    g.Graphics_text(4.5, 6.6, "front");
    g.Graphics_text(7.0, 6.6, "central");
    g.Graphics_text(9.5, 6.6, "back");
    g.Graphics_setTextRotation(0.0);
    g.Graphics_setTextAlignment(H::Right, V::Half);
    g.Graphics_text(3.3, 6.0, "close");
    g.Graphics_text(3.3, 5.0, "close centralized");
    g.Graphics_text(3.3, 4.0, "close-mid");
    g.Graphics_text(3.3, 2.0, "open-mid");
    g.Graphics_text(3.3, 0.0, "open");
    g.Graphics_setFontStyle(0);
    for (x, y, s) in [(4.0, 6.0, "i"), (5.0, 6.0, "y"), (6.5, 6.0, "\\i-"), (7.5, 6.0, "\\u-"), (9.0, 6.0, "\\mt"), (10.0, 6.0, "u"), (4.2, 5.0, "\\ic"), (5.2, 5.0, "\\yc"), (9.8, 5.0, "\\hs"), (4.0, 4.0, "e"), (5.0, 4.0, "\\o/"), (6.5, 4.0, "\\e-"), (7.5, 4.0, "\\o-"), (9.0, 4.0, "\\rh"), (10.0, 4.0, "o"), (7.0, 3.0, "\\sw"), (7.0, 1.0, "\\at"), (4.0, 2.0, "\\ef"), (5.0, 2.0, "\\oe"), (6.5, 2.0, "\\er"), (7.5, 2.0, "\\kb"), (9.0, 2.0, "\\vt"), (10.0, 2.0, "\\ct"), (4.0, 1.0, "\\ae"), (4.0, 0.0, "a"), (5.0, 0.0, "\\Oe"), (9.0, 0.0, "\\as"), (10.0, 0.0, "\\ab")] { drawOneIpaSymbol(g, x, y, s) }
    Ok(())
}
#[derive(PartialEq)]
enum Decoration { None, Minimal, Fancy }
fn draw_SpectrumHann(g: &mut Graphics, f1: f64, f2: f64, stop: bool, garnish: Decoration) -> R<()> {
    let fancy = garnish == Decoration::Fancy;
    let (fmin, fmax, df) = if fancy { (300.0, 1300.0, 1.0) } else { (0.0, 4000.0, 4.0) };
    let mut me = fon::Sound_create(1, fmin, fmax, ((fmax - fmin) / df).floor() as i64 + 1, df, fmin)?;
    const w: f64 = 100.0;
    let (f1left, f1right, f2left, f2right) = (f1 - w, f1 + w, f2 - w, f2 + w);
    let halfpibysmooth = std::f64::consts::PI / (w + w);
    g.Graphics_setWindow(fmin, fmax, -0.1, 1.1)?;
    for i in 1..=me.nx {
        let f = me.x1 + (i - 1) as f64 * me.dx;
        let y = if f < f1left { 0.0 }
            else if f < f1right { if f1 > 0.0 { 0.5 - 0.5 * (halfpibysmooth * (f - f1left)).cos() } else { 1.0 } }
            else if f < f2left { 1.0 }
            else if f < f2right { if f2 < fmax { 0.5 + 0.5 * (halfpibysmooth * (f - f2left)).cos() } else { 1.0 } }
            else { 0.0 };
        me.z[p(1, i)] = if stop { 1.0 - y } else { y };
    }
    if garnish != Decoration::None {
        g.Graphics_drawInnerBox();
        g.Graphics_textLeft(true, "Amplitude filter %H (%f)");
        for y in [0.0, 1.0] { g.Graphics_markLeft(y, true, true, false, None) }
    }
    if garnish == Decoration::Minimal {
        g.Graphics_textBottom(true, "Frequency %f (Hz)");
        for x in [0.0, 500.0, 1000.0, 2000.0, 4000.0] { g.Graphics_markBottom(x, true, true, false, None) }
    }
    if fancy {
        g.Graphics_textBottom(true, "Frequency %f");
        for (x, t) in [(f1left, "%f__1_-%w"), (f1, "%f__1_"), (f1right, "%f__1_+%w"), (f2left, "%f__2_-%w"), (f2, "%f__2_"), (f2right, "%f__2_+%w")] { g.Graphics_markBottom(x, false, true, true, Some(t)) }
        g.Graphics_markRight(1.0, false, true, false, Some("0 dB"));
        g.Graphics_markLeft(0.5, true, true, true, None);
        g.Graphics_markRight(0.5, false, true, false, Some("-6 dB"));
    }
    g.Graphics_setColour(if stop { Melder_BLUE } else { Melder_RED });
    Sound_draw(&me, g, 0.0, 0.0, -0.1, 1.1, false, "curve")?;
    g.Graphics_setColour(Melder_BLACK);
    Ok(())
}
/// Los 20457 números de 16 bits de manual_exampleSound.cpp.
pub fn manual_exampleSound() -> R<Sound> {
    let b = include_bytes!("sonido_del_manual.bin");
    let n = b.len() / 2;
    let mut me = fon::Sound_create(1, 0.0, n as f64 / 44100.0, n as i64, 1.0 / 44100.0, 0.5 / 44100.0)?;
    for i in 0..n { me.z[(1, i + 1)] = i16::from_le_bytes([b[2 * i], b[2 * i + 1]]) as f64 / 32768.0 }
    Ok(me)
}
pub fn manual_examplePitch() -> R<Pitch> { fon::Sound_to_Pitch(&manual_exampleSound()?, 0.0, 200.0, 500.0) }
fn getStandardizedLogFrequencyPolsData() -> R<TableOfReal> {
    let mut me = alg::TableOfReal_create_pols1973(false)?;
    for i in 1..=me.numberOfRows { for j in 1..=3 { me.data[p(i, j)] = me.data[p(i, j)].log10() } }
    alg::TableOfReal_standardizeColumns(&mut me);
    for (i, t) in ["standardized log (%F__1_)", "standardized log (%F__2_)", "standardized log (%F__3_)"].iter().enumerate() { me.columnLabels[i] = Some(t.to_string()) }
    Ok(me)
}
fn drawBoxPlot(g: &mut Graphics) -> R<()> {
    let q25 = 25.0;
    let q50 = 50.0;
    let q75 = 60.0;
    let mean = 45.0;
    let hspread = q75 - q25;
    let r = 0.05;
    let w = 0.2;
    let lowerInnerFence = q25 - 1.5 * hspread;
    let upperInnerFence = q75 + 1.5 * hspread;
    let upperOuterFence = q75 + 3.0 * hspread;
    let lowerWhisker = lowerInnerFence + 0.1 * hspread;
    let upperWhisker = upperInnerFence - 0.5 * hspread;
    let ymin = lowerWhisker - 0.1 * hspread;
    let ymax = q75 + 4.0 * hspread;
    let x = 0.0;
    let dx = 0.01;
    let xar = x + 0.7;
    let xtl = xar + dx;
    let xal1 = x + r + dx;
    let xal2 = x + w + r;
    g.Graphics_setWindow(-1.0, 2.0, ymin, ymax)?;
    g.Graphics_setInner();
    g.Graphics_setTextAlignment(H::Left, V::Half);
    g.Graphics_line(x - r, lowerWhisker, x + r, lowerWhisker);
    g.Graphics_line(x, lowerWhisker, x, q25);
    g.Graphics_line(x - w, q25, x + w, q25);
    g.Graphics_line(x - w, q50, x + w, q50);
    g.Graphics_line(x - w, q75, x + w, q75);
    g.Graphics_line(x - w, q25, x - w, q75);
    g.Graphics_line(x + w, q25, x + w, q75);
    g.Graphics_line(x, q75, x, upperWhisker);
    g.Graphics_line(x - r, upperWhisker, x + r, upperWhisker);
    let mut y = q75 + 2.5 * hspread;
    g.Graphics_text(x, y, "*");
    g.Graphics_arrow(xar, y, xal1, y);
    g.Graphics_text(xtl, y, "outlier > %%upperInnerFence%");
    y = q75 + 3.5 * hspread;
    g.Graphics_text(x, y, "o");
    g.Graphics_arrow(xar, y, xal1, y);
    g.Graphics_text(xtl, y, "outlier > %%upperOuterFence%");
    y = upperOuterFence;
    g.Graphics_setLineType(1);
    g.Graphics_line(-xtl, y, xtl, y);
    g.Graphics_text(xtl, y, "%%upperOuterFence%");
    y = upperInnerFence;
    g.Graphics_line(-xtl, y, xtl, y);
    g.Graphics_text(xtl, y, "%%upperInnerFence%");
    g.Graphics_line(x - w, mean, x + w, mean);
    g.Graphics_setLineType(0);
    y = upperWhisker;
    g.Graphics_arrow(xar, y, xal2, y);
    g.Graphics_text(xtl, y, "%%upperWhisker%");
    y = lowerWhisker;
    g.Graphics_arrow(xar, y, xal2, y);
    g.Graphics_text(xtl, y, "%%lowerWhisker%");
    y = q75;
    g.Graphics_arrow(xar, y, xal2, y);
    g.Graphics_text(xtl, y, "%%q75%");
    y = q25;
    g.Graphics_arrow(xar, y, xal2, y);
    g.Graphics_text(xtl, y, "%%q25%");
    y = q50;
    g.Graphics_arrow(xar, y, xal2, y);
    g.Graphics_text(xtl, y, "%%q50%");
    y = mean;
    g.Graphics_arrow(xar, y, xal2, y);
    g.Graphics_text(xtl, y, "%%mean%");
    g.Graphics_unsetInner();
    Ok(())
}
fn drawPartionedMatrix(g: &mut Graphics) -> R<()> {
    let min = 0.0;
    let max = 10.0;
    g.Graphics_setWindow(min, max, min, max)?;
    let mut x1 = 0.0;
    let mut x2 = max;
    let mut y1 = 7.0;
    let mut y2 = 7.0;
    g.Graphics_setLineType(1);
    g.Graphics_line(x1, y1, x2, y2);
    x2 = 3.0; x1 = x2;
    y1 = 0.0;
    y2 = max;
    g.Graphics_line(x1, y1, x2, y2);
    g.Graphics_setLineType(0);
    x1 = 1.5;
    y1 = 7.0 + 3.0 / 2.0;
    g.Graphics_setFontSize(14.0);
    g.Graphics_setTextAlignment(H::Centre, V::Half);
    g.Graphics_text(x1, y1, "##S__yy_#");
    x1 = 3.0 + 7.0 / 2.0;
    g.Graphics_text(x1, y1, "##S__yx_#");
    y1 = 7.0 / 2.0;
    g.Graphics_text(x1, y1, "##S__xx_#");
    x1 = 1.5;
    g.Graphics_text(x1, y1, "##S__xy_#");
    Ok(())
}
fn drawMDSClassRelations(g: &mut Graphics) -> R<()> {
    let boxWidth = 0.3;
    let boxWidth2 = boxWidth / 2.0;
    let boxWidth3 = boxWidth / 3.0;
    let boxHeight = 0.1;
    let boxHeight2 = boxHeight / 2.0;
    let boxHeight3 = boxHeight / 3.0;
    let r_mm = 3.0;
    let dxt = 0.025;
    let dyt = 0.03;
    let dboxx = 1.0 - 0.2 - 2.0 * boxWidth;
    let dboxy = (1.0 - 4.0 * boxHeight) / 3.0;
    let [mut x1, mut x2, mut xm, mut x23, mut x13, mut y1, mut y2, mut ym, mut y23, mut y13] = [0.0; 10];
    let x = [0.0, 0.2, 0.2, 0.7, 0.2, 0.7, 0.2];
    let y = [0.0, 0.9, 0.6, 0.6, 0.3, 0.3, 0.0];
    let text = ["", "Confusion", "Dissimilarity  %\\de__%%ij%_",  "Similarity", "Distance  %d__%%ij%_, %d\\'p__%%ij%_", "ScalarProduct", "Configuration" ];
    g.Graphics_setWindow(-0.05, 1.05, -0.05, 1.05)?;
    g.Graphics_setTextAlignment(H::Centre, V::Half);
    for i in 1..=6 {
    x2 = x[i] + boxWidth;
    y2 = y[i] + boxHeight;
    xm = x[i] + boxWidth2;
    ym = y[i] + boxHeight2;
    g.Graphics_roundedRectangle(x[i], x2, y[i], y2, r_mm);
    g.Graphics_text(xm, ym, text[i]);
    }
    g.Graphics_setLineWidth(2.0);
    g.Graphics_setTextAlignment(H::Left, V::Bottom);
    xm = x[1] + boxWidth2;
    y2 = y[2] + boxHeight;
    g.Graphics_arrow(xm, y[1], xm, y2);
    g.Graphics_text(xm + dxt, y2 + dboxy / 2.0, "pdf");
    x1 = x[1] + boxWidth;
    xm = x[3] + boxWidth2;
    ym = y[1] + boxHeight2;
    y2 = y[3] + boxHeight;
    g.Graphics_line(x1, ym, xm, ym);
    g.Graphics_arrow(xm, ym, xm, y2);
    y2 += dboxy / 2.0 + dyt / 2.0;
    g.Graphics_text(xm + dxt, y2, "average");
    y2 -= dyt;
    g.Graphics_text(xm + dxt, y2, "houtgast");
    x1 = x[2] + boxWidth;
    y23 = y[2] + 2.0 * boxHeight3;
    g.Graphics_arrow(x1, y23, x[3], y23);
    y13 = y[2] + boxHeight3;
    g.Graphics_arrow(x[3], y13, x1, y13);
    x13 = x[4] + boxWidth3;
    y1 = y[4] + boxHeight;
    g.Graphics_arrow(x13, y1, x13, y[2]);
    x23 = x[4] + 2.0 * boxWidth3;
    g.Graphics_arrow(x23, y[2], x23, y1);
    x1 = x23 + dxt;
    y1 = y[2] - dyt;
    x2 = 0.0 + dxt;
    y1 -= dyt;
    g.Graphics_text(x1, y1, "%d\\'p__%%ij%_ = %\\de__%%ij%_");
    g.Graphics_text(x2, y1, "absolute");
    y1 -= dyt;
    g.Graphics_text(x1, y1, "%d\\'p__%%ij%_ = %b\\.c%\\de__%%ij%_");
    g.Graphics_text(x2, y1, "ratio");
    y1 -= dyt;
    g.Graphics_text(x1, y1, "%d\\'p__%%ij%_ = %b\\.c%\\de__%%ij%_+%a");
    g.Graphics_text(x2, y1, "interval");
    y1 -= dyt;
    g.Graphics_text(x1, y1, "%d\\'p__%%ij%_ = \\s{I}-spline (%\\de__%%ij%_)");
    g.Graphics_text(x2, y1, "\\s{I}\\--spline");
    y1 -= dyt;
    g.Graphics_text(x1, y1, "%d\\'p__%%ij%_ = monotone (%\\de__%%ij%_)");
    g.Graphics_text(x2, y1, "monotone");
    x1 = x[4] + boxWidth;
    ym = y[4] + boxHeight2;
    g.Graphics_arrow(x1, ym, x[5], ym);
    y1 = y[6] + boxHeight;
    g.Graphics_arrow(x13, y1, x13, y[4]);
    x13 = x[5] + boxWidth3;
    x23 = x[6] + 2.0 * boxWidth3;
    y1 = y[5] - dboxy / 2.0;
    g.Graphics_line(x13, y[5], x13, y1);
    g.Graphics_line(x13, y1, x23, y1);
    g.Graphics_arrow(x23, y1, x23, y[6] + boxHeight);
    x1 = x[6] + boxWidth + dboxx / 2.0;
    g.Graphics_setTextAlignment(H::Centre, V::Bottom);
    g.Graphics_text(x1, y1, "\\s{TORSCA}");
    g.Graphics_setTextAlignment(H::Centre, V::Top);
    g.Graphics_text(x1, y1, "\\s{YTL}");
    g.Graphics_setLineType(1);
    x23 = x[5] + 2.0 * boxWidth3;
    ym = y[6] + boxHeight2;
    g.Graphics_line(x23, y[5], x23, ym);
    g.Graphics_arrow(x23, ym, x[6] + boxWidth, ym);
    x1 = x[6] + boxWidth + dboxx / 2.0 + boxWidth3;
    g.Graphics_setTextAlignment(H::Centre, V::Bottom);
    g.Graphics_text(x1, ym, "\\s{INDSCAL}");
    ym = y[2] + boxHeight2;
    y2 = y[6] + boxHeight2;
    g.Graphics_line(x[2], ym, 0.0, ym);
    g.Graphics_line(0.0, ym, 0.0, y2);
    g.Graphics_arrow(0.0, y2, x[6], y2);
    g.Graphics_setLineType(0);
    g.Graphics_setLineWidth(1.0);
    g.Graphics_setTextAlignment(H::Left, V::Bottom);
    Ok(())
}
fn drawSpectra(g: &mut Graphics) -> R<()> {
    let sound = fon::Sound_createAsPureTone(1, 0.0, 3.9799, 10000.0, 3333.0, 1.0, 0.0, 0.0)?;
    let dft = fon::Sound_to_Spectrum(&sound, false)?;
    let fft = fon::Sound_to_Spectrum(&sound, true)?;
    let ups = alg::Sound_to_Spectrum_resampled(&sound, 30)?;
    let fontSize = g.Graphics_inqFontSize();
    g.Graphics_setFontSize(10.0);
    g.Graphics_setLineType(0);
    for (s, c, garnish) in [(&fft, Melder_SILVER, true), (&dft, Melder_BLACK, false), (&ups, Melder_RED, false)] {
        g.Graphics_setColour(c);
        Spectrum_draw(s, g, 0.0, 5000.0, -30.0, 110.0, garnish)?;
    }
    g.Graphics_setColour(Melder_BLACK);
    g.Graphics_setFontSize(fontSize);
    Ok(())
}
/// Un tablón, con el orden de las restricciones cambiado o no.
fn tablon(g: &mut Graphics, mut ot: OTGrammar, index: &[i64], input: &str) -> R<()> {
    ot.index[..index.len()].copy_from_slice(index);
    OTGrammar_drawTableau(&mut ot, g, false, input)
}
/// Dibuja la figura que en C++ hace la función `nombre`.
pub fn dibuja(nombre: &str, g: &mut Graphics) -> R<()> {
    use {kOTGrammar_createTongueRootGrammar_constraintSet as Conjunto, kOTGrammar_createTongueRootGrammar_ranking as Posiciones};
    let npa = alg::OTGrammar_create_NPA_grammar;
    let wolof = || alg::OTGrammar_create_tongueRoot_grammar(Conjunto::FIVE, Posiciones::WOLOF);
    match nombre {
        "Electroglottogram_drawStylized" => Electroglottogram_drawStylized(g, true, false),
        "Electroglottogram_drawStylizedLevels" => Electroglottogram_drawStylized(g, false, true),
        "drawBoxPlot" => drawBoxPlot(g),
        "drawCarrollWishConfigurationExample" => { g.Graphics_setWindow(-2.0, 2.0, -2.0, 2.0)?; Configuration_draw(&alg::Configuration_createCarrollWishExample()?, g, 1, 2, -2.0, 2.0, -2.0, 2.0, 0, true, "", true) }
        "drawCarrollWishSalienceExample" => Salience_draw(&alg::Salience_createCarrollWishExample()?, g, 1, 2, true),
        "drawFFNet_345" => FFNet_drawTopology(&alg::FFNet_create(3, 4, 0, 5, false)?, g),
        "drawIsplineExample" => drawSplines(g, 0.0, 1.0, 0.0, 1.5, kMDS_splineType::I_SPLINE, 3, "0.3 0.5 0.6", true),
        "drawMsplineExample" => drawSplines(g, 0.0, 1.0, 0.0, 10.0, kMDS_splineType::M_SPLINE, 3, "0.3 0.5 0.6", true),
        "drawLetterRConfigurationExample" => { g.Graphics_setWindow(-6.0, 4.0, -7.0, 5.0)?; Configuration_draw(&alg::Configuration_createLetterRExample(1)?, g, 1, 2, -6.0, 4.0, -7.0, 5.0, 0, true, "", true) }
        "drawLetterRConfigurationExample2" => Configuration_draw(&alg::Configuration_createLetterRExample(2)?, g, 1, 2, -0.8, 1.2, -0.8, 0.7, 0, true, "", true),
        "drawLetterRRegression" => { let (d, c) = (alg::Dissimilarity_createLetterRExample(32.5)?, alg::Configuration_createLetterRExample(2)?); Dissimilarity_Configuration_drawMonotoneRegression(&d, &c, g, kMDS_TiesHandling::PRIMARY_APPROACH, 0.0, 200.0, 0.0, 2.2, 1.0, "+", true) }
        "drawLetterRShepard" => { let (d, c) = (alg::Dissimilarity_createLetterRExample(32.5)?, alg::Configuration_createLetterRExample(2)?); Dissimilarity_Configuration_drawShepardDiagram(&d, &c, g, 0.0, 200.0, 0.0, 2.2, 1.0, "+", true) }
        "drawMDSClassRelations" => drawMDSClassRelations(g),
        "drawPartionedMatrix" => drawPartionedMatrix(g),
        "drawPolsDiscriminantConfiguration" => { let me = getStandardizedLogFrequencyPolsData()?; let d = alg::TableOfReal_to_Discriminant(&me)?; Configuration_draw(&alg::Discriminant_TableOfReal_to_Configuration(&d, &me, 2)?, g, 1, 2, -2.9, 2.9, -2.9, 2.9, 0, true, "", true) }
        "drawPolsF1F2ConcentrationEllipses" => Discriminant_drawConcentrationEllipses(&alg::TableOfReal_to_Discriminant(&getStandardizedLogFrequencyPolsData()?)?, g, 1.0, false, None, false, 1, 2, -2.9, 2.9, -2.9, 2.9, 12.0, true),
        "drawPolsF1F2_log" => { g.Graphics_setWindow(-2.9, 2.9, -2.9, 2.9)?; TableOfReal_drawScatterPlot(&getStandardizedLogFrequencyPolsData()?, g, 1, 2, 0, 0, -2.9, 2.9, -2.9, 2.9, 10, true, "+", true) }
        "drawSpectra" => drawSpectra(g),
        "draw_IPA_consonant_chart" => draw_IPA_consonant_chart(g),
        "draw_IPA_vowel_chart" => draw_IPA_vowel_chart(g),
        "draw_Infant_swtI" => {
            let mut ot = alg::OTGrammar_create_tongueRoot_grammar(Conjunto::FIVE, Posiciones::INFANT)?;
            for (c, d) in ot.constraints.iter_mut().zip([3.0, 4.0, 2.0, 1.0, 5.0]) { c.disharmony = d }
            alg::OTGrammar_sort(&mut ot)?;
            tablon(g, ot, &[], "\\swt\\ic")
        }
        "draw_NPA_assimilate_anpa" => tablon(g, npa()?, &[3, 1, 2], "an+pa"),
        "draw_NPA_assimilate_atma" => tablon(g, npa()?, &[3, 1, 2], "at+ma"),
        "draw_NPA_faithful_anpa" => tablon(g, npa()?, &[3, 2, 1], "an+pa"),
        "draw_NPA_faithful_atma" => tablon(g, npa()?, &[3, 2, 1], "at+ma"),
        "draw_NoCoda_pat" => tablon(g, alg::OTGrammar_create_NoCoda_grammar()?, &[], "pat"),
        "draw_NoCoda_reverse" => tablon(g, alg::OTGrammar_create_NoCoda_grammar()?, &[2, 1], "pat"),
        "draw_SpectrumPassHann" => draw_SpectrumHann(g, 500.0, 1000.0, false, Decoration::Fancy),
        "draw_SpectrumPassHann_decompose" => {
            draw_SpectrumHann(g, 0.0, 500.0, false, Decoration::Minimal)?;
            for (a, b) in [(500.0, 1000.0), (1000.0, 2000.0), (2000.0, 4000.0)] { draw_SpectrumHann(g, a, b, false, Decoration::None)? }
            Ok(())
        }
        "draw_SpectrumStopHann" => draw_SpectrumHann(g, 500.0, 1000.0, true, Decoration::Fancy),
        "draw_SpectrumStopHann_decompose" => { draw_SpectrumHann(g, 500.0, 1000.0, false, Decoration::Minimal)?; draw_SpectrumHann(g, 500.0, 1000.0, true, Decoration::None) }
        "draw_TimeDomain_Pitch" => Pitch_draw(&manual_examplePitch()?, g, 0.0, 0.0, 200.0, 500.0, true, false, kPitch_unit::HERTZ),
        "draw_TimeDomain_Sound" => Sound_draw(&manual_exampleSound()?, g, 0.0, 0.0, 0.0, 0.0, true, "curve"),
        "draw_Wolof_ItI" => tablon(g, wolof()?, &[], "\\ict\\ic"),
        "draw_Wolof_etE" => tablon(g, wolof()?, &[], "et\\ef"),
        "draw_Wolof_itE" => tablon(g, wolof()?, &[], "it\\ef"),
        "draw_Wolof_schwatschwa" => tablon(g, wolof()?, &[], "\\swt\\sw"),
        _ => throw(format!("No hay ninguna figura «{nombre}».")),
    }
}
