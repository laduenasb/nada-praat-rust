// SPDX-License-Identifier: GPL-3.0-or-later
//! Generado por genera.py: objetos de muestra de cada clase, para las pruebas. No editar.
#![allow(non_snake_case, unused_variables, unused_parens, clippy::all)]
use crate::{clases::*, enums::*, muestra::{fix, Azar}, thing::*};
use praat_melder::tensor::Mat;

impl ExtendedReal { pub fn fill(&mut self, g: &mut Azar) {
    self.real = g.real();
    self.extension = g.small() as i64;
} }
impl TableCell { pub fn fill(&mut self, g: &mut Azar) {
    self.string = g.string();
} }
impl TableColumnHeader { pub fn fill(&mut self, g: &mut Azar) {
    self.label = g.string();
} }
impl SoundMFC { pub fn fill(&mut self, g: &mut Azar) {
    self.name = g.string();
} }
impl StimulusMFC { pub fn fill(&mut self, g: &mut Azar) {
    self.name = g.string();
    self.visibleText = g.string();
} }
impl ResponseMFC { pub fn fill(&mut self, g: &mut Azar) {
    self.left = g.real32();
    self.right = g.real32();
    self.bottom = g.real32();
    self.top = g.real32();
    self.label = g.string();
    self.fontSize = g.small() as i16;
    self.key = g.string();
    self.name = g.string();
} }
impl GoodnessMFC { pub fn fill(&mut self, g: &mut Azar) {
    self.left = g.real32();
    self.right = g.real32();
    self.bottom = g.real32();
    self.top = g.real32();
    self.label = g.string();
    self.fontSize = g.small() as i16;
    self.key = g.string();
} }
impl TrialMFC { pub fn fill(&mut self, g: &mut Azar) {
    self.stimulus = g.string();
    self.response = g.string();
    self.goodness = g.real();
    self.reactionTime = g.real();
} }
impl Formant_Formant { pub fn fill(&mut self, g: &mut Azar) {
    self.frequency = g.real();
    self.bandwidth = g.real();
} }
impl Formant_Frame { pub fn fill(&mut self, g: &mut Azar) {
    self.intensity = g.real();
    self.numberOfFormants = g.small() as i64;
    self.formant = (0..dim(self.numberOfFormants)).map(|_| { let mut x = Formant_Formant::default(); x.fill(g); x }).collect();
} }
impl Pitch_Candidate { pub fn fill(&mut self, g: &mut Azar) {
    self.frequency = g.real();
    self.strength = g.real();
} }
impl Pitch_Frame { pub fn fill(&mut self, g: &mut Azar) {
    self.intensity = g.real();
    self.nCandidates = g.small() as i64;
    self.candidates = (0..dim(self.nCandidates)).map(|_| { let mut x = Pitch_Candidate::default(); x.fill(g); x }).collect();
} }
impl CC_Frame { pub fn fill(&mut self, g: &mut Azar) {
    self.numberOfCoefficients = g.small() as i64;
    self.c0 = g.real();
    self.c = (0..dim(self.numberOfCoefficients)).map(|_| g.real()).collect();
} }
impl DataModelerData { pub fn fill(&mut self, g: &mut Azar) {
    self.x = g.real();
    self.y = g.real();
    self.sigmaY = g.real();
    self.status = kDataModelerData(g.between(kDataModelerData::MIN.0, kDataModelerData::MAX.0));
} }
impl DataModelerParameter { pub fn fill(&mut self, g: &mut Azar) {
    self.value = g.real();
    self.status = kDataModelerParameterStatus(g.between(kDataModelerParameterStatus::MIN.0, kDataModelerParameterStatus::MAX.0));
} }
impl DTW_Path { pub fn fill(&mut self, g: &mut Azar) {
    self.x = g.small() as i64;
    self.y = g.small() as i64;
} }
impl DTW_Path_Query { pub fn fill(&mut self, g: &mut Azar) {
    self.nx = 3;
    self.ny = 2;
    self.nxy = g.small() as i64;
    { let mut x = Box::<RealTier>::default(); x.fill(g); self.yfromx = Some(x); }
    { let mut x = Box::<RealTier>::default(); x.fill(g); self.xfromy = Some(x); }
} }
impl PairOfInteger { pub fn fill(&mut self, g: &mut Azar) {
    self.x = g.small() as i64;
    self.y = g.small() as i64;
} }
impl IntegerRange { pub fn fill(&mut self, g: &mut Azar) {
    self.first = g.small() as i64;
    self.last = g.small() as i64;
} }
impl Cepstrumc_Frame { pub fn fill(&mut self, g: &mut Azar) {
    self.nCoefficients = g.small() as i32;
    self.c0 = g.real();
    self.c = (0..dim(self.nCoefficients)).map(|_| g.real()).collect();
} }
impl LineSpectralFrequencies_Frame { pub fn fill(&mut self, g: &mut Azar) {
    self.numberOfFrequencies = g.small() as i64;
    self.frequencies = (0..dim(self.numberOfFrequencies)).map(|_| g.real()).collect();
} }
impl LPC_Frame { pub fn fill(&mut self, g: &mut Azar) {
    self.nCoefficients = g.small() as i32;
    self.a = (0..dim(self.nCoefficients)).map(|_| g.real()).collect();
    self.gain = g.real();
} }
impl Tube_Frame { pub fn fill(&mut self, g: &mut Azar) {
    self.numberOfSegments = g.small() as i16;
    self.length = g.real();
    self.c = (0..dim(self.numberOfSegments)).map(|_| g.real()).collect();
} }
impl NetworkNode { pub fn fill(&mut self, g: &mut Azar) {
    self.x = g.real();
    self.y = g.real();
    self.clamped = g.flip();
    self.activity = g.real();
} }
impl NetworkConnection { pub fn fill(&mut self, g: &mut Azar) {
    self.nodeFrom = g.small() as i64;
    self.nodeTo = g.small() as i64;
    self.weight = g.real();
    self.plasticity = g.real();
} }
impl OTGrammarConstraint { pub fn fill(&mut self, g: &mut Azar) {
    self.name = g.string();
    self.ranking = g.real();
    self.disharmony = g.real();
    self.plasticity = g.real();
} }
impl OTGrammarFixedRanking { pub fn fill(&mut self, g: &mut Azar) {
    self.higher = g.small() as i64;
    self.lower = g.small() as i64;
} }
impl OTGrammarCandidate { pub fn fill(&mut self, g: &mut Azar) {
    self.output = g.string();
    self.numberOfConstraints = g.small() as i64;
    self.marks = (0..dim(self.numberOfConstraints)).map(|_| g.small() as i64).collect();
} }
impl OTGrammarTableau { pub fn fill(&mut self, g: &mut Azar) {
    self.input = g.string();
    self.numberOfCandidates = g.small() as i64;
    self.candidates = (0..dim(self.numberOfCandidates)).map(|_| { let mut x = OTGrammarCandidate::default(); x.fill(g); x }).collect();
} }
impl OTConstraint { pub fn fill(&mut self, g: &mut Azar) {
    self.name = g.string();
    self.ranking = g.real();
    self.disharmony = g.real();
    self.plasticity = g.real();
} }
impl OTCandidate { pub fn fill(&mut self, g: &mut Azar) {
    self.string = g.string();
    self.numberOfConstraints = g.small() as i64;
    self.marks = (0..dim(self.numberOfConstraints)).map(|_| g.small() as i64).collect();
} }
impl ArtwordData { pub fn fill(&mut self, g: &mut Azar) {
    self.numberOfTargets = g.small() as i16;
    self.targets = (0..dim(self.numberOfTargets)).map(|_| g.real()).collect();
    self.times = (0..dim(self.numberOfTargets)).map(|_| g.real()).collect();
} }
impl Speaker_CordDimensions { pub fn fill(&mut self, g: &mut Azar) {
    self.numberOfMasses = g.small() as i16;
    self.length = g.real();
} }
impl Speaker_CordSpring { pub fn fill(&mut self, g: &mut Azar) {
    self.thickness = g.real();
    self.mass = g.real();
    self.k1 = g.real();
} }
impl Speaker_GlottalShunt { pub fn fill(&mut self, g: &mut Azar) {
    self.Dx = g.real();
    self.Dy = g.real();
    self.Dz = g.real();
} }
impl Speaker_Velum { pub fn fill(&mut self, g: &mut Azar) {
    self.x = g.real();
    self.y = g.real();
    self.a = g.real();
} }
impl Speaker_Palate { pub fn fill(&mut self, g: &mut Azar) {
    self.radius = g.real();
} }
impl Speaker_Tip { pub fn fill(&mut self, g: &mut Azar) {
    self.length = g.real();
} }
impl Speaker_Alveoli { pub fn fill(&mut self, g: &mut Azar) {
    self.x = g.real();
    self.y = g.real();
    self.a = g.real();
} }
impl Speaker_TeethCavity { pub fn fill(&mut self, g: &mut Azar) {
    self.dx1 = g.real();
    self.dx2 = g.real();
    self.dy = 1.0;
} }
impl Speaker_LowerTeeth { pub fn fill(&mut self, g: &mut Azar) {
    self.r = g.real();
    self.a = g.real();
} }
impl Speaker_UpperTeeth { pub fn fill(&mut self, g: &mut Azar) {
    self.x = g.real();
    self.y = g.real();
} }
impl Speaker_Lip { pub fn fill(&mut self, g: &mut Azar) {
    self.dx = 1.0;
    self.dy = 1.0;
} }
impl Speaker_Nose { pub fn fill(&mut self, g: &mut Azar) {
    self.Dx = g.real();
    self.Dz = g.real();
    self.weq = (0..14).map(|_| g.real()).collect();
} }
impl EMAsensor_Frame { pub fn fill(&mut self, g: &mut Azar) {
    self.x = g.real();
    self.y = g.real();
    self.z = g.real();
    self.phi = g.real();
    self.theta = g.real();
} }
impl EMA_Frame { pub fn fill(&mut self, g: &mut Azar) {
    self.numberOfSensors = g.small() as i64;
    self.sensorFrames = (0..dim(self.numberOfSensors)).map(|_| { let mut x = EMAsensor_Frame::default(); x.fill(g); x }).collect();
} }
impl EMATransmitter_Frame { pub fn fill(&mut self, g: &mut Azar) {
    self.numberOfTransmitters = g.small() as i64;
    self.amplitudes = (0..dim(self.numberOfTransmitters)).map(|_| g.real()).collect();
} }
impl EMArawData_Frame { pub fn fill(&mut self, g: &mut Azar) {
    self.numberOfSensors = g.small() as i64;
    self.transmitterFrames = (0..dim(self.numberOfSensors)).map(|_| { let mut x = EMATransmitter_Frame::default(); x.fill(g); x }).collect();
} }
impl AffineTransform { pub fn fill(&mut self, g: &mut Azar) {
    self.dimension = g.small() as i64;
    self.t = (0..dim(self.dimension)).map(|_| g.real()).collect();
    self.r = Mat::zero(dim(self.dimension), dim(self.dimension)); for x in &mut self.r.cells { *x = g.real(); }
    fix(self);
} }
impl Art { pub fn fill(&mut self, g: &mut Azar) {
    for x in &mut self.art { *x = g.real(); }
    fix(self);
} }
impl Artword { pub fn fill(&mut self, g: &mut Azar) {
    self.totalTime = g.real();
    for x in &mut self.data { x.fill(g); }
    fix(self);
} }
impl CCA { pub fn fill(&mut self, g: &mut Azar) {
    self.numberOfCoefficients = g.small() as i64;
    self.numberOfObservations = g.small() as i64;
    { let mut x = Box::<Strings>::default(); x.fill(g); self.yLabels = Some(x); }
    { let mut x = Box::<Strings>::default(); x.fill(g); self.xLabels = Some(x); }
    { let mut x = Box::<Eigen>::default(); x.fill(g); self.y = Some(x); }
    { let mut x = Box::<Eigen>::default(); x.fill(g); self.x = Some(x); }
    fix(self);
} }
impl Corpus { pub fn fill(&mut self, g: &mut Azar) {
    self.folderWithSoundFiles = g.string();
    self.folderWithAnnotationFiles = g.string();
    { let mut x = Box::<Table>::default(); x.fill(g); self.recordings = Some(x); }
    for _ in 0..2 { let mut x = TextGrid::default(); x.fill(g); self.textGrids.at.push(x); }
    { let mut x = Box::<Table>::default(); x.fill(g); self.speakers = Some(x); }
    fix(self);
} }
impl CouplingGridPlayOptions { pub fn fill(&mut self, g: &mut Azar) {
    self.startTrachealFormant = g.small() as i64;
    self.endTrachealFormant = g.small() as i64;
    self.startTrachealAntiFormant = g.small() as i64;
    self.endTrachealAntiFormant = g.small() as i64;
    self.startDeltaFormant = g.small() as i64;
    self.endDeltaFormant = g.small() as i64;
    self.startDeltaBandwidth = g.small() as i64;
    self.endDeltaBandwidth = g.small() as i64;
    self.openglottis = g.small() as i32;
    self.fadeFraction = g.real();
    fix(self);
} }
impl Discriminant { pub fn fill(&mut self, g: &mut Azar) {
    { let mut x = Box::<Eigen>::default(); x.fill(g); self.eigen = Some(x); }
    self.numberOfGroups = g.small() as i64;
    { let mut x = Box::<SSCPList>::default(); x.fill(g); self.groups = Some(x); }
    { let mut x = Box::<SSCP>::default(); x.fill(g); self.total = Some(x); }
    self.aprioriProbabilities = (0..dim(self.numberOfGroups)).map(|_| g.real()).collect();
    self.costs = Mat::zero(dim(self.numberOfGroups), dim(self.numberOfGroups)); for x in &mut self.costs.cells { *x = g.real(); }
    fix(self);
} }
impl Eigen { pub fn fill(&mut self, g: &mut Azar) {
    self.numberOfEigenvalues = g.small() as i64;
    self.dimension = g.small() as i64;
    self.eigenvalues = (0..dim(self.numberOfEigenvalues)).map(|_| g.real()).collect();
    self.eigenvectors = Mat::zero(dim(self.numberOfEigenvalues), dim(self.dimension)); for x in &mut self.eigenvectors.cells { *x = g.real(); }
    self.onlyReals = g.flip();
    if !self.onlyReals {
    self.eigenvalues_im = (0..dim(self.numberOfEigenvalues)).map(|_| g.real()).collect();
    self.eigenvectors_im = Mat::zero(dim(self.numberOfEigenvalues), dim(self.dimension)); for x in &mut self.eigenvectors_im.cells { *x = g.real(); }
    }
    fix(self);
} }
impl Eigen2 { pub fn fill(&mut self, g: &mut Azar) {
    self.numberOfEigenvalues = g.small() as i64;
    self.dimension = g.small() as i64;
    self.eigenvalues = (0..dim(self.numberOfEigenvalues)).map(|_| (g.real(), g.real())).collect();
    self.eigenvectors = Mat::zero(dim(self.numberOfEigenvalues), dim(self.dimension)); for x in &mut self.eigenvectors.cells { *x = (g.real(), g.real()); }
    self.onlyReals = g.flip();
    fix(self);
} }
impl ExperimentMFC { pub fn fill(&mut self, g: &mut Azar) {
    self.blankWhilePlaying = g.flip();
    self.stimuliAreSounds = g.flip();
    self.stimulusFileNameHead = g.string();
    self.stimulusFileNameTail = g.string();
    self.stimulusCarrierBefore.fill(g);
    self.stimulusCarrierAfter.fill(g);
    self.stimulusInitialSilenceDuration = g.real();
    self.stimulusMedialSilenceDuration = g.real();
    self.stimulusFinalSilenceDuration = g.real();
    self.numberOfDifferentStimuli = g.small() as i64;
    self.stimulus = (0..dim(self.numberOfDifferentStimuli)).map(|_| { let mut x = StimulusMFC::default(); x.fill(g); x }).collect();
    self.numberOfReplicationsPerStimulus = g.small() as i64;
    self.breakAfterEvery = g.small() as i64;
    self.randomize = kExperiment_randomize(g.between(kExperiment_randomize::MIN.0, kExperiment_randomize::MAX.0));
    self.startText = g.string();
    self.runText = g.string();
    self.pauseText = g.string();
    self.endText = g.string();
    self.maximumNumberOfReplays = g.small() as i64;
    self.replay_left = g.real32();
    self.replay_right = g.real32();
    self.replay_bottom = g.real32();
    self.replay_top = g.real32();
    self.replay_label = g.string();
    self.replay_key = g.string();
    self.ok_left = g.real32();
    self.ok_right = g.real32();
    self.ok_bottom = g.real32();
    self.ok_top = g.real32();
    self.ok_label = g.string();
    self.ok_key = g.string();
    self.oops_left = g.real32();
    self.oops_right = g.real32();
    self.oops_bottom = g.real32();
    self.oops_top = g.real32();
    self.oops_label = g.string();
    self.oops_key = g.string();
    self.responsesAreSounds = g.flip();
    self.responseFileNameHead = g.string();
    self.responseFileNameTail = g.string();
    self.responseCarrierBefore.fill(g);
    self.responseCarrierAfter.fill(g);
    self.responseInitialSilenceDuration = g.real();
    self.responseMedialSilenceDuration = g.real();
    self.responseFinalSilenceDuration = g.real();
    self.numberOfDifferentResponses = g.small() as i64;
    self.response = (0..dim(self.numberOfDifferentResponses)).map(|_| { let mut x = ResponseMFC::default(); x.fill(g); x }).collect();
    self.numberOfGoodnessCategories = g.small() as i64;
    self.goodness = (0..dim(self.numberOfGoodnessCategories)).map(|_| { let mut x = GoodnessMFC::default(); x.fill(g); x }).collect();
    fix(self);
} }
impl FFNet { pub fn fill(&mut self, g: &mut Azar) {
    self.numberOfLayers = g.small() as i64;
    self.numberOfInputs = g.small() as i64;
    self.numberOfOutputs = g.small() as i64;
    self.numberOfUnitsInLayer = (0..dim(self.numberOfLayers)).map(|_| g.small() as i64).collect();
    self.outputsAreLinear = g.small() as i32;
    self.nonLinearityType = g.small() as i32;
    self.costFunctionType = g.small() as i32;
    { let mut x = Box::<Categories>::default(); x.fill(g); self.outputCategories = Some(x); }
    self.numberOfWeights = g.small() as i64;
    self.w = (0..dim(self.numberOfWeights)).map(|_| g.real()).collect();
    fix(self);
} }
impl FormantModelerListDrawingSpecification { pub fn fill(&mut self, g: &mut Azar) {
    self.numberOfModelers = g.small() as i64;
    self.numberOfModelersToDraw = g.small() as i64;
    self.drawingOrder = (0..dim(self.numberOfModelers)).map(|_| g.small() as i64).collect();
    self.selectedCandidate = g.small() as i64;
    self.boxLineWidth = g.real();
    self.showOrder = (0..dim(self.numberOfModelers)).map(|_| g.small() as i64).collect();
    self.midTopText = (0..dim(self.numberOfModelers)).map(|_| g.string()).collect();
    fix(self);
} }
impl FricationGridPlayOptions { pub fn fill(&mut self, g: &mut Azar) {
    self.startFricationFormant = g.small() as i64;
    self.endFricationFormant = g.small() as i64;
    self.bypass = g.small() as i32;
    fix(self);
} }
impl Function { pub fn fill(&mut self, g: &mut Azar) {
    self.xmin = 0.0;
    self.xmax = 4.0;
    fix(self);
} }
impl GSVD { pub fn fill(&mut self, g: &mut Azar) {
    self.tolerance = g.real();
    self.numberOfColumns = g.small() as i64;
    self.q = Mat::zero(dim(self.numberOfColumns), dim(self.numberOfColumns)); for x in &mut self.q.cells { *x = g.real(); }
    self.r = Mat::zero(dim(self.numberOfColumns), dim(self.numberOfColumns)); for x in &mut self.r.cells { *x = g.real(); }
    self.d1 = (0..dim(self.numberOfColumns)).map(|_| g.real()).collect();
    self.d2 = (0..dim(self.numberOfColumns)).map(|_| g.real()).collect();
    fix(self);
} }
impl GaussianMixture { pub fn fill(&mut self, g: &mut Azar) {
    self.numberOfComponents = g.small() as i64;
    self.dimension = g.small() as i64;
    self.mixingProbabilities = (0..dim(self.numberOfComponents)).map(|_| g.real()).collect();
    { let mut x = Box::<CovarianceList>::default(); x.fill(g); self.covariances = Some(x); }
    fix(self);
} }
impl HMM { pub fn fill(&mut self, g: &mut Azar) {
    self.notHidden = g.small() as i32;
    self.leftToRight = g.small() as i32;
    self.numberOfStates = g.small() as i64;
    self.numberOfObservationSymbols = g.small() as i64;
    self.numberOfMixtureComponents = g.small() as i64;
    self.componentDimension = g.small() as i64;
    self.componentStorage = kHMMstorage(g.between(kHMMstorage::MIN.0, kHMMstorage::MAX.0));
    self.initialStateProbs = (0..dim(self.numberOfStates)).map(|_| g.real()).collect();
    self.transitionProbs = Mat::zero(dim(self.numberOfStates), dim(self.numberOfStates) + 1); for x in &mut self.transitionProbs.cells { *x = g.real(); }
    self.emissionProbs = Mat::zero(dim(self.numberOfStates), dim(self.numberOfObservationSymbols)); for x in &mut self.emissionProbs.cells { *x = g.real(); }
    { let mut x = Box::<HMMStateList>::default(); x.fill(g); self.states = Some(x); }
    { let mut x = Box::<HMMObservationList>::default(); x.fill(g); self.observationSymbols = Some(x); }
    fix(self);
} }
impl HMMObservation { pub fn fill(&mut self, g: &mut Azar) {
    self.label = g.string();
    { let mut x = Box::<GaussianMixture>::default(); x.fill(g); self.gm = Some(x); }
    fix(self);
} }
impl HMMState { pub fn fill(&mut self, g: &mut Azar) {
    self.label = g.string();
    fix(self);
} }
impl HMMViterbi { pub fn fill(&mut self, g: &mut Azar) {
    self.numberOfTimes = g.small() as i64;
    self.numberOfStates = g.small() as i64;
    self.prob = g.real();
    self.viterbi = Mat::zero(dim(self.numberOfStates), dim(self.numberOfTimes)); for x in &mut self.viterbi.cells { *x = g.real(); }
    self.bp = Mat::zero(dim(self.numberOfStates), dim(self.numberOfTimes)); for x in &mut self.bp.cells { *x = g.small() as i64; }
    self.path = (0..dim(self.numberOfTimes)).map(|_| g.small() as i64).collect();
    fix(self);
} }
impl Harmonics { pub fn fill(&mut self, g: &mut Azar) {
    self.numberOfHarmonics = g.small() as i64;
    self.harmonics = (0..dim(self.numberOfHarmonics)).map(|_| g.real()).collect();
    fix(self);
} }
impl Index { pub fn fill(&mut self, g: &mut Azar) {
    { let mut x = Box::<Ordered>::default(); x.fill(g); self.classes = Some(x); }
    self.numberOfItems = g.small() as i64;
    self.classIndex = (0..dim(self.numberOfItems)).map(|_| g.small() as i64).collect();
    fix(self);
} }
impl KlattGridPlayOptions { pub fn fill(&mut self, g: &mut Azar) {
    self.samplingFrequency = g.real();
    self.scalePeak = g.small() as i32;
    self.xmin = 0.0;
    self.xmax = 4.0;
    fix(self);
} }
impl Layer { pub fn fill(&mut self, g: &mut Azar) {
    self.numberOfInputNodes = g.small() as i64;
    self.inputActivities = (0..dim(self.numberOfInputNodes)).map(|_| g.real()).collect();
    self.numberOfOutputNodes = g.small() as i64;
    self.outputActivities = (0..dim(self.numberOfOutputNodes)).map(|_| g.real()).collect();
    fix(self);
} }
impl MDSVec { pub fn fill(&mut self, g: &mut Azar) {
    self.numberOfPoints = g.small() as i64;
    self.numberOfProximities = g.small() as i64;
    self.proximity = (0..dim(self.numberOfProximities)).map(|_| g.real()).collect();
    self.rowIndex = (0..dim(self.numberOfProximities)).map(|_| g.small() as i64).collect();
    self.columnIndex = (0..dim(self.numberOfProximities)).map(|_| g.small() as i64).collect();
    fix(self);
} }
impl NMF { pub fn fill(&mut self, g: &mut Azar) {
    self.numberOfRows = g.small() as i64;
    self.numberOfColumns = g.small() as i64;
    self.numberOfFeatures = g.small() as i64;
    self.features = Mat::zero(dim(self.numberOfRows), dim(self.numberOfFeatures)); for x in &mut self.features.cells { *x = g.real(); }
    self.weights = Mat::zero(dim(self.numberOfFeatures), dim(self.numberOfColumns)); for x in &mut self.weights.cells { *x = g.real(); }
    fix(self);
} }
impl NUMFourierTable { pub fn fill(&mut self, g: &mut Azar) {
    self.n = g.small() as i64;
    self.trigcacheSize = g.small() as i64;
    self.splitcacheSize = g.small() as i64;
    self.trigcache = (0..dim(self.trigcacheSize)).map(|_| g.real()).collect();
    self.splitcache = (0..dim(self.splitcacheSize)).map(|_| g.small() as i64).collect();
    fix(self);
} }
impl NavigationContext { pub fn fill(&mut self, g: &mut Azar) {
    { let mut x = Box::<Strings>::default(); x.fill(g); self.topicLabels = Some(x); }
    self.topicCriterion = kMelder_string(g.between(kMelder_string::MIN.0, kMelder_string::MAX.0));
    self.topicMatchBoolean = kMatchBoolean(g.between(kMatchBoolean::MIN.0, kMatchBoolean::MAX.0));
    { let mut x = Box::<Strings>::default(); x.fill(g); self.beforeLabels = Some(x); }
    self.beforeCriterion = kMelder_string(g.between(kMelder_string::MIN.0, kMelder_string::MAX.0));
    self.beforeMatchBoolean = kMatchBoolean(g.between(kMatchBoolean::MIN.0, kMatchBoolean::MAX.0));
    { let mut x = Box::<Strings>::default(); x.fill(g); self.afterLabels = Some(x); }
    self.afterCriterion = kMelder_string(g.between(kMelder_string::MIN.0, kMelder_string::MAX.0));
    self.afterMatchBoolean = kMatchBoolean(g.between(kMatchBoolean::MIN.0, kMatchBoolean::MAX.0));
    self.combinationCriterion = kContext_combination(g.between(kContext_combination::MIN.0, kContext_combination::MAX.0));
    self.excludeTopicMatch = g.flip();
    fix(self);
} }
impl Net { pub fn fill(&mut self, g: &mut Azar) {
    { let mut x = Box::<LayerList>::default(); x.fill(g); self.layers = Some(x); }
    fix(self);
} }
impl Network { pub fn fill(&mut self, g: &mut Azar) {
    self.minimumActivity = g.real();
    self.maximumActivity = g.real();
    self.dummyActivitySpreadingRule = g.small() as i8;
    self.shunting = g.real();
    self.activityClippingRule = kNetwork_activityClippingRule(g.between(kNetwork_activityClippingRule::MIN.0, kNetwork_activityClippingRule::MAX.0));
    self.spreadingRate = g.real();
    self.activityLeak = g.real();
    self.minimumWeight = g.real();
    self.maximumWeight = g.real();
    self.dummyWeightUpdateRule = g.small() as i8;
    self.learningRate = g.real();
    self.instar = g.real();
    self.outstar = g.real();
    self.weightLeak = g.real();
    self.xmin = 0.0;
    self.xmax = 4.0;
    self.ymin = 0.0;
    self.ymax = 4.0;
    self.numberOfNodes = g.small() as i64;
    self.nodes = (0..dim(self.numberOfNodes)).map(|_| { let mut x = NetworkNode::default(); x.fill(g); x }).collect();
    self.numberOfConnections = g.small() as i64;
    self.connections = (0..dim(self.numberOfConnections)).map(|_| { let mut x = NetworkConnection::default(); x.fill(g); x }).collect();
    fix(self);
} }
impl OTGrammar { pub fn fill(&mut self, g: &mut Azar) {
    self.decisionStrategy = kOTGrammar_decisionStrategy(g.between(kOTGrammar_decisionStrategy::MIN.0, kOTGrammar_decisionStrategy::MAX.0));
    self.leak = g.real();
    self.numberOfConstraints = g.small() as i64;
    self.constraints = (0..dim(self.numberOfConstraints)).map(|_| { let mut x = OTGrammarConstraint::default(); x.fill(g); x }).collect();
    self.index = (0..dim(self.numberOfConstraints)).map(|_| g.small() as i64).collect();
    self.numberOfFixedRankings = g.small() as i64;
    self.fixedRankings = (0..dim(self.numberOfFixedRankings)).map(|_| { let mut x = OTGrammarFixedRanking::default(); x.fill(g); x }).collect();
    self.numberOfTableaus = g.small() as i64;
    self.tableaus = (0..dim(self.numberOfTableaus)).map(|_| { let mut x = OTGrammarTableau::default(); x.fill(g); x }).collect();
    fix(self);
} }
impl OTMulti { pub fn fill(&mut self, g: &mut Azar) {
    self.decisionStrategy = kOTGrammar_decisionStrategy(g.between(kOTGrammar_decisionStrategy::MIN.0, kOTGrammar_decisionStrategy::MAX.0));
    self.leak = g.real();
    self.numberOfConstraints = g.small() as i64;
    self.constraints = (0..dim(self.numberOfConstraints)).map(|_| { let mut x = OTConstraint::default(); x.fill(g); x }).collect();
    self.index = (0..dim(self.numberOfConstraints)).map(|_| g.small() as i64).collect();
    self.numberOfCandidates = g.small() as i64;
    self.candidates = (0..dim(self.numberOfCandidates)).map(|_| { let mut x = OTCandidate::default(); x.fill(g); x }).collect();
    fix(self);
} }
impl PairDistribution { pub fn fill(&mut self, g: &mut Azar) {
    for _ in 0..2 { let mut x = PairProbability::default(); x.fill(g); self.pairs.at.push(x); }
    fix(self);
} }
impl PairProbability { pub fn fill(&mut self, g: &mut Azar) {
    self.string1 = g.string();
    self.string2 = g.string();
    self.weight = g.real();
    fix(self);
} }
impl Permutation { pub fn fill(&mut self, g: &mut Azar) {
    self.numberOfElements = g.small() as i64;
    self.p = (0..dim(self.numberOfElements)).map(|_| g.small() as i64).collect();
    fix(self);
} }
impl PhonationGridPlayOptions { pub fn fill(&mut self, g: &mut Azar) {
    self.voicing = g.small() as i32;
    self.aspiration = g.small() as i32;
    self.breathiness = g.small() as i32;
    self.flutter = g.small() as i32;
    self.doublePulsing = g.small() as i32;
    self.collisionPhase = g.small() as i32;
    self.spectralTilt = g.small() as i32;
    self.flowFunction = g.small() as i32;
    self.flowDerivative = g.small() as i32;
    self.maximumPeriod = g.real();
    fix(self);
} }
impl Polygon { pub fn fill(&mut self, g: &mut Azar) {
    self.numberOfPoints = g.small() as i64;
    self.x = (0..dim(self.numberOfPoints)).map(|_| g.real()).collect();
    self.y = (0..dim(self.numberOfPoints)).map(|_| g.real()).collect();
    fix(self);
} }
impl Regression { pub fn fill(&mut self, g: &mut Azar) {
    self.intercept = g.real();
    for _ in 0..2 { let mut x = RegressionParameter::default(); x.fill(g); self.parameters.at.push(x); }
    fix(self);
} }
impl RegressionParameter { pub fn fill(&mut self, g: &mut Azar) {
    self.label = g.string();
    self.minimum = g.real();
    self.maximum = g.real();
    self.value = g.real();
    fix(self);
} }
impl ResultsMFC { pub fn fill(&mut self, g: &mut Azar) {
    self.numberOfTrials = g.small() as i64;
    self.result = (0..dim(self.numberOfTrials)).map(|_| { let mut x = TrialMFC::default(); x.fill(g); x }).collect();
    fix(self);
} }
impl Roots { pub fn fill(&mut self, g: &mut Azar) {
    self.numberOfRoots = g.small() as i64;
    self.roots = (0..dim(self.numberOfRoots)).map(|_| (g.real(), g.real())).collect();
    fix(self);
} }
impl SVD { pub fn fill(&mut self, g: &mut Azar) {
    self.tolerance = g.real();
    self.numberOfRows = g.small() as i64;
    self.numberOfColumns = g.small() as i64;
    self.isTransposed = g.flip();
    self.u = Mat::zero(dim(self.numberOfRows), dim(self.numberOfColumns)); for x in &mut self.u.cells { *x = g.real(); }
    self.v = Mat::zero(dim(self.numberOfColumns), dim(self.numberOfColumns)); for x in &mut self.v.cells { *x = g.real(); }
    self.d = (0..dim(self.numberOfColumns)).map(|_| g.real()).collect();
    fix(self);
} }
impl SimpleDouble { pub fn fill(&mut self, g: &mut Azar) {
    self.number = g.real();
    fix(self);
} }
impl SimpleInteger { pub fn fill(&mut self, g: &mut Azar) {
    self.number = g.small() as i64;
    fix(self);
} }
impl SimpleString { pub fn fill(&mut self, g: &mut Azar) {
    self.string = g.string();
    fix(self);
} }
impl Speaker { pub fn fill(&mut self, g: &mut Azar) {
    self.relativeSize = g.real();
    self.cord.fill(g);
    self.lowerCord.fill(g);
    self.upperCord.fill(g);
    self.shunt.fill(g);
    self.velum.fill(g);
    self.palate.fill(g);
    self.tip.fill(g);
    self.neutralBodyDistance = g.real();
    self.alveoli.fill(g);
    self.teethCavity.fill(g);
    self.lowerTeeth.fill(g);
    self.upperTeeth.fill(g);
    self.lowerLip.fill(g);
    self.upperLip.fill(g);
    self.nose.fill(g);
    fix(self);
} }
impl SpeechRecognizer { pub fn fill(&mut self, g: &mut Azar) {
    self.d_modelName = g.string();
    self.d_languageName = g.string();
    fix(self);
} }
impl SpeechSynthesizer { pub fn fill(&mut self, g: &mut Azar) {
    self.dummySynthesizerVersion = g.string();
    self.d_languageName = g.string();
    self.d_voiceName = g.string();
    self.d_phonemeSetName = g.string();
    self.d_wordsPerMinute = g.real();
    self.d_inputTextFormat = g.small() as i32;
    self.d_inputPhonemeCoding = g.small() as i32;
    self.d_samplingFrequency = g.real();
    self.d_wordGap = g.real();
    self.d_pitchAdjustment = g.real();
    self.d_pitchRange = g.real();
    self.d_outputPhonemeCoding = g.small() as i32;
    self.d_estimateSpeechRate = g.flip();
    fix(self);
} }
impl SpellingChecker { pub fn fill(&mut self, g: &mut Azar) {
    self.forbiddenStrings = g.string();
    self.checkMatchingParentheses = g.flip();
    self.separatingCharacters = g.string();
    self.allowAllParenthesized = g.flip();
    self.allowAllNames = g.flip();
    self.namePrefixes = g.string();
    self.allowAllAbbreviations = g.flip();
    self.allowCapsSentenceInitially = g.flip();
    self.allowCapsAfterColon = g.flip();
    self.allowAllWordsContaining = g.string();
    self.allowAllWordsStartingWith = g.string();
    self.allowAllWordsEndingIn = g.string();
    { let mut x = Box::<WordList>::default(); x.fill(g); self.wordList = Some(x); }
    { let mut x = Box::<StringSet>::default(); x.fill(g); self.userDictionary = Some(x); }
    fix(self);
} }
impl Strings { pub fn fill(&mut self, g: &mut Azar) {
    self.numberOfStrings = g.small() as i64;
    self.strings = (0..dim(self.numberOfStrings)).map(|_| g.string()).collect();
    fix(self);
} }
impl Table { pub fn fill(&mut self, g: &mut Azar) {
    self.numberOfColumns = g.small() as i64;
    self.columnHeaders = (0..dim(self.numberOfColumns)).map(|_| { let mut x = TableColumnHeader::default(); x.fill(g); x }).collect();
    for _ in 0..2 { let mut x = TableRow::default(); x.fill(g); self.rows.at.push(x); }
    fix(self);
} }
impl TableOfReal { pub fn fill(&mut self, g: &mut Azar) {
    self.numberOfRows = g.small() as i64;
    self.numberOfColumns = g.small() as i64;
    self.rowLabels = (0..dim(self.numberOfRows)).map(|_| g.string()).collect();
    self.columnLabels = (0..dim(self.numberOfColumns)).map(|_| g.string()).collect();
    self.data = Mat::zero(dim(self.numberOfRows), dim(self.numberOfColumns)); for x in &mut self.data.cells { *x = g.real(); }
    fix(self);
} }
impl TableRow { pub fn fill(&mut self, g: &mut Azar) {
    self.numberOfColumns = g.small() as i64;
    self.cells = (0..dim(self.numberOfColumns)).map(|_| { let mut x = TableCell::default(); x.fill(g); x }).collect();
    fix(self);
} }
impl Transition { pub fn fill(&mut self, g: &mut Azar) {
    self.numberOfStates = g.small() as i64;
    self.stateLabels = (0..dim(self.numberOfStates)).map(|_| g.string()).collect();
    self.data = Mat::zero(dim(self.numberOfStates), dim(self.numberOfStates)); for x in &mut self.data.cells { *x = g.real(); }
    fix(self);
} }
impl VocalTractGridPlayOptions { pub fn fill(&mut self, g: &mut Azar) {
    self.filterModel = kKlattGridFilterModel(g.between(kKlattGridFilterModel::MIN.0, kKlattGridFilterModel::MAX.0));
    self.startOralFormant = g.small() as i64;
    self.endOralFormant = g.small() as i64;
    self.startNasalFormant = g.small() as i64;
    self.endNasalFormant = g.small() as i64;
    self.startNasalAntiFormant = g.small() as i64;
    self.endNasalAntiFormant = g.small() as i64;
    fix(self);
} }
impl WordList { pub fn fill(&mut self, g: &mut Azar) {
    self.string = g.string();
    fix(self);
} }
impl WorkvectorPool { pub fn fill(&mut self, g: &mut Azar) {
    self.poolMemorySize = g.small() as i64;
    self.memoryPool = (0..dim(self.poolMemorySize)).map(|_| g.real()).collect();
    self.numberOfVectors = g.small() as i64;
    self.vectorSizes = (0..dim(self.numberOfVectors)).map(|_| g.small() as i64).collect();
    self.vectorStart = (0..dim(self.numberOfVectors)).map(|_| g.small() as i64).collect();
    self.inuse = (0..dim(self.numberOfVectors)).map(|_| g.flip()).collect();
    self.reusable = g.flip();
    fix(self);
} }
impl AnyPoint { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl AnyTier { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl Autosegment { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl CGNCorpus { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl ClassificationTable { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl Configuration { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    self.metric = g.small() as i64;
    self.w = (0..dim(self.numberOfColumns)).map(|_| g.real()).collect();
    fix(self);
} }
impl Confusion { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl ContingencyTable { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl CouplingGrid { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    { let mut x = Box::<FormantGrid>::default(); x.fill(g); self.tracheal_formants = Some(x); }
    { let mut x = Box::<FormantGrid>::default(); x.fill(g); self.tracheal_antiformants = Some(x); }
    for _ in 0..2 { let mut x = IntensityTier::default(); x.fill(g); self.tracheal_formants_amplitudes.at.push(x); }
    { let mut x = Box::<FormantGrid>::default(); x.fill(g); self.delta_formants = Some(x); }
    fix(self);
} }
impl CubeGrid { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    self.redName = g.string();
    self.greenName = g.string();
    self.blueName = g.string();
    for _ in 0..2 { let mut x = CubeTier::default(); x.fill(g); self.tiers.at.push(x); }
    fix(self);
} }
impl CubePoint { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    self.red = g.real();
    self.green = g.real();
    self.blue = g.real();
    fix(self);
} }
impl CubeTier { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    for _ in 0..2 { let mut x = CubePoint::default(); x.fill(g); self.points.at.push(x); } self.points.at.sort_by(|a, b| a.xmin.total_cmp(&b.xmin));
    fix(self);
} }
impl DataModeler { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    self.r#type = kDataModelerFunction(g.between(kDataModelerFunction::MIN.0, kDataModelerFunction::MAX.0));
    self.numberOfDataPoints = g.small() as i64;
    self.numberOfParameters = g.small() as i64;
    self.data = (0..dim(self.numberOfDataPoints)).map(|_| { let mut x = DataModelerData::default(); x.fill(g); x }).collect();
    self.parameters = (0..dim(self.numberOfParameters)).map(|_| { let mut x = DataModelerParameter::default(); x.fill(g); x }).collect();
    self.parameterNames = (0..dim(self.numberOfParameters)).map(|_| g.string()).collect();
    self.xVariableName = g.string();
    self.yVariableName = g.string();
    self.tolerance = g.real();
    self.weighData = kDataModelerWeights(g.between(kDataModelerWeights::MIN.0, kDataModelerWeights::MAX.0));
    { let mut x = Box::<Covariance>::default(); x.fill(g); self.parameterCovariances = Some(x); }
    fix(self);
} }
impl Diagonalizer { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl Distributions { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl EEG { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    self.numberOfChannels = g.small() as i64;
    self.channelNames = (0..dim(self.numberOfChannels)).map(|_| g.string()).collect();
    { let mut x = Box::<Sound>::default(); x.fill(g); self.sound = Some(x); }
    { let mut x = Box::<TextGrid>::default(); x.fill(g); self.textgrid = Some(x); }
    fix(self);
} }
impl ERPTier { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    for _ in 0..2 { let mut x = ERPPoint::default(); x.fill(g); self.points.at.push(x); } self.points.at.sort_by(|a, b| a.number.total_cmp(&b.number));
    self.numberOfChannels = g.small() as i64;
    self.channelNames = (0..dim(self.numberOfChannels)).map(|_| g.string()).collect();
    fix(self);
} }
impl EditCostsTable { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl EditDistanceTable { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    { let mut x = Box::<Daata>::default(); x.fill(g); self.dummy1 = Some(x); }
    self.pathLength = g.small() as i64;
    self.path = (0..dim(self.pathLength)).map(|_| { let mut x = PairOfInteger::default(); x.fill(g); x }).collect();
    { let mut x = Box::<EditCostsTable>::default(); x.fill(g); self.editCostsTable = Some(x); }
    fix(self);
} }
impl FileInMemory { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    self.d_numberOfBytes = g.small() as i64;
    self.d_position = g.small() as i64;
    self.d_errno = g.small() as i16;
    self.d_eof = g.small() as i16;
    self.ungetChar = g.small() as i32;
    self.d_data = (0..dim(self.d_numberOfBytes) + 1).map(|_| g.small() as u8).collect();
    self.isOpen = g.small() as u8;
    fix(self);
} }
impl FormantGrid { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    for _ in 0..2 { let mut x = RealTier::default(); x.fill(g); self.formants.at.push(x); }
    for _ in 0..2 { let mut x = RealTier::default(); x.fill(g); self.bandwidths.at.push(x); }
    fix(self);
} }
impl FormantModeler { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    self.weighFormants = kFormantModelerWeights(g.between(kFormantModelerWeights::MIN.0, kFormantModelerWeights::MAX.0));
    for _ in 0..2 { let mut x = DataModeler::default(); x.fill(g); self.trackmodelers.at.push(x); }
    fix(self);
} }
impl FormantModelerList { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    self.numberOfModelers = g.small() as i64;
    self.numberOfTracksPerModel = g.small() as i64;
    self.varianceExponent = g.real();
    self.numberOfParametersPerTrack = (0..dim(self.numberOfTracksPerModel)).map(|_| g.small() as i64).collect();
    for _ in 0..2 { let mut x = FormantModeler::default(); x.fill(g); self.formantModelers.at.push(x); }
    fix(self);
} }
impl FormantTier { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    for _ in 0..2 { let mut x = FormantPoint::default(); x.fill(g); self.points.at.push(x); } self.points.at.sort_by(|a, b| a.number.total_cmp(&b.number));
    fix(self);
} }
impl FricationGrid { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    { let mut x = Box::<IntensityTier>::default(); x.fill(g); self.fricationAmplitude = Some(x); }
    { let mut x = Box::<FormantGrid>::default(); x.fill(g); self.frication_formants = Some(x); }
    for _ in 0..2 { let mut x = IntensityTier::default(); x.fill(g); self.frication_formants_amplitudes.at.push(x); }
    { let mut x = Box::<IntensityTier>::default(); x.fill(g); self.bypass = Some(x); }
    fix(self);
} }
impl FujisakiCommand { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    self.amplitude = g.real();
    fix(self);
} }
impl FujisakiPitch { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    self.baseFrequency = g.real();
    self.alpha = g.real();
    self.beta = g.real();
    self.gamma = g.real();
    for _ in 0..2 { let mut x = FujisakiCommand::default(); x.fill(g); self.phraseCommands.at.push(x); } self.phraseCommands.at.sort_by(|a, b| a.xmin.total_cmp(&b.xmin));
    for _ in 0..2 { let mut x = FujisakiCommand::default(); x.fill(g); self.accentCommands.at.push(x); } self.accentCommands.at.sort_by(|a, b| a.xmin.total_cmp(&b.xmin));
    fix(self);
} }
impl FullyConnectedLayer { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    self.weights = Mat::zero(dim(self.numberOfInputNodes), dim(self.numberOfOutputNodes)); for x in &mut self.weights.cells { *x = g.real(); }
    self.outputBiases = (0..dim(self.numberOfOutputNodes)).map(|_| g.real()).collect();
    fix(self);
} }
impl FunctionSeries { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    self.numberOfCoefficients = g.small() as i64;
    self.coefficients = (0..dim(self.numberOfCoefficients)).map(|_| g.real()).collect();
    fix(self);
} }
impl HMMObservationSequence { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl HMMObservationSequenceBag { pub fn fill(&mut self, g: &mut Azar) {
    if self.items.is_empty() { for _ in 0..2 { let mut x = Box::<HMMObservationSequence>::default(); x.fill(g); self.items.push(x); } }
    fix(self);
} }
impl HMMStateSequence { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl InputLayer { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl IntervalTier { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    for _ in 0..2 { let mut x = TextInterval::default(); x.fill(g); self.intervals.at.push(x); } self.intervals.at.sort_by(|a, b| a.xmin.total_cmp(&b.xmin));
    fix(self);
} }
impl KlattGrid { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    { let mut x = Box::<PhonationGrid>::default(); x.fill(g); self.phonation = Some(x); }
    { let mut x = Box::<VocalTractGrid>::default(); x.fill(g); self.vocalTract = Some(x); }
    { let mut x = Box::<CouplingGrid>::default(); x.fill(g); self.coupling = Some(x); }
    { let mut x = Box::<FricationGrid>::default(); x.fill(g); self.frication = Some(x); }
    { let mut x = Box::<IntensityTier>::default(); x.fill(g); self.gain = Some(x); }
    fix(self);
} }
impl KlattTable { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl LinearRegression { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl LogisticRegression { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    self.dependent1 = g.string();
    self.dependent2 = g.string();
    fix(self);
} }
impl LtasBag { pub fn fill(&mut self, g: &mut Azar) {
    if self.items.is_empty() { for _ in 0..2 { let mut x = Box::<Ltas>::default(); x.fill(g); self.items.push(x); } }
    fix(self);
} }
impl Manipulation { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    { let mut x = Box::<Sound>::default(); x.fill(g); self.sound = Some(x); }
    { let mut x = Box::<PointProcess>::default(); x.fill(g); self.pulses = Some(x); }
    { let mut x = Box::<PitchTier>::default(); x.fill(g); self.pitch = Some(x); }
    { let mut x = Box::<IntensityTier>::default(); x.fill(g); self.dummyIntensity = Some(x); }
    { let mut x = Box::<DurationTier>::default(); x.fill(g); self.duration = Some(x); }
    { let mut x = Box::<Image>::default(); x.fill(g); self.dummySpectrogram = Some(x); }
    { let mut x = Box::<FormantTier>::default(); x.fill(g); self.dummyFormantTier = Some(x); }
    { let mut x = Box::<Daata>::default(); x.fill(g); self.dummy1 = Some(x); }
    { let mut x = Box::<Daata>::default(); x.fill(g); self.dummy2 = Some(x); }
    { let mut x = Box::<Daata>::default(); x.fill(g); self.dummy3 = Some(x); }
    self.dummy10 = g.real();
    { let mut x = Box::<Pitch>::default(); x.fill(g); self.dummyPitchAnalysis = Some(x); }
    self.dummy11 = g.real();
    self.dummy12 = g.real();
    { let mut x = Box::<Intensity>::default(); x.fill(g); self.dummyIntensityAnalysis = Some(x); }
    { let mut x = Box::<Formant>::default(); x.fill(g); self.dummyFormantAnalysis = Some(x); }
    self.dummy4 = g.small() as i16;
    self.dummy5 = g.real();
    self.dummy6 = g.real();
    self.dummy7 = g.real();
    self.dummy8 = g.real();
    self.dummy9 = g.real();
    fix(self);
} }
impl MixingMatrix { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl NoulliGrid { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    self.numberOfCategories = g.small() as i64;
    self.categoryNames = (0..dim(self.numberOfCategories)).map(|_| g.string()).collect();
    for _ in 0..2 { let mut x = NoulliTier::default(); x.fill(g); self.tiers.at.push(x); }
    fix(self);
} }
impl NoulliPoint { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    self.numberOfCategories = g.small() as i64;
    self.probabilities = (0..dim(self.numberOfCategories)).map(|_| g.real()).collect();
    fix(self);
} }
impl NoulliTier { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    for _ in 0..2 { let mut x = NoulliPoint::default(); x.fill(g); self.points.at.push(x); } self.points.at.sort_by(|a, b| a.xmin.total_cmp(&b.xmin));
    fix(self);
} }
impl OTHistory { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl PCA { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    self.numberOfObservations = g.small() as i64;
    self.labels = (0..dim(self.dimension)).map(|_| g.string()).collect();
    self.centroid = (0..dim(self.dimension)).map(|_| g.real()).collect();
    fix(self);
} }
impl ParamCurve { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    { let mut x = Box::<Sound>::default(); x.fill(g); self.x = Some(x); }
    { let mut x = Box::<Sound>::default(); x.fill(g); self.y = Some(x); }
    fix(self);
} }
impl PhonationGrid { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    { let mut x = Box::<PitchTier>::default(); x.fill(g); self.pitch = Some(x); }
    { let mut x = Box::<RealTier>::default(); x.fill(g); self.flutter = Some(x); }
    { let mut x = Box::<IntensityTier>::default(); x.fill(g); self.voicingAmplitude = Some(x); }
    { let mut x = Box::<RealTier>::default(); x.fill(g); self.doublePulsing = Some(x); }
    { let mut x = Box::<RealTier>::default(); x.fill(g); self.openPhase = Some(x); }
    { let mut x = Box::<RealTier>::default(); x.fill(g); self.collisionPhase = Some(x); }
    { let mut x = Box::<RealTier>::default(); x.fill(g); self.power1 = Some(x); }
    { let mut x = Box::<RealTier>::default(); x.fill(g); self.power2 = Some(x); }
    { let mut x = Box::<IntensityTier>::default(); x.fill(g); self.spectralTilt = Some(x); }
    { let mut x = Box::<IntensityTier>::default(); x.fill(g); self.aspirationAmplitude = Some(x); }
    { let mut x = Box::<IntensityTier>::default(); x.fill(g); self.breathinessAmplitude = Some(x); }
    fix(self);
} }
impl PhonationTier { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    for _ in 0..2 { let mut x = PhonationPoint::default(); x.fill(g); self.points.at.push(x); } self.points.at.sort_by(|a, b| a.number.total_cmp(&b.number));
    fix(self);
} }
impl PointProcess { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    self.nt = g.small() as i64;
    self.t = (0..dim(self.nt)).map(|_| g.real()).collect();
    fix(self);
} }
impl PolygonBag { pub fn fill(&mut self, g: &mut Azar) {
    if self.items.is_empty() { for _ in 0..2 { let mut x = Box::<Polygon>::default(); x.fill(g); self.items.push(x); } }
    fix(self);
} }
impl Procrustes { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    self.s = g.real();
    fix(self);
} }
impl Proximity { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl RBMLayer { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    self.inputsAreBinary = g.flip();
    self.weights = Mat::zero(dim(self.numberOfInputNodes), dim(self.numberOfOutputNodes)); for x in &mut self.weights.cells { *x = g.real(); }
    self.inputBiases = (0..dim(self.numberOfInputNodes)).map(|_| g.real()).collect();
    self.outputBiases = (0..dim(self.numberOfOutputNodes)).map(|_| g.real()).collect();
    self.inputReconstruction = (0..dim(self.numberOfInputNodes)).map(|_| g.real()).collect();
    self.outputReconstruction = (0..dim(self.numberOfOutputNodes)).map(|_| g.real()).collect();
    fix(self);
} }
impl RealTier { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    for _ in 0..2 { let mut x = RealPoint::default(); x.fill(g); self.points.at.push(x); } self.points.at.sort_by(|a, b| a.number.total_cmp(&b.number));
    fix(self);
} }
impl SSCP { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    self.numberOfObservations = g.real();
    self.centroid = (0..dim(self.numberOfColumns)).map(|_| g.real()).collect();
    fix(self);
} }
impl Salience { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl Sampled { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    self.nx = 3;
    self.dx = 1.0;
    self.x1 = 0.5;
    fix(self);
} }
impl ScalarProduct { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl StringsIndex { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl TIMITCorpus { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl TextGrid { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    { let mut x = Box::<FunctionList>::default(); x.fill(g); self.tiers = Some(x); }
    fix(self);
} }
impl TextGridNavigator { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    for _ in 0..2 { let mut x = TextGridTierNavigator::default(); x.fill(g); self.tierNavigators.at.push(x); }
    fix(self);
} }
impl TextGridTierNavigator { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    self.tierNumber = g.small() as i64;
    { let mut x = Function::default(); x.fill(g); self.tier = Some(std::rc::Rc::new(x)); }
    { let mut x = Box::<NavigationContext>::default(); x.fill(g); self.navigationContext = Some(x); }
    self.beforeRange.fill(g);
    self.afterRange.fill(g);
    self.currentTopicIndex = g.small() as i64;
    self.matchDomain = kMatchDomain(g.between(kMatchDomain::MIN.0, kMatchDomain::MAX.0));
    self.matchDomainAlignment = kMatchDomainAlignment(g.between(kMatchDomainAlignment::MIN.0, kMatchDomainAlignment::MAX.0));
    fix(self);
} }
impl TextInterval { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    self.text = g.string();
    fix(self);
} }
impl TextTier { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    for _ in 0..2 { let mut x = TextPoint::default(); x.fill(g); self.points.at.push(x); } self.points.at.sort_by(|a, b| a.number.total_cmp(&b.number));
    fix(self);
} }
impl VocalTractGrid { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    { let mut x = Box::<FormantGrid>::default(); x.fill(g); self.oral_formants = Some(x); }
    { let mut x = Box::<FormantGrid>::default(); x.fill(g); self.nasal_formants = Some(x); }
    { let mut x = Box::<FormantGrid>::default(); x.fill(g); self.nasal_antiformants = Some(x); }
    for _ in 0..2 { let mut x = IntensityTier::default(); x.fill(g); self.oral_formants_amplitudes.at.push(x); }
    for _ in 0..2 { let mut x = IntensityTier::default(); x.fill(g); self.nasal_formants_amplitudes.at.push(x); }
    fix(self);
} }
impl VocalTractTier { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    for _ in 0..2 { let mut x = VocalTractPoint::default(); x.fill(g); self.d_vocalTracts.at.push(x); } self.d_vocalTracts.at.sort_by(|a, b| a.number.total_cmp(&b.number));
    fix(self);
} }
impl Weight { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl AmplitudeTier { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl CC { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    self.fmin = g.real();
    self.fmax = g.real();
    self.maximumNumberOfCoefficients = g.small() as i64;
    self.frame = (0..dim(self.nx)).map(|_| { let mut x = CC_Frame::default(); x.fill(g); x }).collect();
    fix(self);
} }
impl Cepstrumc { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    self.samplingFrequency = g.real();
    self.maxnCoefficients = g.small() as i32;
    self.frame = (0..dim(self.nx)).map(|_| { let mut x = Cepstrumc_Frame::default(); x.fill(g); x }).collect();
    fix(self);
} }
impl ChebyshevSeries { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl ConfigurationList { pub fn fill(&mut self, g: &mut Azar) {
    if self.items.is_empty() { for _ in 0..2 { let mut x = Box::<Configuration>::default(); x.fill(g); self.items.push(x); } }
    fix(self);
} }
impl ConfusionList { pub fn fill(&mut self, g: &mut Azar) {
    if self.items.is_empty() { for _ in 0..2 { let mut x = Box::<Confusion>::default(); x.fill(g); self.items.push(x); } }
    fix(self);
} }
impl Correlation { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl Covariance { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl CovarianceList { pub fn fill(&mut self, g: &mut Azar) {
    if self.items.is_empty() { for _ in 0..2 { let mut x = Box::<Covariance>::default(); x.fill(g); self.items.push(x); } }
    fix(self);
} }
impl CrossCorrelationTable { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl CrossCorrelationTableList { pub fn fill(&mut self, g: &mut Azar) {
    if self.items.is_empty() { for _ in 0..2 { let mut x = Box::<CrossCorrelationTable>::default(); x.fill(g); self.items.push(x); } }
    fix(self);
} }
impl DaataList { pub fn fill(&mut self, g: &mut Azar) {
    fix(self);
} }
impl Dissimilarity { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl DissimilarityList { pub fn fill(&mut self, g: &mut Azar) {
    if self.items.is_empty() { for _ in 0..2 { let mut x = Box::<Dissimilarity>::default(); x.fill(g); self.items.push(x); } }
    fix(self);
} }
impl Distance { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl DistanceList { pub fn fill(&mut self, g: &mut Azar) {
    if self.items.is_empty() { for _ in 0..2 { let mut x = Box::<Distance>::default(); x.fill(g); self.items.push(x); } }
    fix(self);
} }
impl DurationTier { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl EMA { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    self.numberOfSensors = g.small() as i64;
    self.sensorNames = (0..dim(self.numberOfSensors)).map(|_| g.string()).collect();
    self.emaFrames = (0..dim(self.nx)).map(|_| { let mut x = EMA_Frame::default(); x.fill(g); x }).collect();
    fix(self);
} }
impl EMArawData { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    self.numberOfSensors = g.small() as i64;
    self.numberOfTransmitters = g.small() as i64;
    self.emaRawDataFrames = (0..dim(self.nx)).map(|_| { let mut x = EMArawData_Frame::default(); x.fill(g); x }).collect();
    self.sensorCalibrations = Mat::zero(dim(self.numberOfSensors), dim(self.numberOfTransmitters)); for x in &mut self.sensorCalibrations.cells { *x = g.real(); }
    fix(self);
} }
impl ERPPoint { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    { let mut x = Box::<Sound>::default(); x.fill(g); self.erp = Some(x); }
    fix(self);
} }
impl ExcitationList { pub fn fill(&mut self, g: &mut Azar) {
    if self.items.is_empty() { for _ in 0..2 { let mut x = Box::<Excitation>::default(); x.fill(g); self.items.push(x); } }
    fix(self);
} }
impl ExperimentMFCList { pub fn fill(&mut self, g: &mut Azar) {
    if self.items.is_empty() { for _ in 0..2 { let mut x = Box::<ExperimentMFC>::default(); x.fill(g); self.items.push(x); } }
    fix(self);
} }
impl Formant { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    self.maxnFormants = g.small() as i16;
    self.frames = (0..dim(self.nx)).map(|_| { let mut x = Formant_Frame::default(); x.fill(g); x }).collect();
    fix(self);
} }
impl FormantPath { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    for _ in 0..2 { let mut x = Formant::default(); x.fill(g); self.formantCandidates.at.push(x); }
    self.ceilings = (0..self.formantCandidates.at.len()).map(|_| g.real()).collect();
    { let mut x = Box::<TextGrid>::default(); x.fill(g); self.path = Some(x); }
    fix(self);
} }
impl FormantPoint { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    self.numberOfFormants = g.small() as i64;
    self.formant = (0..dim(self.numberOfFormants)).map(|_| g.real()).collect();
    self.bandwidth = (0..dim(self.numberOfFormants)).map(|_| g.real()).collect();
    fix(self);
} }
impl FunctionList { pub fn fill(&mut self, g: &mut Azar) {
    if self.items.is_empty() { for _ in 0..2 { let mut x = Box::<Function>::default(); x.fill(g); self.items.push(x); } }
    fix(self);
} }
impl H1minusH2Tier { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl HMMObservationList { pub fn fill(&mut self, g: &mut Azar) {
    if self.items.is_empty() { for _ in 0..2 { let mut x = Box::<HMMObservation>::default(); x.fill(g); self.items.push(x); } }
    fix(self);
} }
impl HMMStateList { pub fn fill(&mut self, g: &mut Azar) {
    if self.items.is_empty() { for _ in 0..2 { let mut x = Box::<HMMState>::default(); x.fill(g); self.items.push(x); } }
    fix(self);
} }
impl Image { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    self.ymin = 0.0;
    self.ymax = 4.0;
    self.ny = 2;
    self.dy = 1.0;
    self.y1 = 0.5;
    self.z = Mat::zero(dim(self.ny), dim(self.nx)); for x in &mut self.z.cells { *x = g.small() as u8; }
    fix(self);
} }
impl IntensityTier { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl LPC { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    self.samplingPeriod = g.real();
    self.maxnCoefficients = g.small() as i32;
    self.d_frames = (0..dim(self.nx)).map(|_| { let mut x = LPC_Frame::default(); x.fill(g); x }).collect();
    fix(self);
} }
impl Label { pub fn fill(&mut self, g: &mut Azar) {
    if self.items.is_empty() { for _ in 0..2 { let mut x = Box::<Tier>::default(); x.fill(g); self.items.push(x); } }
    fix(self);
} }
impl LayerList { pub fn fill(&mut self, g: &mut Azar) {
    if self.items.is_empty() { for _ in 0..2 { let mut x = Box::<Layer>::default(); x.fill(g); self.items.push(x); } }
    fix(self);
} }
impl LegendreSeries { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl LineSpectralFrequencies { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    self.maximumFrequency = g.real();
    self.maximumNumberOfFrequencies = g.small() as i64;
    self.d_frames = (0..dim(self.nx)).map(|_| { let mut x = LineSpectralFrequencies_Frame::default(); x.fill(g); x }).collect();
    fix(self);
} }
impl MDSVecList { pub fn fill(&mut self, g: &mut Azar) {
    if self.items.is_empty() { for _ in 0..2 { let mut x = Box::<MDSVec>::default(); x.fill(g); self.items.push(x); } }
    fix(self);
} }
impl Movie { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    { let mut x = Box::<Sound>::default(); x.fill(g); self.d_sound = Some(x); }
    self.d_folderName = g.string();
    { let mut x = Box::<Strings>::default(); x.fill(g); self.d_fileNames = Some(x); }
    fix(self);
} }
impl MultiSampledSpectrogram { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    self.tmin = g.real();
    self.tmax = g.real();
    self.frequencyResolutionInBins = g.real();
    self.numberOfSpectralValues = g.small() as i64;
    self.frequencyAmplifications = (0..dim(self.numberOfSpectralValues)).map(|_| g.real()).collect();
    for _ in 0..2 { let mut x = FrequencyBin::default(); x.fill(g); self.frequencyBins.at.push(x); }
    { let mut x = Box::<FrequencyBin>::default(); x.fill(g); self.zeroBin = Some(x); }
    { let mut x = Box::<FrequencyBin>::default(); x.fill(g); self.nyquistBin = Some(x); }
    fix(self);
} }
impl OptimalCeilingTier { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl PhonationPoint { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    self.period = g.real();
    self.openPhase = g.real();
    self.collisionPhase = g.real();
    self.te = g.real();
    self.power1 = g.real();
    self.power2 = g.real();
    self.pulseScale = g.real();
    fix(self);
} }
impl Pitch { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    self.ceiling = g.real();
    self.maxnCandidates = g.small() as i16;
    self.frames = (0..dim(self.nx)).map(|_| { let mut x = Pitch_Frame::default(); x.fill(g); x }).collect();
    fix(self);
} }
impl PitchTier { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl Polynomial { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl ProximityList { pub fn fill(&mut self, g: &mut Azar) {
    if self.items.is_empty() { for _ in 0..2 { let mut x = Box::<Proximity>::default(); x.fill(g); self.items.push(x); } }
    fix(self);
} }
impl RealPoint { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    self.value = g.real();
    fix(self);
} }
impl SSCPList { pub fn fill(&mut self, g: &mut Azar) {
    if self.items.is_empty() { for _ in 0..2 { let mut x = Box::<SSCP>::default(); x.fill(g); self.items.push(x); } }
    fix(self);
} }
impl SampledXY { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    self.ymin = 0.0;
    self.ymax = 4.0;
    self.ny = 2;
    self.dy = 1.0;
    self.y1 = 0.5;
    fix(self);
} }
impl ScalarProductList { pub fn fill(&mut self, g: &mut Azar) {
    if self.items.is_empty() { for _ in 0..2 { let mut x = Box::<ScalarProduct>::default(); x.fill(g); self.items.push(x); } }
    fix(self);
} }
impl Similarity { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl SoundAndLongSoundList { pub fn fill(&mut self, g: &mut Azar) {
    if self.items.is_empty() { for _ in 0..2 { let mut x = Box::<SampledXY>::default(); x.fill(g); self.items.push(x); } }
    fix(self);
} }
impl SoundList { pub fn fill(&mut self, g: &mut Azar) {
    if self.items.is_empty() { for _ in 0..2 { let mut x = Box::<Sound>::default(); x.fill(g); self.items.push(x); } }
    fix(self);
} }
impl SoundSet { pub fn fill(&mut self, g: &mut Azar) {
    if self.items.is_empty() { for _ in 0..2 { let mut x = Box::<Sound>::default(); x.fill(g); self.items.push(x); } }
    fix(self);
} }
impl SpectrogramList { pub fn fill(&mut self, g: &mut Azar) {
    if self.items.is_empty() { for _ in 0..2 { let mut x = Box::<Spectrogram>::default(); x.fill(g); self.items.push(x); } }
    fix(self);
} }
impl SpectrumTier { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl Spline { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    self.degree = g.small() as i64;
    self.numberOfKnots = g.small() as i64;
    self.knots = (0..dim(self.numberOfKnots)).map(|_| g.real()).collect();
    fix(self);
} }
impl StoredDataList { pub fn fill(&mut self, g: &mut Azar) {
    fix(self);
} }
impl StringList { pub fn fill(&mut self, g: &mut Azar) {
    if self.items.is_empty() { for _ in 0..2 { let mut x = Box::<SimpleString>::default(); x.fill(g); self.items.push(x); } }
    fix(self);
} }
impl TableOfRealList { pub fn fill(&mut self, g: &mut Azar) {
    if self.items.is_empty() { for _ in 0..2 { let mut x = Box::<TableOfReal>::default(); x.fill(g); self.items.push(x); } }
    fix(self);
} }
impl TextPoint { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    self.mark = g.string();
    fix(self);
} }
impl Tier { pub fn fill(&mut self, g: &mut Azar) {
    if self.items.is_empty() { for _ in 0..2 { let mut x = Box::<Autosegment>::default(); x.fill(g); self.items.push(x); } }
    fix(self);
} }
impl Tube { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    self.maxNumberOfSegments = g.small() as i16;
    self.frame = (0..dim(self.nx)).map(|_| { let mut x = Tube_Frame::default(); x.fill(g); x }).collect();
    fix(self);
} }
impl VocalTractPoint { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    { let mut x = Box::<VocalTract>::default(); x.fill(g); self.d_vocalTract = Some(x); }
    fix(self);
} }
impl Area { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl Categories { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    if self.items.is_empty() { for _ in 0..2 { let mut x = Box::<SimpleString>::default(); x.fill(g); self.items.push(x); } }
    fix(self);
} }
impl ConstantQLog2FSpectrogram { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl GaborSpectrogram { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl ISpline { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl LFCC { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl MFCC { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl MSpline { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl Matrix { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    self.z = Mat::zero(dim(self.ny), dim(self.nx)); for x in &mut self.z.cells { *x = g.real(); }
    fix(self);
} }
impl Photo { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    { let mut x = Box::<Matrix>::default(); x.fill(g); self.d_red = Some(x); }
    { let mut x = Box::<Matrix>::default(); x.fill(g); self.d_green = Some(x); }
    { let mut x = Box::<Matrix>::default(); x.fill(g); self.d_blue = Some(x); }
    { let mut x = Box::<Matrix>::default(); x.fill(g); self.d_transparency = Some(x); }
    fix(self);
} }
impl RC { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl SPINET { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    self.gamma = g.small() as i64;
    self.excitationErbProportion = g.real();
    self.inhibitionErbProportion = g.real();
    self.y = Mat::zero(dim(self.ny), dim(self.nx)); for x in &mut self.y.cells { *x = g.real(); }
    self.s = Mat::zero(dim(self.ny), dim(self.nx)); for x in &mut self.s.cells { *x = g.real(); }
    fix(self);
} }
impl ActivationList { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl BandFilterSpectrogram { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl Cepstrogram { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl Cepstrum { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl Cochleagram { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl ComplexSpectrogram { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    self.phase = Mat::zero(dim(self.ny), dim(self.nx)); for x in &mut self.phase.cells { *x = g.real(); }
    fix(self);
} }
impl DTW { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    self.weightedDistance = g.real();
    self.pathLength = g.small() as i64;
    self.path = (0..dim(self.pathLength)).map(|_| { let mut x = DTW_Path::default(); x.fill(g); x }).collect();
    fix(self);
} }
impl FileInMemorySet { pub fn fill(&mut self, g: &mut Azar) {
    if self.items.is_empty() { for _ in 0..2 { let mut x = Box::<FileInMemory>::default(); x.fill(g); self.items.push(x); } }
    fix(self);
} }
impl FilterBank { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl NotebookSet { pub fn fill(&mut self, g: &mut Azar) {
    fix(self);
} }
impl PatternList { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl PowerCepstrogram { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl ScriptSet { pub fn fill(&mut self, g: &mut Azar) {
    fix(self);
} }
impl Spectrogram { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl Spectrum { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl StringSet { pub fn fill(&mut self, g: &mut Azar) {
    if self.items.is_empty() { for _ in 0..2 { let mut x = Box::<SimpleString>::default(); x.fill(g); self.items.push(x); } }
    fix(self);
} }
impl Vector { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl BarkFilter { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl BarkSpectrogram { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl CPP { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl Excitation { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl FormantFilter { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl Harmonicity { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl Intensity { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl Ltas { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl MelFilter { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl MelSpectrogram { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl PowerCepstrum { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl Sound { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl VocalTract { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl AnalyticSound { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl ERP { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    self.channelNames = (0..dim(self.ny)).map(|_| g.string()).collect();
    fix(self);
} }
impl Electroglottogram { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
impl FrequencyBin { pub fn fill(&mut self, g: &mut Azar) {
    self.base.fill(g);
    fix(self);
} }
pub fn sample(class: &str, g: &mut Azar) -> Option<Box<dyn Data>> { Some(match class {
    "ActivationList" => { let mut x = Box::<ActivationList>::default(); x.fill(g); x }
    "AffineTransform" => { let mut x = Box::<AffineTransform>::default(); x.fill(g); x }
    "AmplitudeTier" => { let mut x = Box::<AmplitudeTier>::default(); x.fill(g); x }
    "AnalyticSound" => { let mut x = Box::<AnalyticSound>::default(); x.fill(g); x }
    "Art" => { let mut x = Box::<Art>::default(); x.fill(g); x }
    "Artword" => { let mut x = Box::<Artword>::default(); x.fill(g); x }
    "Autosegment" => { let mut x = Box::<Autosegment>::default(); x.fill(g); x }
    "BarkFilter" => { let mut x = Box::<BarkFilter>::default(); x.fill(g); x }
    "BarkSpectrogram" => { let mut x = Box::<BarkSpectrogram>::default(); x.fill(g); x }
    "CCA" => { let mut x = Box::<CCA>::default(); x.fill(g); x }
    "CGNCorpus" => { let mut x = Box::<CGNCorpus>::default(); x.fill(g); x }
    "CPP" => { let mut x = Box::<CPP>::default(); x.fill(g); x }
    "Categories" => { let mut x = Box::<Categories>::default(); x.fill(g); x }
    "Cepstrogram" => { let mut x = Box::<Cepstrogram>::default(); x.fill(g); x }
    "Cepstrum" => { let mut x = Box::<Cepstrum>::default(); x.fill(g); x }
    "Cepstrumc" => { let mut x = Box::<Cepstrumc>::default(); x.fill(g); x }
    "ChebyshevSeries" => { let mut x = Box::<ChebyshevSeries>::default(); x.fill(g); x }
    "ClassificationTable" => { let mut x = Box::<ClassificationTable>::default(); x.fill(g); x }
    "Cochleagram" => { let mut x = Box::<Cochleagram>::default(); x.fill(g); x }
    "ComplexSpectrogram" => { let mut x = Box::<ComplexSpectrogram>::default(); x.fill(g); x }
    "Configuration" => { let mut x = Box::<Configuration>::default(); x.fill(g); x }
    "Confusion" => { let mut x = Box::<Confusion>::default(); x.fill(g); x }
    "ConstantQLog2FSpectrogram" => { let mut x = Box::<ConstantQLog2FSpectrogram>::default(); x.fill(g); x }
    "ContingencyTable" => { let mut x = Box::<ContingencyTable>::default(); x.fill(g); x }
    "Corpus" => { let mut x = Box::<Corpus>::default(); x.fill(g); x }
    "Correlation" => { let mut x = Box::<Correlation>::default(); x.fill(g); x }
    "Covariance" => { let mut x = Box::<Covariance>::default(); x.fill(g); x }
    "CrossCorrelationTable" => { let mut x = Box::<CrossCorrelationTable>::default(); x.fill(g); x }
    "CrossCorrelationTableList" => { let mut x = Box::<CrossCorrelationTableList>::default(); x.fill(g); x }
    "CubeGrid" => { let mut x = Box::<CubeGrid>::default(); x.fill(g); x }
    "DTW" => { let mut x = Box::<DTW>::default(); x.fill(g); x }
    "DataModeler" => { let mut x = Box::<DataModeler>::default(); x.fill(g); x }
    "Diagonalizer" => { let mut x = Box::<Diagonalizer>::default(); x.fill(g); x }
    "Discriminant" => { let mut x = Box::<Discriminant>::default(); x.fill(g); x }
    "Dissimilarity" => { let mut x = Box::<Dissimilarity>::default(); x.fill(g); x }
    "Distance" => { let mut x = Box::<Distance>::default(); x.fill(g); x }
    "Distributions" => { let mut x = Box::<Distributions>::default(); x.fill(g); x }
    "DurationTier" => { let mut x = Box::<DurationTier>::default(); x.fill(g); x }
    "EEG" => { let mut x = Box::<EEG>::default(); x.fill(g); x }
    "EMA" => { let mut x = Box::<EMA>::default(); x.fill(g); x }
    "EMArawData" => { let mut x = Box::<EMArawData>::default(); x.fill(g); x }
    "ERP" => { let mut x = Box::<ERP>::default(); x.fill(g); x }
    "ERPTier" => { let mut x = Box::<ERPTier>::default(); x.fill(g); x }
    "EditCostsTable" => { let mut x = Box::<EditCostsTable>::default(); x.fill(g); x }
    "EditDistanceTable" => { let mut x = Box::<EditDistanceTable>::default(); x.fill(g); x }
    "Eigen" => { let mut x = Box::<Eigen>::default(); x.fill(g); x }
    "Electroglottogram" => { let mut x = Box::<Electroglottogram>::default(); x.fill(g); x }
    "Excitation" => { let mut x = Box::<Excitation>::default(); x.fill(g); x }
    "ExcitationList" => { let mut x = Box::<ExcitationList>::default(); x.fill(g); x }
    "ExperimentMFC" => { let mut x = Box::<ExperimentMFC>::default(); x.fill(g); x }
    "FFNet" => { let mut x = Box::<FFNet>::default(); x.fill(g); x }
    "FileInMemory" => { let mut x = Box::<FileInMemory>::default(); x.fill(g); x }
    "FileInMemorySet" => { let mut x = Box::<FileInMemorySet>::default(); x.fill(g); x }
    "Formant" => { let mut x = Box::<Formant>::default(); x.fill(g); x }
    "FormantFilter" => { let mut x = Box::<FormantFilter>::default(); x.fill(g); x }
    "FormantGrid" => { let mut x = Box::<FormantGrid>::default(); x.fill(g); x }
    "FormantModeler" => { let mut x = Box::<FormantModeler>::default(); x.fill(g); x }
    "FormantPath" => { let mut x = Box::<FormantPath>::default(); x.fill(g); x }
    "FormantPoint" => { let mut x = Box::<FormantPoint>::default(); x.fill(g); x }
    "FormantTier" => { let mut x = Box::<FormantTier>::default(); x.fill(g); x }
    "FrequencyBin" => { let mut x = Box::<FrequencyBin>::default(); x.fill(g); x }
    "FullyConnectedLayer" => { let mut x = Box::<FullyConnectedLayer>::default(); x.fill(g); x }
    "GaborSpectrogram" => { let mut x = Box::<GaborSpectrogram>::default(); x.fill(g); x }
    "GaussianMixture" => { let mut x = Box::<GaussianMixture>::default(); x.fill(g); x }
    "H1minusH2Tier" => { let mut x = Box::<H1minusH2Tier>::default(); x.fill(g); x }
    "HMM" => { let mut x = Box::<HMM>::default(); x.fill(g); x }
    "HMMObservation" => { let mut x = Box::<HMMObservation>::default(); x.fill(g); x }
    "HMMObservationSequence" => { let mut x = Box::<HMMObservationSequence>::default(); x.fill(g); x }
    "HMMState" => { let mut x = Box::<HMMState>::default(); x.fill(g); x }
    "HMMStateSequence" => { let mut x = Box::<HMMStateSequence>::default(); x.fill(g); x }
    "Harmonicity" => { let mut x = Box::<Harmonicity>::default(); x.fill(g); x }
    "ISpline" => { let mut x = Box::<ISpline>::default(); x.fill(g); x }
    "Index" => { let mut x = Box::<Index>::default(); x.fill(g); x }
    "Intensity" => { let mut x = Box::<Intensity>::default(); x.fill(g); x }
    "IntensityTier" => { let mut x = Box::<IntensityTier>::default(); x.fill(g); x }
    "IntervalTier" => { let mut x = Box::<IntervalTier>::default(); x.fill(g); x }
    "KlattGrid" => { let mut x = Box::<KlattGrid>::default(); x.fill(g); x }
    "KlattTable" => { let mut x = Box::<KlattTable>::default(); x.fill(g); x }
    "LFCC" => { let mut x = Box::<LFCC>::default(); x.fill(g); x }
    "LPC" => { let mut x = Box::<LPC>::default(); x.fill(g); x }
    "Label" => { let mut x = Box::<Label>::default(); x.fill(g); x }
    "LegendreSeries" => { let mut x = Box::<LegendreSeries>::default(); x.fill(g); x }
    "LineSpectralFrequencies" => { let mut x = Box::<LineSpectralFrequencies>::default(); x.fill(g); x }
    "LinearRegression" => { let mut x = Box::<LinearRegression>::default(); x.fill(g); x }
    "LogisticRegression" => { let mut x = Box::<LogisticRegression>::default(); x.fill(g); x }
    "Ltas" => { let mut x = Box::<Ltas>::default(); x.fill(g); x }
    "MDSVec" => { let mut x = Box::<MDSVec>::default(); x.fill(g); x }
    "MFCC" => { let mut x = Box::<MFCC>::default(); x.fill(g); x }
    "MSpline" => { let mut x = Box::<MSpline>::default(); x.fill(g); x }
    "Manipulation" => { let mut x = Box::<Manipulation>::default(); x.fill(g); x }
    "Matrix" => { let mut x = Box::<Matrix>::default(); x.fill(g); x }
    "MelFilter" => { let mut x = Box::<MelFilter>::default(); x.fill(g); x }
    "MelSpectrogram" => { let mut x = Box::<MelSpectrogram>::default(); x.fill(g); x }
    "MixingMatrix" => { let mut x = Box::<MixingMatrix>::default(); x.fill(g); x }
    "Movie" => { let mut x = Box::<Movie>::default(); x.fill(g); x }
    "MultiSampledSpectrogram" => { let mut x = Box::<MultiSampledSpectrogram>::default(); x.fill(g); x }
    "NMF" => { let mut x = Box::<NMF>::default(); x.fill(g); x }
    "NavigationContext" => { let mut x = Box::<NavigationContext>::default(); x.fill(g); x }
    "Net" => { let mut x = Box::<Net>::default(); x.fill(g); x }
    "Network" => { let mut x = Box::<Network>::default(); x.fill(g); x }
    "NoulliGrid" => { let mut x = Box::<NoulliGrid>::default(); x.fill(g); x }
    "NoulliTier" => { let mut x = Box::<NoulliTier>::default(); x.fill(g); x }
    "OTGrammar" => { let mut x = Box::<OTGrammar>::default(); x.fill(g); x }
    "OTHistory" => { let mut x = Box::<OTHistory>::default(); x.fill(g); x }
    "OTMulti" => { let mut x = Box::<OTMulti>::default(); x.fill(g); x }
    "OptimalCeilingTier" => { let mut x = Box::<OptimalCeilingTier>::default(); x.fill(g); x }
    "PCA" => { let mut x = Box::<PCA>::default(); x.fill(g); x }
    "PairDistribution" => { let mut x = Box::<PairDistribution>::default(); x.fill(g); x }
    "ParamCurve" => { let mut x = Box::<ParamCurve>::default(); x.fill(g); x }
    "PatternList" => { let mut x = Box::<PatternList>::default(); x.fill(g); x }
    "Permutation" => { let mut x = Box::<Permutation>::default(); x.fill(g); x }
    "Photo" => { let mut x = Box::<Photo>::default(); x.fill(g); x }
    "Pitch" => { let mut x = Box::<Pitch>::default(); x.fill(g); x }
    "PitchTier" => { let mut x = Box::<PitchTier>::default(); x.fill(g); x }
    "PointProcess" => { let mut x = Box::<PointProcess>::default(); x.fill(g); x }
    "Polygon" => { let mut x = Box::<Polygon>::default(); x.fill(g); x }
    "Polynomial" => { let mut x = Box::<Polynomial>::default(); x.fill(g); x }
    "PowerCepstrogram" => { let mut x = Box::<PowerCepstrogram>::default(); x.fill(g); x }
    "PowerCepstrum" => { let mut x = Box::<PowerCepstrum>::default(); x.fill(g); x }
    "Procrustes" => { let mut x = Box::<Procrustes>::default(); x.fill(g); x }
    "RBMLayer" => { let mut x = Box::<RBMLayer>::default(); x.fill(g); x }
    "RealPoint" => { let mut x = Box::<RealPoint>::default(); x.fill(g); x }
    "RealTier" => { let mut x = Box::<RealTier>::default(); x.fill(g); x }
    "ResultsMFC" => { let mut x = Box::<ResultsMFC>::default(); x.fill(g); x }
    "Roots" => { let mut x = Box::<Roots>::default(); x.fill(g); x }
    "SPINET" => { let mut x = Box::<SPINET>::default(); x.fill(g); x }
    "SSCP" => { let mut x = Box::<SSCP>::default(); x.fill(g); x }
    "SVD" => { let mut x = Box::<SVD>::default(); x.fill(g); x }
    "Salience" => { let mut x = Box::<Salience>::default(); x.fill(g); x }
    "ScalarProduct" => { let mut x = Box::<ScalarProduct>::default(); x.fill(g); x }
    "Similarity" => { let mut x = Box::<Similarity>::default(); x.fill(g); x }
    "SimpleString" => { let mut x = Box::<SimpleString>::default(); x.fill(g); x }
    "Sound" => { let mut x = Box::<Sound>::default(); x.fill(g); x }
    "SoundList" => { let mut x = Box::<SoundList>::default(); x.fill(g); x }
    "SoundSet" => { let mut x = Box::<SoundSet>::default(); x.fill(g); x }
    "Speaker" => { let mut x = Box::<Speaker>::default(); x.fill(g); x }
    "Spectrogram" => { let mut x = Box::<Spectrogram>::default(); x.fill(g); x }
    "Spectrum" => { let mut x = Box::<Spectrum>::default(); x.fill(g); x }
    "SpectrumTier" => { let mut x = Box::<SpectrumTier>::default(); x.fill(g); x }
    "SpeechRecognizer" => { let mut x = Box::<SpeechRecognizer>::default(); x.fill(g); x }
    "SpeechSynthesizer" => { let mut x = Box::<SpeechSynthesizer>::default(); x.fill(g); x }
    "SpellingChecker" => { let mut x = Box::<SpellingChecker>::default(); x.fill(g); x }
    "StringSet" => { let mut x = Box::<StringSet>::default(); x.fill(g); x }
    "Strings" => { let mut x = Box::<Strings>::default(); x.fill(g); x }
    "StringsIndex" => { let mut x = Box::<StringsIndex>::default(); x.fill(g); x }
    "TIMITCorpus" => { let mut x = Box::<TIMITCorpus>::default(); x.fill(g); x }
    "Table" => { let mut x = Box::<Table>::default(); x.fill(g); x }
    "TableOfReal" => { let mut x = Box::<TableOfReal>::default(); x.fill(g); x }
    "TextGrid" => { let mut x = Box::<TextGrid>::default(); x.fill(g); x }
    "TextGridNavigator" => { let mut x = Box::<TextGridNavigator>::default(); x.fill(g); x }
    "TextGridTierNavigator" => { let mut x = Box::<TextGridTierNavigator>::default(); x.fill(g); x }
    "TextInterval" => { let mut x = Box::<TextInterval>::default(); x.fill(g); x }
    "TextPoint" => { let mut x = Box::<TextPoint>::default(); x.fill(g); x }
    "TextTier" => { let mut x = Box::<TextTier>::default(); x.fill(g); x }
    "Tier" => { let mut x = Box::<Tier>::default(); x.fill(g); x }
    "Transition" => { let mut x = Box::<Transition>::default(); x.fill(g); x }
    "VocalTract" => { let mut x = Box::<VocalTract>::default(); x.fill(g); x }
    "VocalTractTier" => { let mut x = Box::<VocalTractTier>::default(); x.fill(g); x }
    "Weight" => { let mut x = Box::<Weight>::default(); x.fill(g); x }
    "WordList" => { let mut x = Box::<WordList>::default(); x.fill(g); x }
    _ => return None
}) }
