// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/KlattGridAreas.h y .cpp, dwtools/KlattGridEditors.h y .cpp: las ventanas de las partes de un KlattGrid.
//! Traducido de Praat 7.0.04 (David Weenink); el aviso de derechos completo está en el original.
//! En C++ hay una clase por ventana, iguales salvo textos y dato; aquí son las filas de dos tablas, ZONAS y VENTANAS.
use crate::*;
use praat_algoritmos::dwtools::KlattGrid::{KlattGrid_getAddressOfAmplitudes_mut, KlattGrid_getAddressOfFormantGrid, KlattGrid_getAddressOfFormantGrid_mut, KlattGrid_getFormantName};
use praat_melder::Context;
use praat_objetos::{clases::KlattGrid, enums::kKlattGridFormantType as Formante};

/// Una zona: textos (título del menú, unidades, cantidad, orden del intervalo, mínimo, máximo) y valores permitidos.
pub struct ZonaKlatt { nombre: &'static str, madre: &'static dyn Clase, textos: [&'static str; 6], legal: [f64; 2] }
const fn unidad(nombre: &'static str, textos: [&'static str; 6], maximo: f64) -> ZonaKlatt { ZonaKlatt { nombre, madre: &cRealTierArea, textos, legal: [0.0, maximo] } }
const fn intensidad(nombre: &'static str, titulo: &'static str) -> ZonaKlatt {
    ZonaKlatt { nombre, madre: &cKlattGrid_IntensityTierArea, textos: [titulo, " dB", "Intensity (dB)", "Set intensity range...", "Minimum intensity (dB)", "Maximum intensity (dB)"], legal: [undefined; 2] }
}
pub static cKlattGrid_IntensityTierArea: ZonaKlatt = ZonaKlatt { madre: &cRealTierArea, ..intensidad("KlattGrid_IntensityTierArea", "RealTier") };
static ZONAS: [ZonaKlatt; 13] = [
    ZonaKlatt { nombre: "KlattGrid_PitchTierArea", madre: &cPitchTierArea, textos: ["", "", "Frequency (Hz)", "Set frequency range...", "Minimum frequency (Hz)", "Maximum frequency (Hz)"], legal: [undefined; 2] },
    intensidad("KlattGrid_VoicingAmplitudeTierArea", "VoicingAmplitudeTier"),
    unidad("KlattGrid_FlutterTierArea", ["FlutterTier", "", "Flutter (0..1)", "Set flutter range...", "Minimum (0..1)", "Maximum (0..1)"], 1.0),
    unidad("KlattGrid_Power1TierArea", ["Power1Tier", "", "Power1", "Set power1 range...", "Minimum", "Maximum"], undefined),
    unidad("KlattGrid_Power2TierArea", ["Power2Tier", "", "Power2", "Set power2 range...", "Minimum", "Maximum"], undefined),
    unidad("KlattGrid_OpenPhaseTierArea", ["OpenPhaseTier", "", "Open phase (0..1)", "Set open phase range...", "Minimum (0..1)", "Maximum (0..1)"], 1.0),
    unidad("KlattGrid_CollisionPhaseTierArea", ["CollisionPhaseTier", "", "Collision phase (0..1)", "Set collision phase range...", "Minimum (0..1)", "Maximum (0..1)"], 1.0),
    unidad("KlattGrid_DoublePulsingTierArea", ["DoublePulsingTier", "", "Double pulsing (0..1)", "Set double pulsing range...", "Minimum (0..1)", "Maximum (0..1)"], 1.0),
    intensidad("KlattGrid_SpectralTiltTierArea", "SpectralTiltTier"),
    intensidad("KlattGrid_AspirationAmplitudeTierArea", "AspirationAmplitudeTier"),
    intensidad("KlattGrid_BreathinessAmplitudeTierArea", "BreathinessAmplitudeTier"),
    intensidad("KlattGrid_FricationBypassTierArea", "FricationBypassTier"),
    intensidad("KlattGrid_FricationAmplitudeTierArea", "FricationAmplitudeTier"),
];
static cKlattGrid_DecibelTierArea: ZonaKlatt = ZonaKlatt { textos: ["FormantAmplitudeTier", " dB", "Amplitude (dB)", "Set amplitude range...", "Minimum amplitude (dB)", "Maximum amplitude (dB)"], ..intensidad("KlattGrid_DecibelTierArea", "") };
impl ZonaKlatt { fn tono(&self) -> bool { self.textos[0].is_empty() } }
impl Clase for ZonaKlatt {
    fn nombre(&self) -> &'static str { self.nombre }
    fn madre(&self) -> &'static dyn Clase { self.madre }
    fn v_menuTitle(&self, dg: DataGui) -> &'static str { if self.tono() { self.madre.v_menuTitle(dg) } else { self.textos[0] } }
    fn v_rightTickUnits(&self, dg: DataGui) -> &'static str { if self.tono() { self.madre.v_rightTickUnits(dg) } else { self.textos[1] } }
    fn v_quantityText(&self, _: DataGui) -> &'static str { self.textos[2] }
    fn v_setRangeTitle(&self, _: DataGui) -> &'static str { self.textos[3] }
    fn v_minimumLabelText(&self, _: DataGui) -> &'static str { self.textos[4] }
    fn v_maximumLabelText(&self, _: DataGui) -> &'static str { self.textos[5] }
    fn v_minimumLegalY(&self, dg: DataGui) -> f64 { if self.legal[0].is_nan() { self.madre.v_minimumLegalY(dg) } else { self.legal[0] } }
    fn v_maximumLegalY(&self, dg: DataGui) -> f64 { if self.legal[1].is_nan() { self.madre.v_maximumLegalY(dg) } else { self.legal[1] } }
}

editor! { structKlattGrid_RealTierEditor as KlattGrid_RealTierEditor : structRealTierEditor => structRealTierEditor, structFunctionEditor, structEditor, structDataGui ; { formantType: Formante = Formante::ORAL, iformant: i64 = 0 } }
impl structKlattGrid_RealTierEditor { pub fn klattgrid(&self) -> Yo<KlattGrid> { self.data().como() } }
fn parte<T: Data>(x: &mut Option<Box<T>>) -> Daata { x.as_mut().map_or(Daata::default(), |x| Daata::de(&mut **x)) }

fn KlattGrid_Editor_defaultPlay(mut me: Yo<KlattGrid>, editor: FunctionEditor, tmin: f64, tmax: f64) -> R<()> {
    if let Some(o) = &mut me.options { o.xmin = tmin; o.xmax = tmax }
    (|| {
        let (thee, a, b) = prepara_klatt(&mut me)?;
        Sound_playPart(&thee, a, b, avisa(editor));
        Ok(())
    })().context(|| format!("{}: not played.", praat_ordenes::comun::messageName(&*me)))
}
// KlattGrid_playSpecial, de dwtools/KlattGrid.cpp. Compartido por menú y editor.
pub(crate) fn prepara_klatt(me: &mut KlattGrid) -> R<(praat_objetos::clases::Sound, f64, f64)> {
    let mut thee = praat_ordenes::a_mano::klattgrid::KlattGrid_to_Sound(me)?;
    let (xmin, xmax) = (me.xmin, me.xmax);
    let Some(his) = &mut me.options else { return throw("Missing KlattGrid play options."); };
    if his.scalePeak != 0 { praat_algoritmos::dwtools::Sound_extensions::Vector_scale(&mut thee, 0.99)? }
    if his.xmin == 0.0 && his.xmax == 0.0 { his.xmin = xmin; his.xmax = xmax }
    Ok((thee, his.xmin, his.xmax))
}
/// Una ventana: zona, dato, leyenda y nombre en el mensaje de error.
pub struct VentanaKlatt { nombre: &'static str, intensidad: bool, dato: fn(KlattGrid_RealTierEditor) -> Daata, leyenda: &'static str }
macro_rules! ventana { ($n:literal $i:literal $l:literal $grupo:ident $campo:ident) => { VentanaKlatt { nombre: $n, intensidad: $i, leyenda: $l, dato: |me| me.klattgrid().$grupo.as_mut().map_or(Daata::default(), |x| parte(&mut x.$campo)) } } }
static VENTANAS: [VentanaKlatt; 13] = [
    ventana!("KlattGrid_PitchTierEditor" false "pitch" phonation pitch),
    ventana!("KlattGrid_VoicingAmplitudeTierEditor" true "voicing amplitude" phonation voicingAmplitude),
    ventana!("KlattGrid_FlutterTierEditor" false "flutter" phonation flutter),
    ventana!("KlattGrid_Power1TierEditor" false "power1" phonation power1),
    ventana!("KlattGrid_Power2TierEditor" false "power2" phonation power2),
    ventana!("KlattGrid_OpenPhaseTierEditor" false "open phase" phonation openPhase),
    ventana!("KlattGrid_CollisionPhaseTierEditor" false "collision phase" phonation collisionPhase),
    ventana!("KlattGrid_DoublePulsingTierEditor" false "double pulsing" phonation doublePulsing),
    ventana!("KlattGrid_SpectralTiltTierEditor" true "spectral tilt" phonation spectralTilt),
    ventana!("KlattGrid_AspirationAmplitudeTierEditor" true "aspiration amplitude" phonation aspirationAmplitude),
    ventana!("KlattGrid_BreathinessAmplitudeTierEditor" true "breathiness amplitude" phonation breathinessAmplitude),
    ventana!("KlattGrid_FricationBypassTierEditor" true "frication bypass" frication bypass),
    ventana!("KlattGrid_FricationAmplitudeTierEditor" true "frication amplitude" frication fricationAmplitude),
];
static cKlattGrid_DecibelTierEditor: VentanaKlatt = VentanaKlatt { nombre: "KlattGrid_DecibelTierEditor", intensidad: true, leyenda: "formant amplitude", dato: |me| {
    let mut k = me.klattgrid();
    let (tipo, i) = (me.formantType, me.iformant as usize - 1);
    KlattGrid_getAddressOfAmplitudes_mut(&mut k, tipo).map_or(Daata::default(), |a| Daata::de(&mut a.at[i]))
} };
impl Clase for VentanaKlatt {
    fn nombre(&self) -> &'static str { self.nombre }
    fn madre(&self) -> &'static dyn Clase { &cRealTierEditor }
    fn v1_dataChanged(&self, dg: DataGui, sender: Editor) {
        let me: KlattGrid_RealTierEditor = dg.como();
        cFunctionEditor.v1_dataChanged(dg, sender);
        me.realTierArea().functionChanged((self.dato)(me))
    }
    fn v_createMenuItems_help(&self, dg: DataGui, menu: EditorMenu) {
        let mut pon = |titulo: &str, orden: Option<Orden>| { EditorMenu_addCommand(menu, titulo, 0, orden); };
        if self.leyenda == "pitch" {
            // Sin llamar a la de la madre, como en C++.
            pon("PitchTierEditor help", cb!(|_: KlattGrid_RealTierEditor, _, _| { Melder_help("PitchTierEditor"); Ok(()) }));
            pon("PitchTier help", cb!(|_: KlattGrid_RealTierEditor, _, _| { Melder_help("PitchTier"); Ok(()) }));
            return;
        }
        cRealTierEditor.v_createMenuItems_help(dg, menu);
        pon("KlattGrid help", cb!(|_: KlattGrid_RealTierEditor, _, _| { Melder_help("KlattGrid"); Ok(()) }));
        if self.intensidad { pon("IntensityTier help", cb!(|_: KlattGrid_RealTierEditor, _, _| { Melder_help("IntensityTier"); Ok(()) })) }
    }
    fn v_play(&self, dg: DataGui, startTime: f64, endTime: f64) -> R<()> {
        let me: KlattGrid_RealTierEditor = dg.como();
        KlattGrid_Editor_defaultPlay(me.klattgrid(), me.into(), startTime, endTime)
    }
    fn v_drawLegends(&self, dg: DataGui) {
        let tier = dg.como::<structKlattGrid_RealTierEditor>().realTierArea();
        FunctionArea_drawLegend(tier, &[(&cat!(FunctionArea_legend_LINES_SPECKLES, " ##modifiable ", self.leyenda, " tier"), DataGui_defaultForegroundColour(tier, false))])
    }
}
fn crea(clase: &'static VentanaKlatt, zona: &'static ZonaKlatt, title: &str, klattgrid: Obj, formantType: Formante, iformant: i64) -> R<Editor> {
    let mut me = KlattGrid_RealTierEditor::nuevo(Default::default());
    me.classInfo = clase;
    me.formantType = formantType;
    me.iformant = iformant;
    me.functionAreas[1] = if zona.tono() { SoundArea_create_de(zona, structPitchTierArea::default(), true, None, me).into() } else { SoundArea_create_de(zona, structRealTierArea::default(), true, None, me).into() };
    let nombre = if iformant > 0 { "decibel" } else { clase.leyenda };
    FunctionEditor_init(me, title, klattgrid).context(|| format!("KlattGrid {nombre} window not created."))?;
    Ok(me.into())
}

editor! { structKlattGrid_FormantGridEditor as KlattGrid_FormantGridEditor : structFormantGridEditor => structFormantGridEditor, structFunctionEditor, structEditor, structDataGui ; { formantType: Formante = Formante::ORAL } }
pub struct claseKlattGrid_FormantGridArea; pub const cKlattGrid_FormantGridArea: claseKlattGrid_FormantGridArea = claseKlattGrid_FormantGridArea;
impl Clase for claseKlattGrid_FormantGridArea {
    fn nombre(&self) -> &'static str { "KlattGrid_FormantGridArea" }
    fn madre(&self) -> &'static dyn Clase { &cFormantGridArea }
    fn v_hasSourceMenu(&self, _: DataGui) -> bool { false }
}
pub fn KlattGrid_FormantGridEditor_create(title: &str, klattgrid: Obj, formantType: Formante) -> R<Editor> {
    (|| -> R<Editor> {
        let vacia = {
            let k: Yo<KlattGrid> = Daata::de_obj(&klattgrid).como();
            let fg = KlattGrid_getAddressOfFormantGrid(&k, formantType);
            fg.formants.at.is_empty() || fg.bandwidths.at.is_empty()
        };
        if vacia { return throw("Cannot edit an empty formant grid.") }
        let mut me = KlattGrid_FormantGridEditor::nuevo(Default::default());
        me.classInfo = &cKlattGrid_FormantGridEditor;
        me.formantType = formantType;
        me.functionAreas[1] = SoundArea_create_de(&cKlattGrid_FormantGridArea, structFormantGridArea::default(), true, None, me).into();
        FunctionEditor_init(me, title, klattgrid)?;
        Ok(me.into())
    })().context(|| "KlattGrid formant window not created.".into())
}
pub struct claseKlattGrid_FormantGridEditor; pub const cKlattGrid_FormantGridEditor: claseKlattGrid_FormantGridEditor = claseKlattGrid_FormantGridEditor;
impl Clase for claseKlattGrid_FormantGridEditor {
    fn nombre(&self) -> &'static str { "KlattGrid_FormantGridEditor" }
    fn madre(&self) -> &'static dyn Clase { &cFormantGridEditor }
    fn v1_dataChanged(&self, dg: DataGui, sender: Editor) {
        let me: KlattGrid_FormantGridEditor = dg.como();
        cFunctionEditor.v1_dataChanged(dg, sender);
        let mut area = me.formantGridArea();
        let mut k: Yo<KlattGrid> = me.data().como();
        area._formantGrid = Yo::de(KlattGrid_getAddressOfFormantGrid_mut(&mut k, me.formantType));
        let mut grid = area._formantGrid;
        let tiers = if area.editingBandwidths { &mut grid.bandwidths } else { &mut grid.formants };
        area.functionChanged(Daata::de(&mut tiers.at[area.selectedFormant as usize - 1]))
    }
    fn v_play(&self, dg: DataGui, startTime: f64, endTime: f64) -> R<()> {
        let me: KlattGrid_FormantGridEditor = dg.como();
        KlattGrid_Editor_defaultPlay(me.data().como(), me.into(), startTime, endTime)
    }
    fn v_drawLegends(&self, dg: DataGui) {
        let area = dg.como::<structKlattGrid_FormantGridEditor>().formantGridArea();
        FunctionArea_drawLegend(area, &[(&cat!(FunctionArea_legend_LINES_SPECKLES, " ##modifiable formant grid"), DataGui_defaultForegroundColour(area, false))])
    }
}

/// Las EDITOR_ONE_KlattGrid_edit… de dwtools/praat_KlattGrid_init.cpp. `que` es lo que sigue a «edit».
pub fn KlattGrid_edita(que: &str, title: &str, klattgrid: Obj, formantNumber: i64) -> R<Editor> {
    let formante = |s: &str| [("Oral", Formante::ORAL), ("Nasal", Formante::NASAL), ("Frication", Formante::FRICATION), ("Tracheal", Formante::TRACHEAL), ("NasalAnti", Formante::NASAL_ANTI), ("TrachealAnti", Formante::TRACHEAL_ANTI), ("Delta", Formante::DELTA)]
        .into_iter().find(|x| x.0 == s).map_or(Formante::UNDEFINED, |x| x.1);
    if let Some(f) = que.strip_suffix("FormantGrid").map(formante) {
        return KlattGrid_FormantGridEditor_create(&cat!(title, ": ", KlattGrid_getFormantName(f), " grid"), klattgrid, f);
    }
    if let Some(f) = que.strip_suffix("FormantAmplitudeTier").map(formante) {
        let mut k: Yo<KlattGrid> = Daata::de_obj(&klattgrid).como();
        let Some(n) = KlattGrid_getAddressOfAmplitudes_mut(&mut k, f).map(|a| a.at.len() as i64) else { return throw("Unknown formant type") };
        if formantNumber > n { return throw("Formant number does not exist.") }
        return crea(&cKlattGrid_DecibelTierEditor, &cKlattGrid_DecibelTierArea, &cat!(title, ": ", KlattGrid_getFormantName(f), " amplitude tier"), klattgrid, f, formantNumber);
    }
    let i = VENTANAS.iter().position(|v| v.nombre.strip_prefix("KlattGrid_").and_then(|x| x.strip_suffix("Editor")) == Some(que));
    let Some(i) = i else { return throw(format!("No KlattGrid editor for {que}.")) };
    crea(&VENTANAS[i], &ZONAS[i], &cat!(title, ": ", VENTANAS[i].leyenda), klattgrid, Formante::UNDEFINED, 0)
}
