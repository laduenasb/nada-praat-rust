// SPDX-License-Identifier: GPL-3.0-or-later
//! Operaciones de examples/compara.rs: estadística multivariable y escalamiento.
use super::{l, n, o, ops_matrices::s, A, V};
use praat_algoritmos::comun::*;
use praat_algoritmos::dwsys::Eigen::*;
use praat_algoritmos::dwtools::{Eigen_and_Matrix::*, CCA::*, ClassificationTable::*, Configuration::*, Correlation::*, Covariance::*, ContingencyTable::*, Discriminant::*, Distance::*, MDS::*, MDSVec::*, PCA::*, Proximity::*, Proximity_and_Distance::*, Procrustes::*, SSCP::*, TableOfReal_extensions::*};
use praat_objetos::{clases::*, enums::*, thing::Data};

fn semilla() { praat_numeros::NUMrandom_initializeWithSeedUnsafelyButPredictably(5) }
/// La parte TableOfReal de cualquiera de sus clases derivadas.
pub fn t(a: &A, i: usize) -> &TableOfReal {
    let x = a.objetos[i].as_ref().expect("objeto").as_any();
    macro_rules! de { ($($c:ident)*) => { $(if let Some(x) = x.downcast_ref::<$c>() { return x })* } }
    de!(TableOfReal Distributions Diagonalizer CrossCorrelationTable EditCostsTable EditDistanceTable MixingMatrix OTHistory Proximity Configuration Confusion ClassificationTable SSCP Covariance Correlation ContingencyTable Dissimilarity Similarity Distance Weight Salience ScalarProduct);
    panic!("{} no es TableOfReal", a.objetos[i].as_ref().unwrap().class_info().name)
}
fn ss(a: &A, i: usize) -> &SSCP { comoSSCP(&**a.objetos[i].as_ref().unwrap()) }
fn eg(a: &A, i: usize) -> &Eigen {
    let x = a.objetos[i].as_ref().unwrap().as_any();
    x.downcast_ref::<Eigen>().or_else(|| x.downcast_ref::<PCA>().map(|p| &**p)).or_else(|| x.downcast_ref::<Discriminant>().map(eigen)).expect("Eigen")
}
/// Aplica un cambio a una copia del objeto, sea TableOfReal o Configuration.
fn muta(a: &A, f: impl FnOnce(&mut TableOfReal)) -> R<V> {
    if let Some(c) = a.objetos[0].as_ref().unwrap().as_any().downcast_ref::<Configuration>() { let mut c = copia(c); f(&mut c); return o(c) }
    let mut m: TableOfReal = copia(t(a, 0));
    f(&mut m);
    o(m)
}
fn uno(x: (f64, f64, f64)) -> R<V> { n(x.0) }
fn conf(a: &A, f: impl FnOnce(&mut Configuration)) -> R<V> { semilla(); let mut c: Configuration = copia(a.o(0)); f(&mut c); o(c) }
pub fn op(nombre: &str, a: &mut A) -> R<V> {
    let varios = |a: &A| -> Vec<Covariance> { (0..a.objetos.iter().flatten().count()).map(|i| a.o::<Covariance>(i).clone()).collect() };
    match nombre {
        "TableOfReal_createIrisDataset" => o(TableOfReal_createIrisDataset()?),
        "TableOfReal_create_sandwell1987" => o(TableOfReal_create_sandwell1987()?),
        "TableOfReal_to_SSCP" => o(TableOfReal_to_SSCP(t(a, 0), a.i(1), a.i(2), a.i(3), a.i(4))?),
        "TableOfReal_to_SSCP_rowWeights" => o(TableOfReal_to_SSCP_rowWeights(t(a, 0), a.i(1), a.i(2), a.i(3), a.i(4), a.i(5))?),
        "TableOfReal_to_Covariance" => o(TableOfReal_to_Covariance(t(a, 0))?),
        "TableOfReal_to_Correlation" => o(TableOfReal_to_Correlation(t(a, 0))?),
        "TableOfReal_to_Correlation_rank" => o(TableOfReal_to_Correlation_rank(t(a, 0))?),
        "TableOfReal_to_PCA_byRows" => o(TableOfReal_to_PCA_byRows(t(a, 0))?),
        "Matrix_to_PCA_byColumns" => o(Matrix_to_PCA_byColumns(a.o(0))?),
        "Matrix_to_PCA_byRows" => o(Matrix_to_PCA_byRows(a.o(0))?),
        "TableOfReal_to_CCA" => o(TableOfReal_to_CCA(t(a, 0), a.i(1))?),
        "TableOfReal_to_Discriminant" => o(TableOfReal_to_Discriminant(t(a, 0))?),
        "TableOfReal_to_Configuration" => { semilla(); o(TableOfReal_to_Configuration(t(a, 0))?) }
        "TableOfReal_to_Configuration_pca" => o(TableOfReal_to_Configuration_pca(t(a, 0), a.i(1))?),
        "TableOfReal_to_Configuration_lda" => o(TableOfReal_to_Configuration_lda(t(a, 0), a.i(1))?),
        "TableOfReal_to_Confusion" => o(TableOfReal_to_Confusion(t(a, 0))?),
        "TableOfReal_to_TableOfReal" => o(TableOfReal_to_TableOfReal(t(a, 0))),
        "TableOfReal_rankColumns" => o(TableOfReal_rankColumns(t(a, 0), a.i(1), a.i(2))?),
        "TableOfReal_meansByRowLabels" => o(TableOfReal_meansByRowLabels(t(a, 0), a.b(1), false)?),
        "TableOfReal_mediansByRowLabels" => o(TableOfReal_meansByRowLabels(t(a, 0), a.b(1), true)?),
        "TableOfReal_choleskyDecomposition" => o(TableOfReal_choleskyDecomposition(t(a, 0), a.b(1), a.b(2))?),
        "TableOfReal_TableOfReal_crossCorrelations" => o(TableOfReal_TableOfReal_crossCorrelations(t(a, 0), t(a, 1), a.a[2] == "columns", a.b(3), a.b(4))?),
        "TableOfRealList_appendColumnsMany" => { let v: Vec<_> = (0..a.objetos.len()).map(|i| t(a, i)).collect(); o(TableOfRealList_appendColumnsMany(&v)?) }
        "TableOfReal_normalizeTable" => { let x = a.f(1); muta(a, |m| TableOfReal_normalizeTable(m, x)) }
        "TableOfReal_normalizeRows" => { let x = a.f(1); muta(a, |m| TableOfReal_normalizeRows(m, x)) }
        "TableOfReal_normalizeColumns" => { let x = a.f(1); muta(a, |m| TableOfReal_normalizeColumns(m, x)) }
        "TableOfReal_centreRows" => muta(a, TableOfReal_centreRows),
        "TableOfReal_centreColumns" => muta(a, TableOfReal_centreColumns),
        "TableOfReal_doubleCentre" => muta(a, TableOfReal_doubleCentre),
        "TableOfReal_standardizeRows" => muta(a, TableOfReal_standardizeRows),
        "TableOfReal_standardizeColumns" => muta(a, TableOfReal_standardizeColumns),
        "TableOfReal_getColumnSum" => n(TableOfReal_getColumnSum(t(a, 0), a.i(1))?),
        "TableOfReal_getRowSum" => n(TableOfReal_getRowSum(t(a, 0), a.i(1))?),
        "TableOfReal_getColumnSumByLabel" => n(TableOfReal_getColumnSumByLabel(t(a, 0), &a.a[1])?),
        "TableOfReal_getRowSumByLabel" => n(TableOfReal_getRowSumByLabel(t(a, 0), &a.a[1])?),
        "TableOfReal_getGrandSum" => n(TableOfReal_getGrandSum(t(a, 0))),
        "TableOfReal_getTableNorm" => n(TableOfReal_getTableNorm(t(a, 0))),
        "TableOfReal_normalityTest_BHEP" => {
            let m = t(a, 0);
            let b = TableOfReal_normalityTest_BHEP(m, a.f(1))?;
            l(&[b.prob, b.tnb, b.lnmu, b.lnvar, b.beta, m.numberOfRows as f64, m.numberOfColumns as f64])
        }
        "TableOfReal_testSphericityOfCovariance" | "TableOfReal_testCovarianceCompoundSymmetry" | "TableOfReal_testCovarianceEqualsIdentityMatrix" => {
            semilla();
            let f = match nombre { "TableOfReal_testSphericityOfCovariance" => TableOfReal_testSphericityOfCovariance, "TableOfReal_testCovarianceCompoundSymmetry" => TableOfReal_testCovarianceCompoundSymmetry, _ => TableOfReal_testCovarianceEqualsIdentityMatrix };
            l(&[f(t(a, 0), a.i(1), a.b(2))?, a.f(1)])
        }
        "TableOfReal_testEqualityOfCovariances" => { semilla(); let (mut x, mut y) = (t(a, 0).clone(), t(a, 1).clone()); l(&[TableOfReal_testEqualityOfCovariances(&mut x, &mut y, a.i(2), a.b(3))?, a.f(2)]) }
        "TableOfReal_to_PatternList" => o(TableOfReal_to_PatternList_and_Categories(t(a, 0), a.i(1), a.i(2), a.i(3), a.i(4))?.0),
        "TableOfReal_to_Categories" => o(TableOfReal_to_PatternList_and_Categories(t(a, 0), a.i(1), a.i(2), a.i(3), a.i(4))?.1),
        // SSCP
        "SSCP_extractCentroid" => o(SSCP_extractCentroid(ss(a, 0))?),
        "SSCP_getConfidenceEllipseArea" => n(SSCP_getConcentrationEllipseArea(ss(a, 0), a.f(1), true, a.i(2), a.i(3))?),
        "SSCP_getConcentrationEllipseArea" => n(SSCP_getConcentrationEllipseArea(ss(a, 0), a.f(1), false, a.i(2), a.i(3))?),
        "SSCP_getFractionVariation" => n(SSCP_getFractionVariation(ss(a, 0), a.i(1), a.i(2))),
        "SSCP_getDegreesOfFreedom" => n(SSCP_getDegreesOfFreedom(ss(a, 0))),
        "SSCP_getNumberOfObservations" => n(ifloor(SSCP_getNumberOfObservations(ss(a, 0)))? as f64),
        "SSCP_getTotalVariance" => n(SSCP_getTotalVariance(ss(a, 0))),
        "SSCP_getCentroidElement" => n(ss(a, 0).centroid[a.i(1) as usize - 1]),
        "SSCP_getLnDeterminant" => n(SSCP_getLnDeterminant(ss(a, 0))),
        "SSCP_getDiagonality_bartlett" => n(SSCP_getDiagonality_bartlett(ss(a, 0), a.i(1))?.1),
        "SSCP_to_Correlation" => o(SSCP_to_Correlation(ss(a, 0))),
        "SSCP_to_Covariance" => o(SSCP_to_Covariance(ss(a, 0), a.i(1))),
        "SSCP_to_PCA" => o(SSCP_to_PCA(ss(a, 0))?),
        // Covariance y Correlation
        "Covariance_createSimple" => o(Covariance_createSimple(&a.v(0), &a.v(1), a.i(2))?),
        "Correlation_createSimple" => o(Correlation_createSimple(&a.v(0), &a.v(1), a.i(2))?),
        "Correlation_confidenceIntervals" => o(Correlation_confidenceIntervals(a.o(0), a.f(1), a.i(2), if a.a[3] == "Ruben" { 1 } else { 2 })?),
        "Correlation_testDiagonality_bartlett" => n(Correlation_testDiagonality_bartlett(a.o(0), a.i(1))?.1),
        "Covariance_getProbabilityAtPosition_string" => { let mut c: Covariance = a.o::<Covariance>(0).clone(); n(Covariance_getProbabilityAtPosition_string(&mut c, &a.a[1])) }
        "Covariance_getSignificanceOfOneMean" => uno(Covariance_getSignificanceOfOneMean(a.o(0), a.i(1), a.f(2))?),
        "Covariance_getSignificanceOfMeansDifference" => uno(Covariance_getSignificanceOfMeansDifference(a.o(0), a.i(1), a.i(2), a.f(3), a.b(4), a.b(5))?),
        "Covariance_getSignificanceOfOneVariance" => uno(Covariance_getSignificanceOfOneVariance(a.o(0), a.i(1), a.f(2))?),
        "Covariance_getSignificanceOfVariancesRatio" => uno(Covariance_getSignificanceOfVariancesRatio(a.o(0), a.i(1), a.i(2), a.f(3))?),
        "Covariances_getMultivariateCentroidDifference" => {
            let (x, y): (&Covariance, &Covariance) = (a.o(0), a.o(1));
            let d = Covariances_getMultivariateCentroidDifference(x, y, a.b(2))?;
            l(&[d.dif, d.fisher, d.prob, 1.0, d.ndof1, 2.0, d.ndof2, 1.0, x.numberOfObservations, 2.0, y.numberOfObservations, x.numberOfRows as f64])
        }
        "Covariances_equality" => {
            let v = varios(a);
            let v: Vec<_> = v.iter().collect();
            let (b, w) = (Covariances_equality(&v, 1)?, Covariances_equality(&v, 2)?);
            l(&[b.0, b.1, b.2, w.0, w.1, w.2])
        }
        "CovarianceList_to_Covariance_pool" | "CovarianceList_to_Covariance_between" | "CovarianceList_to_Covariance_within" => {
            let v = varios(a);
            let v: Vec<_> = v.iter().collect();
            o(match nombre { "CovarianceList_to_Covariance_pool" => CovarianceList_to_Covariance_pool(&v)?, "CovarianceList_to_Covariance_between" => CovarianceList_to_Covariance_between(&v)?, _ => CovarianceList_to_Covariance_within(&v)? })
        }
        "Covariance_to_TableOfReal_randomSampling" => { semilla(); o(Covariance_to_TableOfReal_randomSampling(a.o(0), a.i(1))?) }
        "Covariance_TableOfReal_mahalanobis" => o(Covariance_TableOfReal_mahalanobis(a.o(0), t(a, 1), a.b(2))?),
        // PCA
        "PCA_TableOfReal_getFractionVariance" => n(PCA_TableOfReal_getFractionVariance(a.o(0), t(a, 1), a.i(2), a.i(3))),
        "PCA_Configuration_to_TableOfReal_reconstruct" => o(PCA_Configuration_to_TableOfReal_reconstruct(a.o(0), a.o(1))?),
        "PCA_TableOfReal_to_TableOfReal_projectRows" => o(PCA_TableOfReal_to_TableOfReal_projectRows(a.o(0), t(a, 1), a.i(2))?),
        "PCA_TableOfReal_to_Configuration" => o(PCA_TableOfReal_to_Configuration(a.o(0), t(a, 1), a.i(2))?),
        "PCA_TableOfReal_to_TableOfReal_zscores" => o(PCA_TableOfReal_to_TableOfReal_zscores(a.o(0), t(a, 1), a.i(2))?),
        "PCA_getCentroidElement" => n(a.o::<PCA>(0).centroid[a.i(1) as usize - 1]),
        "PCA_getEqualityOfEigenvalues" => uno(PCA_getEqualityOfEigenvalues(a.o(0), a.i(1), a.i(2), a.b(3))),
        "Eigen_getDimensionOfFraction" => n(Eigen_getDimensionOfFraction(eg(a, 0), a.f(1)) as f64),
        "Eigen_getCumulativeContributionOfComponents" => n(Eigen_getCumulativeContributionOfComponents(eg(a, 0), a.i(1), a.i(2))),
        "PCA_Eigen_getEigenvalue" => n(eg(a, 0).eigenvalues[a.i(1) as usize - 1]),
        "PCA_Eigen_getEigenvectorElement" => n(Eigen_getEigenvectorElement(eg(a, 0), a.i(1), a.i(2))),
        "PCA_Eigen_getSumOfEigenvalues" => n(Eigen_getSumOfEigenvalues(eg(a, 0), a.i(1), a.i(2))),
        "PCA_Eigen_invertEigenvector" => { let mut m: PCA = copia(a.o(0)); Eigen_invertEigenvector(&mut m, a.i(1))?; o(m) }
        "PCA_Eigen_extractEigenvector" => o(Eigen_extractEigenvector(eg(a, 0), a.i(1), a.i(2), a.i(3))?),
        "PCA_Matrix_projectRows" => o(Eigen_Matrix_to_Matrix_projectRows(eg(a, 0), a.o(1), a.i(2))?),
        "PCA_Matrix_projectColumns" => o(Eigen_Matrix_to_Matrix_projectColumns(eg(a, 0), a.o(1), a.i(2))?),
        "PCA_to_Eigen" => o(PCA_to_Eigen(a.o(0))),
        "PCA_to_TableOfReal_reconstruct1" => o(PCA_to_TableOfReal_reconstruct1(a.o(0), &a.v(1))?),
        "Eigens_to_Procrustes" => o(Eigens_to_Procrustes(eg(a, 0), eg(a, 1), a.i(2), a.i(3))?),
        "Eigens_getAngleBetweenEigenplanes_degrees" => n(Eigens_getAngleBetweenEigenplanes_degrees(eg(a, 0), eg(a, 1))?),
        "Eigen_SSCP_project" => o(Eigen_SSCP_project(eg(a, 0), ss(a, 1))?),
        "Eigen_Covariance_project" => o(Eigen_Covariance_project(eg(a, 0), a.o(1))?),
        // CCA
        "CCA_getNumberOfCorrelations" => n(a.o::<praat_objetos::clases::CCA>(0).numberOfCoefficients as f64),
        "CCA_getCorrelationCoefficient" => n(CCA_getCorrelationCoefficient(a.o(0), a.i(1))),
        "CCA_getEigenvectorElement" => n(CCA_getEigenvectorElement(a.o(0), if a.a[1] == "y" { 1 } else { 2 }, a.i(2), a.i(3))),
        "CCA_getZeroCorrelationProbability" => uno(CCA_getZeroCorrelationProbability(a.o(0), a.i(1))),
        "CCA_Correlation_factorLoadings" => o(CCA_Correlation_factorLoadings(a.o(0), a.o(1))?),
        "CCA_Correlation_getVarianceFraction" => n(CCA_Correlation_getVarianceFraction(a.o(0), a.o(1), if a.a[2] == "y" { 1 } else { 2 }, a.i(3), a.i(4))?),
        "CCA_Correlation_getRedundancy_sl" => n(CCA_Correlation_getRedundancy_sl(a.o(0), a.o(1), if a.a[2] == "y" { 1 } else { 2 }, a.i(3), a.i(4))?),
        "CCA_TableOfReal_factorLoadings" => o(CCA_TableOfReal_factorLoadings(a.o(0), t(a, 1))?),
        "CCA_TableOfReal_scores" => o(CCA_TableOfReal_scores(a.o(0), t(a, 1), a.i(2))?),
        "CCA_TableOfReal_predict" => o(CCA_TableOfReal_predict(a.o(0), t(a, 1), a.i(2))?),
        // Discriminant
        "Discriminant_setGroupLabels" => { let mut m: praat_objetos::clases::Discriminant = copia(a.o(0)); Discriminant_setGroupLabels(&mut m, a.o(1))?; o(m) }
        "Discriminant_TableOfReal_to_Configuration" => o(Discriminant_TableOfReal_to_Configuration(a.o(0), t(a, 1), a.i(2))?),
        "Discriminant_TableOfReal_to_ClassificationTable" => { let mut m = a.o::<praat_objetos::clases::Discriminant>(0).clone(); o(Discriminant_TableOfReal_to_ClassificationTable(&mut m, t(a, 1), a.b(2), a.b(3))?) }
        "Discriminant_PatternList_to_Categories" => { let mut m = a.o::<praat_objetos::clases::Discriminant>(0).clone(); o(Discriminant_PatternList_to_Categories(&mut m, a.o(1), a.b(2), a.b(3))?) }
        "PatternList_Categories_to_Discriminant" => o(PatternList_Categories_to_Discriminant(a.o(0), a.o(1))?),
        "Matrix_Categories_to_TableOfReal" => o(Matrix_Categories_to_TableOfReal(&a.o::<Matrix>(0).z, a.o(1))?),
        "Discriminant_TableOfReal_mahalanobis" => { let g = Discriminant_groupLabelToIndex(a.o(0), &a.a[2]); o(Discriminant_TableOfReal_mahalanobis(a.o(0), t(a, 1), g, a.b(3))?) }
        "Discriminant_TableOfReal_mahalanobis_all" => o(Discriminant_TableOfReal_mahalanobis_all(a.o(0), t(a, 1), a.b(2))?),
        "Discriminant_extractPooledWithinGroupsSSCP" => o(Discriminant_extractPooledWithinGroupsSSCP(a.o(0))?),
        "Discriminant_extractWithinGroupSSCP" => o(Discriminant_extractWithinGroupSSCP(a.o(0), a.i(1))?),
        "Discriminant_extractBetweenGroupsSSCP" => o(Discriminant_extractBetweenGroupsSSCP(a.o(0))?),
        "Discriminant_extractGroupCentroids" => o(Discriminant_extractGroupCentroids(a.o(0))?),
        "Discriminant_extractGroupStandardDeviations" => o(Discriminant_extractGroupStandardDeviations(a.o(0))?),
        "Discriminant_extractGroupLabels" => o(Discriminant_extractGroupLabels(a.o(0))),
        "Discriminant_extractCoefficients" => o(Discriminant_extractCoefficients(a.o(0), a.i(1))?),
        "Discriminant_extractEigen" => o(copia(eg(a, 0))),
        "Discriminant_invertEigenvector" => { let mut m: praat_objetos::clases::Discriminant = copia(a.o(0)); Eigen_invertEigenvector(m.eigen.as_mut().unwrap(), a.i(1))?; o(m) }
        "Discriminant_reportEqualityOfCovarianceMatrices" => {
            let v: Vec<Covariance> = grupos(a.o(0)).iter().map(|s| SSCP_to_Covariance(s, 1)).collect();
            let w = Covariances_equality(&v.iter().collect::<Vec<_>>(), 2)?;
            l(&[w.1, w.0, w.2, v.len() as f64])
        }
        "Discriminant_getSigmaEllipseArea" | "Discriminant_getConfidenceEllipseArea" => {
            let m = a.o(0);
            n(Discriminant_getConcentrationEllipseArea(m, Discriminant_groupLabelToIndex(m, &a.a[1]), a.f(2), nombre.contains("Conf"), a.b(3), a.i(4), a.i(5))?)
        }
        _ if nombre.starts_with("Discriminant_get") => {
            let m: &praat_objetos::clases::Discriminant = a.o(0);
            n(match nombre {
                "Discriminant_getNumberOfEigenvectors" => eigen(m).numberOfEigenvalues as f64,
                "Discriminant_getEigenvectorDimension" | "Discriminant_getDimensionOfFunctions" => eigen(m).dimension as f64,
                "Discriminant_getWilksLambda" => Discriminant_getWilksLambda(m, a.i(1)),
                "Discriminant_getPartialDiscriminationProbability" => Discriminant_getPartialDiscriminationProbability(m, a.i(1)).0,
                "Discriminant_getHomegeneityOfCovariances_box" => SSCPList_getHomegeneityOfCovariances_box(&grupos(m))?.0,
                "Discriminant_getLnDeterminant_group" => Discriminant_getLnDeterminant_group(m, Discriminant_groupLabelToIndex(m, &a.a[1])),
                "Discriminant_getLnDeterminant_total" => Discriminant_getLnDeterminant_total(m),
                "Discriminant_getNumberOfFunctions" => Discriminant_getNumberOfFunctions(m) as f64,
                "Discriminant_getNumberOfGroups" => Discriminant_getNumberOfGroups(m) as f64,
                "Discriminant_getNumberOfObservations" => Discriminant_getNumberOfObservations(m, a.i(1))? as f64,
                _ => panic!("operación desconocida: {nombre}"),
            })
        }
        // ClassificationTable y Confusion
        "ClassificationTable_getClassIndexAtMaximumInRow" => n(TableOfReal_getColumnIndexAtMaximumInRow(t(a, 0), a.i(1)) as f64),
        "ClassificationTable_getClassLabelAtMaximumInRow" => s(TableOfReal_getColumnLabelAtMaximumInRow(t(a, 0), a.i(1))),
        "ClassificationTable_to_Confusion" => o(ClassificationTable_to_Confusion(a.o(0), a.b(1))?),
        "ClassificationTable_to_Correlation_columns" => o(ClassificationTable_to_Correlation_columns(a.o(0))),
        "ClassificationTable_to_Strings_maximumProbability" => o(ClassificationTable_to_Strings_maximumProbability(a.o(0))),
        "Confusion_createSimple" => o(Confusion_createSimple(&a.a[0])?),
        "Confusion_increase" => { let mut m: Confusion = copia(a.o(0)); Confusion_increase(&mut m, &a.a[1], &a.a[2])?; o(m) }
        "Confusion_getValue" => n(Confusion_getValue(a.o(0), &a.a[1], &a.a[2])?),
        "Confusion_getFractionCorrect" => n(Confusion_getFractionCorrect(a.o(0))?.0),
        "Confusion_to_TableOfReal_marginals" => o(Confusion_to_TableOfReal_marginals(a.o(0))?),
        "Confusion_difference" => o(Confusion_difference(a.o(0), a.o(1))?),
        // La orden de Praat compara mal la opción (matchType == 2 cuando vale 0 o 1): siempre busca literalmente.
        "Confusion_condense" => o(Confusion_condense(a.o(0), &a.a[1], &a.a[2], a.i(3), false)?),
        "Confusion_group" => o(Confusion_group(a.o(0), &a.a[1], &a.a[2], a.i(3))?),
        "Confusion_groupStimuli" => o(Confusion_groupStimuli(a.o(0), &a.a[1], &a.a[2], a.i(3))?),
        "Confusion_groupResponses" => o(Confusion_groupResponses(a.o(0), &a.a[1], &a.a[2], a.i(3))?),
        "Confusion_getEntropies" => { let e = Confusion_getEntropies(a.o(0))?; l(&[e.h, e.hx, e.hy, e.hygx, e.hxgy, e.uygx, e.uxgy, e.uxy]) }
        "Confusion_ClassificationTable_increase" => { let mut m: Confusion = copia(a.o(0)); Confusion_ClassificationTable_increase(&mut m, a.o(1))?; o(m) }
        "Categories_to_Confusion" => o(Categories_to_Confusion(a.o(0), a.o(1))?),
        // Configuration y sus transformaciones
        "Configuration_create" => { semilla(); o(Configuration_create(a.i(0), a.i(1))?) }
        "Configuration_randomize" => conf(a, Configuration_randomize),
        "Configuration_normalize" => conf(a, |c| Configuration_normalize(c, a.f(1), a.b(2))),
        "Configuration_centralize" => conf(a, |c| TableOfReal_centreColumns(c)),
        "Configuration_rotate" => conf(a, |c| Configuration_rotate(c, a.i(1), a.i(2), a.f(3))),
        "Configuration_invertDimension" => conf(a, |c| Configuration_invertDimension(c, a.i(1))),
        "Configuration_rotateToPrincipalDirections" => { let mut c: Configuration = copia(a.o(0)); Configuration_rotateToPrincipalDirections(&mut c)?; o(c) }
        "Configuration_varimax" => o(Configuration_varimax(a.o(0), a.b(1), a.b(2), a.i(3), a.f(4))),
        "Configurations_to_Procrustes" => o(Configurations_to_Procrustes(a.o(0), a.o(1), a.b(2))?),
        "Configurations_to_AffineTransform_congruence" => o(Configurations_to_AffineTransform_congruence(a.o(0), a.o(1), a.i(2), a.f(3))?),
        "Configuration_AffineTransform_to_Configuration" => o(Configuration_AffineTransform_to_Configuration(a.o(0), a.o::<AffineTransform>(1))?),
        "Configuration_Procrustes_to_Configuration" => o(Configuration_AffineTransform_to_Configuration(a.o(0), a.o::<Procrustes>(1))?),
        "AffineTransform_invert" => o(AffineTransform_invert(a.o(0))?),
        "Procrustes_invert" => o(Procrustes_invert(a.o(0))),
        "AffineTransform_extractMatrix" => o(AffineTransform_extractMatrix(at(a))?),
        "AffineTransform_extractTranslationVector" => o(AffineTransform_extractTranslationVector(at(a))?),
        "AffineTransform_getTransformationElement" => n(at(a).r[(a.i(1) as usize, a.i(2) as usize)]),
        "AffineTransform_getTranslationElement" => n(at(a).t[a.i(1) as usize - 1]),
        "Procrustes_getScale" => n(a.o::<Procrustes>(0).s),
        _ => mds(nombre, a),
    }
}
/// Los objetos de una clase, en orden.
fn todos<T: 'static>(a: &A) -> Vec<&T> { a.objetos.iter().flatten().filter_map(|x| x.as_any().downcast_ref::<T>()).collect() }
fn uno_de<T: 'static>(a: &A) -> Option<&T> { todos(a).into_iter().next() }
fn mds(nombre: &str, a: &mut A) -> R<V> {
    let a = &*a;
    let k = a.objetos.iter().take_while(|x| x.is_some()).count();   // primer argumento que no es un objeto
    let ties = |i: usize| kMDS_TiesHandling::value(&a.a[k + i]);
    let med = |i: usize| kMDS_stressMeasure::value(&a.a[k + i]);
    let kru = |i: usize| kMDS_KruskalStress::value(&a.a[k + i]);
    let (f, i, b) = (|j: usize| a.f(k + j), |j: usize| a.i(k + j), |j: usize| a.b(k + j));
    let d = || uno_de::<Dissimilarity>(a).expect("Dissimilarity");
    let dist = || uno_de::<Distance>(a).expect("Distance");
    let c = || uno_de::<Configuration>(a).expect("Configuration");
    let w = uno_de::<Weight>(a);
    let par = |x: (Configuration, Salience), cual: &str| if cual == "salience" { o(x.1) } else { o(x.0) };
    let (nombre, cual) = nombre.split_once('/').unwrap_or((nombre, ""));
    semilla();
    match nombre {
        "Dissimilarity_createLetterRExample" => o(Dissimilarity_createLetterRExample(a.f(0))?),
        "INDSCAL_createCarrollWishExample" => o(INDSCAL_createCarrollWishExample(a.f(0))?.swap_remove(a.i(1) as usize - 1)),
        "Configuration_to_Distance" => o(Configuration_to_Distance(c())?),
        "ConfigurationList_to_Similarity_cc" => o(ConfigurationList_to_Similarity_cc(&todos(a), w)?),
        "Confusion_to_Dissimilarity_pdf" => o(Confusion_to_Dissimilarity_pdf(a.o(0), f(0))?),
        "Confusion_to_Similarity" => o(Confusion_to_Similarity(a.o(0), b(0), i(1))?),
        "ConfusionList_sum" => o(ConfusionList_sum(&todos(a))?),
        "Confusion_to_ContingencyTable" => o(Confusion_to_ContingencyTable(a.o(0))),
        "TableOfReal_to_ContingencyTable" => o(TableOfReal_to_ContingencyTable(t(a, 0))?),
        "ContingencyTable_to_Configuration_ca" => o(ContingencyTable_to_Configuration_ca(a.o(0), i(0), i(1))?),
        "ContingencyTable_chisqProbability" => n(ContingencyTable_chisqProbability(a.o(0))),
        "ContingencyTable_cramersStatistic" => n(ContingencyTable_cramersStatistic(a.o(0))),
        "ContingencyTable_contingencyCoefficient" => n(ContingencyTable_contingencyCoefficient(a.o(0))),
        "SSCP_to_Configuration" => o(SSCP_to_Configuration(ss(a, 0), i(0))?),
        "Similarity_to_Dissimilarity" => o(Similarity_to_Dissimilarity(a.o(0), f(0))?),
        "Dissimilarity_getAdditiveConstant" => n(Dissimilarity_getAdditiveConstant(d())?),
        "Dissimilarity_to_Distance" => o(Dissimilarity_to_Distance(d(), if b(0) { kMDS_AnalysisScale::ORDINAL } else { kMDS_AnalysisScale::ABSOLUTE_ })?),
        "Dissimilarity_to_Weight" => o(Dissimilarity_to_Weight(d())?),
        "Dissimilarity_to_MDSVec" => o(Dissimilarity_to_MDSVec(d())),
        "Distance_to_ScalarProduct" => o(Distance_to_ScalarProduct(dist(), b(0))?),
        "Distance_to_Dissimilarity" => o(Distance_to_Dissimilarity(dist())?),
        "Distance_to_Configuration_torsca" => o(Distance_to_Configuration_torsca(dist(), i(0))?),
        "Dissimilarity_Distance_monotoneRegression" => o(Dissimilarity_Distance_monotoneRegression(d(), dist(), ties(0))?),
        "TableOfReal_to_Dissimilarity" => o(TableOfReal_to_Dissimilarity(t(a, 0))?),
        "TableOfReal_to_Similarity" => o(TableOfReal_to_Similarity(t(a, 0))?),
        "TableOfReal_to_Distance" => o(TableOfReal_to_Distance(t(a, 0))?),
        "TableOfReal_to_Salience" => o(TableOfReal_to_Salience(t(a, 0))?),
        "TableOfReal_to_Weight" => o(TableOfReal_to_Weight(t(a, 0))?),
        "TableOfReal_to_ScalarProduct" => o(TableOfReal_to_ScalarProduct(t(a, 0))?),
        "Dissimilarity_Configuration_getStress" => n(Dissimilarity_Configuration_getStress(d(), c(), ties(0), kru(1))?),
        "Dissimilarity_Configuration_Weight_absolute_stress" => n(Dissimilarity_Configuration_Weight_absolute_stress(d(), c(), w, med(0))?),
        "Dissimilarity_Configuration_Weight_ratio_stress" => n(Dissimilarity_Configuration_Weight_ratio_stress(d(), c(), w, med(0))?),
        "Dissimilarity_Configuration_Weight_interval_stress" => n(Dissimilarity_Configuration_Weight_interval_stress(d(), c(), w, med(0))?),
        "Dissimilarity_Configuration_Weight_monotone_stress" => n(Dissimilarity_Configuration_Weight_monotone_stress(d(), c(), w, ties(0), med(1))?),
        "Dissimilarity_Configuration_Weight_ispline_stress" => n(Dissimilarity_Configuration_Weight_ispline_stress(d(), c(), w, i(0), i(1), med(2))?),
        "Dissimilarity_Configuration_kruskal" => o(Dissimilarity_Configuration_kruskal(d(), c(), ties(0), kru(1), f(2), i(3), i(4))?),
        "Dissimilarity_Configuration_Weight_absolute_mds" => o(Dissimilarity_Configuration_Weight_absolute_mds(d(), c(), w, f(0), i(1), i(2), true)?),
        "Dissimilarity_Configuration_Weight_ratio_mds" => o(Dissimilarity_Configuration_Weight_ratio_mds(d(), c(), w, f(0), i(1), i(2), true)?),
        "Dissimilarity_Configuration_Weight_interval_mds" => o(Dissimilarity_Configuration_Weight_interval_mds(d(), c(), w, f(0), i(1), i(2), true)?),
        "Dissimilarity_Configuration_Weight_monotone_mds" => o(Dissimilarity_Configuration_Weight_monotone_mds(d(), c(), w, ties(0), f(1), i(2), i(3), true)?),
        "Dissimilarity_Configuration_Weight_ispline_mds" => o(Dissimilarity_Configuration_Weight_ispline_mds(d(), c(), w, i(0), i(1), f(2), i(3), i(4), true)?),
        "Dissimilarity_to_Configuration_kruskal" => o(Dissimilarity_to_Configuration_kruskal(d(), i(0), ties(2), kru(3), f(4), i(5), i(6))?),
        "Dissimilarity_Weight_absolute_mds" => o(Dissimilarity_Weight_absolute_mds(d(), w, i(0), f(1), i(2), i(3), true)?),
        "Dissimilarity_Weight_ratio_mds" => o(Dissimilarity_Weight_ratio_mds(d(), w, i(0), f(1), i(2), i(3), true)?),
        "Dissimilarity_Weight_interval_mds" => o(Dissimilarity_Weight_interval_mds(d(), w, i(0), f(1), i(2), i(3), true)?),
        "Dissimilarity_Weight_monotone_mds" => o(Dissimilarity_Weight_monotone_mds(d(), w, i(0), ties(1), f(2), i(3), i(4), true)?),
        "Dissimilarity_Weight_ispline_mds" => o(Dissimilarity_Weight_ispline_mds(d(), w, i(0), i(1), i(2), f(3), i(4), i(5), true)?),
        "DistanceList_to_Configuration_indscal" => par(DistanceList_to_Configuration_indscal(&todos(a), i(0), b(1), f(2), i(3), i(4), None)?, cual),
        "DissimilarityList_indscal" => par(DissimilarityList_indscal(&todos(a), i(0), ties(1), b(2), f(3), i(4), i(5), None)?, cual),
        "DistanceList_Configuration_indscal" => { let r = DistanceList_Configuration_indscal(&todos(a), c(), b(0), f(1), i(2), None)?; par((r.0, r.1), cual) }
        "DissimilarityList_Configuration_indscal" => { let r = DissimilarityList_Configuration_indscal(&todos(a), c(), ties(0), b(1), f(2), i(3), None)?; par((r.0, r.1), cual) }
        "DistanceList_Configuration_Salience_indscal" => { let r = DistanceList_Configuration_Salience_indscal(&todos(a), c(), uno_de(a).unwrap(), b(0), f(1), i(2), None)?; par((r.0, r.1), cual) }
        "DissimilarityList_Configuration_Salience_indscal" => { let r = DissimilarityList_Configuration_Salience_indscal(&todos(a), c(), uno_de(a).unwrap(), ties(0), b(1), f(2), i(3), None)?; par((r.0, r.1), cual) }
        "DistanceList_Configuration_vaf" => n(DistanceList_Configuration_vaf(&todos(a), c(), b(0))?),
        "DissimilarityList_Configuration_vaf" => n(DissimilarityList_Configuration_vaf(&todos(a), c(), ties(0), b(1))?),
        "DistanceList_Configuration_Salience_vaf" => n(DistanceList_Configuration_Salience_vaf(&todos(a), c(), uno_de(a).unwrap(), b(0))?),
        "DissimilarityList_Configuration_Salience_vaf" => n(DissimilarityList_Configuration_Salience_vaf(&todos(a), c(), uno_de(a).unwrap(), ties(0), b(1))?),
        "DistanceList_to_Configuration_ytl" => par(DistanceList_to_Configuration_ytl(&todos(a), i(0), b(1))?, cual),
        "ScalarProductList_to_Configuration_ytl" => par(ScalarProductList_to_Configuration_ytl(&todos(a), i(0))?, cual),
        _ => tablas(nombre, a),
    }
}
fn at(a: &A) -> &AffineTransform { let x: &dyn Data = &**a.objetos[0].as_ref().unwrap(); let x = x.as_any(); x.downcast_ref::<AffineTransform>().or_else(|| x.downcast_ref::<Procrustes>().map(|p| &p.base)).unwrap() }

fn informe(x: String) -> R<V> { Ok(V::T(x.replace('\n', "¶").replace('\t', "§"))) }
/// Table_extensions y Table_dataSets.
fn tablas(nombre: &str, a: &A) -> R<V> {
    use praat_algoritmos::dwtools::{Table_dataSets::*, Table_extensions::*};
    let mut me: Table = if let Some(Some(x)) = a.objetos.first() { x.as_any().downcast_ref::<Table>().cloned().unwrap_or_default() } else { Table::default() };
    let me = &mut me;
    let c = |me: &Table, i: usize| Table_columnNameToNumber_e(me, &a.a[i]);
    match nombre {
        "tabla_de" => {
            let v: Vec<&str> = a.a[0].split(' ').collect();
            let x: Vec<&str> = a.a[1].split(' ').collect();
            let mut t = praat_algoritmos::tabla::Table_createWithColumnNames((x.len() / v.len()) as i64, &v);
            for (i, s) in x.iter().enumerate() { praat_algoritmos::tabla::Table_setStringValue(&mut t, (i / v.len()) as i64 + 1, (i % v.len()) as i64 + 1, s) }
            o(t)
        }
        "Table_create_petersonBarney1952" => o(Table_create_petersonBarney1952()),
        "Table_create_hillenbrandEtAl1995" => o(Table_create_hillenbrandEtAl1995()),
        "Table_create_polsVanNierop1973" => o(Table_create_polsVanNierop1973()),
        "Table_create_weenink1983" => o(Table_create_weenink1983()),
        "Table_create_keatingEsposito2006" => o(Table_create_keatingEsposito2006()),
        "Table_create_ganong1980" => o(Table_create_ganong1980()),
        "TableOfReal_create_pols1973" => o(TableOfReal_create_pols1973(a.b(0))?),
        "TableOfReal_create_vanNierop1973" => o(TableOfReal_create_vanNierop1973(a.b(0))?),
        "TableOfReal_create_weenink1983" => o(TableOfReal_create_weenink1983(["men", "women", "children"].iter().position(|x| *x == a.a[0]).unwrap() as i64 + 1)?),
        "Table_getMedianAbsoluteDeviation" => { let k = c(me, 1)?; n(Table_getMedianAbsoluteDeviation(me, k)?) }
        "Table_reportHuberMStatistics" => { let k = c(me, 1)?; let r = Table_reportHuberMStatistics(me, k, a.f(2), a.f(3), a.i(4))?; l(&[r.0, r.1]) }
        "Table_getOneWayKruskalWallis" => {
            let (f, k) = (c(me, 2)?, c(me, 1)?);
            let (mut t, p, x, g) = Table_getOneWayKruskalWallis(me, k, f)?;
            informe(format!("One-way Kruskal-Wallis of \"{}\" by \"{}\".\n\nChi squared: {}\nDegrees of freedom: {}\nProbability: {}\n\nMeans:\n\n{}", a.a[1], a.a[2], d(x), d(g), d(p), print_means(&mut t)))
        }
        "Table_getOneWayAnalysisOfVarianceF" => {
            let (f, k) = (c(me, 2)?, c(me, 1)?);
            let mut r = Table_getOneWayAnalysisOfVarianceF(me, k, f)?;
            match a.a.get(3).map(String::as_str) {
                Some("medias") => o(r.means), Some("diferencias") => o(r.meansDiff), Some("probabilidades") => o(r.meansDiffProbabilities),
                _ => informe(format!("One-way analysis of \"{}\" by \"{}\".\n\n{}\nMeans:\n\n{}", a.a[1], a.a[2], Table_printAsAnovaTable(&mut r.anova), print_means(&mut r.means))),
            }
        }
        "Table_getTwoWayAnalysisOfVarianceF" => {
            let (f, g, k) = (c(me, 2)?, c(me, 3)?, c(me, 1)?);
            let (mut r, mut m, mut z) = Table_getTwoWayAnalysisOfVarianceF(me, k, f, g)?;
            if a.a.len() > 4 { return o(m) }
            informe(format!("Two-way analysis of \"{}\" by \"{}\" and \"{}\".\n\n{}\nMeans:\n\n{}\nCell sizes:\n\n{}", a.a[1], a.a[2], a.a[3], Table_printAsAnovaTable(&mut r), Table_printAsMeansTable(&mut m), Table_printAsMeansTable(&mut z)))
        }
        "Table_to_StringsIndex_column" => { let k = c(me, 1)?; o(Table_to_StringsIndex_column(me, k, praat_algoritmos::dwsys::Permutation::kStrings_sorting::NUMBER_AWARE)?) }
        "Table_extractMahalanobis" => {
            let cs = a.a[1].split(' ').map(|x| Table_columnNameToNumber_e(me, x)).collect::<R<Vec<_>>>()?;
            let g = Table_columnNameToNumber_e(me, &a.a[4]).unwrap_or(0);
            o(Table_extractMahalanobis(me, &cs, kMelder_number::value(&a.a[2]), a.f(3), g)?)
        }
        "Table_extractColumnsByNumber" => o(Table_extractColumnsByNumber(me, &a.iv(1))?),
        // La condición de estas tres es «self [columna] > umbral».
        "Table_extractRowsWhere" => { let k = c(me, 1)?; Table_numericize_a(me, k); let u = a.f(2); o(Table_extractRowsWhere(me, |i| Ok(f64::from(me.rows.at[i as usize - 1].cells[k as usize - 1].number > u)))?) }
        "Table_getNumberOfRowsWhere" => { let k = c(me, 1)?; Table_numericize_a(me, k); let u = a.f(2); n(Table_getNumberOfRowsWhere(me, |i| Ok(f64::from(me.rows.at[i as usize - 1].cells[k as usize - 1].number > u)))? as f64) }
        "Table_listRowNumbersWhere" => { let k = c(me, 1)?; Table_numericize_a(me, k); let u = a.f(2); l(&Table_listRowNumbersWhere(me, |i| Ok(f64::from(me.rows.at[i as usize - 1].cells[k as usize - 1].number > u)))?.iter().map(|x| *x as f64).collect::<Vec<_>>()) }
        _ => super::ops_sonidos::op(nombre, a),
    }
}
