// SPDX-License-Identifier: GPL-3.0-or-later
//! Operaciones de examples/compara.rs: matrices, tablas, valores propios y estadística multivariable.
use super::{l, n, o, A, V};
use praat_algoritmos::comun::*;
use praat_algoritmos::dwsys::{Eigen::*, Index::*, Permutation::kStrings_sorting, NMF::*, SVD as dSVD};
use praat_algoritmos::dwtools::{Categories::*, Eigen_and_Matrix::*, Matrix_and_NMF::*, TableOfReal_and_Permutation::*, TableOfReal_and_SVD::*};
use praat_algoritmos::{fon, stat::*};
use praat_numeros::svd::*;
use praat_objetos::{clases::{self, *}, enums::*};

pub fn s(x: impl Into<String>) -> R<V> { Ok(V::T(x.into())) }
pub fn op(nombre: &str, a: &mut A) -> R<V> {
    match nombre {
        // Datos
        "Matrix_de" => { let mut m = fon::Matrix_createSimple(a.i(0), a.i(1)); m.z.cells = a.v(2); o(m) }
        "TableOfReal_de" => {
            let mut m = TableOfReal_create(a.i(0), a.i(1))?;
            m.data.cells = a.v(2);
            let rot = |x: &str| x.split(' ').map(|x| if x == "?" { None } else { Some(x.to_string()) }).collect::<Vec<_>>();
            m.rowLabels = rot(&a.a[3]); m.columnLabels = rot(&a.a[4]);
            o(m)
        }
        "Strings_to_Permutation" => o(praat_algoritmos::dwtools::Strings_extensions::Strings_to_Permutation(a.o(0), kStrings_sorting::value(&a.a[1]))),
        "Strings_Permutation_permuteStrings" => o(praat_algoritmos::dwtools::Strings_extensions::Strings_Permutation_permuteStrings(a.o(0), a.o(1))?),
        "Strings_de" => { let v: Vec<_> = a.a[0].split('|').map(|x| Some(x.to_string())).collect(); o(Strings { numberOfStrings: v.len() as i64, strings: v, ..Default::default() }) }
        // Eigen
        "Matrix_to_Eigen" => o(Matrix_to_Eigen(a.o(0))?),
        "Matrix_to_Eigen_special" => o(Matrix_to_Eigen_special(a.o(0), kMAT_TYPE::value(&a.a[1]), a.i(2), a.b(3))?),
        "Eigen_getNumberOfEigenvalues" => n(a.o::<Eigen>(0).numberOfEigenvalues as f64),
        "Eigen_getNumberOfEigenvectors" => n(Eigen_getNumberOfEigenvectors(a.o(0)) as f64),
        "Eigen_getDimensionOfComponents" => n(Eigen_getDimensionOfComponents(a.o(0)) as f64),
        "Eigen_getEigenvalue" => n(a.o::<Eigen>(0).eigenvalues.get(a.i(1) as usize - 1).copied().unwrap_or(undefined)),
        "Eigen_listEigenvalues" => l(&Eigen_listEigenvalues(a.o(0))),
        "Eigen_listEigenvalues_imag" => l(&Eigen_listEigenvalues_imag(a.o(0))),
        "Eigen_getSumOfEigenvalues" => n(Eigen_getSumOfEigenvalues(a.o(0), a.i(1), a.i(2))),
        "Eigen_getEigenvectorElement" => n(Eigen_getEigenvectorElement(a.o(0), a.i(1), a.i(2))),
        "Eigen_getEigenvector" => l(&Eigen_getEigenvector(a.o(0), a.i(1))?),
        "Eigen_getEigenvector_imag" => l(&Eigen_getEigenvector_imag(a.o(0), a.i(1))?),
        "Eigen_areAllEigenvaluesReal" => n(Eigen_areAllEigenvaluesReal(a.o(0)) as i32 as f64),
        "Eigen_sort_special" => { let mut m: Eigen = copia(a.o(0)); Eigen_sort_special(&mut m, a.b(1))?; o(m) }
        "Eigen_invertEigenvector" => { let mut m: Eigen = copia(a.o(0)); Eigen_invertEigenvector(&mut m, a.i(1))?; o(m) }
        "Eigens_alignEigenvectors" => { let mut v = [a.o::<Eigen>(1).clone(), copia(a.o::<Eigen>(0))]; Eigens_alignEigenvectors(&mut v)?; o(v[1].clone()) }
        "Eigen_extractEigenvector" => o(Eigen_extractEigenvector(a.o(0), a.i(1), a.i(2), a.i(3))?),
        "Eigen_Matrix_to_Matrix_projectColumns" => o(Eigen_Matrix_to_Matrix_projectColumns(a.o(0), a.o(1), a.i(2))?),
        "Eigen_Matrix_to_Matrix_projectRows" => o(Eigen_Matrix_to_Matrix_projectRows(a.o(0), a.o(1), a.i(2))?),
        // SVD
        "Matrix_to_SVD" => o(dSVD::SVD_createFromGeneralMatrix(&a.o::<Matrix>(0).z)?),
        "TableOfReal_to_SVD" => o(TableOfReal_to_SVD(a.o(0))?),
        "SVD_to_Matrix" => o(SVD_to_Matrix(a.o(0), a.i(1), a.i(2))?),
        "SVD_to_TableOfReal" => o(SVD_to_TableOfReal(a.o(0), a.i(1), a.i(2))?),
        "SVD_extractLeftSingularVectors" => o(SVD_extractLeftSingularVectors(a.o(0))?),
        "SVD_extractRightSingularVectors" => o(SVD_extractRightSingularVectors(a.o(0))?),
        "SVD_extractSingularValues" => o(SVD_extractSingularValues(a.o(0))?),
        "TablesOfReal_to_GSVD" => o(TablesOfReal_to_GSVD(a.o(0), a.o(1))?),
        "TablesOfReal_to_Eigen_gsvd" => o(TablesOfReal_to_Eigen_gsvd(a.o(0), a.o(1))?),
        _ if nombre.starts_with("SVD_") => {
            let me: &clases::SVD = a.o(0);
            let m = dSVD::numerica(me);
            n(match nombre {
                "SVD_getNumberOfRows" => (if m.isTransposed { m.numberOfColumns } else { m.numberOfRows }) as f64,
                "SVD_getNumberOfColumns" => (if m.isTransposed { m.numberOfRows } else { m.numberOfColumns }) as f64,
                "SVD_getRank" => SVD_getRank(&m) as f64,
                "SVD_getConditionNumber" => SVD_getConditionNumber(&m),
                "SVD_getSingularValue" => m.d[a.i(1) as usize - 1],
                "SVD_getSumOfSingularValues" => SVD_getSumOfSingularValues(&m, a.i(1), a.i(2))?,
                "SVD_getSumOfSingularValuesAsFractionOfTotal" => SVD_getSumOfSingularValuesAsFractionOfTotal(&m, a.i(1), a.i(2))?,
                "SVD_getMinimumNumberOfSingularValues" => SVD_getMinimumNumberOfSingularValues(&m, a.f(1))? as f64,
                "SVD_getShrinkageParameter" => SVD_getShrinkageParameter(&m, a.f(1)),
                "SVD_getEffectiveDegreesOfFreedom" => SVD_getEffectiveDegreesOfFreedom(&m, a.f(1)),
                _ => panic!("operación desconocida: {nombre}"),
            })
        }
        // NMF
        "Matrix_to_NMF_mu" | "Matrix_to_NMF_als" | "Matrix_to_NMF_is" => {
            praat_numeros::NUMrandom_initializeWithSeedUnsafelyButPredictably(5);
            let f = match nombre { "Matrix_to_NMF_mu" => Matrix_to_NMF_mu, "Matrix_to_NMF_als" => Matrix_to_NMF_als, _ => Matrix_to_NMF_is };
            o(f(a.o(0), a.i(1), a.i(2), a.f(3), a.f(4), kNMF_Initialization::value(&a.a[5]))?)
        }
        "NMF_getEuclideanDistance" => n(NMF_getEuclideanDistance(a.o(0), &a.o::<Matrix>(1).z)?),
        "NMF_getItakuraSaitoDivergence" => n(NMF_getItakuraSaitoDivergence(a.o(0), &a.o::<Matrix>(1).z)?),
        "NMF_improveFactorization_mu" | "NMF_improveFactorization_als" | "NMF_improveFactorization_is" => {
            let mut m: NMF = copia(a.o(0));
            let f = match nombre { "NMF_improveFactorization_mu" => NMF_improveFactorization_mu, "NMF_improveFactorization_als" => NMF_improveFactorization_als, _ => NMF_improveFactorization_is };
            f(&mut m, &a.o::<Matrix>(1).z, a.i(2), a.f(3), a.f(4))?;
            o(m)
        }
        "NMF_to_Matrix" => o(NMF_to_Matrix(a.o(0))),
        // Index
        "Strings_to_StringsIndex" => o(Strings_to_StringsIndex(a.o(0), kStrings_sorting::value(&a.a[1]))?),
        "StringsIndex_getNumberOfClasses" => n(StringsIndex_listAllClasses(a.o(0)).len() as f64),
        "StringsIndex_getClassLabelFromClassIndex" => s(StringsIndex_getClassLabelFromClassIndex(a.o(0), a.i(1))),
        "StringsIndex_getItemLabelFromItemIndex" => s(StringsIndex_getItemLabelFromItemIndex(a.o(0), a.i(1))),
        "Index_getClassIndexFromItemIndex" => n(Index_getClassIndexFromItemIndex(a.o::<StringsIndex>(0), a.i(1)) as f64),
        "StringsIndex_getClassIndexFromClassLabel" => n(StringsIndex_getClassIndexFromClassLabel(a.o(0), &a.a[1]) as f64),
        "StringsIndex_listAllClasses" => s(StringsIndex_listAllClasses(a.o(0)).join("|")),
        "Index_extractPart" => o(Index_extractPart(a.o::<StringsIndex>(0), |x| &mut x.base, a.i(1), a.i(2))?),
        "StringsIndex_to_Strings" => o(StringsIndex_to_Strings(a.o(0))),
        "Index_to_Permutation_permuteRandomly" => { praat_numeros::NUMrandom_initializeWithSeedUnsafelyButPredictably(a.i(2) as u64); l(&Index_to_Permutation_permuteRandomly(a.o::<StringsIndex>(0), a.b(1))?.p.iter().map(|x| *x as f64).collect::<Vec<_>>()) }
        // Categories
        "Strings_to_Categories" => o(Strings_to_Categories(a.o(0))?),
        "Categories_to_Strings" => o(Categories_to_Strings(a.o(0))?),
        "Categories_getNumberOfCategories" => n(a.o::<Categories>(0).items.len() as f64),
        "Categories_selectUniqueItems" => o(Categories_selectUniqueItems(a.o(0))),
        "OrderedOfString_append" => { let mut c: Categories = copia(a.o(0)); OrderedOfString_append(&mut c.items, &a.a[1]); o(c) }
        "OrderedOfString_getNumberOfDifferences" => n(OrderedOfString_getNumberOfDifferences(&a.o::<Categories>(0).items, &a.o::<Categories>(1).items)? as f64),
        "OrderedOfString_getFractionDifferent" => n(OrderedOfString_getFractionDifferent(&a.o::<Categories>(0).items, &a.o::<Categories>(1).items)?),
        "OrderedOfString_joinItems" => { let mut c: Categories = copia(a.o(0)); c.items = OrderedOfString_joinItems(&c.items, &a.o::<Categories>(1).items)?; o(Categories_to_Strings(&c)?) }
        "Collection_permuteItems_inplace" => { praat_numeros::NUMrandom_initializeWithSeedUnsafelyButPredictably(5); let mut c: Categories = copia(a.o(0)); Collection_permuteItems_inplace(&mut c.items)?; o(c) }
        // TableOfReal y Permutation
        "TableOfReal_Permutation_permuteRows" => o(TableOfReal_Permutation_permuteRows(a.o(0), a.o(1))?),
        "TableOfReal_Permutation_permuteColumns" => o(TableOfReal_Permutation_permuteColumns(a.o(0), a.o(1))?),
        "TableOfReal_to_Permutation_sortRowLabels" => o(TableOfReal_to_Permutation_sortRowLabels(a.o(0))),
        _ => super::ops_tablas::op(nombre, a),
    }
}
