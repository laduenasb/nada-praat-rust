// SPDX-License-Identifier: GPL-3.0-or-later
//! Los métodos v1_info de las clases de LPC/, dwsys/ y dwtools/ (David Weenink).
use super::*;
macro_rules! w { ($($x:tt)*) => { MelderInfo_writeLine(&format!($($x)*)) } }
macro_rules! tramas { ($n:ident $c:ident $que:literal $m:ident) => { pub fn $n(me: &$c) {
    info_Daata(me); w!("Time domain: {} to {} (s).", d(me.xmin), d(me.xmax)); if $que.starts_with("Pred") || $que.starts_with("Number") { w!("{}: {}", $que, me.$m) }
    w!("Number of frames: {}", me.nx); w!("Time step: {} (s).", d(me.dx)); w!("First frame at: {} (s).", d(me.x1));
} } }
tramas!(info_LPC LPC "Prediction order" maxnCoefficients);
tramas!(info_LineSpectralFrequencies LineSpectralFrequencies "Number of frequencies" maximumNumberOfFrequencies);
pub fn info_Cepstrumc(me: &Cepstrumc) {
    info_Daata(me); w!("  Start time: {}", d(me.xmin)); w!("  End time: {}", d(me.xmax)); w!("  Number of frames: {}", me.nx); w!("  Time step: {}", d(me.dx)); w!("  First frame at: {}", d(me.x1)); w!("  Number of coefficients: {}", me.maxnCoefficients);
}
pub fn info_Tube(me: &Tube) {
    info_Daata(me); w!("Time domain: {} to {} seconds", d(me.xmin), d(me.xmax)); w!("Maximum number of segments: {}", me.maxNumberOfSegments); w!("Number of frames: {}", me.nx); w!("Time step: {} seconds", d(me.dx)); w!("First frame at: {} seconds", d(me.x1));
}
fn tiempo(xmin: f64, xmax: f64) { w!("Time domain:"); w!("   Start time: {} seconds", d(xmin)); w!("   End time: {} seconds", d(xmax)); w!("   Total duration: {} seconds", d(xmax - xmin)); }
pub fn info_CPP(me: &CPP) {
    info_Daata(me); tiempo(me.xmin, me.xmax);
    w!("Time sampling:"); w!("   Number of frames: {}", me.nx); w!("   Time step: {} seconds", d(me.dx)); w!("   First frame centred at: {} seconds", d(me.x1));
    let mut v: Vec<f64> = (1..=me.nx).filter(|i| me.voiced.get(u(*i)).copied().unwrap_or(false)).map(|i| me.z[(1, i as usize)]).collect();
    if v.is_empty() { return }
    w!("Cepstral Peak Prominence values of sounding frames:"); w!("   Number of sounding frames: {}", v.len());
    v.sort_by(f64::total_cmp);
    let q = |x| ftoa::single(NUMquantile(&v, x));
    w!("   Median {} dB", q(0.50)); w!("   10 % = {} dB   90 %% = {} dB", q(0.10), q(0.90)); w!("   16 % = {} dB   84 %% = {} dB", q(0.16), q(0.84)); w!("   25 % = {} dB   75 %% = {} dB", q(0.25), q(0.75));
    w!("Minimum: {} dB", ftoa::single(v[0])); w!("Maximum: {} dB", ftoa::single(v[v.len() - 1])); w!("Average: {} dB", ftoa::single(NUMmean(&v)));
    if v.len() > 1 { w!("Standard deviation: {} dB", ftoa::single(NUMstdev(&v))) }
}
pub fn info_FormantPath(me: &FormantPath) { info_Daata(me); w!("Number of Formant candidates: {}", me.formantCandidates.at.len()); for (i, c) in me.ceilings.iter().enumerate() { w!("Ceiling {}: {} Hz", i + 1, d(*c)) } }
pub fn info_FormantModeler(me: &FormantModeler) -> R<()> { tiempo(me.xmin, me.xmax); for (i, t) in me.trackmodelers.at.iter().enumerate() { w!("Formant {}", i + 1); info_DataModeler(t)? } Ok(()) }
pub fn info_Permutation(me: &Permutation) { info_Daata(me); w!("Number of elements: {}", me.numberOfElements) }
pub fn info_Index(me: &Index) { info_Daata(me); w!("Number of items: {}", me.numberOfItems) }
pub fn info_Roots(me: &Roots) { info_Daata(me); w!("Number of roots: {}", me.numberOfRoots) }
pub fn info_SVD(me: &SVD) { w!("Number of rows: {}", me.numberOfRows); w!("Number of columns: {}", me.numberOfColumns); w!("This matrix is{} transposed.", if me.isTransposed { "" } else { " not " }) }
pub fn info_GSVD(me: &GSVD) { w!("Number of columns: {}", me.numberOfColumns) }
pub fn info_NMF(me: &NMF) { w!("Number of rows: {}", me.numberOfRows); w!("Number of columns: {}", me.numberOfColumns); w!("Number of features: {}", me.numberOfFeatures) }
pub fn info_Categories(me: &Categories) { info_Daata(me); w!("Number of strings: {}", me.items.len()); w!("Number of unique categories: {}", alg::StringList_to_StringSet(&me.items).items.len()) }
pub fn info_CC(me: &CC) {
    info_Daata(me); w!("Time domain:{} to {} seconds", d(me.xmin), d(me.xmax)); w!("Number of frames: {}", me.nx); w!("Time step: {} seconds", d(me.dx)); w!("First frame at: {} seconds", d(me.x1));
    w!("Maximum number of coefficients possible: {}", me.maximumNumberOfCoefficients); w!("Maximum number of coefficients used: {}", me.frame.iter().map(|f| f.numberOfCoefficients).max().unwrap_or(0).max(0));
}
pub fn info_MFCC(me: &MFCC) { info_CC(me); w!("Minimum frequency: {} mel", d(me.fmin)); w!("Maximum frequency: {} mel", d(me.fmax)) }
pub fn info_PCA(me: &PCA) { info_Daata(me); w!("Number of components: {}", me.numberOfEigenvalues); w!("Number of dimensions: {}", me.dimension); w!("Number of observations: {}", me.numberOfObservations) }
pub fn info_SSCP(me: &SSCP) { info_TableOfReal(me); w!("Minimum value: {}", d(NUMmin_u(&me.data.cells))); w!("Maximum value: {}", d(NUMmax_u(&me.data.cells))) }
fn entropias(e: &praat_numeros::Entropias, de: &str) {
    w!("Entropies (y is row variable):"); w!("  Total: {}", d(e.h)); w!("  Y: {}", d(e.hy)); w!("  X: {}", d(e.hx)); w!("  Y given x: {}", d(e.hygx)); w!("  X given y: {}", d(e.hxgy));
    w!("  Dependency of y on x{} {}", de, d(e.uygx)); w!("  Dependency of x on y: {}", d(e.uxgy)); w!("  Symmetrical dependency: {}", d(e.uxy));
}
pub fn info_Confusion(me: &Confusion) -> R<()> {
    let e = alg::Confusion_getEntropies(me)?; let (f, _) = alg::Confusion_getFractionCorrect(me)?;
    w!("Number of rows: {}", me.numberOfRows); w!("Number of colums: {}", me.numberOfColumns); entropias(&e, ";");
    w!("  Total number of entries: {}", alg::Confusion_getNumberOfEntries(me)?); w!(" Fraction correct: {}", d(f)); Ok(())
}
pub fn info_Configuration(me: &Configuration) { info_Daata(me); w!("Number of points: {}", me.numberOfRows); w!("Number of dimensions: {}", me.numberOfColumns); w!("Metric: {}", me.metric) }
pub fn info_ContingencyTable(me: &ContingencyTable) -> R<()> {
    info_Daata(me); let e = alg::ContingencyTable_getEntropies(me)?; let (chisq, ndf) = alg::ContingencyTable_chisq(me);
    w!("Number of rows: {}", me.numberOfRows); w!("Number of columns: {}", me.numberOfColumns); entropias(&e, ":");
    w!("  Chi squared: {}", d(chisq)); w!("  Degrees of freedom: {}", d(ndf)); w!("  Probability: {}", d(alg::ContingencyTable_chisqProbability(me))); Ok(())
}
pub fn info_DTW(me: &DTW) {
    info_Daata(me); w!("Domain of prototype: {} to {} (s).", d(me.ymin), d(me.ymax)); w!("Domain of candidate: {} to {} (s).", d(me.xmin), d(me.xmax)); w!("Number of frames in prototype: {}", me.ny); w!("Number of frames in candidate: {}", me.nx);
    w!("Path length (frames): {}", me.pathLength); w!("Global warped distance: {}", d(me.weightedDistance));
    if me.nx == me.ny { let mut dd = 0.0; for i in 1..=me.nx { dd += me.z[(i as usize, i as usize)] } w!("Distance along diagonal: {}", d(dd / me.nx as f64)) }
}
pub fn info_Discriminant(me: &Discriminant) -> R<()> {
    let e = me.eigen.as_ref().unwrap(); info_Daata(me); w!("Number of groups: {}", me.numberOfGroups); w!("Number of eigenvalues: {}", e.numberOfEigenvalues); w!("Dimension of eigenvector: {}", e.dimension);
    w!("Number of discriminant functions: {}", alg::Discriminant_getNumberOfFunctions(me)); w!("Number of observations (total): {}", alg::Discriminant_getNumberOfObservations(me, 0)?); Ok(())
}
pub fn info_CCA(me: &CCA) { info_Daata(me); w!("Number of coefficients: {}", me.numberOfCoefficients); w!("ny: {}", me.y.as_ref().unwrap().dimension); w!("nx: {}", me.x.as_ref().unwrap().dimension) }
pub fn info_DataModeler(me: &DataModeler) -> R<()> {
    w!("   Time domain:"); w!("      Start time: {} seconds", d(me.xmin)); w!("      End time: {} seconds", d(me.xmax)); w!("      Total duration: {} seconds", d(me.xmax - me.xmin));
    let r = DataModeler_getCoefficientOfDetermination(me, None, None)?; let (chisq, probability, ndof) = alg::DataModeler_getChiSquaredQ(me)?;
    w!("   Fit: {}", me.r#type.text()); w!("      Number of data points: {}", me.numberOfDataPoints); w!("      Number of parameters: {}", me.numberOfParameters);
    w!("      Each data point has {}", if me.weighData == kDataModelerWeights::EQUAL_WEIGHTS { "the same weight (estimated)." } else if me.weighData == kDataModelerWeights::ONE_OVER_SIGMA { "a different weight (sigmaY)." } else if me.weighData == kDataModelerWeights::RELATIVE_ { "a different relative weight (Y_value/sigmaY)." } else { "a different weight (SQRT(sigmaY))." });
    w!("      Chi squared: {}", d(chisq)); w!("      Number of degrees of freedom: {}", d(ndof)); w!("      Probability: {}", d(probability)); w!("      R-squared: {}", d(r));
    for i in 1..=me.numberOfParameters { let p = &me.parameters[u(i)];
        if p.status == kDataModelerParameterStatus::FIXED_ { w!("      p [{i}] = {} (FIXED)", d(p.value)) } else { w!("      p [{i}] = {}; sigma = {}", d(p.value), d(alg::DataModeler_getParameterStandardDeviation(me, i))) } }
    w!("      Residual standard deviation: {}", d(alg::DataModeler_getResidualStandardDeviation(me))); Ok(())
}
pub fn info_BandFilterSpectrogram(me: &BandFilterSpectrogram) {
    info_Daata(me); tiempo(me.xmin, me.xmax); w!("Time sampling:"); w!("   Number of time slices (frames): {}", me.nx); w!("   Time step (frame distance): {} seconds", d(me.dx)); w!("   First time slice (frame centre) at: {} seconds", d(me.x1));
}
fn bandas(me: &BandFilterSpectrogram, un: &str) {
    info_BandFilterSpectrogram(me); w!("Frequency domain:"); w!("   Lowest frequency: {} {un}", d(me.ymin)); w!("   Highest frequency: {} {un}", d(me.ymax)); w!("   Total bandwidth: {} {un}", d(me.ymax - me.ymin));
    w!("Frequency sampling:"); w!("   Number of frequency bands (bins): {}", me.ny); w!("   Frequency step (bin width): {} {un}", d(me.dy)); w!("   First frequency band around (bin centre at): {} {un}", d(me.y1));
}
pub fn info_BarkSpectrogram(me: &BarkSpectrogram) { bandas(me, "bark") }
pub fn info_MelSpectrogram(me: &MelSpectrogram) { bandas(me, "mel") }
pub fn info_EditCostsTable(me: &EditCostsTable) { info_TableOfReal(me); w!("Target:{} symbols.", me.numberOfRows - 2); w!("Source:{} symbols.", me.numberOfColumns - 2) }
pub fn info_EditDistanceTable(me: &EditDistanceTable) { info_TableOfReal(me); w!("Target:{} symbols.", me.numberOfRows); w!("Source:{} symbols.", me.numberOfColumns) }
fn nombre(o: &Option<String>) -> &str { o.as_deref().unwrap_or("") }
pub fn info_HMM(me: &HMM) {
    info_Daata(me); w!("Number of states: {}", me.numberOfStates); if let Some(l) = &me.states { for x in &l.items { w!("  {}", nombre(&x.as_any().downcast_ref::<HMMState>().unwrap().label)) } }
    w!("Number of symbols: {}", me.numberOfObservationSymbols); if let Some(l) = &me.observationSymbols { for x in &l.items { w!("  {}", nombre(&x.as_any().downcast_ref::<HMMObservation>().unwrap().label)) } }
}
pub fn info_GaussianMixture(me: &GaussianMixture) {
    info_Daata(me); w!("Number of components: {}", me.numberOfComponents); w!("Dimension of component: {}", me.dimension); w!("Mixing probabilities:");
    for (i, x) in me.covariances.as_ref().unwrap().items.iter().enumerate() { w!("  {}: p = {}  Name =  \"{}\"", i + 1, d(me.mixingProbabilities[i]), nombre(&x.thing().name)) }
}
pub fn info_MDSVec(me: &MDSVec) { info_Daata(me); w!("Number of points: {}", me.numberOfPoints); w!("Number of proximities: {}", me.numberOfProximities) }
pub fn info_FFNet(me: &FFNet) {
    info_Daata(me); w!("Number of layers: {}", me.numberOfLayers); w!("Total number of units: {}", me.numberOfNodes - me.numberOfLayers); w!("   Number of units in layer {} (output): {}", me.numberOfLayers, me.numberOfUnitsInLayer[u(me.numberOfLayers)]);
    for i in (1..me.numberOfLayers).rev() { w!("   Number of units in layer {i} (hidden): {}", me.numberOfUnitsInLayer[u(i)]) }
    w!("   Number of units in input: {}", me.numberOfInputs); w!("Outputs are linear: {}", if me.outputsAreLinear != 0 { "yes" } else { "no" }); w!("Number of weights: {} ({} selected)", me.numberOfWeights, me.wSelected.iter().filter(|x| **x != 0).count()); w!("Number of nodes: {}", me.numberOfNodes);
}
/// EEG_getNumberOfCapElectrodes, …ExternalElectrodes y …ExtraSensors («BUG» en el original).
pub fn electrodos(me: &EEG) -> (i64, i64, i64) { let n = me.numberOfChannels; let (cap, extra) = ((n - 1) & !15, if n == 1 { 0 } else if n & 1 != 0 { 1 } else { 8 }); (cap, n - cap - extra, extra) }
pub fn info_EEG(me: &EEG) {
    info_Daata(me); tiempo(me.xmin, me.xmax);
    if let Some(x) = &me.sound { w!("Time sampling of the signal:"); w!("   Number of samples: {}", x.nx); w!("   Sampling period: {} seconds", d(x.dx)); w!("   Sampling frequency: {} Hz", ftoa::single(1.0 / x.dx)); w!("   First sample centred at: {} seconds", d(x.x1)) }
    let (cap, ext, extra) = electrodos(me); w!("Number of cap electrodes: {cap}"); w!("Number of external electrodes: {ext}"); w!("Number of extra sensors: {extra}");
}
pub fn info_Network(me: &Network) {
    info_Daata(me); w!("Spreading rate: {}", d(me.spreadingRate)); w!("Activity clipping rule: {}", me.activityClippingRule.text()); w!("Minimum activity: {}", d(me.minimumActivity)); w!("Maximum activity: {}", d(me.maximumActivity)); w!("Activity leak: {}", d(me.activityLeak));
    w!("Learning rate: {}", d(me.learningRate)); w!("Minimum weight: {}", d(me.minimumWeight)); w!("Maximum weight: {}", d(me.maximumWeight)); w!("Weight leak: {}", d(me.weightLeak)); w!("Number of nodes: {}", me.numberOfNodes); w!("Number of connections: {}", me.numberOfConnections);
}
pub fn info_OTGrammar(me: &OTGrammar) {
    info_Daata(me); w!("Decision strategy: {}", me.decisionStrategy.text()); w!("Number of constraints: {}", me.numberOfConstraints); w!("Number of tableaus: {}", me.numberOfTableaus);
    w!("Number of candidates: {}", me.tableaus.iter().map(|t| t.numberOfCandidates).sum::<i64>()); w!("Number of violation marks: {}", me.tableaus.iter().flat_map(|t| &t.candidates).flat_map(|c| &c.marks).sum::<i64>());
}
pub fn info_OTMulti(me: &OTMulti) {
    info_Daata(me); w!("Decision strategy: {}", me.decisionStrategy.text()); w!("Number of constraints: {}", me.numberOfConstraints); w!("Number of candidates: {}", me.numberOfCandidates); w!("Number of violation marks: {}", me.candidates.iter().flat_map(|c| &c.marks).sum::<i64>());
}
fn dominio(me: &dyn Data, f: &Function) {
    // KlattGrid.cpp llama a v1_info en cada objeto interior.
    let exterior = CLASE_INFO.replace(me.class_info().name);
    info_Daata(me);
    CLASE_INFO.set(exterior);
    w!("  Time domain:"); w!("    Start time:     {} seconds", d(f.xmin)); w!("    End time:       {} seconds", d(f.xmax)); w!("    Total duration: {} seconds", d(f.xmax - f.xmin)) }
fn rejilla(titulo: &str, g: &Option<Box<FormantGrid>>, amplitudes: Option<&CollectionOf<IntensityTier>>) {
    w!("  \nNumber of points in the {titulo} tiers:"); let g = g.as_ref().unwrap(); let na = amplitudes.map_or(0, |a| a.at.len());
    let n = |k: Option<usize>| k.map_or("--undefined--".to_string(), |k| k.to_string());
    for i in 0..g.formants.at.len().max(na) {
        w!("    Formant {}:", i + 1);
        if i < g.formants.at.len() { w!("      formants:   {}", n(g.formants.at.get(i).map(|t| t.points.at.len()))); w!("      bandwidths: {}", n(g.bandwidths.at.get(i).map(|t| t.points.at.len()))) }
        if let Some(a) = amplitudes { w!("      amplitudes: {}", n(a.at.get(i).map(|t| t.points.at.len()))) }
    }
}
/// ICA.cpp (David Weenink), diagonalityMeasure y v1_info.
pub fn info_CrossCorrelationTable(me: &CrossCorrelationTable) {
    info_SSCP(me);
    let n = me.numberOfRows as usize;
    let mut sum = praat_numeros::largo::Largo::from(0.0);
    for i in 1..=n {
        for j in 1..=n {
            if i != j {
                let x = me.data[(i, j)];
                sum += praat_numeros::largo::Largo::from(x * x);
            }
        }
    }
    w!("Diagonality measure: {}", d(if n < 2 { 0.0 } else { sum.f64() / (n * (n - 1)) as f64 }));
}
pub fn info_PhonationGrid(me: &PhonationGrid) {
    dominio(me, &me.base); w!("  \nNumber of points in the PHONATION tiers:");
    macro_rules! p { ($($t:literal $c:ident)*) => { $(w!("    {}{}", $t, me.$c.as_ref().unwrap().points.at.len());)* } }
    p!("pitch:               " pitch "voicingAmplitude:    " voicingAmplitude "openPhase:           " openPhase "collisionPhase:      " collisionPhase "power1:              " power1 "power2:              " power2 "flutter:             " flutter
        "doublePulsing:       " doublePulsing "spectralTilt:        " spectralTilt "aspirationAmplitude: " aspirationAmplitude "breathinessAmplitude:" breathinessAmplitude);
}
pub fn info_VocalTractGrid(me: &VocalTractGrid) { dominio(me, &me.base); rejilla("ORAL FORMANT", &me.oral_formants, Some(&me.oral_formants_amplitudes)); rejilla("NASAL FORMANT", &me.nasal_formants, Some(&me.nasal_formants_amplitudes)); rejilla("NASAL ANTIFORMANT", &me.nasal_antiformants, None) }
pub fn info_CouplingGrid(me: &CouplingGrid) { dominio(me, &me.base); rejilla("TRACHEAL FORMANT", &me.tracheal_formants, Some(&me.tracheal_formants_amplitudes)); rejilla("TRACHEAL ANTIFORMANT", &me.tracheal_antiformants, None); rejilla("DELTA FORMANT", &me.delta_formants, None) }
pub fn info_FricationGrid(me: &FricationGrid) {
    dominio(me, &me.base); w!("  \nNumber of points in the FRICATION tiers:"); w!("    fricationAmplitude:  {}", me.fricationAmplitude.as_ref().unwrap().points.at.len()); w!("    bypass:              {}", me.bypass.as_ref().unwrap().points.at.len());
    rejilla("FRICATION FORMANT", &me.frication_formants, Some(&me.frication_formants_amplitudes));
}
pub fn info_KlattGrid(me: &KlattGrid) {
    info_Daata(me); w!("Time domain:"); w!("   Start time:     {} seconds", d(me.xmin)); w!("   End time:       {} seconds", d(me.xmax)); w!("   Total duration: {} seconds", d(me.xmax - me.xmin));
    w!("\n--- PhonationGrid ---\n"); info_PhonationGrid(me.phonation.as_ref().unwrap()); w!("\n--- VocalTractGrid ---\n"); info_VocalTractGrid(me.vocalTract.as_ref().unwrap());
    w!("\n--- CouplingGrid ---\n"); info_CouplingGrid(me.coupling.as_ref().unwrap()); w!("\n--- FricationGrid ---\n"); info_FricationGrid(me.frication.as_ref().unwrap());
}
/// v1_info de x si es la clase c; sigue por las madres quien llama.
pub fn info_dw(c: &str, x: &dyn Data) -> Option<R<()>> {
    trait Res { fn r(self) -> R<()>; } impl Res for () { fn r(self) -> R<()> { Ok(()) } } impl Res for R<()> { fn r(self) -> R<()> { self } }
    macro_rules! mira { ($($c:ident $f:ident)*) => { match c { $(stringify!($c) => Some($f(<$c>::de(x)?).r()),)* _ => None } } }
    if c == "MultiSampledSpectrogram" { info_MultiSampledSpectrogram(x); return Some(Ok(())) }
    mira!(FileInMemorySet info_FileInMemorySet FileInMemory info_FileInMemory GaborSpectrogram info_GaborSpectrogram ConstantQLog2FSpectrogram info_ConstantQ Electroglottogram info_Electroglottogram TextGridTierNavigator TextGridTierNavigator_v1_info SPINET info_SPINET NavigationContext info_NavigationContext TextGridNavigator info_TextGridNavigator CrossCorrelationTable info_CrossCorrelationTable HMM info_HMM GaussianMixture info_GaussianMixture MDSVec info_MDSVec FFNet info_FFNet EEG info_EEG Network info_Network OTGrammar info_OTGrammar OTMulti info_OTMulti PhonationGrid info_PhonationGrid VocalTractGrid info_VocalTractGrid CouplingGrid info_CouplingGrid FricationGrid info_FricationGrid KlattGrid info_KlattGrid
        LPC info_LPC LineSpectralFrequencies info_LineSpectralFrequencies Cepstrumc info_Cepstrumc Tube info_Tube CPP info_CPP FormantPath info_FormantPath FormantModeler info_FormantModeler Permutation info_Permutation Index info_Index
        Roots info_Roots SVD info_SVD GSVD info_GSVD NMF info_NMF Categories info_Categories CC info_CC MFCC info_MFCC PCA info_PCA SSCP info_SSCP Confusion info_Confusion Configuration info_Configuration ContingencyTable info_ContingencyTable
        DTW info_DTW Discriminant info_Discriminant CCA info_CCA DataModeler info_DataModeler BandFilterSpectrogram info_BandFilterSpectrogram BarkSpectrogram info_BarkSpectrogram MelSpectrogram info_MelSpectrogram EditCostsTable info_EditCostsTable EditDistanceTable info_EditDistanceTable)
}
/// dwtools/SPINET.cpp
fn info_SPINET(me: &SPINET) {
    info_Daata(me);
    let (mut miny, mut maxy, mut mins, mut maxs) = (0.0, 0.0, 0.0, 0.0);
    if SampledXY_getWindowExtrema(me, &me.y, 1, me.nx, 1, me.ny, Some(&mut miny), Some(&mut maxy)) == 0 || SampledXY_getWindowExtrema(me, &me.s, 1, me.nx, 1, me.ny, Some(&mut mins), Some(&mut maxs)) == 0 { return }
    MelderInfo_writeLine(&format!("Minimum power: {}", d(miny))); MelderInfo_writeLine(&format!("Maximum power: {}", d(maxy)));
    MelderInfo_writeLine(&format!("Minimum power rectified: {}", d(mins))); MelderInfo_writeLine(&format!("Maximum power rectified: {}", d(maxs)));
}
/// dwtools/NavigationContext.cpp: sin las clases madre.
fn info_NavigationContext(me: &NavigationContext) {
    match &me.topicLabels { Some(q) if !q.strings.is_empty() => {
        MelderInfo_writeLine(&format!("\tTopic criterion: {}", me.topicCriterion.text()));
        MelderInfo_writeLine(&format!("\tTopic match boolean: {}", me.topicMatchBoolean.text()));
        MelderInfo_writeLine(&format!("\tNumber of Topic labels: {}", q.strings.len()));
    } _ => MelderInfo_writeLine("\tNo Topic labels defined") }
    match &me.beforeLabels { Some(q) if !q.strings.is_empty() => {
        MelderInfo_writeLine(&format!("\tBefore criterion: {}", me.beforeCriterion.text()));
        MelderInfo_writeLine(&format!("\tBefore match boolean: {}", me.beforeMatchBoolean.text()));
        MelderInfo_writeLine(&format!("\tNumber of Before labels: {}", q.strings.len()));
    } _ => MelderInfo_writeLine("\tNo Before labels defined") }
    match &me.afterLabels { Some(q) if !q.strings.is_empty() => {
        MelderInfo_writeLine(&format!("\tAfter criterion: {}", me.afterCriterion.text()));
        MelderInfo_writeLine(&format!("\tAfter match boolean: {}", me.afterMatchBoolean.text()));
        MelderInfo_writeLine(&format!("\tNumber of After labels: {}", q.strings.len()));
    } _ => MelderInfo_writeLine("\tNo After labels defined") }
    MelderInfo_writeLine(&format!("\tBefore and After use: {}", me.combinationCriterion.text()));
    MelderInfo_writeLine(&format!("\tExclude topic match: {}", if me.excludeTopicMatch { "yes" } else { "no" }));
}
/// dwtools/TextGridNavigator.cpp
fn info_TextGridNavigator(me: &TextGridNavigator) {
    let mut yo = me.clone(); let n = TextGridNavigator_getNumberOfMatches(&mut yo).unwrap_or(0);
    let uno = &me.tierNavigators.at[0];
    MelderInfo_writeLine(&format!("Number of complete matches: {} (from {})", n, TextGridTierNavigator_v_getSize(uno)));
    for (i, tn) in me.tierNavigators.at.iter().enumerate() {
        MelderInfo_writeLine(&format!("Tier number: {} (item number: {})", tn.tierNumber, i + 1));
        TextGridTierNavigator_v1_info(tn);
        MelderInfo_writeLine(&format!("\tMatch location to tier number {}: {}", uno.tierNumber, tn.matchDomainAlignment.text()));
    }
}
/// sensors/Electroglottogram.cpp
fn info_Electroglottogram(me: &Electroglottogram) {
    info_Daata(me); w!("Time domain:"); w!("   Start time: {} seconds", d(me.xmin)); w!("   End time: {} seconds", d(me.xmax)); w!("   Total duration: {} seconds", d(me.xmax - me.xmin));
    w!("Time sampling:"); w!("   Number of samples: {}", me.nx); w!("   Sampling period: {} seconds", d(me.dx)); w!("   Sampling frequency: {} Hz", ftoa::single(1.0 / me.dx)); w!("   First sample centred at: {} seconds", d(me.x1));
}
/// dwtools/ConstantQSpectrograms.cpp. El de Gabor llama a la abuela (Sampled), sin las frecuencias.
fn info_ConstantQ(me: &ConstantQLog2FSpectrogram) { info_MultiSampledSpectrogram(me); w!("Frequency resolution in bins: {}", d(me.frequencyResolutionInBins)); w!("Quality factor Q: {}", d(ConstantQLog2FSpectrogram_getQualityFactor(me))); }
fn info_GaborSpectrogram(me: &GaborSpectrogram) { info_Function(me); w!("Frequency resolution in bins: {}", d(me.frequencyResolutionInBins)); }
/// dwsys/FileInMemory.cpp
fn info_FileInMemorySet(me: &FileInMemorySet) {
    w!("Number of files: {}", me.items.len());
    w!("Total number of bytes: {}", me.items.iter().filter_map(|x| x.as_any().downcast_ref::<FileInMemory>()).map(|x| x.d_numberOfBytes).sum::<i64>());
}
fn info_FileInMemory(me: &FileInMemory) { info_Daata(me); w!("File name: {}", s(&me.string)); w!("Number of bytes: {}", me.d_numberOfBytes); }
