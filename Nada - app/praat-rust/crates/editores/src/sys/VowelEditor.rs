// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/VowelEditor (.h y .cpp): dibujar con el ratón una trayectoria de F1 y F2 y oír la vocal.
//! Copyright (C) 2008-2025 David Weenink, 2015-2025 Paul Boersma. Traducido de Praat 7.0.04.
use crate::*;
use praat_algoritmos::dwtools::{KlattGrid::{KlattGrid_create, KlattGrid_replaceFormantGrid}, Table_dataSets::{Table_create_petersonBarney1952, Table_create_polsVanNierop1973, Table_create_weenink1983}};
use praat_graficos::base::{MelderColour_fromColourName, MelderColour_fromColourNameOrNumberStringOrRGBString, MelderColour_fromColourNameOrRGBString};
use praat_graficos::{Graphics, H, V};
use praat_melder::Context;
use praat_numeros::{cmath::{cos, hypot, log, pow}, nummath::NUMpi, vec::splitByWhitespace_VEC};
use praat_objetos::{clases::{FormantGrid, PitchTier, Sound, Table}, enums as ek};
use praat_ordenes::{fon::{FormantGrid_addBandwidthPoint, FormantGrid_addFormantPoint, FormantGrid_createEmpty, PitchTier_create, PitchTier_to_Sound_pulseTrain, RealTier_addPoint, Sound_FormantGrid_filter_inplace, Vector_scale}, stat::*};

type Color = [f64; 3];
#[derive(Clone, Copy)]
struct TrajectoryPoint { number: f64, f1: f64, f2: f64, colour: Color }
/// Los puntos, por orden de tiempo y sin dos en el mismo.
#[derive(Default)]
pub struct Trajectory { xmin: f64, xmax: f64, points: Vec<TrajectoryPoint> }

const STATUS_INFO: i32 = 3 * Gui_LABEL_HEIGHT;
const MARGIN_BOTTOM: i32 = 100 + STATUS_INFO;

editor! { structVowelEditor as VowelEditor : structEditor => structEditor, structDataGui ; {
    graphics: GraphicsScreen = nulo(), width: i32 = 0, height: i32 = 0, marks: Option<Table> = None, trajectory: Trajectory = Default::default(), extraFrequencyBandwidthPairs: Vec<f64> = vec![],
    drawingArea: GuiDrawingArea = nulo(), playButton: GuiButton = nulo(), reverseButton: GuiButton = nulo(), publishButton: GuiButton = nulo(),
    f0TextField: GuiText = nulo(), f0SlopeTextField: GuiText = nulo(), durationTextField: GuiText = nulo(), extendTextField: GuiText = nulo(), startInfo: GuiLabel = nulo(), endInfo: GuiLabel = nulo(),
    anchorTime: f64 = 0.0, previousX: f64 = 0.0, previousY: f64 = 0.0, dt: f64 = 0.0,
} }

fn recorta(a: f64, x: f64, b: f64) -> f64 { if x < a { a } else if x > b { b } else { x } }
impl Trajectory {
    fn create(duration: f64) -> Self { Trajectory { xmin: 0.0, xmax: duration, points: vec![] } }
    fn addPoint(&mut self, time: f64, f1: f64, f2: f64, colour: Color) {
        if self.xmax < time { self.xmax = time }
        let i = self.points.partition_point(|p| p.number < time);
        if self.points.get(i).is_none_or(|p| p.number != time) { self.points.insert(i, TrajectoryPoint { number: time, f1, f2, colour }) }
    }
    fn newDuration(&mut self, newDuration: f64) {
        if newDuration != self.xmax {
            let multiplier = newDuration / self.xmax;
            for p in &mut self.points { p.number *= multiplier }
            self.xmax = newDuration
        }
    }
    fn reverse(&mut self) {
        self.points.reverse();
        for p in &mut self.points { p.number = self.xmax - p.number }
    }
    fn shift_semitones(&mut self, f1_st: f64, f2_st: f64) {
        for p in &mut self.points {
            p.f1 *= pow(2.0, f1_st / 12.0);
            p.f2 *= pow(2.0, f2_st / 12.0)
        }
    }
    /// El punto entre p1 y p2 en ese tiempo.
    fn entre(p1: TrajectoryPoint, p2: TrajectoryPoint, time: f64) -> (f64, f64) {
        let t = (time - p1.number) / (p2.number - p1.number);
        ((p2.f1 - p1.f1).mul_add(t, p1.f1), (p2.f2 - p1.f2).mul_add(t, p1.f2))
    }
    /// If a segment runs from p1 to p2 then its colour is determined by p1.
    fn setColour(&mut self, mut startTime: f64, mut endTime: f64, colour: Color) -> R<()> {
        // Function_intersectRangeWithDomain
        if startTime < self.xmin { startTime = self.xmin }
        if endTime > self.xmax { endTime = self.xmax }
        let n = self.points.len();
        let inicio = self.points.partition_point(|p| p.number < startTime);   // desde 0
        let fin = self.points.partition_point(|p| p.number <= endTime);   // cuántos hay hasta endTime
        if endTime <= startTime || inicio >= n || fin == 0 { return throw("The time interval is not part of the trajectory.") }
        for i in inicio..fin { self.points[i].colour = colour }
        let p1 = self.points[fin - 1];
        if p1.number == endTime {
            if fin < n { self.points[fin - 1].colour = self.points[fin].colour }
        } else if let Some(&p2) = self.points.get(fin) {
            let (f1, f2) = Self::entre(p1, p2, endTime);
            self.addPoint(endTime, f1, f2, if inicio >= fin { p1.colour } else { p2.colour })
        }
        let p2 = self.points[inicio];
        if p2.number == startTime {
            if inicio > 0 { self.points[inicio].colour = colour }
        } else if inicio > 0 {
            let (f1, f2) = Self::entre(self.points[inicio - 1], p2, startTime);
            self.addPoint(startTime, f1, f2, colour)
        }
        Ok(())
    }
}
fn isValidVowelMarksTableFile(file: &str) -> Option<Table> {
    if !std::path::Path::new(file).is_file() { return None }
    let mut data = Data_readFromFile(file).ok()??;
    let marks = std::mem::take(data.as_any_mut().downcast_mut::<Table>()?);
    ["Vowel", "F1", "F2"].iter().all(|c| Table_columnNameToNumber_e(&marks, c).is_ok()).then_some(marks)
}
impl VowelEditor {
    fn getXFromF2(self, f2: f64) -> f64 { let (min, max) = (self.iR("window_f2min"), self.iR("window_f2max")); log(f2 / max) / log(min / max) }
    fn getYFromF1(self, f1: f64) -> f64 { let (min, max) = (self.iR("window_f1min"), self.iR("window_f1max")); log(f1 / max) / log(min / max) }
    /// (x, y)
    fn getXYFromF1F2(self, f1: f64, f2: f64) -> (f64, f64) { (self.getXFromF2(f2), self.getYFromF1(f1)) }
    fn getF1F2FromXY(self, x: f64, y: f64) -> (f64, f64) {
        let f = |min: &str, max: &str, x: f64| self.iR(min) * pow(self.iR(max) / self.iR(min), 1.0 - x);
        (f("window_f1min", "window_f1max", y), f("window_f2min", "window_f2max", x))
    }
    fn clipF1F2(self, f1: f64, f2: f64) -> (f64, f64) { (recorta(self.iR("window_f1min"), f1, self.iR("window_f1max")), recorta(self.iR("window_f2min"), f2, self.iR("window_f2max"))) }
    fn color(self) -> Color { MelderColour_fromColourNameOrRGBString(&self.iS("trajectory_colour")) }
    fn getF0AtTime(self, time: f64) -> f64 { recorta(self.iR("f0_minimum"), self.iR("f0_start") * pow(2.0, self.iR("f0_slope") * time), self.iR("f0_maximum")) }
}
fn VowelEditor_create_twoFormantSchwa(mut me: VowelEditor) {
    let (duracion, colour) = (me.iR("trajectory_minimumDuration"), me.color());
    me.trajectory = Trajectory::create(duracion);
    me.trajectory.addPoint(0.0, 500.0, 1500.0, colour);
    me.trajectory.addPoint(duracion, 500.0, 1500.0, colour)
}
fn getRealFromTextWidget(me: GuiText) -> f64 { Interpreter_numericExpression(&GuiText_getString(me)).unwrap_or(undefined) }
fn VowelEditor_updateFromExtendDurationTextWidget(me: VowelEditor) {
    let (mut extend, minimo) = (getRealFromTextWidget(me.extendTextField), me.iR("trajectory_minimumDuration"));
    if isundef(extend) || extend <= minimo { extend = minimo }
    GuiText_setString(me.extendTextField, &Melder_double(extend));
    me.setInstancePref("trajectory_extendDuration", extend)
}
/// Always update; GuiObject text might have changed.
fn VowelEditor_updateTrajectorySpecification(mut me: VowelEditor) {
    let (mut duration, minimo) = (getRealFromTextWidget(me.durationTextField), me.iR("trajectory_minimumDuration"));
    if isundef(duration) || duration < minimo { duration = minimo }
    me.setInstancePref("trajectory_duration", duration);
    GuiText_setString(me.durationTextField, &Melder_fixed(duration, 6));
    me.trajectory.newDuration(duration);
    let f0 = recorta(me.iR("f0_minimum"), getRealFromTextWidget(me.f0TextField), me.iR("f0_maximum"));
    GuiText_setString(me.f0TextField, &Melder_double(f0));
    me.setInstancePref("f0_start", f0);
    let mut slope = getRealFromTextWidget(me.f0SlopeTextField);
    if isundef(slope) { slope = 0.0 }
    me.setInstancePref("f0_slope", slope);
    GuiText_setString(me.f0SlopeTextField, &Melder_double(slope))
}
fn Sound_fadeIn(me: &mut Sound, duration: f64) {
    let numberOfSamples = (duration / me.dx).floor() as i64;
    if numberOfSamples < 2 { return }
    let nx = me.nx as usize;
    // Lo casi inaudible del principio se pone a cero, y la ventana empieza donde ya suena.
    let zmin = 0.5 / pow(2.0, 16.0);
    let mut istart = 1;
    while me.z[(1, istart)].abs() < zmin && istart < nx { me.z[(1, istart)] = 0.0; istart += 1 }
    let numberOfSamples = (numberOfSamples as usize).min(nx - istart + 1);
    for i in 1..=numberOfSamples {
        let phase = NUMpi * (i - 1) as f64 / (numberOfSamples as i64 - 1) as f64;
        me.z[(1, istart + i - 1)] *= 0.5 * (1.0 - cos(phase))
    }
}
fn Sound_fadeOut(me: &mut Sound, duration: f64) {
    let numberOfSamples = ((duration / me.dx).floor() as i64).min(me.nx);
    if numberOfSamples < 2 { return }
    let istart = (me.nx - numberOfSamples) as usize;
    for i in 1..=numberOfSamples as usize {
        let phase = NUMpi * (i - 1) as f64 / (numberOfSamples - 1) as f64;
        me.z[(1, istart + i)] *= 0.5 * (1.0 + cos(phase))
    }
}
fn VowelEditor_to_FormantGrid(me: VowelEditor) -> R<FormantGrid> {
    (|| {
        let n = me.iI("synthesis_numberOfFormants");
        let mut thee = FormantGrid_createEmpty(me.trajectory.xmin, me.trajectory.xmax, n)?;
        for tp in &me.trajectory.points {
            let time = tp.number;
            FormantGrid_addFormantPoint(&mut thee, 1, time, tp.f1)?;
            FormantGrid_addBandwidthPoint(&mut thee, 1, time, tp.f1 / me.iR("synthesis_q1"))?;
            if n < 2 { continue }
            FormantGrid_addFormantPoint(&mut thee, 2, time, tp.f2)?;
            FormantGrid_addBandwidthPoint(&mut thee, 2, time, tp.f2 / me.iR("synthesis_q2"))?;
            for ifor in 1..=n - 2 {
                let p = &me.extraFrequencyBandwidthPairs[2 * ifor as usize - 2..];
                FormantGrid_addFormantPoint(&mut thee, 2 + ifor, time, p[0])?;
                FormantGrid_addBandwidthPoint(&mut thee, 2 + ifor, time, p[1])?
            }
        }
        Ok(thee)
    })().context(|| "No FormantGrid created.".into())
}
fn VowelEditor_to_PitchTier(me: VowelEditor) -> R<PitchTier> {
    (|| {
        let mut thee = PitchTier_create(me.trajectory.xmin, me.trajectory.xmax)?;
        for p in &me.trajectory.points { RealTier_addPoint(&mut thee, p.number, me.getF0AtTime(p.number))? }
        Ok(thee)
    })().context(|| "PitchTier not created.".into())
}
fn VowelEditor_createTargetSound(me: VowelEditor) -> R<Sound> {
    (|| {
        VowelEditor_updateTrajectorySpecification(me);
        let formantGrid = VowelEditor_to_FormantGrid(me)?;
        let pitchTier = VowelEditor_to_PitchTier(me)?;
        let mut thee = PitchTier_to_Sound_pulseTrain(&pitchTier, me.iR("synthesis_samplingFrequency"), 0.7, 0.05, 30, false)?;
        Sound_FormantGrid_filter_inplace(&mut thee, &formantGrid);
        Vector_scale(&mut thee, 0.99)?;
        Sound_fadeIn(&mut thee, 0.005);
        Sound_fadeOut(&mut thee, 0.005);
        Ok(thee)
    })().context(|| "Target Sound not created.".into())
}
fn VowelEditor_drawF1F2Trajectory(me: VowelEditor, g: &mut Graphics) {
    let puntos = &me.trajectory.points;
    if puntos.len() < 2 { return }
    let (savedLineType, savedLineWidth, savedColour) = (g.Graphics_inqLineType(), g.Graphics_inqLineWidth(), g.Graphics_inqColour());
    g.Graphics_setInner();
    let _ = g.Graphics_setWindow(0.0, 1.0, 0.0, 1.0);
    g.Graphics_setLineType(Graphics_DRAWN);
    if me.trajectory.xmax - me.trajectory.xmin < 0.005 { g.Graphics_setColour(rgb(Melder_RED)) }   // too short to hear?
    let xy = |p: &TrajectoryPoint| me.getXYFromF1F2(p.f1, p.f2);
    let (markEvery, markLength) = (me.iR("trajectory_markEvery"), me.iR("trajectory_markLength"));
    let (mut x1, mut y1) = xy(&puntos[0]);
    let mut t1 = puntos[0].number;
    let mut colour = puntos[0].colour;
    g.Graphics_setColour(colour);
    let mut imark = 1;
    for point in &puntos[1..] {
        let ((x2, y2), t2) = (xy(point), point.number);
        g.Graphics_setLineWidth(me.iR("trajectory_lineWidth"));
        g.Graphics_line(x1, y1, x2, y2);
        // Una raya perpendicular cada markEvery segundos.
        loop {
            let markTime = markEvery * imark as f64;
            if !(markTime < t2) { break }
            let s = (markTime - t1) / (t2 - t1);
            let (dx, dy) = (x2 - x1, y2 - y1);
            let (xm, ym) = (s.mul_add(dx, x1), s.mul_add(dy, y1));
            let v = markLength / (2.0 * hypot(dx, dy));
            g.Graphics_setLineWidth(1.0);
            g.Graphics_line((-v).mul_add(dy, xm), v.mul_add(dx, ym), v.mul_add(dy, xm), (-v).mul_add(dx, ym));
            imark += 1
        }
        (x1, y1, t1) = (x2, y2, t2);
        if colour != point.colour { colour = point.colour; g.Graphics_setColour(colour) }
    }
    let (savedArrowSize, arrowSize) = (g.Graphics_inqArrowSize(), 1.0);
    let resolution = g.Graphics_getResolution() as f64;
    g.Graphics_setArrowSize(arrowSize);
    let (ultimo, resto) = puntos.split_last().expect("puntos");
    let (xu, yu) = xy(ultimo);
    let (x, y) = resto.iter().rev().map(xy).find(|&(x, y)| {
        let (dx, dy) = (resolution * (xu - x), resolution * (yu - y));
        dx.mul_add(dx, dy * dy).sqrt() > arrowSize
    }).unwrap_or_else(|| xy(&resto[0]));
    g.Graphics_arrow(x, y, xu, yu);
    g.Graphics_setArrowSize(savedArrowSize);
    g.Graphics_unsetInner();
    g.Graphics_setLineType(savedLineType);
    g.Graphics_setLineWidth(savedLineWidth);
    g.Graphics_setColour(savedColour)
}
fn Table_addColumnIfNotExists_size(me: &mut Table, size: f64) -> R<()> {
    if Table_columnNameToNumber_0(me, "Size") == 0 {
        Table_appendColumn(me, "Size")?;
        for irow in 1..=me.rows.at.len() as i64 { let c = me.numberOfColumns; Table_setNumericValue(me, irow, c, size)? }
    }
    Ok(())
}
fn VowelEditor_getVowelMarksFromFile(mut me: VowelEditor) -> R<()> {
    let Some(mut marks) = isValidVowelMarksTableFile(&me.iS("marks_fileName")) else { return Ok(()) };
    Table_addColumnIfNotExists_size(&mut marks, me.iR("marks_fontSize"))?;
    me.marks = Some(marks);
    Ok(())
}
fn VowelEditor_getMarks(mut me: VowelEditor) -> R<()> {
    use kVowelEditor_speakerType::*;
    let speaker = me.iE("marks_speakerType");
    let (thee, quien) = match me.iE("marks_dataSet") {
        kVowelEditor_marksDataSet::AMERICAN_ENGLISH => (Table_create_petersonBarney1952(), match speaker { WOMAN => "w", CHILD => "c", _ => "m" }),
        kVowelEditor_marksDataSet::DUTCH if speaker == CHILD => (Table_create_weenink1983(), "c"),
        kVowelEditor_marksDataSet::DUTCH => (Table_create_polsVanNierop1973(), if speaker == MAN { "m" } else { "f" }),   // male + female from Pols van Nierop
        kVowelEditor_marksDataSet::NONE => { me.marks = None; return Ok(()) }
        _ => return VowelEditor_getVowelMarksFromFile(me),
    };
    let mut te = Table_extractRowsWhereColumn_string(&thee, 1, ek::kMelder_string::EQUAL_TO, quien)?;
    let mut newMarks = Table_collapseRows(&mut te, &["IPA".into()], &[], &["F1".into(), "F2".into()], &[], &[], &[])?;
    let col_ipa = Table_columnNameToNumber_0(&newMarks, "IPA");
    Table_renameColumn_e(&mut newMarks, col_ipa, "Vowel")?;
    Table_addColumnIfNotExists_size(&mut newMarks, me.iR("marks_fontSize"))?;
    if Table_columnNameToNumber_0(&newMarks, "Colour") == 0 {
        Table_appendColumn(&mut newMarks, "Colour")?;
        for irow in 1..=newMarks.rows.at.len() as i64 { let c = newMarks.numberOfColumns; Table_setStringValue(&mut newMarks, irow, c, &me.iS("marks_colour"))? }
    }
    me.marks = Some(newMarks);
    Ok(())
}
fn VowelEditor_drawBackground(mut me: VowelEditor, g: &mut Graphics) -> R<()> {
    let [f1min, f1max, f2min, f2max] = ["window_f1min", "window_f1max", "window_f2min", "window_f2max"].map(|n| me.iR(n));
    g.Graphics_setInner();
    g.Graphics_setWindow(0.0, 1.0, 0.0, 1.0)?;
    g.Graphics_setLineType(Graphics_DRAWN);
    g.Graphics_setLineWidth(1.0);
    g.Graphics_setGrey(0.5);
    let fontSize = g.Graphics_inqFontSize();
    let (letra, color_marcas) = (me.iR("marks_fontSize"), me.iS("marks_colour"));
    if let Some(marks) = &mut me.marks {
        let [col_vowel, col_f1, col_f2] = [Table_columnNameToNumber_e(marks, "Vowel")?, Table_columnNameToNumber_e(marks, "F1")?, Table_columnNameToNumber_e(marks, "F2")?];
        let (col_size, col_colour) = (Table_columnNameToNumber_0(marks, "Size"), Table_columnNameToNumber_0(marks, "Colour"));
        for irow in 1..=marks.rows.at.len() as i64 {
            let (f1, f2) = (Table_getNumericValue_a(marks, irow, col_f1), Table_getNumericValue_a(marks, irow, col_f2));
            if !(f1 >= f1min && f1 <= f1max && f2 >= f2min && f2 <= f2max) { continue }
            let (x1, y1) = (log(f2 / f2max) / log(f2min / f2max), log(f1 / f1max) / log(f1min / f1max));
            let size = if col_size != 0 { Table_getNumericValue_a(marks, irow, col_size) } else { letra };
            if col_colour != 0 {
                let mut colour = MelderColour_fromColourNameOrNumberStringOrRGBString(Table_getStringValue_a(marks, irow, col_colour));
                if colour.iter().any(|c| c.is_nan()) { colour = MelderColour_fromColourName(&color_marcas) }
                g.Graphics_setColour(colour)
            }
            g.Graphics_setFontSize(size);
            g.Graphics_setTextAlignment(H::Centre, V::Half);
            g.Graphics_text(x1, y1, Table_getStringValue_a(marks, irow, col_vowel))
        }
    }
    g.Graphics_setFontSize(fontSize);
    g.Graphics_setColour(rgb(Melder_BLACK));
    // La recta F1 = F2.
    let (xl1, yl1) = me.getXYFromF1F2(f2min, f2min);
    if (0.0..=1.0).contains(&yl1) {
        let (xl2, yl2) = me.getXYFromF1F2(f1max, f1max);
        if (0.0..=1.0).contains(&xl2) {
            g.Graphics_setGrey(0.6);
            g.Graphics_fillArea(3, &[xl1, xl2, 1.0], &[yl1, yl2, 0.0])?;
            g.Graphics_setColour(rgb(Melder_BLACK));
            g.Graphics_line(xl1, yl1, xl2, yl2)
        }
    }
    // Las rayas de la rejilla: horizontales y verticales.
    for (vertical, paso, min, max) in [(false, me.iR("grid_df1"), f1min, f1max), (true, me.iR("grid_df2"), f2min, f2max)] {
        if !(paso < max - min) { continue }
        let mut iline = ((min + paso) / paso).floor();
        g.Graphics_setGrey(0.5);
        g.Graphics_setLineType(Graphics_DOTTED);
        while iline * paso < max {
            let f = iline * paso;
            if f > min {
                let ((xg1, yg1), (xg2, yg2)) = if vertical { (me.getXYFromF1F2(f1min, f), me.getXYFromF1F2(f1max, f)) } else { (me.getXYFromF1F2(f, f2min), me.getXYFromF1F2(f, f2max)) };
                g.Graphics_line(xg1, yg1, xg2, yg2)
            }
            iline += 1.0
        }
        g.Graphics_setLineType(Graphics_DRAWN);
        g.Graphics_setColour(rgb(Melder_BLACK))
    }
    g.Graphics_setLineWidth(2.0);
    g.Graphics_rectangle(0.0, 1.0, 0.0, 1.0);
    g.Graphics_unsetInner();
    g.Graphics_setGrey(0.0);
    g.Graphics_markLeft(0.0, false, true, false, Some(&Melder_double(f1max)));
    g.Graphics_markLeft(1.0, false, true, false, Some(&Melder_double(f1min)));
    g.Graphics_markTop(0.0, false, true, false, Some(&Melder_double(f2max)));
    g.Graphics_markTop(1.0, false, true, false, Some(&Melder_double(f2min)));
    Ok(())
}
fn updateInfoLabels(me: VowelEditor) {
    if me.graphics.nulo() { return }   // could be the case in the very beginning
    let t = &me.trajectory;
    let pon = |r: GuiLabel, que: &str, p: &TrajectoryPoint, time: f64| GuiLabel_setText(r, &cat!(que, " (F1,F2,f0) = (", Melder_fixed(p.f1, 1), ", ", Melder_fixed(p.f2, 1), ", ", Melder_fixed(me.getF0AtTime(time), 1), ")"));
    pon(me.startInfo, "Start", &t.points[0], t.xmin);
    pon(me.endInfo, "End", t.points.last().expect("puntos"), t.xmax)
}
fn menu_cb_trajectoryInfo(me: VowelEditor, cmd: EditorCommand, _: Envio) -> R<()> {
    let t = &me.trajectory;
    MelderInfo_open();
    MelderInfo_writeLine("Trajectory info:");
    MelderInfo_writeLine(&cat!("Number of points: ", t.points.len()));
    for (que, time, p) in [("Start", t.xmin, &t.points[0]), ("End", t.xmax, t.points.last().expect("puntos"))] {
        MelderInfo_writeLine(&cat!(que, " time: ", time, " s"));
        MelderInfo_writeLine(&cat!("    F1: ", p.f1, " Hz"));
        MelderInfo_writeLine(&cat!("    F2: ", p.f2, " Hz"))
    }
    MelderInfo_close();
    cmd.INFO_END();
    Ok(())
}
fn menu_cb_settings(mut me: VowelEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Settings", None)? {
        cmd.BOOLEAN("soundFollowsMouse", "Sound follows mouse", me.dB("soundFollowsMouse"))?;
        cmd.COMMENT("F1 and F2 frequencies are specified by the trajectory.")?;
        cmd.COMMENT("The bandwidths of a formant can be specified by its Q-value")?;
        cmd.COMMENT("which defines the sharpness of the peak: Q = frequency / bandwidth. ")?;
        cmd.POSITIVE("q1", "F1 sharpness", me.dS("synthesis_q1"))?;
        cmd.POSITIVE("q2", "F2 sharpness", me.dS("synthesis_q2"))?;
        cmd.COMMENT("You can define extra fixed formants for the synthesis by supplying")?;
        cmd.COMMENT("formant frequency bandwidth pairs.")?;
        cmd.TEXTFIELD("extraFrequencyBandwidthPairs", "Frequency–bandwidth pairs", me.dS("synthesis_extraFBPairs"), 3)?;
        cmd.COMMENT("The total number of formants used for synthesis")?;
        cmd.NATURAL("numberOfFormants", "Number of formants for synthesis", me.dS("synthesis_numberOfFormants"))?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_BOOLEAN("soundFollowsMouse", me.iB("soundFollowsMouse"));
        cmd.SET_REAL("q1", me.iR("synthesis_q1"));
        cmd.SET_REAL("q2", me.iR("synthesis_q2"));
        cmd.SET_STRING("extraFrequencyBandwidthPairs", &me.iS("synthesis_extraFBPairs"));
        cmd.SET_INTEGER("numberOfFormants", me.iI("synthesis_numberOfFormants"));
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    me.setInstancePref("soundFollowsMouse", v.logico("soundFollowsMouse"));
    me.setInstancePref("synthesis_q1", v.real("q1"));
    me.setInstancePref("synthesis_q2", v.real("q2"));
    let pares = splitByWhitespace_VEC(&v.texto("extraFrequencyBandwidthPairs"));
    if pares.len() % 2 != 0 { return throw("There should be an even number of values in the “Frequencies and bandwidths pairs” list.") }
    let nyquist = 0.5 * me.iR("synthesis_samplingFrequency");
    for (i, &x) in pares.iter().enumerate() {
        if !(x > 0.0) { return throw("All frequency values and bandwidth values should be positive.") }
        if i % 2 == 0 && !(x < nyquist) { return throw(cat!("All formant frequencies should be below the Nyquist frequency (", nyquist, " Hz.")) }
    }
    let (numberOfPairs, numberOfFormants) = (pares.len() as i64 / 2, v.entero("numberOfFormants"));
    if numberOfFormants > numberOfPairs + 2 {
        return throw(cat!("The “Number of formants for synthesis” should not exceed 2 plus the number of extra frequency–bandwidth pairs (i.e. 2+", numberOfPairs, "). Either lower the number of formants for synthesis, or specify more frequency–bandwidth pairs."))
    }
    me.setInstancePref("synthesis_extraFBPairs", v.texto("extraFrequencyBandwidthPairs"));
    me.setInstancePref("synthesis_numberOfFormants", numberOfFormants);
    me.extraFrequencyBandwidthPairs = pares;
    Ok(())
}
fn menu_cb_ranges_f1f2(me: VowelEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    const CAMPOS: [(&str, &str); 4] = [("f1min", "left F1 range (Hz)"), ("f1max", "right F1 range (Hz)"), ("f2min", "left F2 range (Hz)"), ("f2max", "right F2 range (Hz)")];
    if cmd.EDITOR_FORM("F1 (vert) and F2 (hor) view ranges", None)? {
        for (n, rotulo) in CAMPOS { cmd.POSITIVE(n, rotulo, me.dS(&cat!("window_", n)))? }
        cmd.EDITOR_OK();
    }
    if e.menu() {
        for (n, _) in CAMPOS { cmd.SET_REAL(n, me.iR(&cat!("window_", n))) }
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    for (n, _) in CAMPOS { me.setInstancePref(&cat!("window_", n), v.real(n)) }
    Graphics_updateWs(me.graphics);
    Ok(())
}
fn CREATE_ONE__publishSound(me: VowelEditor, cmd: EditorCommand, _: Envio) -> R<()> { cmd.CONVERT_DATA_TO_ONE_END(VowelEditor_createTargetSound(me)?, "untitled") }
fn CREATE_ONE__Extract_FormantGrid(me: VowelEditor, cmd: EditorCommand, _: Envio) -> R<()> {
    VowelEditor_updateTrajectorySpecification(me);
    cmd.CONVERT_DATA_TO_ONE_END(VowelEditor_to_FormantGrid(me)?, "untitled")
}
fn CREATE_ONE__Extract_KlattGrid(me: VowelEditor, cmd: EditorCommand, _: Envio) -> R<()> {
    use praat_algoritmos::dwtools::KlattGrid::*;
    VowelEditor_updateTrajectorySpecification(me);
    let fg = VowelEditor_to_FormantGrid(me)?;
    let mut result = KlattGrid_create(fg.xmin, fg.xmax, fg.formants.at.len() as i64, 0, 0, 0, 0, 0, 0);
    KlattGrid_addVoicingAmplitudePoint(&mut result, fg.xmin, 90.0);
    KlattGrid_replacePitchTier(&mut result, &VowelEditor_to_PitchTier(me)?)?;
    KlattGrid_replaceFormantGrid(&mut result, praat_objetos::enums::kKlattGridFormantType::ORAL, &fg)?;
    cmd.CONVERT_DATA_TO_ONE_END(result, "untitled")
}
fn CREATE_ONE__Extract_PitchTier(me: VowelEditor, cmd: EditorCommand, _: Envio) -> R<()> {
    VowelEditor_updateTrajectorySpecification(me);
    cmd.CONVERT_DATA_TO_ONE_END(VowelEditor_to_PitchTier(me)?, "untitled")
}
fn CREATE_ONE__Extract_TrajectoryAsTable(me: VowelEditor, cmd: EditorCommand, _: Envio) -> R<()> {
    VowelEditor_updateTrajectorySpecification(me);
    let mut result = Table_createWithColumnNames(me.trajectory.points.len() as i64, &["Time", "F1", "F2", "Colour"].map(String::from))?;
    for (i, p) in me.trajectory.points.iter().enumerate() {
        let i = i as i64 + 1;
        Table_setNumericValue(&mut result, i, 1, p.number)?;
        Table_setNumericValue(&mut result, i, 2, p.f1)?;
        Table_setNumericValue(&mut result, i, 3, p.f2)?;
        let nombre = MelderColour_name(p.colour);
        Table_setStringValue(&mut result, i, 4, if nombre.starts_with('{') { "" } else { &nombre })?   // MelderColour_namePrettyOrNull
    }
    cmd.CONVERT_DATA_TO_ONE_END(result, "untitled")
}
fn menu_cb_drawTrajectory(me: VowelEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Draw trajectory", None)? {
        me.v_form_pictureWindow(cmd)?;
        cmd.BOOLEAN("garnish", "Garnish", true)?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        me.v_ok_pictureWindow(cmd);
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    me.v_do_pictureWindow(cmd, &v);
    DataGui_pinta(me, |g| {
        if v.logico("garnish") { VowelEditor_drawBackground(me, g)? }
        VowelEditor_drawF1F2Trajectory(me, g);
        Ok(())
    })
}
fn menu_cb_showOneVowelMark(mut me: VowelEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Show one vowel mark", None)? {
        cmd.WORD("mark", "Mark", "u")?;
        cmd.POSITIVE("f1", "F1 (Hz)", "300.0")?;
        cmd.POSITIVE("f2", "F2 (Hz)", "600.0")?;
        cmd.POSITIVE("fontSize", "Font size", "14.0")?;
        cmd.COLOUR("colour", "Colour", "Green")?;
        cmd.EDITOR_OK();
    }
    if e.menu() { return cmd.EDITOR_DO() }
    let v = cmd.EDITOR_LEE(e)?;
    let (f1, f2) = (v.real("f1"), v.real("f2"));
    let [f1min, f1max, f2min, f2max] = ["window_f1min", "window_f1max", "window_f2min", "window_f2max"].map(|n| me.iR(n));
    if !(f1 >= f1min && f1 <= f1max) { return throw(cat!("The first formant should be in the range from ", f1min, " to ", f1max, " Hz.")) }
    if !(f2 >= f2min && f2 <= f1max) { return throw(cat!("The second formant should be in the range from ", f2min, " to ", f2max, " Hz.")) }   // f1max, como el original
    if me.marks.is_none() { me.marks = Some(Table_createWithColumnNames(0, &["IPA", "F1", "F2", "Size", "Colour"].map(String::from))?) }
    let color = MelderColour_name(rgb(v.colour("colour")));
    let marks = me.marks.as_mut().expect("marks");
    Table_appendRow(marks)?;
    let irow = marks.rows.at.len() as i64;
    Table_setStringValue(marks, irow, 1, &v.texto("mark"))?;
    Table_setNumericValue(marks, irow, 2, f1)?;
    Table_setNumericValue(marks, irow, 3, f2)?;
    Table_setNumericValue(marks, irow, 4, v.real("fontSize"))?;
    Table_setStringValue(marks, irow, 5, &color)?;
    Graphics_updateWs(me.graphics);
    Ok(())
}
fn menu_cb_vowelMarks(me: VowelEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    let omision = |n: &str| Melder_atof(me.dS(n)) as i32;
    if cmd.EDITOR_FORM("Show vowel marks", None)? {
        cmd.OPTIONMENU_ENUM(&kVowelEditor_marksDataSet::E, "dataSet", "Data set", omision("marks_dataSet"))?;
        cmd.OPTIONMENU_ENUM(&kVowelEditor_speakerType::E, "speaker", "Speaker", omision("marks_speakerType"))?;
        cmd.POSITIVE("fontSize", "Font size (points)", me.dS("marks_fontSize"))?;
        cmd.WORD("colour", "Colour", me.dS("marks_colour"))?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_ENUM("dataSet", &kVowelEditor_marksDataSet::E, me.iE("marks_dataSet"));
        cmd.SET_ENUM("speaker", &kVowelEditor_speakerType::E, me.iE("marks_speakerType"));
        cmd.SET_REAL("fontSize", me.iR("marks_fontSize"));
        cmd.SET_STRING("colour", &me.iS("trajectory_colour"));   // el de la trayectoria, como el original
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    me.setInstancePref("marks_dataSet", v.opcion("dataSet"));
    me.setInstancePref("marks_speakerType", v.opcion("speaker"));
    me.setInstancePref("marks_fontSize", v.real("fontSize"));
    me.setInstancePref("marks_colour", v.texto("colour"));
    VowelEditor_getMarks(me)?;
    Graphics_updateWs(me.graphics);
    Ok(())
}
fn menu_cb_vowelMarksFromTableFile(me: VowelEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    let Some(file) = cmd.EDITOR_READ(e, "VowelEditor: Show vowel marks from Table file", Some("VowelEditor: Show vowel marks from Table file..."))? else { return Ok(()) };
    let ruta = file.to_string_lossy().into_owned();
    if isValidVowelMarksTableFile(&ruta).is_none() { return throw(cat!("File ", MelderFile_messageName(&file), " does not contain valid Table data.")) }
    me.setInstancePref("marks_fileName", ruta.as_str());
    me.setInstancePref("marks_speakerType", kVowelEditor_speakerType::UNKNOWN);
    me.setInstancePref("marks_dataSet", kVowelEditor_marksDataSet::OTHER);
    VowelEditor_getVowelMarksFromFile(me)?;
    Graphics_updateWs(me.graphics);
    Ok(())
}
fn menu_cb_setF0(me: VowelEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Set f0", None)? {
        cmd.POSITIVE("f0Start", "Start f0 (Hz)", me.dS("f0_start"))?;
        cmd.REAL("f0Slope", "Slope (oct/s)", me.dS("f0_slope"))?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_REAL("f0Start", me.iR("f0_start"));
        cmd.SET_REAL("f0Slope", me.iR("f0_slope"));
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let (f0Start, f0Slope) = (recorta(me.iR("f0_minimum"), v.real("f0Start"), me.iR("f0_maximum")), v.real("f0Slope"));
    me.setInstancePref("f0_start", f0Start);
    me.setInstancePref("f0_slope", f0Slope);
    GuiText_setString(me.f0TextField, &Melder_double(f0Start));
    GuiText_setString(me.f0SlopeTextField, &Melder_double(f0Slope));
    Ok(())
}
fn menu_cb_setF3F4(mut me: VowelEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    const CAMPOS: [(&str, &str, &str); 4] = [("f3", "F3 (Hz)", "2500.0"), ("b3", "B3 (Hz)", "250.0"), ("f4", "F4 (Hz)", "3500.0"), ("b4", "B4 (Hz)", "350.0")];
    if cmd.EDITOR_FORM("Set F3 & F4", None)? {
        for (n, rotulo, x) in CAMPOS { cmd.POSITIVE(n, rotulo, x)? }
        cmd.EDITOR_OK();
    }
    if e.menu() { return cmd.EDITOR_DO() }
    let v = cmd.EDITOR_LEE(e)?;
    if !(v.real("f3") < v.real("f4")) { return throw("F4 should be larger than F3.") }
    me.setInstancePref("synthesis_numberOfFormants", 4i64);
    for (i, c) in CAMPOS.iter().enumerate() { me.extraFrequencyBandwidthPairs[i] = v.real(c.0) }
    Ok(())
}
fn menu_cb_reverseTrajectory(mut me: VowelEditor, _: EditorCommand, _: Envio) -> R<()> {
    me.trajectory.reverse();
    updateInfoLabels(me);
    Graphics_updateWs(me.graphics);
    Ok(())
}
fn menu_cb_newTrajectory(mut me: VowelEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("New Trajectory", None)? {
        cmd.POSITIVE("startF1", "Start F1 (Hz)", "700.0")?;
        cmd.POSITIVE("startF2", "Start F2 (Hz)", "1200.0")?;
        cmd.POSITIVE("endF1", "End F1 (Hz)", "350.0")?;
        cmd.POSITIVE("endF2", "End F2 (Hz)", "800.0")?;
        cmd.POSITIVE("newDuration", "Duration (s)", me.dS("trajectory_newDuration"))?;
        cmd.WORD("colour", "Colour", me.dS("trajectory_colour"))?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_REAL("newDuration", me.iR("trajectory_newDuration"));
        cmd.SET_STRING("colour", &me.iS("trajectory_colour"));
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let (newDuration, colour) = (v.real("newDuration"), MelderColour_fromColourNameOrRGBString(&v.texto("colour")));
    let ((a1, a2), (b1, b2)) = (me.clipF1F2(v.real("startF1"), v.real("startF2")), me.clipF1F2(v.real("endF1"), v.real("endF2")));
    me.trajectory = Trajectory::create(newDuration);
    me.trajectory.addPoint(0.0, a1, a2, colour);
    me.trajectory.addPoint(newDuration, b1, b2, colour);
    GuiText_setString(me.durationTextField, &Melder_fixed(newDuration, 6));
    me.setInstancePref("trajectory_newDuration", newDuration);
    me.setInstancePref("trajectory_colour", v.texto("colour"));
    updateInfoLabels(me);
    Graphics_updateWs(me.graphics);
    Ok(())
}
fn menu_cb_extendTrajectory(mut me: VowelEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Extend Trajectory", None)? {
        cmd.POSITIVE("toF1", "To F1 (Hz)", "500.0")?;
        cmd.POSITIVE("toF2", "To F2 (Hz)", "1500.0")?;
        cmd.POSITIVE("extendDuration", "Extend duration (s)", me.dS("trajectory_extendDuration"))?;
        cmd.WORD("colour", "Colour", me.dS("trajectory_colour"))?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_REAL("extendDuration", me.iR("trajectory_extendDuration"));
        cmd.SET_STRING("colour", &me.iS("trajectory_colour"));
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    let (extendDuration, colour) = (v.real("extendDuration"), MelderColour_fromColourNameOrRGBString(&v.texto("colour")));
    let (toF1, toF2) = me.clipF1F2(v.real("toF1"), v.real("toF2"));
    let ultimo = me.trajectory.points.last_mut().expect("puntos");
    ultimo.colour = colour;
    let endTime = ultimo.number + extendDuration;
    me.trajectory.addPoint(endTime, toF1, toF2, colour);
    GuiText_setString(me.durationTextField, &Melder_fixed(endTime, 6));
    GuiText_setString(me.extendTextField, &Melder_fixed(extendDuration, 6));
    me.setInstancePref("trajectory_extendDuration", extendDuration);
    me.setInstancePref("trajectory_duration", endTime);
    me.setInstancePref("trajectory_colour", v.texto("colour"));
    updateInfoLabels(me);
    Graphics_updateWs(me.graphics);
    Ok(())
}
fn menu_cb_modifyTrajectoryDuration(mut me: VowelEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Modify duration", None)? {
        cmd.POSITIVE("newDuration", "New duration (s)", me.dS("trajectory_duration"))?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_REAL("newDuration", me.iR("trajectory_duration"));
        return cmd.EDITOR_DO();
    }
    let (newDuration, minimo) = (cmd.EDITOR_LEE(e)?.real("newDuration"), me.iR("trajectory_minimumDuration"));
    if !(newDuration > minimo) { return throw(cat!("The duration should be larger than ", minimo, " s.")) }
    me.setInstancePref("trajectory_duration", newDuration);
    me.trajectory.newDuration(newDuration);
    GuiText_setString(me.durationTextField, &Melder_fixed(newDuration, 6));
    Ok(())
}
fn menu_cb_shiftTrajectory(mut me: VowelEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Shift trajectory", None)? {
        cmd.REAL("f1_st", "F1 (semitones)", "0.5")?;
        cmd.REAL("f2_st", "F2 (semitones)", "0.5")?;
        cmd.EDITOR_OK();
    }
    if e.menu() { return cmd.EDITOR_DO() }
    let v = cmd.EDITOR_LEE(e)?;
    me.trajectory.shift_semitones(v.real("f1_st"), v.real("f2_st"));
    updateInfoLabels(me);
    Graphics_updateWs(me.graphics);
    Ok(())
}
fn menu_cb_trajectoryTimeMarksEvery(me: VowelEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Trajectory time marks every", None)? {
        cmd.POSITIVE("distance", "Distance (s)", me.dS("trajectory_markEvery"))?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_REAL("distance", me.iR("trajectory_markEvery"));
        return cmd.EDITOR_DO();
    }
    me.setInstancePref("trajectory_markEvery", cmd.EDITOR_LEE(e)?.real("distance"));
    Graphics_updateWs(me.graphics);
    Ok(())
}
fn menu_cb_trajectory_colour(mut me: VowelEditor, cmd: EditorCommand, e: Envio) -> R<()> {
    if cmd.EDITOR_FORM("Trajectory colour settings", None)? {
        cmd.REAL("startTime", "left Time range (s)", "0.0")?;
        cmd.REAL("endTime", "right Time range (s)", me.dS("trajectory_duration"))?;
        cmd.WORD("colour", "Colour", me.dS("trajectory_colour"))?;
        cmd.EDITOR_OK();
    }
    if e.menu() {
        cmd.SET_REAL("endTime", me.iR("trajectory_duration"));
        cmd.SET_STRING("colour", &me.iS("trajectory_colour"));
        return cmd.EDITOR_DO();
    }
    let v = cmd.EDITOR_LEE(e)?;
    me.setInstancePref("trajectory_colour", v.texto("colour"));
    me.trajectory.setColour(v.real("startTime"), v.real("endTime"), MelderColour_fromColourNameOrRGBString(&v.texto("colour")))?;
    Graphics_updateWs(me.graphics);
    Ok(())
}
fn Sound_play(me: &Sound) { Sound_playPart(me, me.xmin, me.xmax, None) }
fn gui_button_cb_reverse(mut me: VowelEditor) -> R<()> {
    me.trajectory.reverse();
    Sound_play(&VowelEditor_createTargetSound(me)?);
    updateInfoLabels(me);
    Graphics_updateWs(me.graphics);
    Ok(())
}
fn gui_drawingarea_cb_expose(me: VowelEditor) -> R<()> {
    let g = me.graphics;
    if g.nulo() { return Ok(()) }   // could be the case in the very beginning
    Graphics_setGrey(g, 0.9);
    Graphics_fillRectangle(g, 0.0, 1.0, 0.0, 1.0);
    Graphics_setInner(g);
    Graphics_setWindow(g, 0.0, 1.0, 0.0, 1.0);
    Graphics_setGrey(g, 1.0);
    Graphics_fillRectangle(g, 0.0, 1.0, 0.0, 1.0);
    Graphics_unsetInner(g);
    Graphics_setGrey(g, 0.0);
    con_graficos(g, |g| {
        VowelEditor_drawBackground(me, g)?;
        VowelEditor_drawF1F2Trajectory(me, g);
        Ok(())
    })
}
fn gui_drawingarea_cb_resize(mut me: VowelEditor, width: i32, height: i32) {
    let g = me.graphics;
    if g.nulo() { return }   // could be the case in the very beginning
    (me.width, me.height) = (width, height);
    Graphics_setWsViewport(g, 0, width as i64, 0, height as i64);
    Graphics_setWsWindow(g, 0.0, width as f64, 0.0, height as f64);
    Graphics_setViewport(g, 0.0, width as f64, 0.0, height as f64);
    Graphics_updateWs(g);
    me.setClassPref("shellWidth", GuiShell_getShellWidth(me.windowForm));
    me.setClassPref("shellHeight", GuiShell_getShellHeight(me.windowForm))
}
/// shift key always extends what already is.
fn gui_drawingarea_cb_mouse(mut me: VowelEditor, event: &GuiDrawingArea_MouseEvent) -> R<()> {
    Graphics_setInner(me.graphics);
    let (x, y) = Graphics_DCtoWC(me.graphics, event.x as i64, event.y as i64);
    let (mouseX, mouseY) = (recorta(0.0, x, 1.0), recorta(0.0, y, 1.0));
    let (f1, f2) = me.getF1F2FromXY(mouseX, mouseY);
    let (colour, minimo) = (me.color(), me.iR("trajectory_minimumDuration"));
    let r = (|| {
        if event.isClick() {
            me.anchorTime = Melder_clock();
            if event.shiftKeyPressed {
                VowelEditor_updateFromExtendDurationTextWidget(me);
                me.dt = me.trajectory.xmax + me.iR("trajectory_extendDuration");
                let duration = me.dt;
                me.trajectory.addPoint(duration, f1, f2, colour)
            } else {
                me.dt = 0.0;
                me.trajectory = Trajectory::create(minimo);
                me.trajectory.addPoint(0.0, f1, f2, colour);
                if !me.iB("soundFollowsMouse") { me.trajectory.addPoint(minimo, f1, f2, colour) }
            }
            GuiText_setString(me.durationTextField, &Melder_double(me.dt));
            (me.previousX, me.previousY) = (mouseX, mouseY);
            return Ok(())
        }
        let mut duration = Melder_clock() - me.anchorTime + me.dt;
        if mouseX != me.previousX || mouseY != me.previousY {
            me.trajectory.addPoint(duration, f1, f2, colour);
            GuiText_setString(me.durationTextField, &Melder_fixed(duration, 6));
            (me.previousX, me.previousY) = (mouseX, mouseY)
        }
        if event.isDrop() {
            if me.trajectory.points.len() == 1 {
                if duration < minimo { duration = minimo }
                GuiText_setString(me.durationTextField, &Melder_fixed(duration, 6));
                me.trajectory.addPoint(duration, f1, 1.00001 * f2, colour)   // points have to be different
            }
            Sound_play(&VowelEditor_createTargetSound(me)?)
        }
        Ok(())
    })();
    Graphics_unsetInner(me.graphics);
    r?;
    updateInfoLabels(me);
    Graphics_updateWs(me.graphics);
    Ok(())
}
pub fn VowelEditor_create(title: &str) -> R<VowelEditor> {
    let mut me = VowelEditor::nuevo(Default::default());
    me.classInfo = &cVowelEditor;
    (|| -> R<()> {
        VowelEditor_create_twoFormantSchwa_previa(me);
        Editor_init(me, 0, 0, 0, 0, title, None)?;
        me.graphics = Graphics_create_xmdrawingarea(me.drawingArea);
        Graphics_setFontSize(me.graphics, 12.0);
        VowelEditor_getMarks(me)?;
        if me.iI("synthesis_numberOfFormants") <= 0 { me.setInstancePref("synthesis_numberOfFormants", Melder_atof(me.dS("synthesis_numberOfFormants")) as i64) }
        if me.iR("synthesis_q1") <= 0.0 || me.iR("synthesis_q2") <= 0.0 { for n in ["synthesis_q1", "synthesis_q2"] { me.setInstancePref(n, Melder_atof(me.dS(n))) } }
        me.extraFrequencyBandwidthPairs = splitByWhitespace_VEC(&me.iS("synthesis_extraFBPairs"));
        let pares = &me.extraFrequencyBandwidthPairs;
        if pares.len() < 4 {
            let nuevos = if pares.len() < 2 { me.dS("synthesis_extraFBPairs").to_string() } else { let (f3, b3) = (pares[0], pares[1]); cat!(f3, " ", b3, " ", f3 + 1000.0, " ", b3 + 100.0) };
            me.extraFrequencyBandwidthPairs = splitByWhitespace_VEC(&nuevos);
            me.setInstancePref("synthesis_extraFBPairs", nuevos.as_str())
        }
        VowelEditor_create_twoFormantSchwa(me);
        GuiText_setString(me.f0TextField, &Melder_double(me.iR("f0_start")));
        GuiText_setString(me.f0SlopeTextField, &Melder_double(me.iR("f0_slope")));
        GuiText_setString(me.durationTextField, "0.2");   // source has been created
        GuiText_setString(me.extendTextField, &Melder_double(me.iR("trajectory_extendDuration")));
        updateInfoLabels(me);
        Ok(())
    })().context(|| "VowelEditor not created.".into())?;
    Ok(me)
}
/// Por si la ventana se pinta antes de tener su trayectoria.
fn VowelEditor_create_twoFormantSchwa_previa(mut me: VowelEditor) { me.trajectory = Trajectory::create(0.05); me.trajectory.addPoint(0.0, 500.0, 1500.0, [0.0; 3]) }
pub struct claseVowelEditor; pub const cVowelEditor: claseVowelEditor = claseVowelEditor;
impl Clase for claseVowelEditor {
    fn nombre(&self) -> &'static str { "VowelEditor" }
    fn madre(&self) -> &'static dyn Clase { &cEditor }
    fn v_scriptable(&self, _: DataGui) -> bool { false }
    fn v_createMenus(&self, dg: DataGui) {
        cEditor.v_createMenus(dg);
        let me: VowelEditor = dg.como();
        let pon = |menu: &str, titulo: &str, flags: u32, orden| { let _ = Editor_addCommand(me, menu, titulo, flags, orden); };
        pon("File", "Settings...", 0, cb!(menu_cb_settings));
        pon("File", "-- publish data --", 0, None);
        pon("File", "Publish Sound", 0, cb!(CREATE_ONE__publishSound));
        pon("File", "Extract KlattGrid", 0, cb!(CREATE_ONE__Extract_KlattGrid));
        pon("File", "Extract FormantGrid", 0, cb!(CREATE_ONE__Extract_FormantGrid));
        pon("File", "Extract PitchTier", 0, cb!(CREATE_ONE__Extract_PitchTier));
        pon("File", "Extract Trajectory as Table", 0, cb!(CREATE_ONE__Extract_TrajectoryAsTable));
        pon("File", "-- drawing --", 0, None);
        pon("File", "Draw trajectory...", 0, cb!(menu_cb_drawTrajectory));
        pon("File", "-- scripting --", 0, None);
        pon("Edit", "-- f0 --", 0, None);
        pon("Edit", "Set f0...", 0, cb!(menu_cb_setF0));
        pon("Edit", "Set F3 & F4...", GuiMenu_HIDDEN, cb!(menu_cb_setF3F4));
        pon("Edit", "-- trajectory commands --", 0, None);
        pon("Edit", "Reverse trajectory", 0, cb!(menu_cb_reverseTrajectory));
        pon("Edit", "Modify trajectory duration...", 0, cb!(menu_cb_modifyTrajectoryDuration));
        pon("Edit", "New trajectory...", 0, cb!(menu_cb_newTrajectory));
        pon("Edit", "Extend trajectory...", 0, cb!(menu_cb_extendTrajectory));
        pon("Edit", "Shift trajectory...", 0, cb!(menu_cb_shiftTrajectory));
        Editor_addMenu(me, "Query", 0);
        pon("Query", "Trajectory info", 0, cb!(menu_cb_trajectoryInfo));
        Editor_addMenu(me, "View", 0);
        pon("View", "F1 & F2 range...", 0, cb!(menu_cb_ranges_f1f2));
        pon("View", "--show vowel marks--", 0, None);
        pon("View", "Show one vowel mark...", GuiMenu_HIDDEN, cb!(menu_cb_showOneVowelMark));
        pon("View", "Vowel marks...", GuiMenu_HIDDEN, cb!(menu_cb_vowelMarks));
        pon("View", "Vowel marks from fixed set...", 0, cb!(menu_cb_vowelMarks));
        pon("View", "Show vowel marks from Table file...", 0, cb!(menu_cb_vowelMarksFromTableFile));
        pon("View", "--show trajectory settings--", 0, None);
        pon("View", "Trajectory colour...", 0, cb!(menu_cb_trajectory_colour));
        pon("View", "Trajectory time marks every...", 0, cb!(menu_cb_trajectoryTimeMarksEvery))
    }
    fn v_createMenuItems_help(&self, dg: DataGui, menu: EditorMenu) {
        cEditor.v_createMenuItems_help(dg, menu);
        EditorMenu_addCommand(menu, "VowelEditor help", '?' as u32, cb!(|_: VowelEditor, _, _| { Melder_help("VowelEditor"); Ok(()) }));
    }
    fn v_createChildren(&self, dg: DataGui) {
        let mut me: VowelEditor = dg.como();
        let forma = me.windowForm;
        const BOTON: i32 = 90; const TEXTO: i32 = 110; const INFO: i32 = 400;
        let (arriba, abajo) = (-MARGIN_BOTTOM + 10, -STATUS_INFO - Gui_LABEL_HEIGHT);
        let medio = (arriba + abajo) / 2;
        me.playButton = GuiButton_createShown(forma, 10, 100, arriba, abajo, "Play", cb(move |_| { Sound_play(&VowelEditor_createTargetSound(me)?); Ok(()) }), 0);
        me.reverseButton = GuiButton_createShown(forma, 110, 200, arriba, abajo, "Reverse", cb(move |_| gui_button_cb_reverse(me)), 0);
        me.publishButton = GuiButton_createShown(forma, 210, 210 + BOTON, arriba, abajo, "Publish", cb(move |_| Editor_broadcastPublication(me, Box::new(VowelEditor_createTargetSound(me)?))), 0);
        let mut left = 210 + BOTON + 10;
        let mut campo = |rotulo: &str, ancho: i32| {
            let right = left + ancho;
            GuiLabel_createShown(forma, left, right, arriba, medio, rotulo, 0);
            let t = GuiText_createShown(forma, left, right, medio, abajo, 0);
            left = right + 10;
            t
        };
        me.durationTextField = campo("Duration (s):", TEXTO);
        me.extendTextField = campo("Extend (s):", TEXTO);
        me.f0TextField = campo("Start f0 (Hz):", TEXTO);
        me.f0SlopeTextField = campo("Slope f0 (oct/s):", TEXTO + 10);
        let bottom = -(STATUS_INFO - Gui_LABEL_HEIGHT) / 2;
        me.startInfo = GuiLabel_createShown(forma, 10, 10 + INFO, bottom - Gui_LABEL_HEIGHT, bottom, "", 0);
        me.endInfo = GuiLabel_createShown(forma, 10 + INFO, 10 + 2 * INFO, bottom - Gui_LABEL_HEIGHT, bottom, "", 0);
        me.drawingArea = GuiDrawingArea_createShown(forma, 0, 0, Machine_getMenuBarBottom(), -MARGIN_BOTTOM, Avisos {
            expose: cb(move |_| gui_drawingarea_cb_expose(me)), mouse: cb(move |e: GuiDrawingArea_MouseEvent| gui_drawingarea_cb_mouse(me, &e)), key: None,
            resize: cb(move |e: GuiDrawingArea_ResizeEvent| { gui_drawingarea_cb_resize(me, e.width, e.height); Ok(()) }), zoom: None,
        }, 0);
        me.width = GuiControl_getWidth(me.drawingArea);
        me.height = GuiControl_getHeight(me.drawingArea)
    }
    fn v9_repairPreferences(&self, dg: DataGui) {
        let me: VowelEditor = dg.como();
        // Si falla la condición, vuelven a su valor de partida.
        let repara = |bien: bool, cuales: &[&str]| if !bien { for n in cuales { me.setInstancePref(n, Melder_atof(me.dS(n))) } };
        let de_partida = || for n in ["marks_dataSet", "marks_speakerType"] { me.setInstancePref(n, Melder_atof(me.dS(n)) as i32) };
        repara(me.iR("window_f1min") < me.iR("window_f1max"), &["window_f1min", "window_f1max"]);
        repara(me.iR("window_f2min") < me.iR("window_f2max"), &["window_f2min", "window_f2max"]);
        repara(me.iR("marks_fontSize") > 0.0, &["marks_fontSize"]);
        if me.iE("marks_dataSet") == kVowelEditor_marksDataSet::OTHER {
            let archivo = me.iS("marks_fileName");
            if archivo.is_empty() {
                Melder_warning("Although your prederences indicate that you want to read marks from a file, no file was specified. Default marks will be used instead.");
                de_partida()
            } else if isValidVowelMarksTableFile(&archivo).is_none() {
                Melder_warning(&cat!("The file '", archivo, "' which was specified in your preferences is not a valid Table file. Default marks will be used instead."));
                de_partida();
                me.setInstancePref("marks_fileName", "")
            }
        }
        repara(me.iR("synthesis_samplingFrequency") > 0.0, &["synthesis_samplingFrequency"]);
        repara(me.iR("trajectory_minimumDuration") > 0.0, &["trajectory_minimumDuration"]);
        repara(me.iR("trajectory_extendDuration") > 0.0 && me.iR("trajectory_markEvery") > 0.0, &["trajectory_extendDuration", "trajectory_markEvery"]);
        repara(me.iR("f0_start") > 0.0, &["f0_start"]);
        repara(me.iR("f0_slope") > 0.0, &["f0_slope"]);
        repara(me.iR("f0_minimum") > 0.0 && me.iR("f0_maximum") > 0.0, &["f0_minimum", "f0_maximum"]);
        repara(me.iR("grid_df1") > 0.0, &["grid_df1"]);
        repara(me.iR("grid_df2") > 0.0, &["grid_df2"]);
        cEditor.v9_repairPreferences(dg)
    }
}
