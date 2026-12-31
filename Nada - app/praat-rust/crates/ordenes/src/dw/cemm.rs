// SPDX-License-Identifier: GPL-3.0-or-later
//! dwtools/GaussianMixture.cpp. Copyright (C) 2011-2024 David Weenink.
use crate::comun::MelderInfo_writeLine;
use praat_algoritmos::dwtools::GaussianMixture::{
    GaussianMixture_TableOfReal_to_GaussianMixture_CEMM_con_informe,
    TableOfReal_to_GaussianMixture_CEMM_con_informe,
};
use praat_melder::R;
use praat_objetos::{clases::{GaussianMixture, TableOfReal}, enums::kGaussianMixtureStorage};

pub fn TableOfReal_to_GaussianMixture_CEMM(me: &TableOfReal, minimumNumberOfComponents: i64, maximumNumberOfComponents: i64, storage: kGaussianMixtureStorage, maximumNumberOfIterations: i64, tolerance: f64, info: bool) -> R<GaussianMixture> {
    TableOfReal_to_GaussianMixture_CEMM_con_informe(
        me, minimumNumberOfComponents, maximumNumberOfComponents, storage,
        maximumNumberOfIterations, tolerance, info.then_some(MelderInfo_writeLine),
    )
}

pub fn GaussianMixture_TableOfReal_to_GaussianMixture_CEMM(me: &GaussianMixture, thee: &TableOfReal, minimumNumberOfComponents: i64, maxNumberOfIterations: i64, tolerance: f64, info: bool) -> R<GaussianMixture> {
    GaussianMixture_TableOfReal_to_GaussianMixture_CEMM_con_informe(
        me, thee, minimumNumberOfComponents, maxNumberOfIterations, tolerance,
        info.then_some(MelderInfo_writeLine),
    )
}
