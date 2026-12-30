// SPDX-License-Identifier: GPL-3.0-or-later
//! Generado por pruebas/ancestros.py a partir de praat-objetos. No editar.
#![allow(non_snake_case)]
use praat_objetos::{clases::*, thing::Data};
pub fn como_Function(x: &dyn Data) -> Option<&Function> {
    let x = x.as_any();
    if x.is::<Function>() { let y: &Function = x.downcast_ref::<Function>()?; return Some(y); }
    if x.is::<AnyTier>() { let y: &Function = x.downcast_ref::<AnyTier>()?; return Some(y); }
    if x.is::<Autosegment>() { let y: &Function = x.downcast_ref::<Autosegment>()?; return Some(y); }
    if x.is::<CouplingGrid>() { let y: &Function = x.downcast_ref::<CouplingGrid>()?; return Some(y); }
    if x.is::<CubeGrid>() { let y: &Function = x.downcast_ref::<CubeGrid>()?; return Some(y); }
    if x.is::<CubePoint>() { let y: &Function = x.downcast_ref::<CubePoint>()?; return Some(y); }
    if x.is::<CubeTier>() { let y: &Function = x.downcast_ref::<CubeTier>()?; return Some(y); }
    if x.is::<DataModeler>() { let y: &Function = x.downcast_ref::<DataModeler>()?; return Some(y); }
    if x.is::<EEG>() { let y: &Function = x.downcast_ref::<EEG>()?; return Some(y); }
    if x.is::<ERPTier>() { let y: &Function = x.downcast_ref::<ERPTier>()?; return Some(y); }
    if x.is::<FormantGrid>() { let y: &Function = x.downcast_ref::<FormantGrid>()?; return Some(y); }
    if x.is::<FormantModeler>() { let y: &Function = x.downcast_ref::<FormantModeler>()?; return Some(y); }
    if x.is::<FormantModelerList>() { let y: &Function = x.downcast_ref::<FormantModelerList>()?; return Some(y); }
    if x.is::<FormantTier>() { let y: &Function = x.downcast_ref::<FormantTier>()?; return Some(y); }
    if x.is::<FricationGrid>() { let y: &Function = x.downcast_ref::<FricationGrid>()?; return Some(y); }
    if x.is::<FujisakiCommand>() { let y: &Function = x.downcast_ref::<FujisakiCommand>()?; return Some(y); }
    if x.is::<FujisakiPitch>() { let y: &Function = x.downcast_ref::<FujisakiPitch>()?; return Some(y); }
    if x.is::<FunctionSeries>() { let y: &Function = x.downcast_ref::<FunctionSeries>()?; return Some(y); }
    if x.is::<IntervalTier>() { let y: &Function = x.downcast_ref::<IntervalTier>()?; return Some(y); }
    if x.is::<KlattGrid>() { let y: &Function = x.downcast_ref::<KlattGrid>()?; return Some(y); }
    if x.is::<Manipulation>() { let y: &Function = x.downcast_ref::<Manipulation>()?; return Some(y); }
    if x.is::<NoulliGrid>() { let y: &Function = x.downcast_ref::<NoulliGrid>()?; return Some(y); }
    if x.is::<NoulliPoint>() { let y: &Function = x.downcast_ref::<NoulliPoint>()?; return Some(y); }
    if x.is::<NoulliTier>() { let y: &Function = x.downcast_ref::<NoulliTier>()?; return Some(y); }
    if x.is::<ParamCurve>() { let y: &Function = x.downcast_ref::<ParamCurve>()?; return Some(y); }
    if x.is::<PhonationGrid>() { let y: &Function = x.downcast_ref::<PhonationGrid>()?; return Some(y); }
    if x.is::<PhonationTier>() { let y: &Function = x.downcast_ref::<PhonationTier>()?; return Some(y); }
    if x.is::<PointProcess>() { let y: &Function = x.downcast_ref::<PointProcess>()?; return Some(y); }
    if x.is::<RealTier>() { let y: &Function = x.downcast_ref::<RealTier>()?; return Some(y); }
    if x.is::<Sampled>() { let y: &Function = x.downcast_ref::<Sampled>()?; return Some(y); }
    if x.is::<TextGrid>() { let y: &Function = x.downcast_ref::<TextGrid>()?; return Some(y); }
    if x.is::<TextGridNavigator>() { let y: &Function = x.downcast_ref::<TextGridNavigator>()?; return Some(y); }
    if x.is::<TextGridTierNavigator>() { let y: &Function = x.downcast_ref::<TextGridTierNavigator>()?; return Some(y); }
    if x.is::<TextInterval>() { let y: &Function = x.downcast_ref::<TextInterval>()?; return Some(y); }
    if x.is::<TextTier>() { let y: &Function = x.downcast_ref::<TextTier>()?; return Some(y); }
    if x.is::<VocalTractGrid>() { let y: &Function = x.downcast_ref::<VocalTractGrid>()?; return Some(y); }
    if x.is::<VocalTractTier>() { let y: &Function = x.downcast_ref::<VocalTractTier>()?; return Some(y); }
    if x.is::<AmplitudeTier>() { let y: &Function = x.downcast_ref::<AmplitudeTier>()?; return Some(y); }
    if x.is::<CC>() { let y: &Function = x.downcast_ref::<CC>()?; return Some(y); }
    if x.is::<Cepstrumc>() { let y: &Function = x.downcast_ref::<Cepstrumc>()?; return Some(y); }
    if x.is::<ChebyshevSeries>() { let y: &Function = x.downcast_ref::<ChebyshevSeries>()?; return Some(y); }
    if x.is::<DurationTier>() { let y: &Function = x.downcast_ref::<DurationTier>()?; return Some(y); }
    if x.is::<EMA>() { let y: &Function = x.downcast_ref::<EMA>()?; return Some(y); }
    if x.is::<EMArawData>() { let y: &Function = x.downcast_ref::<EMArawData>()?; return Some(y); }
    if x.is::<Formant>() { let y: &Function = x.downcast_ref::<Formant>()?; return Some(y); }
    if x.is::<FormantPath>() { let y: &Function = x.downcast_ref::<FormantPath>()?; return Some(y); }
    if x.is::<H1minusH2Tier>() { let y: &Function = x.downcast_ref::<H1minusH2Tier>()?; return Some(y); }
    if x.is::<Image>() { let y: &Function = x.downcast_ref::<Image>()?; return Some(y); }
    if x.is::<IntensityTier>() { let y: &Function = x.downcast_ref::<IntensityTier>()?; return Some(y); }
    if x.is::<LPC>() { let y: &Function = x.downcast_ref::<LPC>()?; return Some(y); }
    if x.is::<LegendreSeries>() { let y: &Function = x.downcast_ref::<LegendreSeries>()?; return Some(y); }
    if x.is::<LineSpectralFrequencies>() { let y: &Function = x.downcast_ref::<LineSpectralFrequencies>()?; return Some(y); }
    if x.is::<Movie>() { let y: &Function = x.downcast_ref::<Movie>()?; return Some(y); }
    if x.is::<MultiSampledSpectrogram>() { let y: &Function = x.downcast_ref::<MultiSampledSpectrogram>()?; return Some(y); }
    if x.is::<OptimalCeilingTier>() { let y: &Function = x.downcast_ref::<OptimalCeilingTier>()?; return Some(y); }
    if x.is::<Pitch>() { let y: &Function = x.downcast_ref::<Pitch>()?; return Some(y); }
    if x.is::<PitchTier>() { let y: &Function = x.downcast_ref::<PitchTier>()?; return Some(y); }
    if x.is::<Polynomial>() { let y: &Function = x.downcast_ref::<Polynomial>()?; return Some(y); }
    if x.is::<SampledXY>() { let y: &Function = x.downcast_ref::<SampledXY>()?; return Some(y); }
    if x.is::<SpectrumTier>() { let y: &Function = x.downcast_ref::<SpectrumTier>()?; return Some(y); }
    if x.is::<Spline>() { let y: &Function = x.downcast_ref::<Spline>()?; return Some(y); }
    if x.is::<Tube>() { let y: &Function = x.downcast_ref::<Tube>()?; return Some(y); }
    if x.is::<Area>() { let y: &Function = x.downcast_ref::<Area>()?; return Some(y); }
    if x.is::<ConstantQLog2FSpectrogram>() { let y: &Function = x.downcast_ref::<ConstantQLog2FSpectrogram>()?; return Some(y); }
    if x.is::<GaborSpectrogram>() { let y: &Function = x.downcast_ref::<GaborSpectrogram>()?; return Some(y); }
    if x.is::<ISpline>() { let y: &Function = x.downcast_ref::<ISpline>()?; return Some(y); }
    if x.is::<LFCC>() { let y: &Function = x.downcast_ref::<LFCC>()?; return Some(y); }
    if x.is::<MFCC>() { let y: &Function = x.downcast_ref::<MFCC>()?; return Some(y); }
    if x.is::<MSpline>() { let y: &Function = x.downcast_ref::<MSpline>()?; return Some(y); }
    if x.is::<Matrix>() { let y: &Function = x.downcast_ref::<Matrix>()?; return Some(y); }
    if x.is::<Photo>() { let y: &Function = x.downcast_ref::<Photo>()?; return Some(y); }
    if x.is::<RC>() { let y: &Function = x.downcast_ref::<RC>()?; return Some(y); }
    if x.is::<SPINET>() { let y: &Function = x.downcast_ref::<SPINET>()?; return Some(y); }
    if x.is::<ActivationList>() { let y: &Function = x.downcast_ref::<ActivationList>()?; return Some(y); }
    if x.is::<BandFilterSpectrogram>() { let y: &Function = x.downcast_ref::<BandFilterSpectrogram>()?; return Some(y); }
    if x.is::<Cepstrogram>() { let y: &Function = x.downcast_ref::<Cepstrogram>()?; return Some(y); }
    if x.is::<Cepstrum>() { let y: &Function = x.downcast_ref::<Cepstrum>()?; return Some(y); }
    if x.is::<Cochleagram>() { let y: &Function = x.downcast_ref::<Cochleagram>()?; return Some(y); }
    if x.is::<ComplexSpectrogram>() { let y: &Function = x.downcast_ref::<ComplexSpectrogram>()?; return Some(y); }
    if x.is::<DTW>() { let y: &Function = x.downcast_ref::<DTW>()?; return Some(y); }
    if x.is::<FilterBank>() { let y: &Function = x.downcast_ref::<FilterBank>()?; return Some(y); }
    if x.is::<PatternList>() { let y: &Function = x.downcast_ref::<PatternList>()?; return Some(y); }
    if x.is::<PowerCepstrogram>() { let y: &Function = x.downcast_ref::<PowerCepstrogram>()?; return Some(y); }
    if x.is::<Spectrogram>() { let y: &Function = x.downcast_ref::<Spectrogram>()?; return Some(y); }
    if x.is::<Spectrum>() { let y: &Function = x.downcast_ref::<Spectrum>()?; return Some(y); }
    if x.is::<Vector>() { let y: &Function = x.downcast_ref::<Vector>()?; return Some(y); }
    if x.is::<BarkFilter>() { let y: &Function = x.downcast_ref::<BarkFilter>()?; return Some(y); }
    if x.is::<BarkSpectrogram>() { let y: &Function = x.downcast_ref::<BarkSpectrogram>()?; return Some(y); }
    if x.is::<CPP>() { let y: &Function = x.downcast_ref::<CPP>()?; return Some(y); }
    if x.is::<Excitation>() { let y: &Function = x.downcast_ref::<Excitation>()?; return Some(y); }
    if x.is::<FormantFilter>() { let y: &Function = x.downcast_ref::<FormantFilter>()?; return Some(y); }
    if x.is::<Harmonicity>() { let y: &Function = x.downcast_ref::<Harmonicity>()?; return Some(y); }
    if x.is::<Intensity>() { let y: &Function = x.downcast_ref::<Intensity>()?; return Some(y); }
    if x.is::<Ltas>() { let y: &Function = x.downcast_ref::<Ltas>()?; return Some(y); }
    if x.is::<MelFilter>() { let y: &Function = x.downcast_ref::<MelFilter>()?; return Some(y); }
    if x.is::<MelSpectrogram>() { let y: &Function = x.downcast_ref::<MelSpectrogram>()?; return Some(y); }
    if x.is::<PowerCepstrum>() { let y: &Function = x.downcast_ref::<PowerCepstrum>()?; return Some(y); }
    if x.is::<Sound>() { let y: &Function = x.downcast_ref::<Sound>()?; return Some(y); }
    if x.is::<VocalTract>() { let y: &Function = x.downcast_ref::<VocalTract>()?; return Some(y); }
    if x.is::<AnalyticSound>() { let y: &Function = x.downcast_ref::<AnalyticSound>()?; return Some(y); }
    if x.is::<ERP>() { let y: &Function = x.downcast_ref::<ERP>()?; return Some(y); }
    if x.is::<Electroglottogram>() { let y: &Function = x.downcast_ref::<Electroglottogram>()?; return Some(y); }
    if x.is::<FrequencyBin>() { let y: &Function = x.downcast_ref::<FrequencyBin>()?; return Some(y); }
    None
}
pub fn como_Sampled(x: &dyn Data) -> Option<&Sampled> {
    let x = x.as_any();
    if x.is::<Sampled>() { let y: &Sampled = x.downcast_ref::<Sampled>()?; return Some(y); }
    if x.is::<CC>() { let y: &Sampled = x.downcast_ref::<CC>()?; return Some(y); }
    if x.is::<Cepstrumc>() { let y: &Sampled = x.downcast_ref::<Cepstrumc>()?; return Some(y); }
    if x.is::<EMA>() { let y: &Sampled = x.downcast_ref::<EMA>()?; return Some(y); }
    if x.is::<EMArawData>() { let y: &Sampled = x.downcast_ref::<EMArawData>()?; return Some(y); }
    if x.is::<Formant>() { let y: &Sampled = x.downcast_ref::<Formant>()?; return Some(y); }
    if x.is::<FormantPath>() { let y: &Sampled = x.downcast_ref::<FormantPath>()?; return Some(y); }
    if x.is::<Image>() { let y: &Sampled = x.downcast_ref::<Image>()?; return Some(y); }
    if x.is::<LPC>() { let y: &Sampled = x.downcast_ref::<LPC>()?; return Some(y); }
    if x.is::<LineSpectralFrequencies>() { let y: &Sampled = x.downcast_ref::<LineSpectralFrequencies>()?; return Some(y); }
    if x.is::<Movie>() { let y: &Sampled = x.downcast_ref::<Movie>()?; return Some(y); }
    if x.is::<MultiSampledSpectrogram>() { let y: &Sampled = x.downcast_ref::<MultiSampledSpectrogram>()?; return Some(y); }
    if x.is::<Pitch>() { let y: &Sampled = x.downcast_ref::<Pitch>()?; return Some(y); }
    if x.is::<SampledXY>() { let y: &Sampled = x.downcast_ref::<SampledXY>()?; return Some(y); }
    if x.is::<Tube>() { let y: &Sampled = x.downcast_ref::<Tube>()?; return Some(y); }
    if x.is::<Area>() { let y: &Sampled = x.downcast_ref::<Area>()?; return Some(y); }
    if x.is::<ConstantQLog2FSpectrogram>() { let y: &Sampled = x.downcast_ref::<ConstantQLog2FSpectrogram>()?; return Some(y); }
    if x.is::<GaborSpectrogram>() { let y: &Sampled = x.downcast_ref::<GaborSpectrogram>()?; return Some(y); }
    if x.is::<LFCC>() { let y: &Sampled = x.downcast_ref::<LFCC>()?; return Some(y); }
    if x.is::<MFCC>() { let y: &Sampled = x.downcast_ref::<MFCC>()?; return Some(y); }
    if x.is::<Matrix>() { let y: &Sampled = x.downcast_ref::<Matrix>()?; return Some(y); }
    if x.is::<Photo>() { let y: &Sampled = x.downcast_ref::<Photo>()?; return Some(y); }
    if x.is::<RC>() { let y: &Sampled = x.downcast_ref::<RC>()?; return Some(y); }
    if x.is::<SPINET>() { let y: &Sampled = x.downcast_ref::<SPINET>()?; return Some(y); }
    if x.is::<ActivationList>() { let y: &Sampled = x.downcast_ref::<ActivationList>()?; return Some(y); }
    if x.is::<BandFilterSpectrogram>() { let y: &Sampled = x.downcast_ref::<BandFilterSpectrogram>()?; return Some(y); }
    if x.is::<Cepstrogram>() { let y: &Sampled = x.downcast_ref::<Cepstrogram>()?; return Some(y); }
    if x.is::<Cepstrum>() { let y: &Sampled = x.downcast_ref::<Cepstrum>()?; return Some(y); }
    if x.is::<Cochleagram>() { let y: &Sampled = x.downcast_ref::<Cochleagram>()?; return Some(y); }
    if x.is::<ComplexSpectrogram>() { let y: &Sampled = x.downcast_ref::<ComplexSpectrogram>()?; return Some(y); }
    if x.is::<DTW>() { let y: &Sampled = x.downcast_ref::<DTW>()?; return Some(y); }
    if x.is::<FilterBank>() { let y: &Sampled = x.downcast_ref::<FilterBank>()?; return Some(y); }
    if x.is::<PatternList>() { let y: &Sampled = x.downcast_ref::<PatternList>()?; return Some(y); }
    if x.is::<PowerCepstrogram>() { let y: &Sampled = x.downcast_ref::<PowerCepstrogram>()?; return Some(y); }
    if x.is::<Spectrogram>() { let y: &Sampled = x.downcast_ref::<Spectrogram>()?; return Some(y); }
    if x.is::<Spectrum>() { let y: &Sampled = x.downcast_ref::<Spectrum>()?; return Some(y); }
    if x.is::<Vector>() { let y: &Sampled = x.downcast_ref::<Vector>()?; return Some(y); }
    if x.is::<BarkFilter>() { let y: &Sampled = x.downcast_ref::<BarkFilter>()?; return Some(y); }
    if x.is::<BarkSpectrogram>() { let y: &Sampled = x.downcast_ref::<BarkSpectrogram>()?; return Some(y); }
    if x.is::<CPP>() { let y: &Sampled = x.downcast_ref::<CPP>()?; return Some(y); }
    if x.is::<Excitation>() { let y: &Sampled = x.downcast_ref::<Excitation>()?; return Some(y); }
    if x.is::<FormantFilter>() { let y: &Sampled = x.downcast_ref::<FormantFilter>()?; return Some(y); }
    if x.is::<Harmonicity>() { let y: &Sampled = x.downcast_ref::<Harmonicity>()?; return Some(y); }
    if x.is::<Intensity>() { let y: &Sampled = x.downcast_ref::<Intensity>()?; return Some(y); }
    if x.is::<Ltas>() { let y: &Sampled = x.downcast_ref::<Ltas>()?; return Some(y); }
    if x.is::<MelFilter>() { let y: &Sampled = x.downcast_ref::<MelFilter>()?; return Some(y); }
    if x.is::<MelSpectrogram>() { let y: &Sampled = x.downcast_ref::<MelSpectrogram>()?; return Some(y); }
    if x.is::<PowerCepstrum>() { let y: &Sampled = x.downcast_ref::<PowerCepstrum>()?; return Some(y); }
    if x.is::<Sound>() { let y: &Sampled = x.downcast_ref::<Sound>()?; return Some(y); }
    if x.is::<VocalTract>() { let y: &Sampled = x.downcast_ref::<VocalTract>()?; return Some(y); }
    if x.is::<AnalyticSound>() { let y: &Sampled = x.downcast_ref::<AnalyticSound>()?; return Some(y); }
    if x.is::<ERP>() { let y: &Sampled = x.downcast_ref::<ERP>()?; return Some(y); }
    if x.is::<Electroglottogram>() { let y: &Sampled = x.downcast_ref::<Electroglottogram>()?; return Some(y); }
    if x.is::<FrequencyBin>() { let y: &Sampled = x.downcast_ref::<FrequencyBin>()?; return Some(y); }
    None
}
pub fn como_SampledXY(x: &dyn Data) -> Option<&SampledXY> {
    let x = x.as_any();
    if x.is::<SampledXY>() { let y: &SampledXY = x.downcast_ref::<SampledXY>()?; return Some(y); }
    if x.is::<Matrix>() { let y: &SampledXY = x.downcast_ref::<Matrix>()?; return Some(y); }
    if x.is::<Photo>() { let y: &SampledXY = x.downcast_ref::<Photo>()?; return Some(y); }
    if x.is::<SPINET>() { let y: &SampledXY = x.downcast_ref::<SPINET>()?; return Some(y); }
    if x.is::<ActivationList>() { let y: &SampledXY = x.downcast_ref::<ActivationList>()?; return Some(y); }
    if x.is::<BandFilterSpectrogram>() { let y: &SampledXY = x.downcast_ref::<BandFilterSpectrogram>()?; return Some(y); }
    if x.is::<Cepstrogram>() { let y: &SampledXY = x.downcast_ref::<Cepstrogram>()?; return Some(y); }
    if x.is::<Cepstrum>() { let y: &SampledXY = x.downcast_ref::<Cepstrum>()?; return Some(y); }
    if x.is::<Cochleagram>() { let y: &SampledXY = x.downcast_ref::<Cochleagram>()?; return Some(y); }
    if x.is::<ComplexSpectrogram>() { let y: &SampledXY = x.downcast_ref::<ComplexSpectrogram>()?; return Some(y); }
    if x.is::<DTW>() { let y: &SampledXY = x.downcast_ref::<DTW>()?; return Some(y); }
    if x.is::<FilterBank>() { let y: &SampledXY = x.downcast_ref::<FilterBank>()?; return Some(y); }
    if x.is::<PatternList>() { let y: &SampledXY = x.downcast_ref::<PatternList>()?; return Some(y); }
    if x.is::<PowerCepstrogram>() { let y: &SampledXY = x.downcast_ref::<PowerCepstrogram>()?; return Some(y); }
    if x.is::<Spectrogram>() { let y: &SampledXY = x.downcast_ref::<Spectrogram>()?; return Some(y); }
    if x.is::<Spectrum>() { let y: &SampledXY = x.downcast_ref::<Spectrum>()?; return Some(y); }
    if x.is::<Vector>() { let y: &SampledXY = x.downcast_ref::<Vector>()?; return Some(y); }
    if x.is::<BarkFilter>() { let y: &SampledXY = x.downcast_ref::<BarkFilter>()?; return Some(y); }
    if x.is::<BarkSpectrogram>() { let y: &SampledXY = x.downcast_ref::<BarkSpectrogram>()?; return Some(y); }
    if x.is::<CPP>() { let y: &SampledXY = x.downcast_ref::<CPP>()?; return Some(y); }
    if x.is::<Excitation>() { let y: &SampledXY = x.downcast_ref::<Excitation>()?; return Some(y); }
    if x.is::<FormantFilter>() { let y: &SampledXY = x.downcast_ref::<FormantFilter>()?; return Some(y); }
    if x.is::<Harmonicity>() { let y: &SampledXY = x.downcast_ref::<Harmonicity>()?; return Some(y); }
    if x.is::<Intensity>() { let y: &SampledXY = x.downcast_ref::<Intensity>()?; return Some(y); }
    if x.is::<Ltas>() { let y: &SampledXY = x.downcast_ref::<Ltas>()?; return Some(y); }
    if x.is::<MelFilter>() { let y: &SampledXY = x.downcast_ref::<MelFilter>()?; return Some(y); }
    if x.is::<MelSpectrogram>() { let y: &SampledXY = x.downcast_ref::<MelSpectrogram>()?; return Some(y); }
    if x.is::<PowerCepstrum>() { let y: &SampledXY = x.downcast_ref::<PowerCepstrum>()?; return Some(y); }
    if x.is::<Sound>() { let y: &SampledXY = x.downcast_ref::<Sound>()?; return Some(y); }
    if x.is::<VocalTract>() { let y: &SampledXY = x.downcast_ref::<VocalTract>()?; return Some(y); }
    if x.is::<AnalyticSound>() { let y: &SampledXY = x.downcast_ref::<AnalyticSound>()?; return Some(y); }
    if x.is::<ERP>() { let y: &SampledXY = x.downcast_ref::<ERP>()?; return Some(y); }
    if x.is::<Electroglottogram>() { let y: &SampledXY = x.downcast_ref::<Electroglottogram>()?; return Some(y); }
    if x.is::<FrequencyBin>() { let y: &SampledXY = x.downcast_ref::<FrequencyBin>()?; return Some(y); }
    None
}
pub fn como_Matrix(x: &dyn Data) -> Option<&Matrix> {
    let x = x.as_any();
    if x.is::<Matrix>() { let y: &Matrix = x.downcast_ref::<Matrix>()?; return Some(y); }
    if x.is::<ActivationList>() { let y: &Matrix = x.downcast_ref::<ActivationList>()?; return Some(y); }
    if x.is::<BandFilterSpectrogram>() { let y: &Matrix = x.downcast_ref::<BandFilterSpectrogram>()?; return Some(y); }
    if x.is::<Cepstrogram>() { let y: &Matrix = x.downcast_ref::<Cepstrogram>()?; return Some(y); }
    if x.is::<Cepstrum>() { let y: &Matrix = x.downcast_ref::<Cepstrum>()?; return Some(y); }
    if x.is::<Cochleagram>() { let y: &Matrix = x.downcast_ref::<Cochleagram>()?; return Some(y); }
    if x.is::<ComplexSpectrogram>() { let y: &Matrix = x.downcast_ref::<ComplexSpectrogram>()?; return Some(y); }
    if x.is::<DTW>() { let y: &Matrix = x.downcast_ref::<DTW>()?; return Some(y); }
    if x.is::<FilterBank>() { let y: &Matrix = x.downcast_ref::<FilterBank>()?; return Some(y); }
    if x.is::<PatternList>() { let y: &Matrix = x.downcast_ref::<PatternList>()?; return Some(y); }
    if x.is::<PowerCepstrogram>() { let y: &Matrix = x.downcast_ref::<PowerCepstrogram>()?; return Some(y); }
    if x.is::<Spectrogram>() { let y: &Matrix = x.downcast_ref::<Spectrogram>()?; return Some(y); }
    if x.is::<Spectrum>() { let y: &Matrix = x.downcast_ref::<Spectrum>()?; return Some(y); }
    if x.is::<Vector>() { let y: &Matrix = x.downcast_ref::<Vector>()?; return Some(y); }
    if x.is::<BarkFilter>() { let y: &Matrix = x.downcast_ref::<BarkFilter>()?; return Some(y); }
    if x.is::<BarkSpectrogram>() { let y: &Matrix = x.downcast_ref::<BarkSpectrogram>()?; return Some(y); }
    if x.is::<CPP>() { let y: &Matrix = x.downcast_ref::<CPP>()?; return Some(y); }
    if x.is::<Excitation>() { let y: &Matrix = x.downcast_ref::<Excitation>()?; return Some(y); }
    if x.is::<FormantFilter>() { let y: &Matrix = x.downcast_ref::<FormantFilter>()?; return Some(y); }
    if x.is::<Harmonicity>() { let y: &Matrix = x.downcast_ref::<Harmonicity>()?; return Some(y); }
    if x.is::<Intensity>() { let y: &Matrix = x.downcast_ref::<Intensity>()?; return Some(y); }
    if x.is::<Ltas>() { let y: &Matrix = x.downcast_ref::<Ltas>()?; return Some(y); }
    if x.is::<MelFilter>() { let y: &Matrix = x.downcast_ref::<MelFilter>()?; return Some(y); }
    if x.is::<MelSpectrogram>() { let y: &Matrix = x.downcast_ref::<MelSpectrogram>()?; return Some(y); }
    if x.is::<PowerCepstrum>() { let y: &Matrix = x.downcast_ref::<PowerCepstrum>()?; return Some(y); }
    if x.is::<Sound>() { let y: &Matrix = x.downcast_ref::<Sound>()?; return Some(y); }
    if x.is::<VocalTract>() { let y: &Matrix = x.downcast_ref::<VocalTract>()?; return Some(y); }
    if x.is::<AnalyticSound>() { let y: &Matrix = x.downcast_ref::<AnalyticSound>()?; return Some(y); }
    if x.is::<ERP>() { let y: &Matrix = x.downcast_ref::<ERP>()?; return Some(y); }
    if x.is::<Electroglottogram>() { let y: &Matrix = x.downcast_ref::<Electroglottogram>()?; return Some(y); }
    if x.is::<FrequencyBin>() { let y: &Matrix = x.downcast_ref::<FrequencyBin>()?; return Some(y); }
    None
}
pub fn como_Matrix_mut(x: &mut dyn Data) -> Option<&mut Matrix> {
    let x = x.as_any_mut();
    if x.is::<Matrix>() { let y: &mut Matrix = x.downcast_mut::<Matrix>()?; return Some(y); }
    if x.is::<ActivationList>() { let y: &mut Matrix = x.downcast_mut::<ActivationList>()?; return Some(y); }
    if x.is::<BandFilterSpectrogram>() { let y: &mut Matrix = x.downcast_mut::<BandFilterSpectrogram>()?; return Some(y); }
    if x.is::<Cepstrogram>() { let y: &mut Matrix = x.downcast_mut::<Cepstrogram>()?; return Some(y); }
    if x.is::<Cepstrum>() { let y: &mut Matrix = x.downcast_mut::<Cepstrum>()?; return Some(y); }
    if x.is::<Cochleagram>() { let y: &mut Matrix = x.downcast_mut::<Cochleagram>()?; return Some(y); }
    if x.is::<ComplexSpectrogram>() { let y: &mut Matrix = x.downcast_mut::<ComplexSpectrogram>()?; return Some(y); }
    if x.is::<DTW>() { let y: &mut Matrix = x.downcast_mut::<DTW>()?; return Some(y); }
    if x.is::<FilterBank>() { let y: &mut Matrix = x.downcast_mut::<FilterBank>()?; return Some(y); }
    if x.is::<PatternList>() { let y: &mut Matrix = x.downcast_mut::<PatternList>()?; return Some(y); }
    if x.is::<PowerCepstrogram>() { let y: &mut Matrix = x.downcast_mut::<PowerCepstrogram>()?; return Some(y); }
    if x.is::<Spectrogram>() { let y: &mut Matrix = x.downcast_mut::<Spectrogram>()?; return Some(y); }
    if x.is::<Spectrum>() { let y: &mut Matrix = x.downcast_mut::<Spectrum>()?; return Some(y); }
    if x.is::<Vector>() { let y: &mut Matrix = x.downcast_mut::<Vector>()?; return Some(y); }
    if x.is::<BarkFilter>() { let y: &mut Matrix = x.downcast_mut::<BarkFilter>()?; return Some(y); }
    if x.is::<BarkSpectrogram>() { let y: &mut Matrix = x.downcast_mut::<BarkSpectrogram>()?; return Some(y); }
    if x.is::<CPP>() { let y: &mut Matrix = x.downcast_mut::<CPP>()?; return Some(y); }
    if x.is::<Excitation>() { let y: &mut Matrix = x.downcast_mut::<Excitation>()?; return Some(y); }
    if x.is::<FormantFilter>() { let y: &mut Matrix = x.downcast_mut::<FormantFilter>()?; return Some(y); }
    if x.is::<Harmonicity>() { let y: &mut Matrix = x.downcast_mut::<Harmonicity>()?; return Some(y); }
    if x.is::<Intensity>() { let y: &mut Matrix = x.downcast_mut::<Intensity>()?; return Some(y); }
    if x.is::<Ltas>() { let y: &mut Matrix = x.downcast_mut::<Ltas>()?; return Some(y); }
    if x.is::<MelFilter>() { let y: &mut Matrix = x.downcast_mut::<MelFilter>()?; return Some(y); }
    if x.is::<MelSpectrogram>() { let y: &mut Matrix = x.downcast_mut::<MelSpectrogram>()?; return Some(y); }
    if x.is::<PowerCepstrum>() { let y: &mut Matrix = x.downcast_mut::<PowerCepstrum>()?; return Some(y); }
    if x.is::<Sound>() { let y: &mut Matrix = x.downcast_mut::<Sound>()?; return Some(y); }
    if x.is::<VocalTract>() { let y: &mut Matrix = x.downcast_mut::<VocalTract>()?; return Some(y); }
    if x.is::<AnalyticSound>() { let y: &mut Matrix = x.downcast_mut::<AnalyticSound>()?; return Some(y); }
    if x.is::<ERP>() { let y: &mut Matrix = x.downcast_mut::<ERP>()?; return Some(y); }
    if x.is::<Electroglottogram>() { let y: &mut Matrix = x.downcast_mut::<Electroglottogram>()?; return Some(y); }
    if x.is::<FrequencyBin>() { let y: &mut Matrix = x.downcast_mut::<FrequencyBin>()?; return Some(y); }
    None
}
pub fn como_Vector(x: &dyn Data) -> Option<&Vector> {
    let x = x.as_any();
    if x.is::<Vector>() { let y: &Vector = x.downcast_ref::<Vector>()?; return Some(y); }
    if x.is::<CPP>() { let y: &Vector = x.downcast_ref::<CPP>()?; return Some(y); }
    if x.is::<Excitation>() { let y: &Vector = x.downcast_ref::<Excitation>()?; return Some(y); }
    if x.is::<Harmonicity>() { let y: &Vector = x.downcast_ref::<Harmonicity>()?; return Some(y); }
    if x.is::<Intensity>() { let y: &Vector = x.downcast_ref::<Intensity>()?; return Some(y); }
    if x.is::<Ltas>() { let y: &Vector = x.downcast_ref::<Ltas>()?; return Some(y); }
    if x.is::<Sound>() { let y: &Vector = x.downcast_ref::<Sound>()?; return Some(y); }
    if x.is::<VocalTract>() { let y: &Vector = x.downcast_ref::<VocalTract>()?; return Some(y); }
    if x.is::<AnalyticSound>() { let y: &Vector = x.downcast_ref::<AnalyticSound>()?; return Some(y); }
    if x.is::<ERP>() { let y: &Vector = x.downcast_ref::<ERP>()?; return Some(y); }
    if x.is::<Electroglottogram>() { let y: &Vector = x.downcast_ref::<Electroglottogram>()?; return Some(y); }
    if x.is::<FrequencyBin>() { let y: &Vector = x.downcast_ref::<FrequencyBin>()?; return Some(y); }
    None
}
pub fn como_Sound(x: &dyn Data) -> Option<&Sound> {
    let x = x.as_any();
    if x.is::<Sound>() { let y: &Sound = x.downcast_ref::<Sound>()?; return Some(y); }
    if x.is::<AnalyticSound>() { let y: &Sound = x.downcast_ref::<AnalyticSound>()?; return Some(y); }
    if x.is::<ERP>() { let y: &Sound = x.downcast_ref::<ERP>()?; return Some(y); }
    if x.is::<Electroglottogram>() { let y: &Sound = x.downcast_ref::<Electroglottogram>()?; return Some(y); }
    if x.is::<FrequencyBin>() { let y: &Sound = x.downcast_ref::<FrequencyBin>()?; return Some(y); }
    None
}
pub fn como_RealTier(x: &dyn Data) -> Option<&RealTier> {
    let x = x.as_any();
    if x.is::<RealTier>() { let y: &RealTier = x.downcast_ref::<RealTier>()?; return Some(y); }
    if x.is::<AmplitudeTier>() { let y: &RealTier = x.downcast_ref::<AmplitudeTier>()?; return Some(y); }
    if x.is::<DurationTier>() { let y: &RealTier = x.downcast_ref::<DurationTier>()?; return Some(y); }
    if x.is::<H1minusH2Tier>() { let y: &RealTier = x.downcast_ref::<H1minusH2Tier>()?; return Some(y); }
    if x.is::<IntensityTier>() { let y: &RealTier = x.downcast_ref::<IntensityTier>()?; return Some(y); }
    if x.is::<OptimalCeilingTier>() { let y: &RealTier = x.downcast_ref::<OptimalCeilingTier>()?; return Some(y); }
    if x.is::<PitchTier>() { let y: &RealTier = x.downcast_ref::<PitchTier>()?; return Some(y); }
    if x.is::<SpectrumTier>() { let y: &RealTier = x.downcast_ref::<SpectrumTier>()?; return Some(y); }
    None
}
pub fn como_Table(x: &dyn Data) -> Option<&Table> {
    let x = x.as_any();
    if x.is::<Table>() { let y: &Table = x.downcast_ref::<Table>()?; return Some(y); }
    if x.is::<HMMObservationSequence>() { let y: &Table = x.downcast_ref::<HMMObservationSequence>()?; return Some(y); }
    if x.is::<KlattTable>() { let y: &Table = x.downcast_ref::<KlattTable>()?; return Some(y); }
    None
}
pub fn como_TableOfReal(x: &dyn Data) -> Option<&TableOfReal> {
    let x = x.as_any();
    if x.is::<TableOfReal>() { let y: &TableOfReal = x.downcast_ref::<TableOfReal>()?; return Some(y); }
    if x.is::<ClassificationTable>() { let y: &TableOfReal = x.downcast_ref::<ClassificationTable>()?; return Some(y); }
    if x.is::<Configuration>() { let y: &TableOfReal = x.downcast_ref::<Configuration>()?; return Some(y); }
    if x.is::<Confusion>() { let y: &TableOfReal = x.downcast_ref::<Confusion>()?; return Some(y); }
    if x.is::<ContingencyTable>() { let y: &TableOfReal = x.downcast_ref::<ContingencyTable>()?; return Some(y); }
    if x.is::<Diagonalizer>() { let y: &TableOfReal = x.downcast_ref::<Diagonalizer>()?; return Some(y); }
    if x.is::<Distributions>() { let y: &TableOfReal = x.downcast_ref::<Distributions>()?; return Some(y); }
    if x.is::<EditCostsTable>() { let y: &TableOfReal = x.downcast_ref::<EditCostsTable>()?; return Some(y); }
    if x.is::<EditDistanceTable>() { let y: &TableOfReal = x.downcast_ref::<EditDistanceTable>()?; return Some(y); }
    if x.is::<MixingMatrix>() { let y: &TableOfReal = x.downcast_ref::<MixingMatrix>()?; return Some(y); }
    if x.is::<OTHistory>() { let y: &TableOfReal = x.downcast_ref::<OTHistory>()?; return Some(y); }
    if x.is::<Proximity>() { let y: &TableOfReal = x.downcast_ref::<Proximity>()?; return Some(y); }
    if x.is::<SSCP>() { let y: &TableOfReal = x.downcast_ref::<SSCP>()?; return Some(y); }
    if x.is::<Salience>() { let y: &TableOfReal = x.downcast_ref::<Salience>()?; return Some(y); }
    if x.is::<ScalarProduct>() { let y: &TableOfReal = x.downcast_ref::<ScalarProduct>()?; return Some(y); }
    if x.is::<Weight>() { let y: &TableOfReal = x.downcast_ref::<Weight>()?; return Some(y); }
    if x.is::<Correlation>() { let y: &TableOfReal = x.downcast_ref::<Correlation>()?; return Some(y); }
    if x.is::<Covariance>() { let y: &TableOfReal = x.downcast_ref::<Covariance>()?; return Some(y); }
    if x.is::<CrossCorrelationTable>() { let y: &TableOfReal = x.downcast_ref::<CrossCorrelationTable>()?; return Some(y); }
    if x.is::<Dissimilarity>() { let y: &TableOfReal = x.downcast_ref::<Dissimilarity>()?; return Some(y); }
    if x.is::<Distance>() { let y: &TableOfReal = x.downcast_ref::<Distance>()?; return Some(y); }
    if x.is::<Similarity>() { let y: &TableOfReal = x.downcast_ref::<Similarity>()?; return Some(y); }
    None
}
pub fn como_Strings(x: &dyn Data) -> Option<&Strings> {
    let x = x.as_any();
    if x.is::<Strings>() { let y: &Strings = x.downcast_ref::<Strings>()?; return Some(y); }
    if x.is::<HMMStateSequence>() { let y: &Strings = x.downcast_ref::<HMMStateSequence>()?; return Some(y); }
    None
}
