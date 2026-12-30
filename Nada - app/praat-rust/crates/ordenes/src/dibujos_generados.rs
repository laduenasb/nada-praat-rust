// SPDX-License-Identifier: GPL-3.0-or-later
//! Generado por generar/ordenes.py desde los praat_*.cpp de Praat (Paul Boersma, David Weenink y otros). No editar.
#![allow(unused, clippy::all)]
use crate::{contexto::{cambia, ver, Ctx}, dibujo::{color, dibujo, h, letra, v}, Tabla};
use praat_graficos::comun::*;
pub fn apunta(t: &mut Tabla) {
    t.insert("GRAPHICS_NONE__Times", o_GRAPHICS_NONE__Times);
    t.insert("GRAPHICS_NONE__Helvetica", o_GRAPHICS_NONE__Helvetica);
    t.insert("GRAPHICS_NONE__Palatino", o_GRAPHICS_NONE__Palatino);
    t.insert("GRAPHICS_NONE__Courier", o_GRAPHICS_NONE__Courier);
    t.insert("GRAPHICS_10", o_GRAPHICS_10);
    t.insert("GRAPHICS_12", o_GRAPHICS_12);
    t.insert("GRAPHICS_14", o_GRAPHICS_14);
    t.insert("GRAPHICS_18", o_GRAPHICS_18);
    t.insert("GRAPHICS_24", o_GRAPHICS_24);
    t.insert("GRAPHICS_Font_size", o_GRAPHICS_Font_size);
    t.insert("GRAPHICS_MouseSelectsInnerViewport", o_GRAPHICS_MouseSelectsInnerViewport);
    t.insert("GRAPHICS_MouseSelectsOuterViewport", o_GRAPHICS_MouseSelectsOuterViewport);
    t.insert("GRAPHICS_SelectInnerViewport", o_GRAPHICS_SelectInnerViewport);
    t.insert("GRAPHICS_SelectOuterViewport", o_GRAPHICS_SelectOuterViewport);
    t.insert("GRAPHICS_ViewportText", o_GRAPHICS_ViewportText);
    t.insert("GRAPHICS_Solid_line", o_GRAPHICS_Solid_line);
    t.insert("GRAPHICS_Dotted_line", o_GRAPHICS_Dotted_line);
    t.insert("GRAPHICS_Dashed_line", o_GRAPHICS_Dashed_line);
    t.insert("GRAPHICS_Dashed_dotted_line", o_GRAPHICS_Dashed_dotted_line);
    t.insert("GRAPHICS_Line_width", o_GRAPHICS_Line_width);
    t.insert("GRAPHICS_Arrow_size", o_GRAPHICS_Arrow_size);
    t.insert("GRAPHICS_Speckle_size", o_GRAPHICS_Speckle_size);
    t.insert("GRAPHICS_Black", o_GRAPHICS_Black);
    t.insert("GRAPHICS_White", o_GRAPHICS_White);
    t.insert("GRAPHICS_Red", o_GRAPHICS_Red);
    t.insert("GRAPHICS_Green", o_GRAPHICS_Green);
    t.insert("GRAPHICS_Blue", o_GRAPHICS_Blue);
    t.insert("GRAPHICS_Yellow", o_GRAPHICS_Yellow);
    t.insert("GRAPHICS_Cyan", o_GRAPHICS_Cyan);
    t.insert("GRAPHICS_Magenta", o_GRAPHICS_Magenta);
    t.insert("GRAPHICS_Maroon", o_GRAPHICS_Maroon);
    t.insert("GRAPHICS_Lime", o_GRAPHICS_Lime);
    t.insert("GRAPHICS_Navy", o_GRAPHICS_Navy);
    t.insert("GRAPHICS_Teal", o_GRAPHICS_Teal);
    t.insert("GRAPHICS_Purple", o_GRAPHICS_Purple);
    t.insert("GRAPHICS_Olive", o_GRAPHICS_Olive);
    t.insert("GRAPHICS_Pink", o_GRAPHICS_Pink);
    t.insert("GRAPHICS_Silver", o_GRAPHICS_Silver);
    t.insert("GRAPHICS_Grey", o_GRAPHICS_Grey);
    t.insert("GRAPHICS_Colour", o_GRAPHICS_Colour);
    t.insert("GRAPHICS_Undo", o_GRAPHICS_Undo);
    t.insert("GRAPHICS_Erase_all", o_GRAPHICS_Erase_all);
    t.insert("GRAPHICS_Text", o_GRAPHICS_Text);
    t.insert("GRAPHICS_TextSpecial", o_GRAPHICS_TextSpecial);
    t.insert("GRAPHICS_RectangleText_MaximalFit", o_GRAPHICS_RectangleText_MaximalFit);
    t.insert("GRAPHICS_RectangleText_WrapAndTruncate", o_GRAPHICS_RectangleText_WrapAndTruncate);
    t.insert("GRAPHICS_DrawLine", o_GRAPHICS_DrawLine);
    t.insert("GRAPHICS_DrawArrow", o_GRAPHICS_DrawArrow);
    t.insert("GRAPHICS_DrawDoubleArrow", o_GRAPHICS_DrawDoubleArrow);
    t.insert("GRAPHICS_DrawRectangle", o_GRAPHICS_DrawRectangle);
    t.insert("GRAPHICS_PaintRectangle", o_GRAPHICS_PaintRectangle);
    t.insert("GRAPHICS_DrawRoundedRectangle", o_GRAPHICS_DrawRoundedRectangle);
    t.insert("GRAPHICS_PaintRoundedRectangle", o_GRAPHICS_PaintRoundedRectangle);
    t.insert("GRAPHICS_DrawArc", o_GRAPHICS_DrawArc);
    t.insert("GRAPHICS_DrawEllipse", o_GRAPHICS_DrawEllipse);
    t.insert("GRAPHICS_PaintEllipse", o_GRAPHICS_PaintEllipse);
    t.insert("GRAPHICS_DrawCircle", o_GRAPHICS_DrawCircle);
    t.insert("GRAPHICS_PaintCircle", o_GRAPHICS_PaintCircle);
    t.insert("GRAPHICS_DrawCircle_mm", o_GRAPHICS_DrawCircle_mm);
    t.insert("GRAPHICS_PaintCircle_mm", o_GRAPHICS_PaintCircle_mm);
    t.insert("GRAPHICS_InsertPictureFromFile", o_GRAPHICS_InsertPictureFromFile);
    t.insert("GRAPHICS_InsertPictureFromFile_embedded", o_GRAPHICS_InsertPictureFromFile_embedded);
    t.insert("GRAPHICS_Axes", o_GRAPHICS_Axes);
    t.insert("GRAPHICS_DrawInnerBox", o_GRAPHICS_DrawInnerBox);
    t.insert("GRAPHICS_TextLeft", o_GRAPHICS_TextLeft);
    t.insert("GRAPHICS_TextRight", o_GRAPHICS_TextRight);
    t.insert("GRAPHICS_TextTop", o_GRAPHICS_TextTop);
    t.insert("GRAPHICS_TextBottom", o_GRAPHICS_TextBottom);
    t.insert("GRAPHICS_MarksLeftEvery", o_GRAPHICS_MarksLeftEvery);
    t.insert("GRAPHICS_MarksRightEvery", o_GRAPHICS_MarksRightEvery);
    t.insert("GRAPHICS_MarksBottomEvery", o_GRAPHICS_MarksBottomEvery);
    t.insert("GRAPHICS_MarksTopEvery", o_GRAPHICS_MarksTopEvery);
    t.insert("GRAPHICS_MarksLeft", o_GRAPHICS_MarksLeft);
    t.insert("GRAPHICS_MarksRight", o_GRAPHICS_MarksRight);
    t.insert("GRAPHICS_MarksBottom", o_GRAPHICS_MarksBottom);
    t.insert("GRAPHICS_MarksTop", o_GRAPHICS_MarksTop);
    t.insert("GRAPHICS_LogarithmicMarksLeft", o_GRAPHICS_LogarithmicMarksLeft);
    t.insert("GRAPHICS_LogarithmicMarksRight", o_GRAPHICS_LogarithmicMarksRight);
    t.insert("GRAPHICS_LogarithmicMarksBottom", o_GRAPHICS_LogarithmicMarksBottom);
    t.insert("GRAPHICS_LogarithmicMarksTop", o_GRAPHICS_LogarithmicMarksTop);
    t.insert("GRAPHICS_OneMarkLeft", o_GRAPHICS_OneMarkLeft);
    t.insert("GRAPHICS_OneMarkRight", o_GRAPHICS_OneMarkRight);
    t.insert("GRAPHICS_OneMarkTop", o_GRAPHICS_OneMarkTop);
    t.insert("GRAPHICS_OneMarkBottom", o_GRAPHICS_OneMarkBottom);
    t.insert("GRAPHICS_OneLogarithmicMarkLeft", o_GRAPHICS_OneLogarithmicMarkLeft);
    t.insert("GRAPHICS_OneLogarithmicMarkRight", o_GRAPHICS_OneLogarithmicMarkRight);
    t.insert("GRAPHICS_OneLogarithmicMarkTop", o_GRAPHICS_OneLogarithmicMarkTop);
    t.insert("GRAPHICS_OneLogarithmicMarkBottom", o_GRAPHICS_OneLogarithmicMarkBottom);
    t.insert("GRAPHICS_HorizontalMmToWorldCoordinates", o_GRAPHICS_HorizontalMmToWorldCoordinates);
    t.insert("GRAPHICS_HorizontalWorldCoordinatesToMm", o_GRAPHICS_HorizontalWorldCoordinatesToMm);
    t.insert("GRAPHICS_VerticalMmToWorldCoordinates", o_GRAPHICS_VerticalMmToWorldCoordinates);
    t.insert("GRAPHICS_VerticalWorldCoordinatesToMm", o_GRAPHICS_VerticalWorldCoordinatesToMm);
    t.insert("GRAPHICS_TextWidth_worldCoordinates", o_GRAPHICS_TextWidth_worldCoordinates);
    t.insert("GRAPHICS_TextWidth_mm", o_GRAPHICS_TextWidth_mm);
    t.insert("GRAPHICS_PostScriptTextWidth_worldCoordinates", o_GRAPHICS_PostScriptTextWidth_worldCoordinates);
    t.insert("GRAPHICS_PostScriptTextWidth_mm", o_GRAPHICS_PostScriptTextWidth_mm);
    t.insert("GRAPHICS_Picture_settings_report", o_GRAPHICS_Picture_settings_report);
    t.insert("GRAPHICS_ERP_draw", o_GRAPHICS_ERP_draw);
    t.insert("GRAPHICS_ERP_drawScalp", o_GRAPHICS_ERP_drawScalp);
    t.insert("GRAPHICS_ERP_drawScalp_colour", o_GRAPHICS_ERP_drawScalp_colour);
    t.insert("GRAPHICS_ERP_drawScalp_garnish", o_GRAPHICS_ERP_drawScalp_garnish);
    t.insert("GRAPHICS_EACH__FFNet_drawTopology", o_GRAPHICS_EACH__FFNet_drawTopology);
    t.insert("GRAPHICS_EACH__FFNet_drawWeights", o_GRAPHICS_EACH__FFNet_drawWeights);
    t.insert("GRAPHICS_EACH__FFNet_drawWeightsToLayer", o_GRAPHICS_EACH__FFNet_drawWeightsToLayer);
    t.insert("GRAPHICS_ONE_AND_ONE__FFNet_Eigen_drawIntersection", o_GRAPHICS_ONE_AND_ONE__FFNet_Eigen_drawIntersection);
    t.insert("GRAPHICS_ONE_AND_ONE__FFNet_PatternList_drawActivation", o_GRAPHICS_ONE_AND_ONE__FFNet_PatternList_drawActivation);
    t.insert("GRAPHICS_ONE_AND_ONE__FFNet_PCA_drawDecisionPlaneInEigenspace", o_GRAPHICS_ONE_AND_ONE__FFNet_PCA_drawDecisionPlaneInEigenspace);
    t.insert("GRAPHICS_EACH__CPP_draw", o_GRAPHICS_EACH__CPP_draw);
    t.insert("GRAPHICS_EACH__FormantPath_drawAsGrid", o_GRAPHICS_EACH__FormantPath_drawAsGrid);
    t.insert("GRAPHICS_EACH__Cepstrum_drawLinear", o_GRAPHICS_EACH__Cepstrum_drawLinear);
    t.insert("GRAPHICS_EACH__PowerCepstrum_draw", o_GRAPHICS_EACH__PowerCepstrum_draw);
    t.insert("GRAPHICS_EACH__PowerCepstrum_drawTrendLine", o_GRAPHICS_EACH__PowerCepstrum_drawTrendLine);
    t.insert("GRAPHICS_EACH__old_PowerCepstrogram_paint", o_GRAPHICS_EACH__old_PowerCepstrogram_paint);
    t.insert("GRAPHICS_EACH__PowerCepstrogram_paint", o_GRAPHICS_EACH__PowerCepstrogram_paint);
    t.insert("GRAPHICS_EACH__LineSpectralFrequencies_drawFrequencies", o_GRAPHICS_EACH__LineSpectralFrequencies_drawFrequencies);
    t.insert("GRAPHICS_EACH__LPC_drawGain", o_GRAPHICS_EACH__LPC_drawGain);
    t.insert("GRAPHICS_EACH__LPC_drawPoles", o_GRAPHICS_EACH__LPC_drawPoles);
    t.insert("GRAPHICS_EACH__VocalTract_drawSegments", o_GRAPHICS_EACH__VocalTract_drawSegments);
    t.insert("GRAPHICS_Artword_draw", o_GRAPHICS_Artword_draw);
    t.insert("GRAPHICS_Art_Speaker_draw", o_GRAPHICS_Art_Speaker_draw);
    t.insert("GRAPHICS_Art_Speaker_fillInnerContour", o_GRAPHICS_Art_Speaker_fillInnerContour);
    t.insert("GRAPHICS_Art_Speaker_drawMesh", o_GRAPHICS_Art_Speaker_drawMesh);
    t.insert("GRAPHICS_VocalTract_draw", o_GRAPHICS_VocalTract_draw);
    t.insert("GRAPHICS_EACH__DataModeler_speckle", o_GRAPHICS_EACH__DataModeler_speckle);
    t.insert("GRAPHICS_EACH__DataModeler_drawModel", o_GRAPHICS_EACH__DataModeler_drawModel);
    t.insert("GRAPHICS_EACH__DataModeler_drawEstimatedTrack", o_GRAPHICS_EACH__DataModeler_drawEstimatedTrack);
    t.insert("GRAPHICS_EACH__DataModeler_drawResiduals", o_GRAPHICS_EACH__DataModeler_drawResiduals);
    t.insert("GRAPHICS_EACH__FormantModeler_drawEstimatedTracks", o_GRAPHICS_EACH__FormantModeler_drawEstimatedTracks);
    t.insert("GRAPHICS_EACH__FormantModeler_drawTracks", o_GRAPHICS_EACH__FormantModeler_drawTracks);
    t.insert("GRAPHICS_EACH__FormantModeler_speckle", o_GRAPHICS_EACH__FormantModeler_speckle);
    t.insert("GRAPHICS_EACH__FormantModeler_drawOutliersMarked", o_GRAPHICS_EACH__FormantModeler_drawOutliersMarked);
    t.insert("GRAPHICS_EACH__FormantModeler_drawVariancesOfShiftedTracks", o_GRAPHICS_EACH__FormantModeler_drawVariancesOfShiftedTracks);
    t.insert("GRAPHICS_EACH__FormantModeler_drawCumulativeChisqScores", o_GRAPHICS_EACH__FormantModeler_drawCumulativeChisqScores);
    t.insert("GRAPHICS_EACH__FormantModeler_normalProbabilityPlot", o_GRAPHICS_EACH__FormantModeler_normalProbabilityPlot);
    t.insert("GRAPHICS_EACH__FormantModeler_drawBasisFunction", o_GRAPHICS_EACH__FormantModeler_drawBasisFunction);
    t.insert("GRAPHICS_EACH__BarkFilter_drawSpectrum", o_GRAPHICS_EACH__BarkFilter_drawSpectrum);
    t.insert("GRAPHICS_EACH__BarkFilter_drawSekeyHansonFilterFunctions", o_GRAPHICS_EACH__BarkFilter_drawSekeyHansonFilterFunctions);
    t.insert("GRAPHICS_EACH__BarkSpectrogram_drawSekeyHansonAuditoryFilters", o_GRAPHICS_EACH__BarkSpectrogram_drawSekeyHansonAuditoryFilters);
    t.insert("GRAPHICS_EACH__BarkFilter_paint", o_GRAPHICS_EACH__BarkFilter_paint);
    t.insert("GRAPHICS_EACH__CC_paint", o_GRAPHICS_EACH__CC_paint);
    t.insert("GRAPHICS_EACH__CC_drawC0", o_GRAPHICS_EACH__CC_drawC0);
    t.insert("GRAPHICS_EACH__CCA_drawEigenvector", o_GRAPHICS_EACH__CCA_drawEigenvector);
    t.insert("GRAPHICS_EACH__Confusion_drawAsNumbers", o_GRAPHICS_EACH__Confusion_drawAsNumbers);
    t.insert("GRAPHICS_ONE_AND_ONE__Confusion_Matrix_draw", o_GRAPHICS_ONE_AND_ONE__Confusion_Matrix_draw);
    t.insert("GRAPHICS_EACH__Discriminant_drawEigenvalues", o_GRAPHICS_EACH__Discriminant_drawEigenvalues);
    t.insert("GRAPHICS_EACH__Discriminant_drawEigenvector", o_GRAPHICS_EACH__Discriminant_drawEigenvector);
    t.insert("GRAPHICS_EACH__Discriminant_drawSigmaEllipses", o_GRAPHICS_EACH__Discriminant_drawSigmaEllipses);
    t.insert("GRAPHICS_EACH__Discriminant_drawOneSigmaEllipse", o_GRAPHICS_EACH__Discriminant_drawOneSigmaEllipse);
    t.insert("GRAPHICS_EACH__Discriminant_drawConfidenceEllipses", o_GRAPHICS_EACH__Discriminant_drawConfidenceEllipses);
    t.insert("GRAPHICS_EACH__Discriminant_drawOneConfidenceEllipse", o_GRAPHICS_EACH__Discriminant_drawOneConfidenceEllipse);
    t.insert("GRAPHICS_TWO_AND_ONE__DTW_Sounds_draw", o_GRAPHICS_TWO_AND_ONE__DTW_Sounds_draw);
    t.insert("GRAPHICS_TWO_AND_ONE__DTW_Sounds_drawWarp_x", o_GRAPHICS_TWO_AND_ONE__DTW_Sounds_drawWarp_x);
    t.insert("GRAPHICS_EACH__DTW_drawPath", o_GRAPHICS_EACH__DTW_drawPath);
    t.insert("GRAPHICS_EACH__DTW_drawDistancesAlongPath", o_GRAPHICS_EACH__DTW_drawDistancesAlongPath);
    t.insert("GRAPHICS_EACH__DTW_paintDistances", o_GRAPHICS_EACH__DTW_paintDistances);
    t.insert("GRAPHICS_EACH__DTW_drawWarp_x", o_GRAPHICS_EACH__DTW_drawWarp_x);
    t.insert("GRAPHICS_EACH__DTW_drawWarp_y", o_GRAPHICS_EACH__DTW_drawWarp_y);
    t.insert("GRAPHICS_EACH__EditDistanceTable_draw", o_GRAPHICS_EACH__EditDistanceTable_draw);
    t.insert("GRAPHICS_EACH__EditDistanceTable_drawEditOperations", o_GRAPHICS_EACH__EditDistanceTable_drawEditOperations);
    t.insert("GRAPHICS_EACH__Eigen_drawEigenvalues", o_GRAPHICS_EACH__Eigen_drawEigenvalues);
    t.insert("GRAPHICS_EACH__Eigen_drawEigenvector", o_GRAPHICS_EACH__Eigen_drawEigenvector);
    t.insert("GRAPHICS_EACH__FilterBank_drawFilters", o_GRAPHICS_EACH__FilterBank_drawFilters);
    t.insert("GRAPHICS_EACH__FilterBank_drawOneContour", o_GRAPHICS_EACH__FilterBank_drawOneContour);
    t.insert("GRAPHICS_EACH__FilterBank_drawContours", o_GRAPHICS_EACH__FilterBank_drawContours);
    t.insert("GRAPHICS_EACH__FilterBank_drawFrequencyScales", o_GRAPHICS_EACH__FilterBank_drawFrequencyScales);
    t.insert("GRAPHICS_EACH__MelSpectrogram_drawFrequencyScale", o_GRAPHICS_EACH__MelSpectrogram_drawFrequencyScale);
    t.insert("GRAPHICS_EACH__BarkSpectrogram_drawFrequencyScale", o_GRAPHICS_EACH__BarkSpectrogram_drawFrequencyScale);
    t.insert("GRAPHICS_EACH__MelSpectrogram_paintImage", o_GRAPHICS_EACH__MelSpectrogram_paintImage);
    t.insert("GRAPHICS_EACH__BarkSpectrogram_paintImage", o_GRAPHICS_EACH__BarkSpectrogram_paintImage);
    t.insert("GRAPHICS_EACH__FilterBank_paintImage", o_GRAPHICS_EACH__FilterBank_paintImage);
    t.insert("GRAPHICS_EACH__FilterBank_paintContours", o_GRAPHICS_EACH__FilterBank_paintContours);
    t.insert("GRAPHICS_EACH__FilterBank_paintCells", o_GRAPHICS_EACH__FilterBank_paintCells);
    t.insert("GRAPHICS_EACH__FilterBank_paintSurface", o_GRAPHICS_EACH__FilterBank_paintSurface);
    t.insert("GRAPHICS_EACH__FormantFilter_drawFilterFunctions", o_GRAPHICS_EACH__FormantFilter_drawFilterFunctions);
    t.insert("GRAPHICS_EACH__FormantFilter_drawSpectrum_slice", o_GRAPHICS_EACH__FormantFilter_drawSpectrum_slice);
    t.insert("GRAPHICS_EACH__old_FormantGrid_draw", o_GRAPHICS_EACH__old_FormantGrid_draw);
    t.insert("GRAPHICS_EACH__FormantGrid_draw", o_GRAPHICS_EACH__FormantGrid_draw);
    t.insert("GRAPHICS_EACH__FunctionSeries_draw", o_GRAPHICS_EACH__FunctionSeries_draw);
    t.insert("GRAPHICS_EACH__FunctionSeries_drawBasisFunction", o_GRAPHICS_EACH__FunctionSeries_drawBasisFunction);
    t.insert("GRAPHICS_EACH__Matrix_drawAsSquares", o_GRAPHICS_EACH__Matrix_drawAsSquares);
    t.insert("GRAPHICS_EACH__Matrix_drawDistribution", o_GRAPHICS_EACH__Matrix_drawDistribution);
    t.insert("GRAPHICS_EACH__Matrix_drawCumulativeDistribution", o_GRAPHICS_EACH__Matrix_drawCumulativeDistribution);
    t.insert("GRAPHICS_EACH__Matrix_scatterPlot", o_GRAPHICS_EACH__Matrix_scatterPlot);
    t.insert("GRAPHICS_EACH__MelFilter_drawFilterFunctions", o_GRAPHICS_EACH__MelFilter_drawFilterFunctions);
    t.insert("GRAPHICS_EACH__MelSpectrogram_drawTriangularFilterFunctions", o_GRAPHICS_EACH__MelSpectrogram_drawTriangularFilterFunctions);
    t.insert("GRAPHICS_EACH__MelFilter_drawSpectrum", o_GRAPHICS_EACH__MelFilter_drawSpectrum);
    t.insert("GRAPHICS_EACH__MelSpectrogram_drawSpectrumAtNearestTimeSlice", o_GRAPHICS_EACH__MelSpectrogram_drawSpectrumAtNearestTimeSlice);
    t.insert("GRAPHICS_EACH__BarkSpectrogram_drawSpectrumAtNearestTimeSlice", o_GRAPHICS_EACH__BarkSpectrogram_drawSpectrumAtNearestTimeSlice);
    t.insert("GRAPHICS_EACH__MelFilter_paint", o_GRAPHICS_EACH__MelFilter_paint);
    t.insert("GRAPHICS_EACH__NMF_paintFeatures", o_GRAPHICS_EACH__NMF_paintFeatures);
    t.insert("GRAPHICS_EACH__NMF_paintWeights", o_GRAPHICS_EACH__NMF_paintWeights);
    t.insert("GRAPHICS_EACH__PatternList_draw", o_GRAPHICS_EACH__PatternList_draw);
    t.insert("GRAPHICS_EACH__Permutation_drawAsLine", o_GRAPHICS_EACH__Permutation_drawAsLine);
    t.insert("GRAPHICS_ONE_AND_ONE__Polygon_Categories_draw", o_GRAPHICS_ONE_AND_ONE__Polygon_Categories_draw);
    t.insert("GRAPHICS_EACH__Roots_draw", o_GRAPHICS_EACH__Roots_draw);
    t.insert("GRAPHICS_EACH__Sound_drawWhere", o_GRAPHICS_EACH__Sound_drawWhere);
    t.insert("GRAPHICS_EACH__Sound_paintWhere", o_GRAPHICS_EACH__Sound_paintWhere);
    t.insert("GRAPHICS_TWO__Sounds_paintEnclosed", o_GRAPHICS_TWO__Sounds_paintEnclosed);
    t.insert("GRAPHICS_EACH__Spectrogram_drawLongtermSpectralFlatness", o_GRAPHICS_EACH__Spectrogram_drawLongtermSpectralFlatness);
    t.insert("GRAPHICS_EACH__Spectrum_drawPhases", o_GRAPHICS_EACH__Spectrum_drawPhases);
    t.insert("GRAPHICS_EACH__Spline_drawKnots", o_GRAPHICS_EACH__Spline_drawKnots);
    t.insert("GRAPHICS_EACH__SSCP_drawConfidenceEllipse", o_GRAPHICS_EACH__SSCP_drawConfidenceEllipse);
    t.insert("GRAPHICS_EACH__SSCP_drawSigmaEllipse", o_GRAPHICS_EACH__SSCP_drawSigmaEllipse);
    t.insert("GRAPHICS_EACH__Table_scatterPlotWhere", o_GRAPHICS_EACH__Table_scatterPlotWhere);
    t.insert("GRAPHICS_EACH__Table_scatterPlotMarkWhere", o_GRAPHICS_EACH__Table_scatterPlotMarkWhere);
    t.insert("GRAPHICS_EACH__Table_barPlotWhere", o_GRAPHICS_EACH__Table_barPlotWhere);
    t.insert("GRAPHICS_EACH__Table_barPlot", o_GRAPHICS_EACH__Table_barPlot);
    t.insert("GRAPHICS_EACH__Table_LineGraphWhere", o_GRAPHICS_EACH__Table_LineGraphWhere);
    t.insert("GRAPHICS_EACH__Table_LineGraph_old", o_GRAPHICS_EACH__Table_LineGraph_old);
    t.insert("GRAPHICS_EACH__Table_LineGraph", o_GRAPHICS_EACH__Table_LineGraph);
    t.insert("GRAPHICS_EACH__Table_boxPlots", o_GRAPHICS_EACH__Table_boxPlots);
    t.insert("GRAPHICS_EACH__Table_boxPlotsWhere", o_GRAPHICS_EACH__Table_boxPlotsWhere);
    t.insert("GRAPHICS_EACH__Table_drawEllipseWhere", o_GRAPHICS_EACH__Table_drawEllipseWhere);
    t.insert("GRAPHICS_EACH__Table_drawEllipses", o_GRAPHICS_EACH__Table_drawEllipses);
    t.insert("GRAPHICS_EACH__Table_drawEllipsesWhere", o_GRAPHICS_EACH__Table_drawEllipsesWhere);
    t.insert("GRAPHICS_EACH__Table_normalProbabilityPlot", o_GRAPHICS_EACH__Table_normalProbabilityPlot);
    t.insert("GRAPHICS_EACH__Table_normalProbabilityPlotWhere", o_GRAPHICS_EACH__Table_normalProbabilityPlotWhere);
    t.insert("GRAPHICS_EACH__Table_quantileQuantilePlot", o_GRAPHICS_EACH__Table_quantileQuantilePlot);
    t.insert("GRAPHICS_EACH__Table_quantileQuantilePlot_betweenLevels", o_GRAPHICS_EACH__Table_quantileQuantilePlot_betweenLevels);
    t.insert("GRAPHICS_EACH__Table_lagPlot", o_GRAPHICS_EACH__Table_lagPlot);
    t.insert("GRAPHICS_EACH__Table_lagPlotWhere", o_GRAPHICS_EACH__Table_lagPlotWhere);
    t.insert("GRAPHICS_EACH__Table_distributionPlot", o_GRAPHICS_EACH__Table_distributionPlot);
    t.insert("GRAPHICS_EACH__Table_distributionPlotWhere", o_GRAPHICS_EACH__Table_distributionPlotWhere);
    t.insert("GRAPHICS_EACH__Table_horizontalErrorBarsPlot", o_GRAPHICS_EACH__Table_horizontalErrorBarsPlot);
    t.insert("GRAPHICS_EACH__Table_horizontalErrorBarsPlotWhere", o_GRAPHICS_EACH__Table_horizontalErrorBarsPlotWhere);
    t.insert("GRAPHICS_EACH__Table_verticalErrorBarsPlot", o_GRAPHICS_EACH__Table_verticalErrorBarsPlot);
    t.insert("GRAPHICS_EACH__Table_verticalErrorBarsPlotWhere", o_GRAPHICS_EACH__Table_verticalErrorBarsPlotWhere);
    t.insert("GRAPHICS_EACH__TableOfReal_drawAsScalableSquares", o_GRAPHICS_EACH__TableOfReal_drawAsScalableSquares);
    t.insert("GRAPHICS_EACH__TableOfReal_drawScatterPlot", o_GRAPHICS_EACH__TableOfReal_drawScatterPlot);
    t.insert("GRAPHICS_EACH__TableOfReal_drawScatterPlotMatrix", o_GRAPHICS_EACH__TableOfReal_drawScatterPlotMatrix);
    t.insert("GRAPHICS_EACH__TableOfReal_drawBiplot", o_GRAPHICS_EACH__TableOfReal_drawBiplot);
    t.insert("GRAPHICS_EACH__TableOfReal_drawVectors", o_GRAPHICS_EACH__TableOfReal_drawVectors);
    t.insert("GRAPHICS_EACH__TableOfReal_drawRowAsHistogram", o_GRAPHICS_EACH__TableOfReal_drawRowAsHistogram);
    t.insert("GRAPHICS_EACH__TableOfReal_drawRowsAsHistogram", o_GRAPHICS_EACH__TableOfReal_drawRowsAsHistogram);
    t.insert("GRAPHICS_EACH__TableOfReal_drawBoxPlots", o_GRAPHICS_EACH__TableOfReal_drawBoxPlots);
    t.insert("GRAPHICS_EACH__TableOfReal_drawColumnAsDistribution", o_GRAPHICS_EACH__TableOfReal_drawColumnAsDistribution);
    t.insert("GRAPHICS_EACH__GaussianMixture_drawConcentrationEllipses", o_GRAPHICS_EACH__GaussianMixture_drawConcentrationEllipses);
    t.insert("GRAPHICS_ONE_AND_ONE__GaussianMixture_PCA_drawConcentrationEllipses", o_GRAPHICS_ONE_AND_ONE__GaussianMixture_PCA_drawConcentrationEllipses);
    t.insert("GRAPHICS_EACH__GaussianMixture_drawMarginalPdf", o_GRAPHICS_EACH__GaussianMixture_drawMarginalPdf);
    t.insert("GRAPHICS_ONE_AND_ONE__GaussianMixture_PCA_drawMarginalPdf", o_GRAPHICS_ONE_AND_ONE__GaussianMixture_PCA_drawMarginalPdf);
    t.insert("GRAPHICS_EACH__HMM_draw", o_GRAPHICS_EACH__HMM_draw);
    t.insert("GRAPHICS_ONE_AND_ONE__HMM_HMMStateSequence_drawTrellis", o_GRAPHICS_ONE_AND_ONE__HMM_HMMStateSequence_drawTrellis);
    t.insert("GRAPHICS_NONE__HMM_drawForwardProbabilitiesIllustration", o_GRAPHICS_NONE__HMM_drawForwardProbabilitiesIllustration);
    t.insert("GRAPHICS_NONE__HMM_drawBackwardProbabilitiesIllustration", o_GRAPHICS_NONE__HMM_drawBackwardProbabilitiesIllustration);
    t.insert("GRAPHICS_NONE__HMM_drawForwardAndBackwardProbabilitiesIllustration", o_GRAPHICS_NONE__HMM_drawForwardAndBackwardProbabilitiesIllustration);
    t.insert("GRAPHICS_EACH__KlattGrid_draw", o_GRAPHICS_EACH__KlattGrid_draw);
    t.insert("GRAPHICS_EACH__KlattGrid_drawVocalTract", o_GRAPHICS_EACH__KlattGrid_drawVocalTract);
    t.insert("GRAPHICS_EACH__KlattGrid_drawPhonation", o_GRAPHICS_EACH__KlattGrid_drawPhonation);
    t.insert("GRAPHICS_EACH__KlattGrid_drawFrication", o_GRAPHICS_EACH__KlattGrid_drawFrication);
    t.insert("GRAPHICS_NONE__drawSplines", o_GRAPHICS_NONE__drawSplines);
    t.insert("GRAPHICS_NONE__drawMDSClassRelations", o_GRAPHICS_NONE__drawMDSClassRelations);
    t.insert("GRAPHICS_EACH__Configuration_draw", o_GRAPHICS_EACH__Configuration_draw);
    t.insert("GRAPHICS_EACH__Configuration_drawSigmaEllipses", o_GRAPHICS_EACH__Configuration_drawSigmaEllipses);
    t.insert("GRAPHICS_EACH__Configuration_drawOneSigmaEllipse", o_GRAPHICS_EACH__Configuration_drawOneSigmaEllipse);
    t.insert("GRAPHICS_EACH__Configuration_drawConfidenceEllipses", o_GRAPHICS_EACH__Configuration_drawConfidenceEllipses);
    t.insert("GRAPHICS_EACH__Configuration_drawOneConfidenceEllipse", o_GRAPHICS_EACH__Configuration_drawOneConfidenceEllipse);
    t.insert("GRAPHICS_ONE_AND_ONE__Dissimilarity_Configuration_drawShepardDiagram", o_GRAPHICS_ONE_AND_ONE__Dissimilarity_Configuration_drawShepardDiagram);
    t.insert("GRAPHICS_ONE_AND_ONE__Dissimilarity_Configuration_drawAbsoluteRegression", o_GRAPHICS_ONE_AND_ONE__Dissimilarity_Configuration_drawAbsoluteRegression);
    t.insert("GRAPHICS_ONE_AND_ONE__Dissimilarity_Configuration_drawRatioRegression", o_GRAPHICS_ONE_AND_ONE__Dissimilarity_Configuration_drawRatioRegression);
    t.insert("GRAPHICS_ONE_AND_ONE__Dissimilarity_Configuration_drawIntervalRegression", o_GRAPHICS_ONE_AND_ONE__Dissimilarity_Configuration_drawIntervalRegression);
    t.insert("GRAPHICS_ONE_AND_ONE__Dissimilarity_Configuration_drawMonotoneRegression", o_GRAPHICS_ONE_AND_ONE__Dissimilarity_Configuration_drawMonotoneRegression);
    t.insert("GRAPHICS_ONE_AND_ONE__Dissimilarity_Configuration_drawISplineRegression", o_GRAPHICS_ONE_AND_ONE__Dissimilarity_Configuration_drawISplineRegression);
    t.insert("GRAPHICS_ONE_AND_ONE__Distance_Configuration_drawScatterDiagram", o_GRAPHICS_ONE_AND_ONE__Distance_Configuration_drawScatterDiagram);
    t.insert("GRAPHICS_ONE_AND_ONE__Distance_Dissimilarity_drawShepardDiagram", o_GRAPHICS_ONE_AND_ONE__Distance_Dissimilarity_drawShepardDiagram);
    t.insert("GRAPHICS_EACH__Salience_draw", o_GRAPHICS_EACH__Salience_draw);
    t.insert("GRAPHICS_EACH__ConstantQLog2FSpectrogram_paint", o_GRAPHICS_EACH__ConstantQLog2FSpectrogram_paint);
    t.insert("GRAPHICS_EACH__GaborSpectrogram_paint", o_GRAPHICS_EACH__GaborSpectrogram_paint);
    t.insert("GRAPHICS_Matrix_drawRows", o_GRAPHICS_Matrix_drawRows);
    t.insert("GRAPHICS_Matrix_drawOneContour", o_GRAPHICS_Matrix_drawOneContour);
    t.insert("GRAPHICS_Matrix_drawContours", o_GRAPHICS_Matrix_drawContours);
    t.insert("GRAPHICS_Matrix_paintImage", o_GRAPHICS_Matrix_paintImage);
    t.insert("GRAPHICS_Matrix_paintContours", o_GRAPHICS_Matrix_paintContours);
    t.insert("GRAPHICS_Matrix_paintCells", o_GRAPHICS_Matrix_paintCells);
    t.insert("GRAPHICS_Matrix_paintSurface", o_GRAPHICS_Matrix_paintSurface);
    t.insert("GRAPHICS_Photo_paintCells", o_GRAPHICS_Photo_paintCells);
    t.insert("GRAPHICS_Photo_paintImage", o_GRAPHICS_Photo_paintImage);
    t.insert("GRAPHICS_Movie_paintOneImage", o_GRAPHICS_Movie_paintOneImage);
    t.insert("GRAPHICS_EACH__old_Sound_draw", o_GRAPHICS_EACH__old_Sound_draw);
    t.insert("GRAPHICS_EACH__Sound_draw", o_GRAPHICS_EACH__Sound_draw);
    t.insert("GRAPHICS_TextGrid_Pitch_draw", o_GRAPHICS_TextGrid_Pitch_draw);
    t.insert("GRAPHICS_TextGrid_Pitch_drawErb", o_GRAPHICS_TextGrid_Pitch_drawErb);
    t.insert("GRAPHICS_TextGrid_Pitch_drawLogarithmic", o_GRAPHICS_TextGrid_Pitch_drawLogarithmic);
    t.insert("GRAPHICS_TextGrid_Pitch_drawMel", o_GRAPHICS_TextGrid_Pitch_drawMel);
    t.insert("GRAPHICS_TextGrid_Pitch_drawSemitones", o_GRAPHICS_TextGrid_Pitch_drawSemitones);
    t.insert("GRAPHICS_TextGrid_Pitch_drawSeparately", o_GRAPHICS_TextGrid_Pitch_drawSeparately);
    t.insert("GRAPHICS_TextGrid_Pitch_drawSeparatelyErb", o_GRAPHICS_TextGrid_Pitch_drawSeparatelyErb);
    t.insert("GRAPHICS_TextGrid_Pitch_drawSeparatelyLogarithmic", o_GRAPHICS_TextGrid_Pitch_drawSeparatelyLogarithmic);
    t.insert("GRAPHICS_TextGrid_Pitch_drawSeparatelyMel", o_GRAPHICS_TextGrid_Pitch_drawSeparatelyMel);
    t.insert("GRAPHICS_TextGrid_Pitch_drawSeparatelySemitones", o_GRAPHICS_TextGrid_Pitch_drawSeparatelySemitones);
    t.insert("GRAPHICS_TextGrid_Pitch_speckle", o_GRAPHICS_TextGrid_Pitch_speckle);
    t.insert("GRAPHICS_TextGrid_Pitch_speckleErb", o_GRAPHICS_TextGrid_Pitch_speckleErb);
    t.insert("GRAPHICS_TextGrid_Pitch_speckleLogarithmic", o_GRAPHICS_TextGrid_Pitch_speckleLogarithmic);
    t.insert("GRAPHICS_TextGrid_Pitch_speckleMel", o_GRAPHICS_TextGrid_Pitch_speckleMel);
    t.insert("GRAPHICS_TextGrid_Pitch_speckleSemitones", o_GRAPHICS_TextGrid_Pitch_speckleSemitones);
    t.insert("GRAPHICS_TextGrid_Pitch_speckleSeparately", o_GRAPHICS_TextGrid_Pitch_speckleSeparately);
    t.insert("GRAPHICS_TextGrid_Pitch_speckleSeparatelyErb", o_GRAPHICS_TextGrid_Pitch_speckleSeparatelyErb);
    t.insert("GRAPHICS_TextGrid_Pitch_speckleSeparatelyLogarithmic", o_GRAPHICS_TextGrid_Pitch_speckleSeparatelyLogarithmic);
    t.insert("GRAPHICS_TextGrid_Pitch_speckleSeparatelyMel", o_GRAPHICS_TextGrid_Pitch_speckleSeparatelyMel);
    t.insert("GRAPHICS_TextGrid_Pitch_speckleSeparatelySemitones", o_GRAPHICS_TextGrid_Pitch_speckleSeparatelySemitones);
    t.insert("GRAPHICS_TextGrid_Sound_draw", o_GRAPHICS_TextGrid_Sound_draw);
    t.insert("GRAPHICS_TextGrid_draw", o_GRAPHICS_TextGrid_draw);
    t.insert("GRAPHICS_FormantTier_speckle", o_GRAPHICS_FormantTier_speckle);
    t.insert("GRAPHICS_old_PitchTier_draw", o_GRAPHICS_old_PitchTier_draw);
    t.insert("GRAPHICS_PitchTier_draw", o_GRAPHICS_PitchTier_draw);
    t.insert("GRAPHICS_PointProcess_draw", o_GRAPHICS_PointProcess_draw);
    t.insert("GRAPHICS_old_SpectrumTier_draw", o_GRAPHICS_old_SpectrumTier_draw);
    t.insert("GRAPHICS_SpectrumTier_draw", o_GRAPHICS_SpectrumTier_draw);
    t.insert("GRAPHICS_Cochleagram_paint", o_GRAPHICS_Cochleagram_paint);
    t.insert("GRAPHICS_Excitation_draw", o_GRAPHICS_Excitation_draw);
    t.insert("GRAPHICS_Formant_drawSpeckles", o_GRAPHICS_Formant_drawSpeckles);
    t.insert("GRAPHICS_Formant_drawTracks", o_GRAPHICS_Formant_drawTracks);
    t.insert("GRAPHICS_Formant_scatterPlot", o_GRAPHICS_Formant_scatterPlot);
    t.insert("GRAPHICS_Harmonicity_draw", o_GRAPHICS_Harmonicity_draw);
    t.insert("GRAPHICS_Intensity_draw", o_GRAPHICS_Intensity_draw);
    t.insert("GRAPHICS_Pitch_Intensity_draw", o_GRAPHICS_Pitch_Intensity_draw);
    t.insert("GRAPHICS_old_Ltas_draw", o_GRAPHICS_old_Ltas_draw);
    t.insert("GRAPHICS_Ltas_draw", o_GRAPHICS_Ltas_draw);
    t.insert("GRAPHICS_ParamCurve_draw", o_GRAPHICS_ParamCurve_draw);
    t.insert("GRAPHICS_Pitch_draw", o_GRAPHICS_Pitch_draw);
    t.insert("GRAPHICS_Pitch_drawErb", o_GRAPHICS_Pitch_drawErb);
    t.insert("GRAPHICS_Pitch_drawLogarithmic", o_GRAPHICS_Pitch_drawLogarithmic);
    t.insert("GRAPHICS_Pitch_drawMel", o_GRAPHICS_Pitch_drawMel);
    t.insert("GRAPHICS_Pitch_drawSemitones100", o_GRAPHICS_Pitch_drawSemitones100);
    t.insert("GRAPHICS_Pitch_drawSemitones200", o_GRAPHICS_Pitch_drawSemitones200);
    t.insert("GRAPHICS_Pitch_drawSemitones440", o_GRAPHICS_Pitch_drawSemitones440);
    t.insert("GRAPHICS_Pitch_speckle", o_GRAPHICS_Pitch_speckle);
    t.insert("GRAPHICS_Pitch_speckleErb", o_GRAPHICS_Pitch_speckleErb);
    t.insert("GRAPHICS_Pitch_speckleLogarithmic", o_GRAPHICS_Pitch_speckleLogarithmic);
    t.insert("GRAPHICS_Pitch_speckleMel", o_GRAPHICS_Pitch_speckleMel);
    t.insert("GRAPHICS_Pitch_speckleSemitones100", o_GRAPHICS_Pitch_speckleSemitones100);
    t.insert("GRAPHICS_Pitch_speckleSemitones200", o_GRAPHICS_Pitch_speckleSemitones200);
    t.insert("GRAPHICS_Pitch_speckleSemitones440", o_GRAPHICS_Pitch_speckleSemitones440);
    t.insert("GRAPHICS_old_PitchTier_Pitch_draw", o_GRAPHICS_old_PitchTier_Pitch_draw);
    t.insert("GRAPHICS_PitchTier_Pitch_draw", o_GRAPHICS_PitchTier_Pitch_draw);
    t.insert("GRAPHICS_Polygon_draw", o_GRAPHICS_Polygon_draw);
    t.insert("GRAPHICS_Polygon_drawCircles", o_GRAPHICS_Polygon_drawCircles);
    t.insert("GRAPHICS_Polygon_drawClosed", o_GRAPHICS_Polygon_drawClosed);
    t.insert("GRAPHICS_Polygons_drawConnection", o_GRAPHICS_Polygons_drawConnection);
    t.insert("GRAPHICS_Polygon_paint", o_GRAPHICS_Polygon_paint);
    t.insert("GRAPHICS_Polygon_paintCircles", o_GRAPHICS_Polygon_paintCircles);
    t.insert("GRAPHICS_Spectrogram_paint", o_GRAPHICS_Spectrogram_paint);
    t.insert("GRAPHICS_Spectrum_draw", o_GRAPHICS_Spectrum_draw);
    t.insert("GRAPHICS_Spectrum_drawLogFreq", o_GRAPHICS_Spectrum_drawLogFreq);
    t.insert("GRAPHICS_Transition_drawAsNumbers", o_GRAPHICS_Transition_drawAsNumbers);
    t.insert("GRAPHICS_EACH__Network_draw", o_GRAPHICS_EACH__Network_draw);
    t.insert("GRAPHICS_EACH__OTGrammar_drawTableau", o_GRAPHICS_EACH__OTGrammar_drawTableau);
    t.insert("GRAPHICS_EACH__OTGrammar_drawTableau_narrowly", o_GRAPHICS_EACH__OTGrammar_drawTableau_narrowly);
    t.insert("GRAPHICS_EACH__OTMulti_drawTableau", o_GRAPHICS_EACH__OTMulti_drawTableau);
    t.insert("GRAPHICS_EACH__OTMulti_drawTableau_narrowly", o_GRAPHICS_EACH__OTMulti_drawTableau_narrowly);
    t.insert("GRAPHICS_NoulliGrid_paint", o_GRAPHICS_NoulliGrid_paint);
    t.insert("GRAPHICS_CubeGrid_paint", o_GRAPHICS_CubeGrid_paint);
    t.insert("GRAPHICS_EACH__LogisticRegression_drawBoundary", o_GRAPHICS_EACH__LogisticRegression_drawBoundary);
    t.insert("GRAPHICS_EACH__Table_scatterPlot", o_GRAPHICS_EACH__Table_scatterPlot);
    t.insert("GRAPHICS_EACH__Table_scatterPlot_mark", o_GRAPHICS_EACH__Table_scatterPlot_mark);
    t.insert("GRAPHICS_EACH__Table_drawEllipse", o_GRAPHICS_EACH__Table_drawEllipse);
    t.insert("GRAPHICS_TableOfReal_drawAsNumbers", o_GRAPHICS_TableOfReal_drawAsNumbers);
    t.insert("GRAPHICS_TableOfReal_drawAsNumbers_if", o_GRAPHICS_TableOfReal_drawAsNumbers_if);
    t.insert("GRAPHICS_TableOfReal_drawAsSquares", o_GRAPHICS_TableOfReal_drawAsSquares);
    t.insert("GRAPHICS_TableOfReal_drawHorizontalLines", o_GRAPHICS_TableOfReal_drawHorizontalLines);
    t.insert("GRAPHICS_TableOfReal_drawLeftAndRightLines", o_GRAPHICS_TableOfReal_drawLeftAndRightLines);
    t.insert("GRAPHICS_TableOfReal_drawTopAndBottomLines", o_GRAPHICS_TableOfReal_drawTopAndBottomLines);
    t.insert("GRAPHICS_TableOfReal_drawVerticalLines", o_GRAPHICS_TableOfReal_drawVerticalLines);
}
pub fn o_GRAPHICS_NONE__Times(c: &mut Ctx) -> R<()> { dibujo(c).GRAPHICS_NONE__Times(); Ok(()) }
pub fn o_GRAPHICS_NONE__Helvetica(c: &mut Ctx) -> R<()> { dibujo(c).GRAPHICS_NONE__Helvetica(); Ok(()) }
pub fn o_GRAPHICS_NONE__Palatino(c: &mut Ctx) -> R<()> { dibujo(c).GRAPHICS_NONE__Palatino(); Ok(()) }
pub fn o_GRAPHICS_NONE__Courier(c: &mut Ctx) -> R<()> { dibujo(c).GRAPHICS_NONE__Courier(); Ok(()) }
pub fn o_GRAPHICS_10(c: &mut Ctx) -> R<()> { dibujo(c).GRAPHICS_10(); Ok(()) }
pub fn o_GRAPHICS_12(c: &mut Ctx) -> R<()> { dibujo(c).GRAPHICS_12(); Ok(()) }
pub fn o_GRAPHICS_14(c: &mut Ctx) -> R<()> { dibujo(c).GRAPHICS_14(); Ok(()) }
pub fn o_GRAPHICS_18(c: &mut Ctx) -> R<()> { dibujo(c).GRAPHICS_18(); Ok(()) }
pub fn o_GRAPHICS_24(c: &mut Ctx) -> R<()> { dibujo(c).GRAPHICS_24(); Ok(()) }
pub fn o_GRAPHICS_Font_size(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); dibujo(c).GRAPHICS_Font_size(a.r("fontSize")); Ok(()) }
pub fn o_GRAPHICS_MouseSelectsInnerViewport(c: &mut Ctx) -> R<()> { dibujo(c).GRAPHICS_MouseSelectsInnerViewport(); Ok(()) }
pub fn o_GRAPHICS_MouseSelectsOuterViewport(c: &mut Ctx) -> R<()> { dibujo(c).GRAPHICS_MouseSelectsOuterViewport(); Ok(()) }
pub fn o_GRAPHICS_SelectInnerViewport(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); dibujo(c).GRAPHICS_SelectInnerViewport(a.r("left"), a.r("right"), a.r("top"), a.r("bottom"))?; Ok(()) }
pub fn o_GRAPHICS_SelectOuterViewport(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); dibujo(c).GRAPHICS_SelectOuterViewport(a.r("left"), a.r("right"), a.r("top"), a.r("bottom"))?; Ok(()) }
pub fn o_GRAPHICS_ViewportText(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); dibujo(c).GRAPHICS_ViewportText(h(a.i("horizontalAlignment")), v(a.i("verticalAlignment")), a.r("rotation"), a.s("text")); Ok(()) }
pub fn o_GRAPHICS_Solid_line(c: &mut Ctx) -> R<()> { dibujo(c).GRAPHICS_Solid_line(); Ok(()) }
pub fn o_GRAPHICS_Dotted_line(c: &mut Ctx) -> R<()> { dibujo(c).GRAPHICS_Dotted_line(); Ok(()) }
pub fn o_GRAPHICS_Dashed_line(c: &mut Ctx) -> R<()> { dibujo(c).GRAPHICS_Dashed_line(); Ok(()) }
pub fn o_GRAPHICS_Dashed_dotted_line(c: &mut Ctx) -> R<()> { dibujo(c).GRAPHICS_Dashed_dotted_line(); Ok(()) }
pub fn o_GRAPHICS_Line_width(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); dibujo(c).GRAPHICS_Line_width(a.r("lineWidth")); Ok(()) }
pub fn o_GRAPHICS_Arrow_size(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); dibujo(c).GRAPHICS_Arrow_size(a.r("arrowSize")); Ok(()) }
pub fn o_GRAPHICS_Speckle_size(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); dibujo(c).GRAPHICS_Speckle_size(a.r("speckleSize")); Ok(()) }
pub fn o_GRAPHICS_Black(c: &mut Ctx) -> R<()> { dibujo(c).GRAPHICS_Black(); Ok(()) }
pub fn o_GRAPHICS_White(c: &mut Ctx) -> R<()> { dibujo(c).GRAPHICS_White(); Ok(()) }
pub fn o_GRAPHICS_Red(c: &mut Ctx) -> R<()> { dibujo(c).GRAPHICS_Red(); Ok(()) }
pub fn o_GRAPHICS_Green(c: &mut Ctx) -> R<()> { dibujo(c).GRAPHICS_Green(); Ok(()) }
pub fn o_GRAPHICS_Blue(c: &mut Ctx) -> R<()> { dibujo(c).GRAPHICS_Blue(); Ok(()) }
pub fn o_GRAPHICS_Yellow(c: &mut Ctx) -> R<()> { dibujo(c).GRAPHICS_Yellow(); Ok(()) }
pub fn o_GRAPHICS_Cyan(c: &mut Ctx) -> R<()> { dibujo(c).GRAPHICS_Cyan(); Ok(()) }
pub fn o_GRAPHICS_Magenta(c: &mut Ctx) -> R<()> { dibujo(c).GRAPHICS_Magenta(); Ok(()) }
pub fn o_GRAPHICS_Maroon(c: &mut Ctx) -> R<()> { dibujo(c).GRAPHICS_Maroon(); Ok(()) }
pub fn o_GRAPHICS_Lime(c: &mut Ctx) -> R<()> { dibujo(c).GRAPHICS_Lime(); Ok(()) }
pub fn o_GRAPHICS_Navy(c: &mut Ctx) -> R<()> { dibujo(c).GRAPHICS_Navy(); Ok(()) }
pub fn o_GRAPHICS_Teal(c: &mut Ctx) -> R<()> { dibujo(c).GRAPHICS_Teal(); Ok(()) }
pub fn o_GRAPHICS_Purple(c: &mut Ctx) -> R<()> { dibujo(c).GRAPHICS_Purple(); Ok(()) }
pub fn o_GRAPHICS_Olive(c: &mut Ctx) -> R<()> { dibujo(c).GRAPHICS_Olive(); Ok(()) }
pub fn o_GRAPHICS_Pink(c: &mut Ctx) -> R<()> { dibujo(c).GRAPHICS_Pink(); Ok(()) }
pub fn o_GRAPHICS_Silver(c: &mut Ctx) -> R<()> { dibujo(c).GRAPHICS_Silver(); Ok(()) }
pub fn o_GRAPHICS_Grey(c: &mut Ctx) -> R<()> { dibujo(c).GRAPHICS_Grey(); Ok(()) }
pub fn o_GRAPHICS_Colour(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); dibujo(c).GRAPHICS_Colour(color(a.c("colour"))); Ok(()) }
pub fn o_GRAPHICS_Undo(c: &mut Ctx) -> R<()> { dibujo(c).GRAPHICS_Undo(); Ok(()) }
pub fn o_GRAPHICS_Erase_all(c: &mut Ctx) -> R<()> { dibujo(c).GRAPHICS_Erase_all(); Ok(()) }
pub fn o_GRAPHICS_Text(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); dibujo(c).GRAPHICS_Text(a.r("horizontalPosition"), h(a.i("horizontalAlignment")), a.r("verticalPosition"), v(a.i("verticalAlignment")), a.s("text")); Ok(()) }
pub fn o_GRAPHICS_TextSpecial(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); dibujo(c).GRAPHICS_TextSpecial(a.r("horizontalPosition"), h(a.i("horizontalAlignment")), a.r("verticalPosition"), v(a.i("verticalAlignment")), letra(a.i("font")), a.r("fontSize"), a.s("rotation"), a.s("text")); Ok(()) }
pub fn o_GRAPHICS_RectangleText_MaximalFit(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); dibujo(c).GRAPHICS_RectangleText_MaximalFit(a.r("fromX"), a.r("toX"), h(a.i("horizontalAlignment")), a.r("minimumHorizontalMargin_in_textHeights"), a.r("minimumHorizontalMargin_mm"), a.r("fromY"), a.r("toY"), v(a.i("verticalAlignment")), a.r("minimumVerticalMargin_in_textHeights"), a.r("minimumVerticalMargin_mm"), a.s("text")); Ok(()) }
pub fn o_GRAPHICS_RectangleText_WrapAndTruncate(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); dibujo(c).GRAPHICS_RectangleText_WrapAndTruncate(a.r("fromX"), a.r("toX"), h(a.i("horizontalAlignment")), a.r("fromY"), a.r("toY"), v(a.i("verticalAlignment")), a.s("text")); Ok(()) }
pub fn o_GRAPHICS_DrawLine(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); dibujo(c).GRAPHICS_DrawLine(a.r("fromX"), a.r("fromY"), a.r("toX"), a.r("toY")); Ok(()) }
pub fn o_GRAPHICS_DrawArrow(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); dibujo(c).GRAPHICS_DrawArrow(a.r("fromX"), a.r("fromY"), a.r("toX"), a.r("toY")); Ok(()) }
pub fn o_GRAPHICS_DrawDoubleArrow(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); dibujo(c).GRAPHICS_DrawDoubleArrow(a.r("fromX"), a.r("fromY"), a.r("toX"), a.r("toY")); Ok(()) }
pub fn o_GRAPHICS_DrawRectangle(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); dibujo(c).GRAPHICS_DrawRectangle(a.r("fromX"), a.r("toX"), a.r("fromY"), a.r("toY")); Ok(()) }
pub fn o_GRAPHICS_PaintRectangle(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); dibujo(c).GRAPHICS_PaintRectangle(color(a.c("colour")), a.r("fromX"), a.r("toX"), a.r("fromY"), a.r("toY")); Ok(()) }
pub fn o_GRAPHICS_DrawRoundedRectangle(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); dibujo(c).GRAPHICS_DrawRoundedRectangle(a.r("fromX"), a.r("toX"), a.r("fromY"), a.r("toY"), a.r("radius")); Ok(()) }
pub fn o_GRAPHICS_PaintRoundedRectangle(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); dibujo(c).GRAPHICS_PaintRoundedRectangle(color(a.c("colour")), a.r("fromX"), a.r("toX"), a.r("fromY"), a.r("toY"), a.r("radius")); Ok(()) }
pub fn o_GRAPHICS_DrawArc(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); dibujo(c).GRAPHICS_DrawArc(a.r("centreX"), a.r("centreY"), a.r("radius"), a.r("fromAngle"), a.r("toAngle")); Ok(()) }
pub fn o_GRAPHICS_DrawEllipse(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); dibujo(c).GRAPHICS_DrawEllipse(a.r("fromX"), a.r("toX"), a.r("fromY"), a.r("toY")); Ok(()) }
pub fn o_GRAPHICS_PaintEllipse(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); dibujo(c).GRAPHICS_PaintEllipse(color(a.c("colour")), a.r("fromX"), a.r("toX"), a.r("fromY"), a.r("toY")); Ok(()) }
pub fn o_GRAPHICS_DrawCircle(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); dibujo(c).GRAPHICS_DrawCircle(a.r("centreX"), a.r("centreY"), a.r("radius")); Ok(()) }
pub fn o_GRAPHICS_PaintCircle(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); dibujo(c).GRAPHICS_PaintCircle(color(a.c("colour")), a.r("centreX"), a.r("centreY"), a.r("radius")); Ok(()) }
pub fn o_GRAPHICS_DrawCircle_mm(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); dibujo(c).GRAPHICS_DrawCircle_mm(a.r("centreX"), a.r("centreY"), a.r("diameter")); Ok(()) }
pub fn o_GRAPHICS_PaintCircle_mm(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); dibujo(c).GRAPHICS_PaintCircle_mm(color(a.c("colour")), a.r("centreX"), a.r("centreY"), a.r("diameter")); Ok(()) }
pub fn o_GRAPHICS_InsertPictureFromFile(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); dibujo(c).GRAPHICS_InsertPictureFromFile(a.s("fileName"), a.r("fromX"), a.r("toX"), a.r("fromY"), a.r("toY")); Ok(()) }
pub fn o_GRAPHICS_InsertPictureFromFile_embedded(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); dibujo(c).GRAPHICS_InsertPictureFromFile_embedded(a.s("fileName"), a.r("fromX"), a.r("toX"), a.r("fromY"), a.r("toY"))?; Ok(()) }
pub fn o_GRAPHICS_Axes(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); dibujo(c).GRAPHICS_Axes(a.r("left"), a.r("right"), a.r("bottom"), a.r("top"))?; Ok(()) }
pub fn o_GRAPHICS_DrawInnerBox(c: &mut Ctx) -> R<()> { dibujo(c).GRAPHICS_DrawInnerBox(); Ok(()) }
pub fn o_GRAPHICS_TextLeft(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); dibujo(c).GRAPHICS_TextLeft(a.b("farr"), a.s("text")); Ok(()) }
pub fn o_GRAPHICS_TextRight(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); dibujo(c).GRAPHICS_TextRight(a.b("farr"), a.s("text")); Ok(()) }
pub fn o_GRAPHICS_TextTop(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); dibujo(c).GRAPHICS_TextTop(a.b("farr"), a.s("text")); Ok(()) }
pub fn o_GRAPHICS_TextBottom(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); dibujo(c).GRAPHICS_TextBottom(a.b("farr"), a.s("text")); Ok(()) }
pub fn o_GRAPHICS_MarksLeftEvery(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); dibujo(c).GRAPHICS_MarksLeftEvery(a.r("units"), a.r("distance"), a.b("writeNumbers"), a.b("drawTicks"), a.b("drawDottedLines"))?; Ok(()) }
pub fn o_GRAPHICS_MarksRightEvery(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); dibujo(c).GRAPHICS_MarksRightEvery(a.r("units"), a.r("distance"), a.b("writeNumbers"), a.b("drawTicks"), a.b("drawDottedLines"))?; Ok(()) }
pub fn o_GRAPHICS_MarksBottomEvery(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); dibujo(c).GRAPHICS_MarksBottomEvery(a.r("units"), a.r("distance"), a.b("writeNumbers"), a.b("drawTicks"), a.b("drawDottedLines"))?; Ok(()) }
pub fn o_GRAPHICS_MarksTopEvery(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); dibujo(c).GRAPHICS_MarksTopEvery(a.r("units"), a.r("distance"), a.b("writeNumbers"), a.b("drawTicks"), a.b("drawDottedLines"))?; Ok(()) }
pub fn o_GRAPHICS_MarksLeft(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); dibujo(c).GRAPHICS_MarksLeft(a.i("numberOfMarks"), a.b("writeNumbers"), a.b("drawTicks"), a.b("drawDottedLines"))?; Ok(()) }
pub fn o_GRAPHICS_MarksRight(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); dibujo(c).GRAPHICS_MarksRight(a.i("numberOfMarks"), a.b("writeNumbers"), a.b("drawTicks"), a.b("drawDottedLines"))?; Ok(()) }
pub fn o_GRAPHICS_MarksBottom(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); dibujo(c).GRAPHICS_MarksBottom(a.i("numberOfMarks"), a.b("writeNumbers"), a.b("drawTicks"), a.b("drawDottedLines"))?; Ok(()) }
pub fn o_GRAPHICS_MarksTop(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); dibujo(c).GRAPHICS_MarksTop(a.i("numberOfMarks"), a.b("writeNumbers"), a.b("drawTicks"), a.b("drawDottedLines"))?; Ok(()) }
pub fn o_GRAPHICS_LogarithmicMarksLeft(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); dibujo(c).GRAPHICS_LogarithmicMarksLeft(a.i("marksPerDecade"), a.b("writeNumbers"), a.b("drawTicks"), a.b("drawDottedLines"))?; Ok(()) }
pub fn o_GRAPHICS_LogarithmicMarksRight(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); dibujo(c).GRAPHICS_LogarithmicMarksRight(a.i("marksPerDecade"), a.b("writeNumbers"), a.b("drawTicks"), a.b("drawDottedLines"))?; Ok(()) }
pub fn o_GRAPHICS_LogarithmicMarksBottom(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); dibujo(c).GRAPHICS_LogarithmicMarksBottom(a.i("marksPerDecade"), a.b("writeNumbers"), a.b("drawTicks"), a.b("drawDottedLines"))?; Ok(()) }
pub fn o_GRAPHICS_LogarithmicMarksTop(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); dibujo(c).GRAPHICS_LogarithmicMarksTop(a.i("marksPerDecade"), a.b("writeNumbers"), a.b("drawTicks"), a.b("drawDottedLines"))?; Ok(()) }
pub fn o_GRAPHICS_OneMarkLeft(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); dibujo(c).GRAPHICS_OneMarkLeft(a.r("position"), a.b("writeNumber"), a.b("drawTick"), a.b("drawDottedLine"), a.s("text"))?; Ok(()) }
pub fn o_GRAPHICS_OneMarkRight(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); dibujo(c).GRAPHICS_OneMarkRight(a.r("position"), a.b("writeNumber"), a.b("drawTick"), a.b("drawDottedLine"), a.s("text"))?; Ok(()) }
pub fn o_GRAPHICS_OneMarkTop(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); dibujo(c).GRAPHICS_OneMarkTop(a.r("position"), a.b("writeNumber"), a.b("drawTick"), a.b("drawDottedLine"), a.s("text"))?; Ok(()) }
pub fn o_GRAPHICS_OneMarkBottom(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); dibujo(c).GRAPHICS_OneMarkBottom(a.r("position"), a.b("writeNumber"), a.b("drawTick"), a.b("drawDottedLine"), a.s("text"))?; Ok(()) }
pub fn o_GRAPHICS_OneLogarithmicMarkLeft(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); dibujo(c).GRAPHICS_OneLogarithmicMarkLeft(a.r("position"), a.b("writeNumber"), a.b("drawTick"), a.b("drawDottedLine"), a.s("text"))?; Ok(()) }
pub fn o_GRAPHICS_OneLogarithmicMarkRight(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); dibujo(c).GRAPHICS_OneLogarithmicMarkRight(a.r("position"), a.b("writeNumber"), a.b("drawTick"), a.b("drawDottedLine"), a.s("text"))?; Ok(()) }
pub fn o_GRAPHICS_OneLogarithmicMarkTop(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); dibujo(c).GRAPHICS_OneLogarithmicMarkTop(a.r("position"), a.b("writeNumber"), a.b("drawTick"), a.b("drawDottedLine"), a.s("text"))?; Ok(()) }
pub fn o_GRAPHICS_OneLogarithmicMarkBottom(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); dibujo(c).GRAPHICS_OneLogarithmicMarkBottom(a.r("position"), a.b("writeNumber"), a.b("drawTick"), a.b("drawDottedLine"), a.s("text"))?; Ok(()) }
pub fn o_GRAPHICS_HorizontalMmToWorldCoordinates(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); let x = dibujo(c).GRAPHICS_HorizontalMmToWorldCoordinates(a.r("distance"))?; c.real(x, " (world coordinates)"); Ok(()) }
pub fn o_GRAPHICS_HorizontalWorldCoordinatesToMm(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); let x = dibujo(c).GRAPHICS_HorizontalWorldCoordinatesToMm(a.r("distance"))?; c.real(x, " mm"); Ok(()) }
pub fn o_GRAPHICS_VerticalMmToWorldCoordinates(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); let x = dibujo(c).GRAPHICS_VerticalMmToWorldCoordinates(a.r("distance"))?; c.real(x, " (world coordinates)"); Ok(()) }
pub fn o_GRAPHICS_VerticalWorldCoordinatesToMm(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); let x = dibujo(c).GRAPHICS_VerticalWorldCoordinatesToMm(a.r("distance"))?; c.real(x, " mm"); Ok(()) }
pub fn o_GRAPHICS_TextWidth_worldCoordinates(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); let x = dibujo(c).GRAPHICS_TextWidth_worldCoordinates(a.s("text"))?; c.real(x, " (world coordinates)"); Ok(()) }
pub fn o_GRAPHICS_TextWidth_mm(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); let x = dibujo(c).GRAPHICS_TextWidth_mm(a.s("text"))?; c.real(x, " mm"); Ok(()) }
pub fn o_GRAPHICS_PostScriptTextWidth_worldCoordinates(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); let x = dibujo(c).GRAPHICS_PostScriptTextWidth_worldCoordinates(a.i("phoneticFont") != 0, a.s("text"))?; c.real(x, " (world coordinates)"); Ok(()) }
pub fn o_GRAPHICS_PostScriptTextWidth_mm(c: &mut Ctx) -> R<()> { let a = std::mem::take(&mut c.a); let x = dibujo(c).GRAPHICS_PostScriptTextWidth_mm(a.i("phoneticFont") != 0, a.s("text"))?; c.real(x, " mm"); Ok(()) }
pub fn o_GRAPHICS_Picture_settings_report(c: &mut Ctx) -> R<()> { let x = dibujo(c).GRAPHICS_Picture_settings_report(); c.informa(&x); Ok(()) }
pub fn o_GRAPHICS_ERP_draw(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut channelName = a.s("channelName");
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromVoltage = a.r("fromVoltage");
    let mut toVoltage = a.r("toVoltage");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<ERP>() {
    let me = &mut *cambia::<ERP>(&o_.0);
    ERP_drawChannel_name(me, GRAPHICS, channelName, fromTime, toTime, fromVoltage, toVoltage, garnish);
    }
    Ok(())
}
pub fn o_GRAPHICS_ERP_drawScalp(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromVoltage = a.r("fromVoltage");
    let mut toVoltage = a.r("toVoltage");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<ERP>() {
    let me = &mut *cambia::<ERP>(&o_.0);
    ERP_drawScalp(me, GRAPHICS, fromTime, toTime, fromVoltage, toVoltage, kGraphics_colourScale::GREY, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_ERP_drawScalp_colour(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromVoltage = a.r("fromVoltage");
    let mut toVoltage = a.r("toVoltage");
    let mut colourScale = kGraphics_colourScale(a.i("colourScale") as i32);
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<ERP>() {
    let me = &mut *cambia::<ERP>(&o_.0);
    ERP_drawScalp(me, GRAPHICS, fromTime, toTime, fromVoltage, toVoltage, colourScale, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_ERP_drawScalp_garnish(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromVoltage = a.r("fromVoltage");
    let mut toVoltage = a.r("toVoltage");
    let mut colourScale = kGraphics_colourScale(a.i("colourScale") as i32);
    ERP_drawScalp_garnish(GRAPHICS, fromVoltage, toVoltage, colourScale)?;
    Ok(())
}
pub fn o_GRAPHICS_EACH__FFNet_drawTopology(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    for o_ in c.todos::<FFNet>() {
    let me = &mut *cambia::<FFNet>(&o_.0);
    FFNet_drawTopology(me, GRAPHICS)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__FFNet_drawWeights(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut layer = a.i("layer");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<FFNet>() {
    let me = &mut *cambia::<FFNet>(&o_.0);
    FFNet_drawWeights(me, GRAPHICS, layer, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__FFNet_drawWeightsToLayer(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut layer = a.i("layer");
    let mut scale = a.i("scale");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<FFNet>() {
    let me = &mut *cambia::<FFNet>(&o_.0);
    FFNet_drawWeightsToLayer(me, GRAPHICS, layer, scale, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_ONE_AND_ONE__FFNet_Eigen_drawIntersection(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut pcx = a.i("pcx");
    let mut pcy = a.i("pcy");
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let o_me = c.n_esimo::<FFNet>(0);
    let o_you = c.n_esimo::<Eigen>(0);
    let me = &mut *cambia::<FFNet>(&o_me.0);
    let you = &*ver::<Eigen>(&o_you.0);
    FFNet_Eigen_drawIntersection(me, you, GRAPHICS, pcx, pcy, xmin, xmax, ymin, ymax)?;
    Ok(())
}
pub fn o_GRAPHICS_ONE_AND_ONE__FFNet_PatternList_drawActivation(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut row = a.i("row");
    let o_me = c.n_esimo::<FFNet>(0);
    let o_you = c.n_esimo::<PatternList>(0);
    let me = &mut *cambia::<FFNet>(&o_me.0);
    let you = &*ver::<PatternList>(&o_you.0);
    FFNet_PatternList_drawActivation(me, you, GRAPHICS, row)?;
    Ok(())
}
pub fn o_GRAPHICS_ONE_AND_ONE__FFNet_PCA_drawDecisionPlaneInEigenspace(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut unitNumber = a.i("unitNumber");
    let mut layer = a.i("layer");
    let mut horizontalEigenvectorNumber = a.i("horizontalEigenvectorNumber");
    let mut verticalEigenvectorNumber = a.i("verticalEigenvectorNumber");
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let o_me = c.n_esimo::<FFNet>(0);
    let o_you = c.n_esimo::<PCA>(0);
    let me = &mut *cambia::<FFNet>(&o_me.0);
    let you = &*ver::<PCA>(&o_you.0);
    FFNet_Eigen_drawDecisionPlaneInEigenspace(me, you, GRAPHICS, unitNumber, layer, horizontalEigenvectorNumber, verticalEigenvectorNumber, xmin, xmax, ymin, ymax)?;
    Ok(())
}
pub fn o_GRAPHICS_EACH__CPP_draw(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut tmin = a.r("tmin");
    let mut tmax = a.r("tmax");
    let mut cppmax = a.r("cppmax");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<CPP>() {
    let me = &mut *cambia::<CPP>(&o_.0);
    CPP_draw(me, GRAPHICS, tmin, tmax, 0.0, cppmax, garnish);
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__FormantPath_drawAsGrid(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut tmin = a.r("tmin");
    let mut tmax = a.r("tmax");
    let mut fmax = a.r("fmax");
    let mut fromFormant = a.i("fromFormant");
    let mut toFormant = a.i("toFormant");
    let mut showBandwidths = a.b("showBandwidths");
    let mut odd = color(a.c("odd"));
    let mut even = color(a.c("even"));
    let mut numberOfRows = a.i("numberOfRows");
    let mut numberOfColumns = a.i("numberOfColumns");
    let mut xSpaceFraction = a.r("xSpaceFraction");
    let mut ySpaceFraction = a.r("ySpaceFraction");
    let mut lineEvery_Hz = a.r("lineEvery_Hz");
    let mut xCursor = a.r("xCursor");
    let mut yCursor = a.r("yCursor");
    let mut parameters = a.iv("parameters");
    let mut markCandidatesWithinPath = a.b("markCandidatesWithinPath");
    let mut markColour = color(a.c("markColour"));
    let mut showStress = a.b("showStress");
    let mut powerf = a.r("powerf");
    let mut showEstimatedModels = a.b("showEstimatedModels");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<FormantPath>() {
    let me = &mut *cambia::<FormantPath>(&o_.0);
    FormantPath_drawAsGrid(me, GRAPHICS, tmin, tmax, fmax, fromFormant, toFormant, showBandwidths, odd, even, numberOfRows, numberOfColumns, xSpaceFraction, ySpaceFraction, lineEvery_Hz, xCursor, yCursor, markColour, parameters, markCandidatesWithinPath, showStress, powerf, showEstimatedModels, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__Cepstrum_drawLinear(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromQuefrency = a.r("fromQuefrency");
    let mut toQuefrency = a.r("toQuefrency");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Cepstrum>() {
    let me = &mut *cambia::<Cepstrum>(&o_.0);
    Cepstrum_drawLinear(me, GRAPHICS, fromQuefrency, toQuefrency, ymin, ymax, garnish);
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__PowerCepstrum_draw(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromQuefrency = a.r("fromQuefrency");
    let mut toQuefrency = a.r("toQuefrency");
    let mut fromAmplitude_dB = a.r("fromAmplitude_dB");
    let mut toAmplitude_dB = a.r("toAmplitude_dB");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<PowerCepstrum>() {
    let me = &mut *cambia::<PowerCepstrum>(&o_.0);
    PowerCepstrum_draw(me, GRAPHICS, fromQuefrency, toQuefrency, fromAmplitude_dB, toAmplitude_dB, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__PowerCepstrum_drawTrendLine(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromQuefrency = a.r("fromQuefrency");
    let mut toQuefrency = a.r("toQuefrency");
    let mut fromAmplitude_dB = a.r("fromAmplitude_dB");
    let mut toAmplitude_dB = a.r("toAmplitude_dB");
    let mut fromQuefrency_trendLine = a.r("fromQuefrency_trendLine");
    let mut toQuefrency_trendLine = a.r("toQuefrency_trendLine");
    let mut lineType = kCepstrum_trendType(a.i("lineType") as i32);
    let mut fitMethod = kCepstrum_trendFit(a.i("fitMethod") as i32);
    for o_ in c.todos::<PowerCepstrum>() {
    let me = &mut *cambia::<PowerCepstrum>(&o_.0);
    PowerCepstrum_drawTrendLine(me, GRAPHICS, fromQuefrency, toQuefrency, fromAmplitude_dB, toAmplitude_dB, fromQuefrency_trendLine, toQuefrency_trendLine, alg::kCepstrum_trendType(lineType.0), alg::kCepstrum_trendFit(fitMethod.0))?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__old_PowerCepstrogram_paint(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromQuefrency = a.r("fromQuefrency");
    let mut toQuefrency = a.r("toQuefrency");
    let mut minimum_dB = a.r("minimum_dB");
    let mut maximum_dB = a.r("maximum_dB");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<PowerCepstrogram>() {
    let me = &mut *cambia::<PowerCepstrogram>(&o_.0);
    PowerCepstrogram_paint(me, GRAPHICS, fromTime, toTime, fromQuefrency, toQuefrency, maximum_dB, false as i64, maximum_dB - minimum_dB, 0.0, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__PowerCepstrogram_paint(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromQuefrency = a.r("fromQuefrency");
    let mut toQuefrency = a.r("toQuefrency");
    let mut maximum_dB = a.r("maximum_dB");
    let mut autoscaling = a.b("autoscaling");
    let mut dynamicRange_dB = a.r("dynamicRange_dB");
    let mut compression = a.r("compression");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<PowerCepstrogram>() {
    let me = &mut *cambia::<PowerCepstrogram>(&o_.0);
    PowerCepstrogram_paint(me, GRAPHICS, fromTime, toTime, fromQuefrency, toQuefrency, maximum_dB, autoscaling as i64, dynamicRange_dB, compression, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__LineSpectralFrequencies_drawFrequencies(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<LineSpectralFrequencies>() {
    let me = &mut *cambia::<LineSpectralFrequencies>(&o_.0);
    LineSpectralFrequencies_drawFrequencies(me, GRAPHICS, fromTime, toTime, fromFrequency, toFrequency, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__LPC_drawGain(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut minimumGain = a.r("minimumGain");
    let mut maximumGain = a.r("maximumGain");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<LPC>() {
    let me = &mut *cambia::<LPC>(&o_.0);
    LPC_drawGain(me, GRAPHICS, fromTime, toTime, minimumGain, maximumGain, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__LPC_drawPoles(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut time = a.r("time");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<LPC>() {
    let me = &mut *cambia::<LPC>(&o_.0);
    LPC_drawPoles(me, GRAPHICS, time, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__VocalTract_drawSegments(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut maximumLength = a.r("maximumLength");
    let mut maximumArea = a.r("maximumArea");
    let mut glottisClosed = a.b("glottisClosed");
    for o_ in c.todos::<VocalTract>() {
    let me = &mut *cambia::<VocalTract>(&o_.0);
    VocalTract_drawSegments(me, GRAPHICS, maximumLength, maximumArea, glottisClosed)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_Artword_draw(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut muscle = a.i("muscle");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Artword>() {
    let me = &mut *cambia::<Artword>(&o_.0);
    Artword_draw(me, GRAPHICS, kArt_muscle(muscle as i32), garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_Art_Speaker_draw(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let o_me = c.n_esimo::<Art>(0);
    let o_you = c.n_esimo::<Speaker>(0);
    let me = &mut *cambia::<Art>(&o_me.0);
    let you = &*ver::<Speaker>(&o_you.0);
    Art_Speaker_draw(me, you, GRAPHICS)?;
    Ok(())
}
pub fn o_GRAPHICS_Art_Speaker_fillInnerContour(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let o_me = c.n_esimo::<Art>(0);
    let o_you = c.n_esimo::<Speaker>(0);
    let me = &mut *cambia::<Art>(&o_me.0);
    let you = &*ver::<Speaker>(&o_you.0);
    Art_Speaker_fillInnerContour(me, you, GRAPHICS)?;
    Ok(())
}
pub fn o_GRAPHICS_Art_Speaker_drawMesh(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let o_me = c.n_esimo::<Art>(0);
    let o_you = c.n_esimo::<Speaker>(0);
    let me = &mut *cambia::<Art>(&o_me.0);
    let you = &*ver::<Speaker>(&o_you.0);
    Art_Speaker_drawMesh(me, you, GRAPHICS)?;
    Ok(())
}
pub fn o_GRAPHICS_VocalTract_draw(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    for o_ in c.todos::<VocalTract>() {
    let me = &mut *cambia::<VocalTract>(&o_.0);
    VocalTract_draw(me, GRAPHICS)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__DataModeler_speckle(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut errorBars = a.b("errorBars");
    let mut barWidth_wc = a.r("barWidth_wc");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<DataModeler>() {
    let me = &mut *cambia::<DataModeler>(&o_.0);
    DataModeler_speckle(me, GRAPHICS, xmin, xmax, ymin, ymax, false, errorBars, barWidth_wc, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__DataModeler_drawModel(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut numberOfPoints = a.i("numberOfPoints");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<DataModeler>() {
    let me = &mut *cambia::<DataModeler>(&o_.0);
    DataModeler_drawModel(me, GRAPHICS, xmin, xmax, ymin, ymax, numberOfPoints, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__DataModeler_drawEstimatedTrack(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<DataModeler>() {
    let me = &mut *cambia::<DataModeler>(&o_.0);
    DataModeler_drawTrack(me, GRAPHICS, xmin, xmax, ymin, ymax, true, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__DataModeler_drawResiduals(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<DataModeler>() {
    let me = &mut *cambia::<DataModeler>(&o_.0);
    DataModeler_drawResiduals(me, GRAPHICS, xmin, xmax, ymin, ymax, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__FormantModeler_drawEstimatedTracks(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut maximumFrequency = a.r("maximumFrequency");
    let mut fromFormant = a.i("fromFormant");
    let mut toFormant = a.i("toFormant");
    let mut order = a.i("order");
    let mut garnish = a.b("garnish");
    if !(order >= 0) { return throw("The order should be at least zero."); }
    for o_ in c.todos::<FormantModeler>() {
    let me = &mut *cambia::<FormantModeler>(&o_.0);
    FormantModeler_drawTracks(me, GRAPHICS, fromTime, toTime, maximumFrequency, fromFormant, toFormant, true, order + 1, Melder_BLACK, Melder_BLACK, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__FormantModeler_drawTracks(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut maximumFrequency = a.r("maximumFrequency");
    let mut fromFormant = a.i("fromFormant");
    let mut toFormant = a.i("toFormant");
    let mut garnish = a.b("garnish");
    let order = 6;
    for o_ in c.todos::<FormantModeler>() {
    let me = &mut *cambia::<FormantModeler>(&o_.0);
    FormantModeler_drawTracks(me, GRAPHICS, fromTime, toTime, maximumFrequency, fromFormant, toFormant, false, order + 1, Melder_BLACK, Melder_BLACK, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__FormantModeler_speckle(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut maximumFrequency = a.r("maximumFrequency");
    let mut fromFormant = a.i("fromFormant");
    let mut toFormant = a.i("toFormant");
    let mut errorBars = a.b("errorBars");
    let mut garnish = a.b("garnish");
    let order = 6;
    for o_ in c.todos::<FormantModeler>() {
    let me = &mut *cambia::<FormantModeler>(&o_.0);
    FormantModeler_speckle(me, GRAPHICS, fromTime, toTime, maximumFrequency, fromFormant, toFormant, 0 != 0, order + 1, errorBars, Melder_BLACK, Melder_BLACK, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__FormantModeler_drawOutliersMarked(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut maximumFrequency = a.r("maximumFrequency");
    let mut fromFormant = a.i("fromFormant");
    let mut toFormant = a.i("toFormant");
    let mut numberOfSigmas = a.r("numberOfSigmas");
    let mut mark_string = a.s("mark_string");
    let mut fontSize = a.r("fontSize");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<FormantModeler>() {
    let me = &mut *cambia::<FormantModeler>(&o_.0);
    FormantModeler_drawOutliersMarked(me, GRAPHICS, fromTime, toTime, maximumFrequency, fromFormant, toFormant, numberOfSigmas, mark_string, fontSize, Melder_BLACK, Melder_BLACK, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__FormantModeler_drawVariancesOfShiftedTracks(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromVariance = a.r("fromVariance");
    let mut toVariance = a.r("toVariance");
    let mut shiftTracks = kFormantModelerTrackShift(a.i("shiftTracks") as i32);
    let mut fromFormant = a.i("fromFormant");
    let mut toFormant = a.i("toFormant");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<FormantModeler>() {
    let me = &mut *cambia::<FormantModeler>(&o_.0);
    FormantModeler_drawVariancesOfShiftedTracks(me, GRAPHICS, fromTime, toTime, fromVariance, toVariance, shiftTracks, fromFormant, toFormant, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__FormantModeler_drawCumulativeChisqScores(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromChisq = a.r("fromChisq");
    let mut toChisq = a.r("toChisq");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<FormantModeler>() {
    let me = &mut *cambia::<FormantModeler>(&o_.0);
    FormantModeler_drawCumulativeChiScores(me, GRAPHICS, fromTime, toTime, fromChisq, toChisq, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__FormantModeler_normalProbabilityPlot(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut formantNumber = a.i("formantNumber");
    let mut numberOfQuantiles = a.i("numberOfQuantiles");
    let mut numberOfSigmas = a.r("numberOfSigmas");
    let mut fontSize = a.r("fontSize");
    let mut label = a.s("label");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<FormantModeler>() {
    let me = &mut *cambia::<FormantModeler>(&o_.0);
    FormantModeler_normalProbabilityPlot(me, GRAPHICS, formantNumber, numberOfQuantiles, numberOfSigmas, fontSize, label, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__FormantModeler_drawBasisFunction(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut formantNumber = a.i("formantNumber");
    let mut basisFunctionIndex = a.i("basisFunctionIndex");
    let mut scale = a.b("scale");
    let mut numberOfPoints = a.i("numberOfPoints");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<FormantModeler>() {
    let me = &mut *cambia::<FormantModeler>(&o_.0);
    FormantModeler_drawBasisFunction(me, GRAPHICS, fromTime, toTime, ymin, ymax, formantNumber, basisFunctionIndex, scale, numberOfPoints, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__BarkFilter_drawSpectrum(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut time = a.r("time");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut fromAmplitude = a.r("fromAmplitude");
    let mut toAmplitude = a.r("toAmplitude");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<BarkFilter>() {
    let me = &mut *cambia::<BarkFilter>(&o_.0);
    FilterBank_drawTimeSlice(me, GRAPHICS, time, fromFrequency, toFrequency, fromAmplitude, toAmplitude, "Barks", garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__BarkFilter_drawSekeyHansonFilterFunctions(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromFilter = a.i("fromFilter");
    let mut toFilter = a.i("toFilter");
    let mut frequencyScale = a.i("frequencyScale");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut amplitudeScale_dB = a.b("amplitudeScale_dB");
    let mut fromAmplitude = a.r("fromAmplitude");
    let mut toAmplitude = a.r("toAmplitude");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<BarkFilter>() {
    let me = &mut *cambia::<BarkFilter>(&o_.0);
    BarkFilter_drawSekeyHansonFilterFunctions(me, GRAPHICS, frequencyScale, fromFilter, toFilter, fromFrequency, toFrequency, amplitudeScale_dB as i64, fromAmplitude, toAmplitude, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__BarkSpectrogram_drawSekeyHansonAuditoryFilters(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromFilter = a.i("fromFilter");
    let mut toFilter = a.i("toFilter");
    let mut frequencyScale = a.i("frequencyScale");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut amplitudeScale_dB = a.b("amplitudeScale_dB");
    let mut fromAmplitude = a.r("fromAmplitude");
    let mut toAmplitude = a.r("toAmplitude");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<BarkSpectrogram>() {
    let me = &mut *cambia::<BarkSpectrogram>(&o_.0);
    let xIsHertz = (frequencyScale == 1);
    BarkSpectrogram_drawSekeyHansonFilterFunctions(me, GRAPHICS, xIsHertz, fromFilter, toFilter, fromFrequency, toFrequency, amplitudeScale_dB, fromAmplitude, toAmplitude, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__BarkFilter_paint(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut fromAmplitude = a.r("fromAmplitude");
    let mut toAmplitude = a.r("toAmplitude");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<BarkFilter>() {
    let me = &mut *cambia::<BarkFilter>(&o_.0);
    FilterBank_paint(me, GRAPHICS, fromTime, toTime, fromFrequency, toFrequency, fromAmplitude, toAmplitude, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__CC_paint(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromCoefficient = a.i("fromCoefficient");
    let mut toCoefficient = a.i("toCoefficient");
    let mut minimum = a.r("minimum");
    let mut maximum = a.r("maximum");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<CC>() {
    let me = &mut *cambia::<CC>(&o_.0);
    CC_paint(me, GRAPHICS, fromTime, toTime, fromCoefficient, toCoefficient, minimum, maximum, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__CC_drawC0(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromAmplitude = a.r("fromAmplitude");
    let mut toAmplitude = a.r("toAmplitude");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<CC>() {
    let me = &mut *cambia::<CC>(&o_.0);
    CC_drawC0(me, GRAPHICS, fromTime, toTime, fromAmplitude, toAmplitude, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__CCA_drawEigenvector(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut xOrY = a.i("xOrY");
    let mut eigenVectorNumber = a.i("eigenVectorNumber");
    let mut useComponentLoadings = a.b("useComponentLoadings");
    let mut fromElement = a.i("fromElement");
    let mut toElement = a.i("toElement");
    let mut fromAmplitude = a.r("fromAmplitude");
    let mut toAmplitude = a.r("toAmplitude");
    let mut markSize_mm = a.r("markSize_mm");
    let mut mark_string = a.s("mark_string");
    let mut connectPoints = a.b("connectPoints");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<CCA>() {
    let me = &mut *cambia::<CCA>(&o_.0);
    CCA_drawEigenvector(me, GRAPHICS, xOrY, eigenVectorNumber, fromElement, toElement, fromAmplitude, toAmplitude, useComponentLoadings as i64, markSize_mm, mark_string, connectPoints as i64, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__Confusion_drawAsNumbers(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut drawMarginals = a.b("drawMarginals");
    let mut format = a.i("format");
    let mut precision = a.i("precision");
    for o_ in c.todos::<Confusion>() {
    let me = &mut *cambia::<Confusion>(&o_.0);
    Confusion_drawAsNumbers(me, GRAPHICS, drawMarginals, format, precision)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_ONE_AND_ONE__Confusion_Matrix_draw(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut categoryPosition = a.i("categoryPosition");
    let mut lowerLevel = a.r("lowerLevel");
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut garnish = a.b("garnish");
    if !(categoryPosition >= 0) { return throw("Your category position should be at least 0."); }
    let o_me = c.n_esimo::<Confusion>(0);
    let o_you = c.n_esimo::<Matrix>(0);
    let me = &mut *cambia::<Confusion>(&o_me.0);
    let you = &*ver::<Matrix>(&o_you.0);
    Confusion_Matrix_draw(me, you, GRAPHICS, categoryPosition, lowerLevel, xmin, xmax, ymin, ymax, garnish)?;
    Ok(())
}
pub fn o_GRAPHICS_EACH__Discriminant_drawEigenvalues(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromEigenvalue = a.i("fromEigenvalue");
    let mut toEigenvalue = a.i("toEigenvalue");
    let mut fromAmplitude = a.r("fromAmplitude");
    let mut toAmplitude = a.r("toAmplitude");
    let mut showFractions = a.b("showFractions");
    let mut showCumulativeValues = a.b("showCumulativeValues");
    let mut markSize_mm = a.r("markSize_mm");
    let mut mark_string = a.s("mark_string");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Discriminant>() {
    let me = &mut *cambia::<Discriminant>(&o_.0);
    Eigen_drawEigenvalues(me.eigen.as_ref().unwrap(), GRAPHICS, fromEigenvalue, toEigenvalue, fromAmplitude, toAmplitude, showFractions, showCumulativeValues, markSize_mm, mark_string, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__Discriminant_drawEigenvector(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut eigenvectorNumber = a.i("eigenvectorNumber");
    let mut componentLoadings = a.b("componentLoadings");
    let mut fromElement = a.i("fromElement");
    let mut toElement = a.i("toElement");
    let mut fromAmplitude = a.r("fromAmplitude");
    let mut toAmplitude = a.r("toAmplitude");
    let mut markSize_mm = a.r("markSize_mm");
    let mut mark_string = a.s("mark_string");
    let mut connectPoints = a.b("connectPoints");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Discriminant>() {
    let me = &mut *cambia::<Discriminant>(&o_.0);
    Eigen_drawEigenvector(me.eigen.as_ref().unwrap(), GRAPHICS, eigenvectorNumber, fromElement, toElement, fromAmplitude, toAmplitude, componentLoadings, markSize_mm, mark_string, connectPoints, None, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__Discriminant_drawSigmaEllipses(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut numberOfSigmas = a.r("numberOfSigmas");
    let mut discriminantPlane = a.b("discriminantPlane");
    let mut xDimension = a.i("xDimension");
    let mut yDimension = a.i("yDimension");
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut labelSize = a.r("labelSize");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Discriminant>() {
    let me = &mut *cambia::<Discriminant>(&o_.0);
    Discriminant_drawConcentrationEllipses(me, GRAPHICS, numberOfSigmas, false, None, discriminantPlane, xDimension, yDimension, xmin, xmax, ymin, ymax, labelSize, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__Discriminant_drawOneSigmaEllipse(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut label = a.s("label");
    let mut numberOfSigmas = a.r("numberOfSigmas");
    let mut discriminantPlane = a.b("discriminantPlane");
    let mut xDimension = a.i("xDimension");
    let mut yDimension = a.i("yDimension");
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut labelSize = a.r("labelSize");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Discriminant>() {
    let me = &mut *cambia::<Discriminant>(&o_.0);
    Discriminant_drawConcentrationEllipses(me, GRAPHICS, numberOfSigmas, false, Some(label), discriminantPlane, xDimension, yDimension, xmin, xmax, ymin, ymax, labelSize, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__Discriminant_drawConfidenceEllipses(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut confidenceLevel = a.r("confidenceLevel");
    let mut discriminantPlane = a.b("discriminantPlane");
    let mut xDimension = a.i("xDimension");
    let mut yDimension = a.i("yDimension");
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut labelSize = a.r("labelSize");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Discriminant>() {
    let me = &mut *cambia::<Discriminant>(&o_.0);
    Discriminant_drawConcentrationEllipses(me, GRAPHICS, confidenceLevel, true, None, discriminantPlane, xDimension, yDimension, xmin, xmax, ymin, ymax, labelSize, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__Discriminant_drawOneConfidenceEllipse(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut label = a.s("label");
    let mut confidenceLevel = a.r("confidenceLevel");
    let mut discriminantPlane = a.b("discriminantPlane");
    let mut xDimension = a.i("xDimension");
    let mut yDimension = a.i("yDimension");
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut labelSize = a.r("labelSize");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Discriminant>() {
    let me = &mut *cambia::<Discriminant>(&o_.0);
    Discriminant_drawConcentrationEllipses(me, GRAPHICS, confidenceLevel, true, Some(label), discriminantPlane, xDimension, yDimension, xmin, xmax, ymin, ymax, labelSize, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_TWO_AND_ONE__DTW_Sounds_draw(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut garnish = a.b("garnish");
    let o_me = c.n_esimo::<Sound>(0);
    let o_you = c.n_esimo::<Sound>(1);
    let o_him = c.n_esimo::<DTW>(0);
    let me = &mut *cambia::<Sound>(&o_me.0);
    let you = &*ver::<Sound>(&o_you.0);
    let him = &*ver::<DTW>(&o_him.0);
    DTW_Sounds_draw(him, you, me, GRAPHICS, xmin, xmax, ymin, ymax, garnish)?;
    Ok(())
}
pub fn o_GRAPHICS_TWO_AND_ONE__DTW_Sounds_drawWarp_x(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut time = a.r("time");
    let mut garnish = a.b("garnish");
    let o_me = c.n_esimo::<Sound>(0);
    let o_you = c.n_esimo::<Sound>(1);
    let o_him = c.n_esimo::<DTW>(0);
    let me = &mut *cambia::<Sound>(&o_me.0);
    let you = &*ver::<Sound>(&o_you.0);
    let him = &*ver::<DTW>(&o_him.0);
    DTW_Sounds_drawWarpX(him, you, me, GRAPHICS, xmin, xmax, ymin, ymax, time, garnish)?;
    Ok(())
}
pub fn o_GRAPHICS_EACH__DTW_drawPath(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<DTW>() {
    let me = &mut *cambia::<DTW>(&o_.0);
    DTW_drawPath(me, GRAPHICS, xmin, xmax, ymin, ymax, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__DTW_drawDistancesAlongPath(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<DTW>() {
    let me = &mut *cambia::<DTW>(&o_.0);
    DTW_drawDistancesAlongPath(me, GRAPHICS, xmin, xmax, ymin, ymax, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__DTW_paintDistances(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut minimum = a.r("minimum");
    let mut maximum = a.r("maximum");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<DTW>() {
    let me = &mut *cambia::<DTW>(&o_.0);
    DTW_paintDistances(me, GRAPHICS, xmin, xmax, ymin, ymax, minimum, maximum, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__DTW_drawWarp_x(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut time = a.r("time");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<DTW>() {
    let me = &mut *cambia::<DTW>(&o_.0);
    DTW_drawWarpX(me, GRAPHICS, xmin, xmax, ymin, ymax, time, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__DTW_drawWarp_y(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut time = a.r("time");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<DTW>() {
    let me = &mut *cambia::<DTW>(&o_.0);
    DTW_drawWarpY(me, GRAPHICS, xmin, xmax, ymin, ymax, time, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__EditDistanceTable_draw(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut format = a.i("format");
    let mut precision = a.i("precision");
    let mut angle = a.r("angle");
    for o_ in c.todos::<EditDistanceTable>() {
    let me = &mut *cambia::<EditDistanceTable>(&o_.0);
    EditDistanceTable_draw(me, GRAPHICS, format, precision, angle)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__EditDistanceTable_drawEditOperations(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    for o_ in c.todos::<EditDistanceTable>() {
    let me = &mut *cambia::<EditDistanceTable>(&o_.0);
    EditDistanceTable_drawEditOperations(me, GRAPHICS)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__Eigen_drawEigenvalues(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromEigenvalue = a.i("fromEigenvalue");
    let mut toEigenvalue = a.i("toEigenvalue");
    let mut fromAmplitude = a.r("fromAmplitude");
    let mut toAmplitude = a.r("toAmplitude");
    let mut fractionSummed = a.b("fractionSummed");
    let mut cumulative = a.b("cumulative");
    let mut markSize_mm = a.r("markSize_mm");
    let mut mark_string = a.s("mark_string");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Eigen>() {
    let me = &mut *cambia::<Eigen>(&o_.0);
    Eigen_drawEigenvalues(me, GRAPHICS, fromEigenvalue, toEigenvalue, fromAmplitude, toAmplitude, fractionSummed, cumulative, markSize_mm, mark_string, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__Eigen_drawEigenvector(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut eigenvectorNumber = a.i("eigenvectorNumber");
    let mut loadings = a.b("loadings");
    let mut fromElement = a.i("fromElement");
    let mut toElement = a.i("toElement");
    let mut fromAmplitude = a.r("fromAmplitude");
    let mut toAmplitude = a.r("toAmplitude");
    let mut markSize_mm = a.r("markSize_mm");
    let mut mark_string = a.s("mark_string");
    let mut connectPoints = a.b("connectPoints");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Eigen>() {
    let me = &mut *cambia::<Eigen>(&o_.0);
    Eigen_drawEigenvector(me, GRAPHICS, eigenvectorNumber, fromElement, toElement, fromAmplitude, toAmplitude, loadings, markSize_mm, mark_string, connectPoints, None, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__FilterBank_drawFilters(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut fromAmplitude = a.r("fromAmplitude");
    let mut toAmplitude = a.r("toAmplitude");
    for o_ in c.todos::<Matrix>() {
    let me = &mut *cambia::<Matrix>(&o_.0);
    Matrix_drawRows(me, GRAPHICS, fromTime, toTime, fromFrequency, toFrequency, fromAmplitude, toAmplitude);
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__FilterBank_drawOneContour(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut height = a.r("height");
    for o_ in c.todos::<Matrix>() {
    let me = &mut *cambia::<Matrix>(&o_.0);
    Matrix_drawOneContour(me, GRAPHICS, fromTime, toTime, fromFrequency, toFrequency, height);
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__FilterBank_drawContours(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut fromAmplitude = a.r("fromAmplitude");
    let mut toAmplitude = a.r("toAmplitude");
    for o_ in c.todos::<Matrix>() {
    let me = &mut *cambia::<Matrix>(&o_.0);
    Matrix_drawContours(me, GRAPHICS, fromTime, toTime, fromFrequency, toFrequency, fromAmplitude, toAmplitude);
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__FilterBank_drawFrequencyScales(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut xFrequencyScale = a.i("xFrequencyScale");
    let mut xFromFrequency = a.r("xFromFrequency");
    let mut xToFrequency = a.r("xToFrequency");
    let mut yFrequencyScale = a.i("yFrequencyScale");
    let mut yFromFrequency = a.r("yFromFrequency");
    let mut yToFrequency = a.r("yToFrequency");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<FilterBank>() {
    let b_ = o_.0.borrow(); let me = filtro_dibujable(&**b_);
    FilterBank_drawFrequencyScales(me, GRAPHICS, xFrequencyScale, xFromFrequency, xToFrequency, yFrequencyScale, yFromFrequency, yToFrequency, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__MelSpectrogram_drawFrequencyScale(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut yFromFrequency = a.r("yFromFrequency");
    let mut yToFrequency = a.r("yToFrequency");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<BandFilterSpectrogram>() {
    let b_ = o_.0.borrow(); let me = banda_dibujable(&**b_);
    BandFilterSpectrogram_drawFrequencyScale(me, GRAPHICS, fromFrequency, toFrequency, yFromFrequency, yToFrequency, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__BarkSpectrogram_drawFrequencyScale(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut yFromFrequency = a.r("yFromFrequency");
    let mut yToFrequency = a.r("yToFrequency");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<BandFilterSpectrogram>() {
    let b_ = o_.0.borrow(); let me = banda_dibujable(&**b_);
    BandFilterSpectrogram_drawFrequencyScale(me, GRAPHICS, fromFrequency, toFrequency, yFromFrequency, yToFrequency, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__MelSpectrogram_paintImage(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut fromAmplitude = a.r("fromAmplitude");
    let mut toAmplitude = a.r("toAmplitude");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<BandFilterSpectrogram>() {
    let b_ = o_.0.borrow(); let me = banda_dibujable(&**b_);
    BandFilterSpectrogram_paintImage(me, GRAPHICS, fromTime, toTime, fromFrequency, toFrequency, fromAmplitude, toAmplitude, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__BarkSpectrogram_paintImage(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut fromAmplitude = a.r("fromAmplitude");
    let mut toAmplitude = a.r("toAmplitude");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<BandFilterSpectrogram>() {
    let b_ = o_.0.borrow(); let me = banda_dibujable(&**b_);
    BandFilterSpectrogram_paintImage(me, GRAPHICS, fromTime, toTime, fromFrequency, toFrequency, fromAmplitude, toAmplitude, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__FilterBank_paintImage(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut fromAmplitude = a.r("fromAmplitude");
    let mut toAmplitude = a.r("toAmplitude");
    for o_ in c.todos::<Matrix>() {
    let me = &mut *cambia::<Matrix>(&o_.0);
    Matrix_paintImage(me, GRAPHICS, fromTime, toTime, fromFrequency, toFrequency, fromAmplitude, toAmplitude);
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__FilterBank_paintContours(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut fromAmplitude = a.r("fromAmplitude");
    let mut toAmplitude = a.r("toAmplitude");
    for o_ in c.todos::<Matrix>() {
    let me = &mut *cambia::<Matrix>(&o_.0);
    Matrix_paintContours(me, GRAPHICS, fromTime, toTime, fromFrequency, toFrequency, fromAmplitude, toAmplitude)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__FilterBank_paintCells(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut fromAmplitude = a.r("fromAmplitude");
    let mut toAmplitude = a.r("toAmplitude");
    for o_ in c.todos::<Matrix>() {
    let me = &mut *cambia::<Matrix>(&o_.0);
    Matrix_paintCells(me, GRAPHICS, fromTime, toTime, fromFrequency, toFrequency, fromAmplitude, toAmplitude);
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__FilterBank_paintSurface(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut fromAmplitude = a.r("fromAmplitude");
    let mut toAmplitude = a.r("toAmplitude");
    for o_ in c.todos::<Matrix>() {
    let me = &mut *cambia::<Matrix>(&o_.0);
    Matrix_paintSurface(me, GRAPHICS, fromTime, toTime, fromFrequency, toFrequency, fromAmplitude, toAmplitude, 30.0, 45.0);
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__FormantFilter_drawFilterFunctions(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromFilter = a.i("fromFilter");
    let mut toFilter = a.i("toFilter");
    let mut bandwidth = a.r("bandwidth");
    let mut frequencyScale = a.i("frequencyScale");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut dBScale = a.b("dBScale");
    let mut fromAmplitude = a.r("fromAmplitude");
    let mut toAmplitude = a.r("toAmplitude");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<FormantFilter>() {
    let me = &mut *cambia::<FormantFilter>(&o_.0);
    FormantFilter_drawFilterFunctions(me, GRAPHICS, bandwidth, frequencyScale, fromFilter, toFilter, fromFrequency, toFrequency, dBScale as i64, fromAmplitude, toAmplitude, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__FormantFilter_drawSpectrum_slice(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut time = a.r("time");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut fromAmplitude = a.r("fromAmplitude");
    let mut toAmplitude = a.r("toAmplitude");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<FilterBank>() {
    let b_ = o_.0.borrow(); let me = filtro_dibujable(&**b_);
    FilterBank_drawTimeSlice(me, GRAPHICS, time, fromFrequency, toFrequency, fromAmplitude, toAmplitude, "Hz", garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__old_FormantGrid_draw(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut bandwidths = a.b("bandwidths");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<FormantGrid>() {
    let me = &mut *cambia::<FormantGrid>(&o_.0);
    FormantGrid_draw(me, GRAPHICS, fromTime, toTime, fromFrequency, toFrequency, bandwidths, garnish, "lines and speckles")?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__FormantGrid_draw(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut bandwidths = a.b("bandwidths");
    let mut garnish = a.b("garnish");
    let mut drawingMethod = a.s("drawingMethod");
    for o_ in c.todos::<FormantGrid>() {
    let me = &mut *cambia::<FormantGrid>(&o_.0);
    FormantGrid_draw(me, GRAPHICS, fromTime, toTime, fromFrequency, toFrequency, bandwidths, garnish, drawingMethod)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__FunctionSeries_draw(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut extrapolate = a.b("extrapolate");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<FunctionSeries>() {
    let b_ = o_.0.borrow(); let me = serie_dibujable(&**b_);
    FunctionSeries_draw(me, GRAPHICS, xmin, xmax, ymin, ymax, extrapolate as i64, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__FunctionSeries_drawBasisFunction(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut index = a.i("index");
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut extrapolate = a.b("extrapolate");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<FunctionSeries>() {
    let b_ = o_.0.borrow(); let me = serie_dibujable(&**b_);
    FunctionSeries_drawBasisFunction(me, GRAPHICS, index, xmin, xmax, ymin, ymax, extrapolate as i64, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__Matrix_drawAsSquares(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Matrix>() {
    let me = &mut *cambia::<Matrix>(&o_.0);
    Matrix_drawAsSquares(me, GRAPHICS, xmin, xmax, ymin, ymax, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__Matrix_drawDistribution(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut minimumValue = a.r("minimumValue");
    let mut maximumValue = a.r("maximumValue");
    let mut numberOfBins = a.i("numberOfBins");
    let mut minimumFrequency = a.r("minimumFrequency");
    let mut maximumFrequency = a.r("maximumFrequency");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Matrix>() {
    let me = &mut *cambia::<Matrix>(&o_.0);
    Matrix_drawDistribution(me, GRAPHICS, xmin, xmax, ymin, ymax, minimumValue, maximumValue, numberOfBins, minimumFrequency, maximumFrequency, false, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__Matrix_drawCumulativeDistribution(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut minimumValue = a.r("minimumValue");
    let mut maximumValue = a.r("maximumValue");
    let mut numberOfBins = a.i("numberOfBins");
    let mut minimum = a.r("minimum");
    let mut maximum = a.r("maximum");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Matrix>() {
    let me = &mut *cambia::<Matrix>(&o_.0);
    Matrix_drawDistribution(me, GRAPHICS, xmin, xmax, ymin, ymax, minimumValue, maximumValue, numberOfBins, minimum, maximum, true, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__Matrix_scatterPlot(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut xColumn = a.i("xColumn");
    let mut yColumn = a.i("yColumn");
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut markSize_mm = a.r("markSize_mm");
    let mut mark_string = a.s("mark_string");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Matrix>() {
    let me = &mut *cambia::<Matrix>(&o_.0);
    Matrix_scatterPlot(me, GRAPHICS, xColumn, yColumn, xmin, xmax, ymin, ymax, markSize_mm, mark_string, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__MelFilter_drawFilterFunctions(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromFilter = a.i("fromFilter");
    let mut toFilter = a.i("toFilter");
    let mut frequencyScale = a.i("frequencyScale");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut dBScale = a.b("dBScale");
    let mut fromAmplitude = a.r("fromAmplitude");
    let mut toAmplitude = a.r("toAmplitude");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<MelFilter>() {
    let me = &mut *cambia::<MelFilter>(&o_.0);
    MelFilter_drawFilterFunctions(me, GRAPHICS, frequencyScale, fromFilter, toFilter, fromFrequency, toFrequency, dBScale as i64, fromAmplitude, toAmplitude, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__MelSpectrogram_drawTriangularFilterFunctions(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromFilter = a.i("fromFilter");
    let mut toFilter = a.i("toFilter");
    let mut frequencyScale = a.i("frequencyScale");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut dBScale = a.b("dBScale");
    let mut fromAmplitude = a.r("fromAmplitude");
    let mut toAmplitude = a.r("toAmplitude");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<MelSpectrogram>() {
    let me = &mut *cambia::<MelSpectrogram>(&o_.0);
    MelSpectrogram_drawTriangularFilterFunctions(me, GRAPHICS, frequencyScale - 1 != 0, fromFilter, toFilter, fromFrequency, toFrequency, dBScale, fromAmplitude, toAmplitude, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__MelFilter_drawSpectrum(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut time = a.r("time");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut fromAmplitude = a.r("fromAmplitude");
    let mut toAmplitude = a.r("toAmplitude");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<FilterBank>() {
    let b_ = o_.0.borrow(); let me = filtro_dibujable(&**b_);
    FilterBank_drawTimeSlice(me, GRAPHICS, time, fromFrequency, toFrequency, fromAmplitude, toAmplitude, "Mels", garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__MelSpectrogram_drawSpectrumAtNearestTimeSlice(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut time = a.r("time");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut fromAmplitude = a.r("fromAmplitude");
    let mut toAmplitude = a.r("toAmplitude");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<BandFilterSpectrogram>() {
    let b_ = o_.0.borrow(); let me = banda_dibujable(&**b_);
    BandFilterSpectrogram_drawSpectrumAtNearestTimeSlice(me, GRAPHICS, time, fromFrequency, toFrequency, fromAmplitude, toAmplitude, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__BarkSpectrogram_drawSpectrumAtNearestTimeSlice(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut time = a.r("time");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut fromAmplitude = a.r("fromAmplitude");
    let mut toAmplitude = a.r("toAmplitude");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<BandFilterSpectrogram>() {
    let b_ = o_.0.borrow(); let me = banda_dibujable(&**b_);
    BandFilterSpectrogram_drawSpectrumAtNearestTimeSlice(me, GRAPHICS, time, fromFrequency, toFrequency, fromAmplitude, toAmplitude, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__MelFilter_paint(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut fromAmplitude = a.r("fromAmplitude");
    let mut toAmplitude = a.r("toAmplitude");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<MelFilter>() {
    let me = &mut *cambia::<MelFilter>(&o_.0);
    FilterBank_paint(me, GRAPHICS, fromTime, toTime, fromFrequency, toFrequency, fromAmplitude, toAmplitude, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__NMF_paintFeatures(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromFeature = a.i("fromFeature");
    let mut toFeature = a.i("toFeature");
    let mut fromRow = a.i("fromRow");
    let mut toRow = a.i("toRow");
    let mut minimum = a.r("minimum");
    let mut maximum = a.r("maximum");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<NMF>() {
    let me = &mut *cambia::<NMF>(&o_.0);
    NMF_paintFeatures(me, GRAPHICS, fromFeature, toFeature, fromRow, toRow, minimum, maximum, 0, 0, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__NMF_paintWeights(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromWeight = a.i("fromWeight");
    let mut toWeight = a.i("toWeight");
    let mut fromRow = a.i("fromRow");
    let mut toRow = a.i("toRow");
    let mut minimum = a.r("minimum");
    let mut maximum = a.r("maximum");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<NMF>() {
    let me = &mut *cambia::<NMF>(&o_.0);
    NMF_paintWeights(me, GRAPHICS, fromWeight, toWeight, fromRow, toRow, minimum, maximum, 0, 0, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__PatternList_draw(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut patternNumber = a.i("patternNumber");
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<PatternList>() {
    let me = &mut *cambia::<PatternList>(&o_.0);
    PatternList_draw(me, GRAPHICS, patternNumber, xmin, xmax, ymin, ymax, garnish);
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__Permutation_drawAsLine(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Permutation>() {
    let me = &mut *cambia::<Permutation>(&o_.0);
    Permutation_drawAsLine(me, GRAPHICS, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_ONE_AND_ONE__Polygon_Categories_draw(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut garnish = a.b("garnish");
    let o_me = c.n_esimo::<Polygon>(0);
    let o_you = c.n_esimo::<Categories>(0);
    let me = &mut *cambia::<Polygon>(&o_me.0);
    let you = &*ver::<Categories>(&o_you.0);
    Polygon_Categories_draw(me, you, GRAPHICS, xmin, xmax, ymin, ymax, garnish)?;
    Ok(())
}
pub fn o_GRAPHICS_EACH__Roots_draw(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut mark_string = a.s("mark_string");
    let mut markSize = a.r("markSize");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Roots>() {
    let me = &mut *cambia::<Roots>(&o_.0);
    Roots_draw(me, GRAPHICS, xmin, xmax, ymin, ymax, mark_string, markSize, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__Sound_drawWhere(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut garnish = a.b("garnish");
    let mut drawingMethod = a.s("drawingMethod");
    let mut formula = a.s("formula");
    let numberOfBisections = 10;
    for o_ in c.todos::<Sound>() {
    let me = &mut *cambia::<Sound>(&o_.0);
    Sound_drawWhere(me, GRAPHICS, fromTime, toTime, ymin, ymax, garnish, drawingMethod, numberOfBisections, formula, c.p)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__Sound_paintWhere(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut colour = color(a.c("colour"));
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut level = a.r("level");
    let mut garnish = a.b("garnish");
    let mut formula = a.s("formula");
    let numberOfBisections = 10;
    for o_ in c.todos::<Sound>() {
    let me = &mut *cambia::<Sound>(&o_.0);
    Sound_paintWhere(me, GRAPHICS, colour, fromTime, toTime, ymin, ymax, level, garnish, numberOfBisections, formula, c.p)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_TWO__Sounds_paintEnclosed(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut colour = color(a.c("colour"));
    let mut xFromTime = a.r("xFromTime");
    let mut xToTime = a.r("xToTime");
    let mut yFromTime = a.r("yFromTime");
    let mut yToTime = a.r("yToTime");
    let mut garnish = a.b("garnish");
    let o_me = c.n_esimo::<Sound>(0);
    let o_you = c.n_esimo::<Sound>(1);
    let me = &mut *cambia::<Sound>(&o_me.0);
    let you = &*ver::<Sound>(&o_you.0);
    Sounds_paintEnclosed(me, you, GRAPHICS, colour, xFromTime, xToTime, yFromTime, yToTime, garnish)?;
    Ok(())
}
pub fn o_GRAPHICS_EACH__Spectrogram_drawLongtermSpectralFlatness(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut minimumFlatness_db = a.r("minimumFlatness_db");
    let mut longtimeWindow = a.r("longtimeWindow");
    let mut shorttimeWindow = a.r("shorttimeWindow");
    let mut fmin = a.r("fmin");
    let mut fmax = a.r("fmax");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Spectrogram>() {
    let me = &mut *cambia::<Spectrogram>(&o_.0);
    Spectrogram_drawLongTermFlatness(me, GRAPHICS, fromTime, toTime, minimumFlatness_db, longtimeWindow, shorttimeWindow, fmin, fmax, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__Spectrum_drawPhases(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut fromPhase = a.r("fromPhase");
    let mut toPhase = a.r("toPhase");
    let mut unwrap = a.b("unwrap");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Spectrum>() {
    let me = &mut *cambia::<Spectrum>(&o_.0);
    Spectrum_drawPhases(me, GRAPHICS, fromFrequency, toFrequency, fromPhase, toPhase, unwrap as i64, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__Spline_drawKnots(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Spline>() {
    let b_ = o_.0.borrow(); let me = serie_dibujable(&**b_);
    Spline_drawKnots(me, GRAPHICS, xmin, xmax, ymin, ymax, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__SSCP_drawConfidenceEllipse(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut confidenceLevel = a.r("confidenceLevel");
    let mut xIndex = a.i("xIndex");
    let mut yIndex = a.i("yIndex");
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<SSCP>() {
    let me = &mut *cambia::<SSCP>(&o_.0);
    SSCP_drawConcentrationEllipse(me, GRAPHICS, confidenceLevel, 1, xIndex, yIndex, xmin, xmax, ymin, ymax, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__SSCP_drawSigmaEllipse(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut numberOfSigmas = a.r("numberOfSigmas");
    let mut xIndex = a.i("xIndex");
    let mut yIndex = a.i("yIndex");
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<SSCP>() {
    let me = &mut *cambia::<SSCP>(&o_.0);
    SSCP_drawConcentrationEllipse(me, GRAPHICS, numberOfSigmas, 0, xIndex, yIndex, xmin, xmax, ymin, ymax, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__Table_scatterPlotWhere(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut xColumnName = a.s("xColumnName");
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut yColumnName = a.s("yColumnName");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut markColumnName = a.s("markColumnName");
    let mut fontSize = a.r("fontSize");
    let mut garnish = a.b("garnish");
    let mut condition = a.s("condition");
    for o_ in c.todos::<Table>() {
    let me = &mut *cambia::<Table>(&o_.0);
    let xColumnNumber = alg::Table_columnNameToNumber_e(me, xColumnName)?;
    let yColumnNumber = alg::Table_columnNameToNumber_e(me, yColumnName)?;
    let markColumnNumber = alg::Table_columnNameToNumber_e(me, markColumnName)?;
    let mut part = Table_extractRowsWhere(me, condition, c.p)?;
    Table_scatterPlot(&mut part, GRAPHICS, xColumnNumber, yColumnNumber, xmin, xmax, ymin, ymax, markColumnNumber, fontSize, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__Table_scatterPlotMarkWhere(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut xColumnName = a.s("xColumnName");
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut yColumnName = a.s("yColumnName");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut markSize_mm = a.r("markSize_mm");
    let mut garnish = a.b("garnish");
    let mut mark_string = a.s("mark_string");
    let mut condition = a.s("condition");
    for o_ in c.todos::<Table>() {
    let me = &mut *cambia::<Table>(&o_.0);
    let xColumnNumber = alg::Table_columnNameToNumber_e(me, xColumnName)?;
    let yColumnNumber = alg::Table_columnNameToNumber_e(me, yColumnName)?;
    let mut part = Table_extractRowsWhere_e(me, condition, c.p)?;
    Table_scatterPlot_mark(&mut part, GRAPHICS, xColumnNumber, yColumnNumber, xmin, xmax, ymin, ymax, markSize_mm, mark_string, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__Table_barPlotWhere(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut columnNames = a.t("columnNames");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut labelColumnName = a.s("labelColumnName");
    let mut distanceFromBorder = a.r("distanceFromBorder");
    let mut distanceBetweenGroups = a.r("distanceBetweenGroups");
    let mut distanceWithinGroup = a.r("distanceWithinGroup");
    let mut colours = a.t("colours");
    let mut angle = a.r("angle");
    let mut garnish = a.b("garnish");
    let mut condition = a.s("condition");
    for o_ in c.todos::<Table>() {
    let me = &mut *cambia::<Table>(&o_.0);
    let mut columnNumbers = Table_columnNamesToNumbers(me, columnNames)?;
    let labelColumnNumber = Table_columnNameToNumber_0(me, labelColumnName);
    let mut part = Table_extractRowsWhere_e(me, condition, c.p)?;
    Table_barPlot(&mut part, GRAPHICS, &columnNumbers, ymin, ymax, labelColumnNumber, distanceFromBorder, distanceWithinGroup, distanceBetweenGroups, colours, angle, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__Table_barPlot(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut columnNames = a.t("columnNames");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut labelColumnName = a.s("labelColumnName");
    let mut distanceFromBorder = a.r("distanceFromBorder");
    let mut distanceBetweenGroups = a.r("distanceBetweenGroups");
    let mut distanceWithinGroup = a.r("distanceWithinGroup");
    let mut colours = a.t("colours");
    let mut angle = a.r("angle");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Table>() {
    let me = &mut *cambia::<Table>(&o_.0);
    let mut columnNumbers = Table_columnNamesToNumbers(me, columnNames)?;
    let labelColumnNumber = Table_columnNameToNumber_0(me, labelColumnName);
    Table_barPlot(me, GRAPHICS, &columnNumbers, ymin, ymax, labelColumnNumber, distanceFromBorder, distanceWithinGroup, distanceBetweenGroups, colours, angle, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__Table_LineGraphWhere(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut yColumnName = a.s("yColumnName");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut xColumnName = a.s("xColumnName");
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut text = a.s("text");
    let mut angle = a.r("angle");
    let mut garnish = a.b("garnish");
    let mut condition = a.s("condition");
    for o_ in c.todos::<Table>() {
    let me = &mut *cambia::<Table>(&o_.0);
    let yColumnNumber = alg::Table_columnNameToNumber_e(me, yColumnName)?;
    let xColumnNumber = if xColumnName == "" { 0 } else { alg::Table_columnNameToNumber_e(me, xColumnName)? };
    let mut part = Table_extractRowsWhere_e(me, condition, c.p)?;
    Table_lineGraph_old(&mut part, GRAPHICS, xColumnNumber, xmin, xmax, yColumnNumber, ymin, ymax, text, angle, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__Table_LineGraph_old(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut yColumnName = a.s("yColumnName");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut xColumnName = a.s("xColumnName");
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut text = a.s("text");
    let mut angle = a.r("angle");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Table>() {
    let me = &mut *cambia::<Table>(&o_.0);
    let yColumnNumber = alg::Table_columnNameToNumber_e(me, yColumnName)?;
    let xColumnNumber = if xColumnName == "" { 0 } else { alg::Table_columnNameToNumber_e(me, xColumnName)? };
    Table_lineGraph_old(me, GRAPHICS, xColumnNumber, xmin, xmax, yColumnNumber, ymin, ymax, text, angle, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__Table_LineGraph(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut yColumnName = a.s("yColumnName");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut xColumnName = a.s("xColumnName");
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut text = a.s("text");
    let mut textFontSize = a.r("textFontSize");
    let mut angle = a.r("angle");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Table>() {
    let me = &mut *cambia::<Table>(&o_.0);
    let yColumnNumber = alg::Table_columnNameToNumber_e(me, yColumnName)?;
    let xColumnNumber = if xColumnName == "" { 0 } else { alg::Table_columnNameToNumber_e(me, xColumnName)? };
    Table_lineGraph(me, GRAPHICS, xColumnNumber, xmin, xmax, yColumnNumber, ymin, ymax, text, textFontSize, angle, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__Table_boxPlots(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut dataColumnNames = a.t("dataColumnNames");
    let mut factorColumnName = a.s("factorColumnName");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Table>() {
    let me = &mut *cambia::<Table>(&o_.0);
    let factorColumnNumber = alg::Table_columnNameToNumber_e(me, factorColumnName)?;
    let mut dataColumnNumbers = Table_columnNamesToNumbers(me, dataColumnNames)?;
    Table_boxPlots(me, GRAPHICS, &dataColumnNumbers, factorColumnNumber, ymin, ymax, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__Table_boxPlotsWhere(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut dataColumnNames = a.t("dataColumnNames");
    let mut factorColumnName = a.s("factorColumnName");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut garnish = a.b("garnish");
    let mut condition = a.s("condition");
    for o_ in c.todos::<Table>() {
    let me = &mut *cambia::<Table>(&o_.0);
    let factorColumnNumber = alg::Table_columnNameToNumber_e(me, factorColumnName)?;
    let mut dataColumnNumbers = Table_columnNamesToNumbers(me, dataColumnNames)?;
    let mut part = Table_extractRowsWhere_e(me, condition, c.p)?;
    Table_boxPlots(&mut part, GRAPHICS, &dataColumnNumbers, factorColumnNumber, ymin, ymax, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__Table_drawEllipseWhere(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut xColumnName = a.s("xColumnName");
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut yColumnName = a.s("yColumnName");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut numberOfSigmas = a.r("numberOfSigmas");
    let mut garnish = a.b("garnish");
    let mut condition = a.s("condition");
    for o_ in c.todos::<Table>() {
    let me = &mut *cambia::<Table>(&o_.0);
    let xColumnNumber = alg::Table_columnNameToNumber_e(me, xColumnName)?;
    let yColumnNumber = alg::Table_columnNameToNumber_e(me, yColumnName)?;
    let mut thee = Table_extractRowsWhere_e(me, condition, c.p)?;
    Table_drawEllipse_e(&mut thee, GRAPHICS, xColumnNumber, yColumnNumber, xmin, xmax, ymin, ymax, numberOfSigmas, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__Table_drawEllipses(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut xColumnName = a.s("xColumnName");
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut yColumnName = a.s("yColumnName");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut factorColumnName = a.s("factorColumnName");
    let mut numberOfSigmas = a.r("numberOfSigmas");
    let mut fontSize = a.r("fontSize");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Table>() {
    let me = &mut *cambia::<Table>(&o_.0);
    let xColumnNumber = alg::Table_columnNameToNumber_e(me, xColumnName)?;
    let yColumnNumber = alg::Table_columnNameToNumber_e(me, yColumnName)?;
    let factorColumnNumber = alg::Table_columnNameToNumber_e(me, factorColumnName)?;
    Table_drawEllipses(me, GRAPHICS, xColumnNumber, yColumnNumber, factorColumnNumber, xmin, xmax, ymin, ymax, numberOfSigmas, fontSize, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__Table_drawEllipsesWhere(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut xColumnName = a.s("xColumnName");
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut yColumnName = a.s("yColumnName");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut factorColumnName = a.s("factorColumnName");
    let mut numberOfSigmas = a.r("numberOfSigmas");
    let mut fontSize = a.r("fontSize");
    let mut garnish = a.b("garnish");
    let mut condition = a.s("condition");
    for o_ in c.todos::<Table>() {
    let me = &mut *cambia::<Table>(&o_.0);
    let xColumnNumber = alg::Table_columnNameToNumber_e(me, xColumnName)?;
    let yColumnNumber = alg::Table_columnNameToNumber_e(me, yColumnName)?;
    let factorColumnNumber = alg::Table_columnNameToNumber_e(me, factorColumnName)?;
    Table_extractRowsWhere_e(me, condition, c.p)?;
    Table_drawEllipses(me, GRAPHICS, xColumnNumber, yColumnNumber, factorColumnNumber, xmin, xmax, ymin, ymax, numberOfSigmas, fontSize, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__Table_normalProbabilityPlot(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut columnName = a.s("columnName");
    let mut numberOfQuantiles = a.i("numberOfQuantiles");
    let mut numberOfSigmas = a.r("numberOfSigmas");
    let mut labelSize = a.i("labelSize");
    let mut label = a.s("label");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Table>() {
    let me = &mut *cambia::<Table>(&o_.0);
    let columnNumber = alg::Table_columnNameToNumber_e(me, columnName)?;
    Table_normalProbabilityPlot(me, GRAPHICS, columnNumber, numberOfQuantiles, numberOfSigmas, labelSize as f64, label, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__Table_normalProbabilityPlotWhere(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut columnName = a.s("columnName");
    let mut numberOfQuantiles = a.i("numberOfQuantiles");
    let mut numberOfSigmas = a.r("numberOfSigmas");
    let mut labelSize = a.i("labelSize");
    let mut label = a.s("label");
    let mut garnish = a.b("garnish");
    let mut condition = a.s("condition");
    for o_ in c.todos::<Table>() {
    let me = &mut *cambia::<Table>(&o_.0);
    let columnNumber = alg::Table_columnNameToNumber_e(me, columnName)?;
    let mut thee = Table_extractRowsWhere(me, condition, c.p)?;
    Table_normalProbabilityPlot(&mut thee, GRAPHICS, columnNumber, numberOfQuantiles, numberOfSigmas, labelSize as f64, label, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__Table_quantileQuantilePlot(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut xColumnName = a.s("xColumnName");
    let mut yColumnName = a.s("yColumnName");
    let mut numberOfQuantiles = a.i("numberOfQuantiles");
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut labelSize = a.i("labelSize");
    let mut label = a.s("label");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Table>() {
    let me = &mut *cambia::<Table>(&o_.0);
    let xColumnNumber = alg::Table_columnNameToNumber_e(me, xColumnName)?;
    let yColumnNumber = alg::Table_columnNameToNumber_e(me, yColumnName)?;
    Table_quantileQuantilePlot(me, GRAPHICS, xColumnNumber, yColumnNumber, numberOfQuantiles, xmin, xmax, ymin, ymax, labelSize as f64, label, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__Table_quantileQuantilePlot_betweenLevels(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut dataColumnName = a.s("dataColumnName");
    let mut factorColumnName = a.s("factorColumnName");
    let mut xLevel_string = a.s("xLevel_string");
    let mut yLevelString = a.s("yLevelString");
    let mut numberOfQuantiles = a.i("numberOfQuantiles");
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut labelSize = a.i("labelSize");
    let mut label = a.s("label");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Table>() {
    let me = &mut *cambia::<Table>(&o_.0);
    let dataColumnNumber = alg::Table_columnNameToNumber_e(me, dataColumnName)?;
    let factorColumnNumber = alg::Table_columnNameToNumber_e(me, factorColumnName)?;
    Table_quantileQuantilePlot_betweenLevels(me, GRAPHICS, dataColumnNumber, factorColumnNumber, xLevel_string, yLevelString, numberOfQuantiles, xmin, xmax, ymin, ymax, labelSize as f64, label, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__Table_lagPlot(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut dataColumnName = a.s("dataColumnName");
    let mut lag = a.i("lag");
    let mut fromXY = a.r("fromXY");
    let mut toXY = a.r("toXY");
    let mut labelSize = a.i("labelSize");
    let mut label = a.s("label");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Table>() {
    let me = &mut *cambia::<Table>(&o_.0);
    let dataColumnNumber = alg::Table_columnNameToNumber_e(me, dataColumnName)?;
    Table_lagPlot(me, GRAPHICS, dataColumnNumber, lag, fromXY, toXY, label, labelSize as f64, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__Table_lagPlotWhere(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut dataColumnName = a.s("dataColumnName");
    let mut lag = a.i("lag");
    let mut fromXY = a.r("fromXY");
    let mut toXY = a.r("toXY");
    let mut labelSize = a.i("labelSize");
    let mut label = a.s("label");
    let mut garnish = a.b("garnish");
    let mut condition = a.s("condition");
    for o_ in c.todos::<Table>() {
    let me = &mut *cambia::<Table>(&o_.0);
    let dataColumnNumber = alg::Table_columnNameToNumber_e(me, dataColumnName)?;
    let mut thee = Table_extractRowsWhere_e(me, condition, c.p)?;
    Table_lagPlot(me, GRAPHICS, dataColumnNumber, lag, fromXY, toXY, label, labelSize as f64, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__Table_distributionPlot(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut dataColumnName = a.s("dataColumnName");
    let mut minimumValue = a.r("minimumValue");
    let mut maximumValue = a.r("maximumValue");
    let mut numberOfBins = a.i("numberOfBins");
    let mut minimumFrequency = a.r("minimumFrequency");
    let mut maximumFrequency = a.r("maximumFrequency");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Table>() {
    let me = &mut *cambia::<Table>(&o_.0);
    let dataColumnNumber = alg::Table_columnNameToNumber_e(me, dataColumnName)?;
    Table_distributionPlot(me, GRAPHICS, dataColumnNumber, minimumValue, maximumValue, numberOfBins, minimumFrequency, maximumFrequency, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__Table_distributionPlotWhere(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut dataColumnName = a.s("dataColumnName");
    let mut minimumValue = a.r("minimumValue");
    let mut maximumValue = a.r("maximumValue");
    let mut numberOfBins = a.i("numberOfBins");
    let mut minimumFrequency = a.r("minimumFrequency");
    let mut maximumFrequency = a.r("maximumFrequency");
    let mut garnish = a.b("garnish");
    let mut condition = a.s("condition");
    for o_ in c.todos::<Table>() {
    let me = &mut *cambia::<Table>(&o_.0);
    let dataColumnNumber = alg::Table_columnNameToNumber_e(me, dataColumnName)?;
    let mut thee = Table_extractRowsWhere_e(me, condition, c.p)?;
    Table_distributionPlot(&mut thee, GRAPHICS, dataColumnNumber, minimumValue, maximumValue, numberOfBins, minimumFrequency, maximumFrequency, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__Table_horizontalErrorBarsPlot(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut xColumnName = a.s("xColumnName");
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut yColumnName = a.s("yColumnName");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut lowerErrorColumnName = a.s("lowerErrorColumnName");
    let mut upperErrorColumnName = a.s("upperErrorColumnName");
    let mut barSize_mm = a.r("barSize_mm");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Table>() {
    let me = &mut *cambia::<Table>(&o_.0);
    let xColumnNumber = alg::Table_columnNameToNumber_e(me, xColumnName)?;
    let yColumnNumber = alg::Table_columnNameToNumber_e(me, yColumnName)?;
    let xlColumnNumber = Table_columnNameToNumber_0(me, lowerErrorColumnName);
    let xuColumnNumber = Table_columnNameToNumber_0(me, upperErrorColumnName);
    Table_horizontalErrorBarsPlot(me, GRAPHICS, xColumnNumber, yColumnNumber, xmin, xmax, ymin, ymax, xlColumnNumber, xuColumnNumber, barSize_mm, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__Table_horizontalErrorBarsPlotWhere(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut xColumnName = a.s("xColumnName");
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut yColumnName = a.s("yColumnName");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut lowerErrorColumnName = a.s("lowerErrorColumnName");
    let mut upperErrorColumnName = a.s("upperErrorColumnName");
    let mut barSize_mm = a.r("barSize_mm");
    let mut garnish = a.b("garnish");
    let mut condition = a.s("condition");
    for o_ in c.todos::<Table>() {
    let me = &mut *cambia::<Table>(&o_.0);
    let xColumnNumber = alg::Table_columnNameToNumber_e(me, xColumnName)?;
    let yColumnNumber = alg::Table_columnNameToNumber_e(me, yColumnName)?;
    let xlColumnNumber = Table_columnNameToNumber_0(me, lowerErrorColumnName);
    let xuColumnNumber = Table_columnNameToNumber_0(me, upperErrorColumnName);
    let mut thee = Table_extractRowsWhere_e(me, condition, c.p)?;
    Table_horizontalErrorBarsPlot(me, GRAPHICS, xColumnNumber, yColumnNumber, xmin, xmax, ymin, ymax, xlColumnNumber, xuColumnNumber, barSize_mm, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__Table_verticalErrorBarsPlot(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut xColumnName = a.s("xColumnName");
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut yColumnName = a.s("yColumnName");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut lowerErrorColumnName = a.s("lowerErrorColumnName");
    let mut upperErrorColumnName = a.s("upperErrorColumnName");
    let mut barSize_mm = a.r("barSize_mm");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Table>() {
    let me = &mut *cambia::<Table>(&o_.0);
    let xColumnNumber = alg::Table_columnNameToNumber_e(me, xColumnName)?;
    let yColumnNumber = alg::Table_columnNameToNumber_e(me, yColumnName)?;
    let ylColumnNumber = Table_columnNameToNumber_0(me, lowerErrorColumnName);
    let yuColumnNumber = Table_columnNameToNumber_0(me, upperErrorColumnName);
    Table_verticalErrorBarsPlot(me, GRAPHICS, xColumnNumber, yColumnNumber, xmin, xmax, ymin, ymax, ylColumnNumber, yuColumnNumber, barSize_mm, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__Table_verticalErrorBarsPlotWhere(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut xColumnName = a.s("xColumnName");
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut yColumnName = a.s("yColumnName");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut lowerErrorColumnName = a.s("lowerErrorColumnName");
    let mut upperErrorColumnName = a.s("upperErrorColumnName");
    let mut barSize_mm = a.r("barSize_mm");
    let mut garnish = a.b("garnish");
    let mut condition = a.s("condition");
    for o_ in c.todos::<Table>() {
    let me = &mut *cambia::<Table>(&o_.0);
    let xColumnNumber = alg::Table_columnNameToNumber_e(me, xColumnName)?;
    let yColumnNumber = alg::Table_columnNameToNumber_e(me, yColumnName)?;
    let ylColumnNumber = Table_columnNameToNumber_0(me, lowerErrorColumnName);
    let yuColumnNumber = Table_columnNameToNumber_0(me, upperErrorColumnName);
    let mut thee = Table_extractRowsWhere_e(me, condition, c.p)?;
    Table_verticalErrorBarsPlot(&mut thee, GRAPHICS, xColumnNumber, yColumnNumber, xmin, xmax, ymin, ymax, ylColumnNumber, yuColumnNumber, barSize_mm, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__TableOfReal_drawAsScalableSquares(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut rowmin = a.i("rowmin");
    let mut rowmax = a.i("rowmax");
    let mut colmin = a.i("colmin");
    let mut colmax = a.i("colmax");
    let mut origin = kGraphicsMatrixOrigin(a.i("origin") as i32);
    let mut scaleFactor = a.r("scaleFactor");
    let mut drawingOrder = kGraphicsMatrixCellDrawingOrder(a.i("drawingOrder") as i32);
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<TableOfReal>() {
    let me = &mut *cambia::<TableOfReal>(&o_.0);
    TableOfReal_drawAsScalableSquares(me, GRAPHICS, rowmin, rowmax, colmin, colmax, origin, scaleFactor, drawingOrder, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__TableOfReal_drawScatterPlot(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut xColumn = a.i("xColumn");
    let mut yColumn = a.i("yColumn");
    let mut fromRow = a.i("fromRow");
    let mut toRow = a.i("toRow");
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut labelSize = a.i("labelSize");
    let mut useRowLabels = a.b("useRowLabels");
    let mut label = a.s("label");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<TableOfReal>() {
    let me = &mut *cambia::<TableOfReal>(&o_.0);
    TableOfReal_drawScatterPlot(me, GRAPHICS, xColumn, yColumn, fromRow, toRow, xmin, xmax, ymin, ymax, labelSize, useRowLabels, label, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__TableOfReal_drawScatterPlotMatrix(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromColumn = a.i("fromColumn");
    let mut toColumn = a.i("toColumn");
    let mut fractionWhite = a.r("fractionWhite");
    for o_ in c.todos::<TableOfReal>() {
    let me = &mut *cambia::<TableOfReal>(&o_.0);
    TableOfReal_drawScatterPlotMatrix(me, GRAPHICS, fromColumn, toColumn, fractionWhite)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__TableOfReal_drawBiplot(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut splitFactor = a.r("splitFactor");
    let mut labelSize = a.i("labelSize");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<TableOfReal>() {
    let me = &mut *cambia::<TableOfReal>(&o_.0);
    TableOfReal_drawBiplot(me, GRAPHICS, xmin, xmax, ymin, ymax, splitFactor, labelSize, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__TableOfReal_drawVectors(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut x1Column = a.i("x1Column");
    let mut y1Column = a.i("y1Column");
    let mut x2Column = a.i("x2Column");
    let mut y2Column = a.i("y2Column");
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut vectorType = a.i("vectorType");
    let mut labelSize = a.i("labelSize");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<TableOfReal>() {
    let me = &mut *cambia::<TableOfReal>(&o_.0);
    TableOfReal_drawVectors(me, GRAPHICS, x1Column, y1Column, x2Column, y2Column, xmin, xmax, ymin, ymax, vectorType, labelSize, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__TableOfReal_drawRowAsHistogram(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut rowNumber = a.i("rowNumber");
    let mut fromColumn = a.i("fromColumn");
    let mut toColumn = a.i("toColumn");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut xOffset = a.r("xOffset");
    let mut distanceBetweenBars = a.r("distanceBetweenBars");
    let mut greyValue = a.r("greyValue");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<TableOfReal>() {
    let me = &mut *cambia::<TableOfReal>(&o_.0);
    TableOfReal_drawRowsAsHistogram(me, GRAPHICS, &[rowNumber], fromColumn, toColumn, ymin, ymax, xOffset, 0.0, distanceBetweenBars, &[greyValue], garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__TableOfReal_drawRowsAsHistogram(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut rowNumbers = a.iv("rowNumbers");
    let mut fromColumn = a.i("fromColumn");
    let mut toColumn = a.i("toColumn");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut xOffset = a.r("xOffset");
    let mut distanceBetweenBarGroups = a.r("distanceBetweenBarGroups");
    let mut distanceBetweenBars = a.r("distanceBetweenBars");
    let mut greys = a.v("greys");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<TableOfReal>() {
    let me = &mut *cambia::<TableOfReal>(&o_.0);
    TableOfReal_drawRowsAsHistogram(me, GRAPHICS, rowNumbers, fromColumn, toColumn, ymin, ymax, xOffset, distanceBetweenBars, distanceBetweenBarGroups, greys, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__TableOfReal_drawBoxPlots(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromRow = a.i("fromRow");
    let mut toRow = a.i("toRow");
    let mut fromColumn = a.i("fromColumn");
    let mut toColumn = a.i("toColumn");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<TableOfReal>() {
    let me = &mut *cambia::<TableOfReal>(&o_.0);
    TableOfReal_drawBoxPlots(me, GRAPHICS, fromRow, toRow, fromColumn, toColumn, ymin, ymax, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__TableOfReal_drawColumnAsDistribution(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut columnNumber = a.i("columnNumber");
    let mut fromValue = a.r("fromValue");
    let mut toValue = a.r("toValue");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut numberOfBins = a.i("numberOfBins");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<TableOfReal>() {
    let me = &mut *cambia::<TableOfReal>(&o_.0);
    TableOfReal_drawColumnAsDistribution(me, GRAPHICS, columnNumber, fromValue, toValue, numberOfBins, fromFrequency, toFrequency, false, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__GaussianMixture_drawConcentrationEllipses(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut numberOfSigmas = a.r("numberOfSigmas");
    let mut principalComponentPlane = a.b("principalComponentPlane");
    let mut xDimension = a.i("xDimension");
    let mut yDimension = a.i("yDimension");
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut labelSize = a.r("labelSize");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<GaussianMixture>() {
    let me = &mut *cambia::<GaussianMixture>(&o_.0);
    GaussianMixture_drawConcentrationEllipses(me, GRAPHICS, numberOfSigmas, false, None, principalComponentPlane, xDimension, yDimension, xmin, xmax, ymin, ymax, labelSize, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_ONE_AND_ONE__GaussianMixture_PCA_drawConcentrationEllipses(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut numberOfSigmas = a.r("numberOfSigmas");
    let mut xDimension = a.i("xDimension");
    let mut yDimension = a.i("yDimension");
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut labelSize = a.r("labelSize");
    let mut garnish = a.b("garnish");
    let o_me = c.n_esimo::<GaussianMixture>(0);
    let o_you = c.n_esimo::<PCA>(0);
    let me = &mut *cambia::<GaussianMixture>(&o_me.0);
    let you = &*ver::<PCA>(&o_you.0);
    GaussianMixture_PCA_drawConcentrationEllipses(me, you, GRAPHICS, numberOfSigmas, false, None, xDimension, yDimension, xmin, xmax, ymin, ymax, labelSize, garnish)?;
    Ok(())
}
pub fn o_GRAPHICS_EACH__GaussianMixture_drawMarginalPdf(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut xDimension = a.i("xDimension");
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut numberOfPoints = a.i("numberOfPoints");
    let mut numberOfBins = a.i("numberOfBins");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<GaussianMixture>() {
    let me = &mut *cambia::<GaussianMixture>(&o_.0);
    GaussianMixture_drawMarginalPdf(me, GRAPHICS, xDimension, xmin, xmax, ymin, ymax, numberOfPoints, numberOfBins, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_ONE_AND_ONE__GaussianMixture_PCA_drawMarginalPdf(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut xDimension = a.i("xDimension");
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut numberOfPoints = a.i("numberOfPoints");
    let mut numberOfBins = a.i("numberOfBins");
    let mut garnish = a.b("garnish");
    let o_me = c.n_esimo::<GaussianMixture>(0);
    let o_you = c.n_esimo::<PCA>(0);
    let me = &mut *cambia::<GaussianMixture>(&o_me.0);
    let you = &*ver::<PCA>(&o_you.0);
    GaussianMixture_PCA_drawMarginalPdf(me, you, GRAPHICS, xDimension, xmin, xmax, ymin, ymax, numberOfPoints, numberOfBins, garnish)?;
    Ok(())
}
pub fn o_GRAPHICS_EACH__HMM_draw(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<HMM>() {
    let me = &mut *cambia::<HMM>(&o_.0);
    HMM_draw(me, GRAPHICS, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_ONE_AND_ONE__HMM_HMMStateSequence_drawTrellis(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut connect = a.b("connect");
    let mut garnish = a.b("garnish");
    let o_me = c.n_esimo::<HMM>(0);
    let o_you = c.n_esimo::<HMMStateSequence>(0);
    let me = &mut *cambia::<HMM>(&o_me.0);
    let you = &*ver::<HMMStateSequence>(&o_you.0);
    HMM_HMMStateSequence_drawTrellis(me, you, GRAPHICS, connect, garnish)?;
    Ok(())
}
pub fn o_GRAPHICS_NONE__HMM_drawForwardProbabilitiesIllustration(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    HMM_drawForwardProbabilitiesIllustration(GRAPHICS, true)?;
    Ok(())
}
pub fn o_GRAPHICS_NONE__HMM_drawBackwardProbabilitiesIllustration(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    HMM_drawBackwardProbabilitiesIllustration(GRAPHICS, true)?;
    Ok(())
}
pub fn o_GRAPHICS_NONE__HMM_drawForwardAndBackwardProbabilitiesIllustration(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    HMM_drawForwardAndBackwardProbabilitiesIllustration(GRAPHICS, true)?;
    Ok(())
}
pub fn o_GRAPHICS_EACH__KlattGrid_draw(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut filterModel = kKlattGridFilterModel(a.i("filterModel") as i32);
    for o_ in c.todos::<KlattGrid>() {
    let me = &mut *cambia::<KlattGrid>(&o_.0);
    KlattGrid_draw(me, GRAPHICS, filterModel)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__KlattGrid_drawVocalTract(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut filterModel = kKlattGridFilterModel(a.i("filterModel") as i32);
    let mut includeTrachealFormants = a.b("includeTrachealFormants");
    for o_ in c.todos::<KlattGrid>() {
    let me = &mut *cambia::<KlattGrid>(&o_.0);
    KlattGrid_drawVocalTract(me, GRAPHICS, filterModel, includeTrachealFormants as i64)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__KlattGrid_drawPhonation(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    for o_ in c.todos::<KlattGrid>() {
    let me = &mut *cambia::<KlattGrid>(&o_.0);
    PhonationGrid_draw(me.phonation.as_ref().unwrap(), GRAPHICS)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__KlattGrid_drawFrication(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    for o_ in c.todos::<KlattGrid>() {
    let me = &mut *cambia::<KlattGrid>(&o_.0);
    FricationGrid_draw(me.frication.as_ref().unwrap(), GRAPHICS)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_NONE__drawSplines(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut splineType = kMDS_splineType(a.i("splineType") as i32);
    let mut order = a.i("order");
    let mut interiorKnots_string = a.s("interiorKnots_string");
    let mut garnish = a.b("garnish");
    if !(xmin < xmax) { return throw("For the horizontal range the minimum value needs to be smaller than the maximum value."); }
    if !(xmin < xmax) { return throw("For the verticalal range the minimum value needs to be smaller than the maximum value."); }
    drawSplines(GRAPHICS, xmin, xmax, ymin, ymax, splineType, order, interiorKnots_string, garnish)?;
    Ok(())
}
pub fn o_GRAPHICS_NONE__drawMDSClassRelations(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    drawMDSClassRelations(GRAPHICS)?;
    Ok(())
}
pub fn o_GRAPHICS_EACH__Configuration_draw(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut horizontalDimension = a.i("horizontalDimension");
    let mut verticalDimension = a.i("verticalDimension");
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut labelSize = a.i("labelSize");
    let mut useRowLables = a.b("useRowLables");
    let mut label = a.s("label");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Configuration>() {
    let me = &mut *cambia::<Configuration>(&o_.0);
    Configuration_draw(me, GRAPHICS, horizontalDimension, verticalDimension, xmin, xmax, ymin, ymax, labelSize, useRowLables, label, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__Configuration_drawSigmaEllipses(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut numberOfSigmas = a.r("numberOfSigmas");
    let mut horizontalDimension = a.i("horizontalDimension");
    let mut verticalDimension = a.i("verticalDimension");
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut labelSize = a.r("labelSize");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Configuration>() {
    let me = &mut *cambia::<Configuration>(&o_.0);
    Configuration_drawConcentrationEllipses(me, GRAPHICS, numberOfSigmas, false, None, horizontalDimension, verticalDimension, xmin, xmax, ymin, ymax, labelSize, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__Configuration_drawOneSigmaEllipse(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut label = a.s("label");
    let mut numberOfSigmas = a.r("numberOfSigmas");
    let mut horizontalDimension = a.i("horizontalDimension");
    let mut verticalDimension = a.i("verticalDimension");
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut labelSize = a.r("labelSize");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Configuration>() {
    let me = &mut *cambia::<Configuration>(&o_.0);
    Configuration_drawConcentrationEllipses(me, GRAPHICS, numberOfSigmas, false, Some(label), horizontalDimension, verticalDimension, xmin, xmax, ymin, ymax, labelSize, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__Configuration_drawConfidenceEllipses(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut confidenceLevel = a.r("confidenceLevel");
    let mut horizontalDimension = a.i("horizontalDimension");
    let mut verticalDimension = a.i("verticalDimension");
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut labelSize = a.r("labelSize");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Configuration>() {
    let me = &mut *cambia::<Configuration>(&o_.0);
    Configuration_drawConcentrationEllipses(me, GRAPHICS, confidenceLevel, true, None, horizontalDimension, verticalDimension, xmin, xmax, ymin, ymax, labelSize, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__Configuration_drawOneConfidenceEllipse(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut label = a.s("label");
    let mut confidenceLevel = a.r("confidenceLevel");
    let mut horizontalDimension = a.i("horizontalDimension");
    let mut verticalDimension = a.i("verticalDimension");
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut labelSize = a.r("labelSize");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Configuration>() {
    let me = &mut *cambia::<Configuration>(&o_.0);
    Configuration_drawConcentrationEllipses(me, GRAPHICS, confidenceLevel, true, Some(label), horizontalDimension, verticalDimension, xmin, xmax, ymin, ymax, labelSize, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_ONE_AND_ONE__Dissimilarity_Configuration_drawShepardDiagram(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromProximity = a.r("fromProximity");
    let mut toProximity = a.r("toProximity");
    let mut fromDistance = a.r("fromDistance");
    let mut toDistance = a.r("toDistance");
    let mut markSize = a.r("markSize");
    let mut markString = a.s("markString");
    let mut garnish = a.b("garnish");
    let o_me = c.n_esimo::<Dissimilarity>(0);
    let o_you = c.n_esimo::<Configuration>(0);
    let me = &mut *cambia::<Dissimilarity>(&o_me.0);
    let you = &*ver::<Configuration>(&o_you.0);
    Dissimilarity_Configuration_drawShepardDiagram(me, you, GRAPHICS, fromProximity, toProximity, fromDistance, toDistance, markSize, markString, garnish)?;
    Ok(())
}
pub fn o_GRAPHICS_ONE_AND_ONE__Dissimilarity_Configuration_drawAbsoluteRegression(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromProximity = a.r("fromProximity");
    let mut toProximity = a.r("toProximity");
    let mut fromDistance = a.r("fromDistance");
    let mut toDistance = a.r("toDistance");
    let mut markSize = a.r("markSize");
    let mut markString = a.s("markString");
    let mut garnish = a.b("garnish");
    let o_me = c.n_esimo::<Dissimilarity>(0);
    let o_you = c.n_esimo::<Configuration>(0);
    let me = &mut *cambia::<Dissimilarity>(&o_me.0);
    let you = &*ver::<Configuration>(&o_you.0);
    Dissimilarity_Configuration_Weight_drawAbsoluteRegression(me, you, None, GRAPHICS, fromProximity, toProximity, fromDistance, toDistance, markSize, markString, garnish)?;
    Ok(())
}
pub fn o_GRAPHICS_ONE_AND_ONE__Dissimilarity_Configuration_drawRatioRegression(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromProximity = a.r("fromProximity");
    let mut toProximity = a.r("toProximity");
    let mut fromDistance = a.r("fromDistance");
    let mut toDistance = a.r("toDistance");
    let mut markSize = a.r("markSize");
    let mut markString = a.s("markString");
    let mut garnish = a.b("garnish");
    let o_me = c.n_esimo::<Dissimilarity>(0);
    let o_you = c.n_esimo::<Configuration>(0);
    let me = &mut *cambia::<Dissimilarity>(&o_me.0);
    let you = &*ver::<Configuration>(&o_you.0);
    Dissimilarity_Configuration_Weight_drawRatioRegression(me, you, None, GRAPHICS, fromProximity, toProximity, fromDistance, toDistance, markSize, markString, garnish)?;
    Ok(())
}
pub fn o_GRAPHICS_ONE_AND_ONE__Dissimilarity_Configuration_drawIntervalRegression(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromProximity = a.r("fromProximity");
    let mut toProximity = a.r("toProximity");
    let mut fromDistance = a.r("fromDistance");
    let mut toDistance = a.r("toDistance");
    let mut markSize = a.r("markSize");
    let mut markString = a.s("markString");
    let mut garnish = a.b("garnish");
    let o_me = c.n_esimo::<Dissimilarity>(0);
    let o_you = c.n_esimo::<Configuration>(0);
    let me = &mut *cambia::<Dissimilarity>(&o_me.0);
    let you = &*ver::<Configuration>(&o_you.0);
    Dissimilarity_Configuration_Weight_drawIntervalRegression(me, you, None, GRAPHICS, fromProximity, toProximity, fromDistance, toDistance, markSize, markString, garnish)?;
    Ok(())
}
pub fn o_GRAPHICS_ONE_AND_ONE__Dissimilarity_Configuration_drawMonotoneRegression(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut tiesHandling = kMDS_TiesHandling(a.i("tiesHandling") as i32);
    let mut fromProximity = a.r("fromProximity");
    let mut toProximity = a.r("toProximity");
    let mut fromDistance = a.r("fromDistance");
    let mut toDistance = a.r("toDistance");
    let mut markSize = a.r("markSize");
    let mut markString = a.s("markString");
    let mut garnish = a.b("garnish");
    let o_me = c.n_esimo::<Dissimilarity>(0);
    let o_you = c.n_esimo::<Configuration>(0);
    let me = &mut *cambia::<Dissimilarity>(&o_me.0);
    let you = &*ver::<Configuration>(&o_you.0);
    Dissimilarity_Configuration_Weight_drawMonotoneRegression(me, you, None, GRAPHICS, tiesHandling, fromProximity, toProximity, fromDistance, toDistance, markSize, markString, garnish)?;
    Ok(())
}
pub fn o_GRAPHICS_ONE_AND_ONE__Dissimilarity_Configuration_drawISplineRegression(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut numberOfInteriorKnots = a.i("numberOfInteriorKnots");
    let mut order = a.i("order");
    let mut fromProximity = a.r("fromProximity");
    let mut toProximity = a.r("toProximity");
    let mut fromDistance = a.r("fromDistance");
    let mut toDistance = a.r("toDistance");
    let mut markSize = a.r("markSize");
    let mut markString = a.s("markString");
    let mut garnish = a.b("garnish");
    let o_me = c.n_esimo::<Dissimilarity>(0);
    let o_you = c.n_esimo::<Configuration>(0);
    let me = &mut *cambia::<Dissimilarity>(&o_me.0);
    let you = &*ver::<Configuration>(&o_you.0);
    Dissimilarity_Configuration_Weight_drawISplineRegression(me, you, None, GRAPHICS, numberOfInteriorKnots, order, fromProximity, toProximity, fromDistance, toDistance, markSize, markString, garnish)?;
    Ok(())
}
pub fn o_GRAPHICS_ONE_AND_ONE__Distance_Configuration_drawScatterDiagram(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut markSize = a.r("markSize");
    let mut markString = a.s("markString");
    let mut garnish = a.b("garnish");
    let o_me = c.n_esimo::<Distance>(0);
    let o_you = c.n_esimo::<Configuration>(0);
    let me = &mut *cambia::<Distance>(&o_me.0);
    let you = &*ver::<Configuration>(&o_you.0);
    Distance_Configuration_drawScatterDiagram(me, you, GRAPHICS, xmin, xmax, ymin, ymax, markSize, markString, garnish)?;
    Ok(())
}
pub fn o_GRAPHICS_ONE_AND_ONE__Distance_Dissimilarity_drawShepardDiagram(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromDissimilarity = a.r("fromDissimilarity");
    let mut toDissimilarity = a.r("toDissimilarity");
    let mut fromDistance = a.r("fromDistance");
    let mut toDistance = a.r("toDistance");
    let mut markSize = a.r("markSize");
    let mut markString = a.s("markString");
    let mut garnish = a.b("garnish");
    let o_me = c.n_esimo::<Dissimilarity>(0);
    let o_you = c.n_esimo::<Distance>(0);
    let me = &mut *cambia::<Dissimilarity>(&o_me.0);
    let you = &*ver::<Distance>(&o_you.0);
    Proximity_Distance_drawScatterDiagram(me, you, GRAPHICS, fromDissimilarity, toDissimilarity, fromDistance, toDistance, markSize, markString, garnish)?;
    Ok(())
}
pub fn o_GRAPHICS_EACH__Salience_draw(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut horizontalDimension = a.i("horizontalDimension");
    let mut verticalDimension = a.i("verticalDimension");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Salience>() {
    let me = &mut *cambia::<Salience>(&o_.0);
    Salience_draw(me, GRAPHICS, horizontalDimension, verticalDimension, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__ConstantQLog2FSpectrogram_paint(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut dBRange = a.r("dBRange");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<ConstantQLog2FSpectrogram>() {
    let me = &mut *cambia::<ConstantQLog2FSpectrogram>(&o_.0);
    ConstantQLog2FSpectrogram_paint(me, GRAPHICS, xmin, xmax, ymin, ymax, dBRange, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__GaborSpectrogram_paint(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut dBRange = a.r("dBRange");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<GaborSpectrogram>() {
    let me = &mut *cambia::<GaborSpectrogram>(&o_.0);
    GaborSpectrogram_paint(me, GRAPHICS, xmin, xmax, ymin, ymax, dBRange, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_Matrix_drawRows(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromX = a.r("fromX");
    let mut toX = a.r("toX");
    let mut fromY = a.r("fromY");
    let mut toY = a.r("toY");
    let mut minimum = a.r("minimum");
    let mut maximum = a.r("maximum");
    for o_ in c.todos::<Matrix>() {
    let me = &mut *cambia::<Matrix>(&o_.0);
    Matrix_drawRows(me, GRAPHICS, fromX, toX, fromY, toY, minimum, maximum);
    }
    Ok(())
}
pub fn o_GRAPHICS_Matrix_drawOneContour(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromX = a.r("fromX");
    let mut toX = a.r("toX");
    let mut fromY = a.r("fromY");
    let mut toY = a.r("toY");
    let mut height = a.r("height");
    for o_ in c.todos::<Matrix>() {
    let me = &mut *cambia::<Matrix>(&o_.0);
    Matrix_drawOneContour(me, GRAPHICS, fromX, toX, fromY, toY, height);
    }
    Ok(())
}
pub fn o_GRAPHICS_Matrix_drawContours(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromX = a.r("fromX");
    let mut toX = a.r("toX");
    let mut fromY = a.r("fromY");
    let mut toY = a.r("toY");
    let mut minimum = a.r("minimum");
    let mut maximum = a.r("maximum");
    for o_ in c.todos::<Matrix>() {
    let me = &mut *cambia::<Matrix>(&o_.0);
    Matrix_drawContours(me, GRAPHICS, fromX, toX, fromY, toY, minimum, maximum);
    }
    Ok(())
}
pub fn o_GRAPHICS_Matrix_paintImage(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromX = a.r("fromX");
    let mut toX = a.r("toX");
    let mut fromY = a.r("fromY");
    let mut toY = a.r("toY");
    let mut minimum = a.r("minimum");
    let mut maximum = a.r("maximum");
    for o_ in c.todos::<Matrix>() {
    let me = &mut *cambia::<Matrix>(&o_.0);
    Matrix_paintImage(me, GRAPHICS, fromX, toX, fromY, toY, minimum, maximum);
    }
    Ok(())
}
pub fn o_GRAPHICS_Matrix_paintContours(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromX = a.r("fromX");
    let mut toX = a.r("toX");
    let mut fromY = a.r("fromY");
    let mut toY = a.r("toY");
    let mut minimum = a.r("minimum");
    let mut maximum = a.r("maximum");
    for o_ in c.todos::<Matrix>() {
    let me = &mut *cambia::<Matrix>(&o_.0);
    Matrix_paintContours(me, GRAPHICS, fromX, toX, fromY, toY, minimum, maximum)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_Matrix_paintCells(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromX = a.r("fromX");
    let mut toX = a.r("toX");
    let mut fromY = a.r("fromY");
    let mut toY = a.r("toY");
    let mut minimum = a.r("minimum");
    let mut maximum = a.r("maximum");
    for o_ in c.todos::<Matrix>() {
    let me = &mut *cambia::<Matrix>(&o_.0);
    Matrix_paintCells(me, GRAPHICS, fromX, toX, fromY, toY, minimum, maximum);
    }
    Ok(())
}
pub fn o_GRAPHICS_Matrix_paintSurface(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromX = a.r("fromX");
    let mut toX = a.r("toX");
    let mut fromY = a.r("fromY");
    let mut toY = a.r("toY");
    let mut minimum = a.r("minimum");
    let mut maximum = a.r("maximum");
    for o_ in c.todos::<Matrix>() {
    let me = &mut *cambia::<Matrix>(&o_.0);
    Matrix_paintSurface(me, GRAPHICS, fromX, toX, fromY, toY, minimum, maximum, 30.0, 45.0);
    }
    Ok(())
}
pub fn o_GRAPHICS_Photo_paintCells(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromX = a.r("fromX");
    let mut toX = a.r("toX");
    let mut fromY = a.r("fromY");
    let mut toY = a.r("toY");
    for o_ in c.todos::<Photo>() {
    let me = &mut *cambia::<Photo>(&o_.0);
    Photo_paintCells(me, GRAPHICS, fromX, toX, fromY, toY);
    }
    Ok(())
}
pub fn o_GRAPHICS_Photo_paintImage(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromX = a.r("fromX");
    let mut toX = a.r("toX");
    let mut fromY = a.r("fromY");
    let mut toY = a.r("toY");
    for o_ in c.todos::<Photo>() {
    let me = &mut *cambia::<Photo>(&o_.0);
    Photo_paintImage(me, GRAPHICS, fromX, toX, fromY, toY);
    }
    Ok(())
}
pub fn o_GRAPHICS_Movie_paintOneImage(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut frameNumber = a.i("frameNumber");
    let mut fromX = a.r("fromX");
    let mut toX = a.r("toX");
    let mut fromY = a.r("fromY");
    let mut toY = a.r("toY");
    for o_ in c.todos::<Movie>() {
    let me = &mut *cambia::<Movie>(&o_.0);
    Movie_paintOneImage(me, GRAPHICS, frameNumber, fromX, toX, fromY, toY)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__old_Sound_draw(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromAmplitude = a.r("fromAmplitude");
    let mut toAmplitude = a.r("toAmplitude");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Sound>() {
    let me = &mut *cambia::<Sound>(&o_.0);
    Sound_draw(me, GRAPHICS, fromTime, toTime, fromAmplitude, toAmplitude, garnish, "curve");
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__Sound_draw(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromAmplitude = a.r("fromAmplitude");
    let mut toAmplitude = a.r("toAmplitude");
    let mut garnish = a.b("garnish");
    let mut drawingMethod = a.s("drawingMethod");
    for o_ in c.todos::<Sound>() {
    let me = &mut *cambia::<Sound>(&o_.0);
    Sound_draw(me, GRAPHICS, fromTime, toTime, fromAmplitude, toAmplitude, garnish, drawingMethod);
    }
    Ok(())
}
pub fn o_GRAPHICS_TextGrid_Pitch_draw(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut tierNumber = a.i("tierNumber");
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut fontSize = a.r("fontSize");
    let mut useTextStyles = a.b("useTextStyles");
    let mut textAlignment = a.i("textAlignment");
    let mut garnish = a.b("garnish");
    let o_me = c.n_esimo::<TextGrid>(0);
    let o_you = c.n_esimo::<Pitch>(0);
    let me = &mut *cambia::<TextGrid>(&o_me.0);
    let you = &*ver::<Pitch>(&o_you.0);
    TextGrid_Pitch_draw(me, you, GRAPHICS, tierNumber, fromTime, toTime, fromFrequency, toFrequency, fontSize, useTextStyles, textAlignment, garnish, Pitch_speckle_NO, kPitch_unit::HERTZ)?;
    Ok(())
}
pub fn o_GRAPHICS_TextGrid_Pitch_drawErb(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut tierNumber = a.i("tierNumber");
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut fontSize = a.r("fontSize");
    let mut useTextStyles = a.b("useTextStyles");
    let mut textAlignment = a.i("textAlignment");
    let mut garnish = a.b("garnish");
    let o_me = c.n_esimo::<TextGrid>(0);
    let o_you = c.n_esimo::<Pitch>(0);
    let me = &mut *cambia::<TextGrid>(&o_me.0);
    let you = &*ver::<Pitch>(&o_you.0);
    TextGrid_Pitch_draw(me, you, GRAPHICS, tierNumber, fromTime, toTime, fromFrequency, toFrequency, fontSize, useTextStyles, textAlignment, garnish, Pitch_speckle_NO, kPitch_unit::ERB)?;
    Ok(())
}
pub fn o_GRAPHICS_TextGrid_Pitch_drawLogarithmic(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut tierNumber = a.i("tierNumber");
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut fontSize = a.r("fontSize");
    let mut useTextStyles = a.b("useTextStyles");
    let mut textAlignment = a.i("textAlignment");
    let mut garnish = a.b("garnish");
    let o_me = c.n_esimo::<TextGrid>(0);
    let o_you = c.n_esimo::<Pitch>(0);
    let me = &mut *cambia::<TextGrid>(&o_me.0);
    let you = &*ver::<Pitch>(&o_you.0);
    TextGrid_Pitch_draw(me, you, GRAPHICS, tierNumber, fromTime, toTime, fromFrequency, toFrequency, fontSize, useTextStyles, textAlignment, garnish, Pitch_speckle_NO, kPitch_unit::HERTZ_LOGARITHMIC)?;
    Ok(())
}
pub fn o_GRAPHICS_TextGrid_Pitch_drawMel(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut tierNumber = a.i("tierNumber");
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut fontSize = a.r("fontSize");
    let mut useTextStyles = a.b("useTextStyles");
    let mut textAlignment = a.i("textAlignment");
    let mut garnish = a.b("garnish");
    let o_me = c.n_esimo::<TextGrid>(0);
    let o_you = c.n_esimo::<Pitch>(0);
    let me = &mut *cambia::<TextGrid>(&o_me.0);
    let you = &*ver::<Pitch>(&o_you.0);
    TextGrid_Pitch_draw(me, you, GRAPHICS, tierNumber, fromTime, toTime, fromFrequency, toFrequency, fontSize, useTextStyles, textAlignment, garnish, Pitch_speckle_NO, kPitch_unit::MEL)?;
    Ok(())
}
pub fn o_GRAPHICS_TextGrid_Pitch_drawSemitones(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut tierNumber = a.i("tierNumber");
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut fontSize = a.r("fontSize");
    let mut useTextStyles = a.b("useTextStyles");
    let mut textAlignment = a.i("textAlignment");
    let mut garnish = a.b("garnish");
    let o_me = c.n_esimo::<TextGrid>(0);
    let o_you = c.n_esimo::<Pitch>(0);
    let me = &mut *cambia::<TextGrid>(&o_me.0);
    let you = &*ver::<Pitch>(&o_you.0);
    TextGrid_Pitch_draw(me, you, GRAPHICS, tierNumber, fromTime, toTime, fromFrequency, toFrequency, fontSize, useTextStyles, textAlignment, garnish, Pitch_speckle_NO, kPitch_unit::SEMITONES_100)?;
    Ok(())
}
pub fn o_GRAPHICS_TextGrid_Pitch_drawSeparately(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut showBoundaries = a.b("showBoundaries");
    let mut useTextStyles = a.b("useTextStyles");
    let mut garnish = a.b("garnish");
    let o_me = c.n_esimo::<TextGrid>(0);
    let o_you = c.n_esimo::<Pitch>(0);
    let me = &mut *cambia::<TextGrid>(&o_me.0);
    let you = &*ver::<Pitch>(&o_you.0);
    TextGrid_Pitch_drawSeparately(me, you, GRAPHICS, fromTime, toTime, fromFrequency, toFrequency, showBoundaries, useTextStyles, garnish, Pitch_speckle_NO, kPitch_unit::HERTZ)?;
    Ok(())
}
pub fn o_GRAPHICS_TextGrid_Pitch_drawSeparatelyErb(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut showBoundaries = a.b("showBoundaries");
    let mut useTextStyles = a.b("useTextStyles");
    let mut garnish = a.b("garnish");
    let o_me = c.n_esimo::<TextGrid>(0);
    let o_you = c.n_esimo::<Pitch>(0);
    let me = &mut *cambia::<TextGrid>(&o_me.0);
    let you = &*ver::<Pitch>(&o_you.0);
    TextGrid_Pitch_drawSeparately(me, you, GRAPHICS, fromTime, toTime, fromFrequency, toFrequency, showBoundaries, useTextStyles, garnish, Pitch_speckle_NO, kPitch_unit::ERB)?;
    Ok(())
}
pub fn o_GRAPHICS_TextGrid_Pitch_drawSeparatelyLogarithmic(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut showBoundaries = a.b("showBoundaries");
    let mut useTextStyles = a.b("useTextStyles");
    let mut garnish = a.b("garnish");
    let o_me = c.n_esimo::<TextGrid>(0);
    let o_you = c.n_esimo::<Pitch>(0);
    let me = &mut *cambia::<TextGrid>(&o_me.0);
    let you = &*ver::<Pitch>(&o_you.0);
    TextGrid_Pitch_drawSeparately(me, you, GRAPHICS, fromTime, toTime, fromFrequency, toFrequency, showBoundaries, useTextStyles, garnish, Pitch_speckle_NO, kPitch_unit::HERTZ_LOGARITHMIC)?;
    Ok(())
}
pub fn o_GRAPHICS_TextGrid_Pitch_drawSeparatelyMel(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut showBoundaries = a.b("showBoundaries");
    let mut useTextStyles = a.b("useTextStyles");
    let mut garnish = a.b("garnish");
    let o_me = c.n_esimo::<TextGrid>(0);
    let o_you = c.n_esimo::<Pitch>(0);
    let me = &mut *cambia::<TextGrid>(&o_me.0);
    let you = &*ver::<Pitch>(&o_you.0);
    TextGrid_Pitch_drawSeparately(me, you, GRAPHICS, fromTime, toTime, fromFrequency, toFrequency, showBoundaries, useTextStyles, garnish, Pitch_speckle_NO, kPitch_unit::MEL)?;
    Ok(())
}
pub fn o_GRAPHICS_TextGrid_Pitch_drawSeparatelySemitones(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut showBoundaries = a.b("showBoundaries");
    let mut useTextStyles = a.b("useTextStyles");
    let mut garnish = a.b("garnish");
    let o_me = c.n_esimo::<TextGrid>(0);
    let o_you = c.n_esimo::<Pitch>(0);
    let me = &mut *cambia::<TextGrid>(&o_me.0);
    let you = &*ver::<Pitch>(&o_you.0);
    TextGrid_Pitch_drawSeparately(me, you, GRAPHICS, fromTime, toTime, fromFrequency, toFrequency, showBoundaries, useTextStyles, garnish, Pitch_speckle_NO, kPitch_unit::SEMITONES_100)?;
    Ok(())
}
pub fn o_GRAPHICS_TextGrid_Pitch_speckle(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut showBoundaries = a.b("showBoundaries");
    let mut useTextStyles = a.b("useTextStyles");
    let mut garnish = a.b("garnish");
    let o_me = c.n_esimo::<TextGrid>(0);
    let o_you = c.n_esimo::<Pitch>(0);
    let me = &mut *cambia::<TextGrid>(&o_me.0);
    let you = &*ver::<Pitch>(&o_you.0);
    TextGrid_Pitch_drawSeparately(me, you, GRAPHICS, fromTime, toTime, fromFrequency, toFrequency, showBoundaries, useTextStyles, garnish, Pitch_speckle_YES, kPitch_unit::HERTZ)?;
    Ok(())
}
pub fn o_GRAPHICS_TextGrid_Pitch_speckleErb(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut showBoundaries = a.b("showBoundaries");
    let mut useTextStyles = a.b("useTextStyles");
    let mut garnish = a.b("garnish");
    let o_me = c.n_esimo::<TextGrid>(0);
    let o_you = c.n_esimo::<Pitch>(0);
    let me = &mut *cambia::<TextGrid>(&o_me.0);
    let you = &*ver::<Pitch>(&o_you.0);
    TextGrid_Pitch_drawSeparately(me, you, GRAPHICS, fromTime, toTime, fromFrequency, toFrequency, showBoundaries, useTextStyles, garnish, Pitch_speckle_YES, kPitch_unit::ERB)?;
    Ok(())
}
pub fn o_GRAPHICS_TextGrid_Pitch_speckleLogarithmic(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut showBoundaries = a.b("showBoundaries");
    let mut useTextStyles = a.b("useTextStyles");
    let mut garnish = a.b("garnish");
    let o_me = c.n_esimo::<TextGrid>(0);
    let o_you = c.n_esimo::<Pitch>(0);
    let me = &mut *cambia::<TextGrid>(&o_me.0);
    let you = &*ver::<Pitch>(&o_you.0);
    TextGrid_Pitch_drawSeparately(me, you, GRAPHICS, fromTime, toTime, fromFrequency, toFrequency, showBoundaries, useTextStyles, garnish, Pitch_speckle_YES, kPitch_unit::HERTZ_LOGARITHMIC)?;
    Ok(())
}
pub fn o_GRAPHICS_TextGrid_Pitch_speckleMel(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut showBoundaries = a.b("showBoundaries");
    let mut useTextStyles = a.b("useTextStyles");
    let mut garnish = a.b("garnish");
    let o_me = c.n_esimo::<TextGrid>(0);
    let o_you = c.n_esimo::<Pitch>(0);
    let me = &mut *cambia::<TextGrid>(&o_me.0);
    let you = &*ver::<Pitch>(&o_you.0);
    TextGrid_Pitch_drawSeparately(me, you, GRAPHICS, fromTime, toTime, fromFrequency, toFrequency, showBoundaries, useTextStyles, garnish, Pitch_speckle_YES, kPitch_unit::MEL)?;
    Ok(())
}
pub fn o_GRAPHICS_TextGrid_Pitch_speckleSemitones(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut showBoundaries = a.b("showBoundaries");
    let mut useTextStyles = a.b("useTextStyles");
    let mut garnish = a.b("garnish");
    let o_me = c.n_esimo::<TextGrid>(0);
    let o_you = c.n_esimo::<Pitch>(0);
    let me = &mut *cambia::<TextGrid>(&o_me.0);
    let you = &*ver::<Pitch>(&o_you.0);
    TextGrid_Pitch_drawSeparately(me, you, GRAPHICS, fromTime, toTime, fromFrequency, toFrequency, showBoundaries, useTextStyles, garnish, Pitch_speckle_YES, kPitch_unit::SEMITONES_100)?;
    Ok(())
}
pub fn o_GRAPHICS_TextGrid_Pitch_speckleSeparately(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut showBoundaries = a.b("showBoundaries");
    let mut useTextStyles = a.b("useTextStyles");
    let mut garnish = a.b("garnish");
    let o_me = c.n_esimo::<TextGrid>(0);
    let o_you = c.n_esimo::<Pitch>(0);
    let me = &mut *cambia::<TextGrid>(&o_me.0);
    let you = &*ver::<Pitch>(&o_you.0);
    TextGrid_Pitch_drawSeparately(me, you, GRAPHICS, fromTime, toTime, fromFrequency, toFrequency, showBoundaries, useTextStyles, garnish, Pitch_speckle_YES, kPitch_unit::HERTZ)?;
    Ok(())
}
pub fn o_GRAPHICS_TextGrid_Pitch_speckleSeparatelyErb(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut showBoundaries = a.b("showBoundaries");
    let mut useTextStyles = a.b("useTextStyles");
    let mut garnish = a.b("garnish");
    let o_me = c.n_esimo::<TextGrid>(0);
    let o_you = c.n_esimo::<Pitch>(0);
    let me = &mut *cambia::<TextGrid>(&o_me.0);
    let you = &*ver::<Pitch>(&o_you.0);
    TextGrid_Pitch_drawSeparately(me, you, GRAPHICS, fromTime, toTime, fromFrequency, toFrequency, showBoundaries, useTextStyles, garnish, Pitch_speckle_YES, kPitch_unit::ERB)?;
    Ok(())
}
pub fn o_GRAPHICS_TextGrid_Pitch_speckleSeparatelyLogarithmic(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut showBoundaries = a.b("showBoundaries");
    let mut useTextStyles = a.b("useTextStyles");
    let mut garnish = a.b("garnish");
    let o_me = c.n_esimo::<TextGrid>(0);
    let o_you = c.n_esimo::<Pitch>(0);
    let me = &mut *cambia::<TextGrid>(&o_me.0);
    let you = &*ver::<Pitch>(&o_you.0);
    TextGrid_Pitch_drawSeparately(me, you, GRAPHICS, fromTime, toTime, fromFrequency, toFrequency, showBoundaries, useTextStyles, garnish, Pitch_speckle_YES, kPitch_unit::HERTZ_LOGARITHMIC)?;
    Ok(())
}
pub fn o_GRAPHICS_TextGrid_Pitch_speckleSeparatelyMel(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut showBoundaries = a.b("showBoundaries");
    let mut useTextStyles = a.b("useTextStyles");
    let mut garnish = a.b("garnish");
    let o_me = c.n_esimo::<TextGrid>(0);
    let o_you = c.n_esimo::<Pitch>(0);
    let me = &mut *cambia::<TextGrid>(&o_me.0);
    let you = &*ver::<Pitch>(&o_you.0);
    TextGrid_Pitch_drawSeparately(me, you, GRAPHICS, fromTime, toTime, fromFrequency, toFrequency, showBoundaries, useTextStyles, garnish, Pitch_speckle_YES, kPitch_unit::MEL)?;
    Ok(())
}
pub fn o_GRAPHICS_TextGrid_Pitch_speckleSeparatelySemitones(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut showBoundaries = a.b("showBoundaries");
    let mut useTextStyles = a.b("useTextStyles");
    let mut garnish = a.b("garnish");
    let o_me = c.n_esimo::<TextGrid>(0);
    let o_you = c.n_esimo::<Pitch>(0);
    let me = &mut *cambia::<TextGrid>(&o_me.0);
    let you = &*ver::<Pitch>(&o_you.0);
    TextGrid_Pitch_drawSeparately(me, you, GRAPHICS, fromTime, toTime, fromFrequency, toFrequency, showBoundaries, useTextStyles, garnish, Pitch_speckle_YES, kPitch_unit::MEL)?;
    Ok(())
}
pub fn o_GRAPHICS_TextGrid_Sound_draw(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut showBoundaries = a.b("showBoundaries");
    let mut useTextStyles = a.b("useTextStyles");
    let mut garnish = a.b("garnish");
    let o_me = c.n_esimo::<TextGrid>(0);
    let o_you = c.n_esimo::<Sound>(0);
    let me = &mut *cambia::<TextGrid>(&o_me.0);
    let you = &*ver::<Sound>(&o_you.0);
    TextGrid_Sound_draw(me, Some(you), GRAPHICS, fromTime, toTime, showBoundaries, useTextStyles, garnish)?;
    Ok(())
}
pub fn o_GRAPHICS_TextGrid_draw(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut showBoundaries = a.b("showBoundaries");
    let mut useTextStyles = a.b("useTextStyles");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<TextGrid>() {
    let me = &mut *cambia::<TextGrid>(&o_.0);
    TextGrid_Sound_draw(me, None, GRAPHICS, fromTime, toTime, showBoundaries, useTextStyles, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_FormantTier_speckle(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut maximumFrequency = a.r("maximumFrequency");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<FormantTier>() {
    let me = &mut *cambia::<FormantTier>(&o_.0);
    FormantTier_speckle(me, GRAPHICS, fromTime, toTime, maximumFrequency, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_old_PitchTier_draw(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut garnish = a.b("garnish");
    if !(toFrequency > fromFrequency) { return throw("Your maximum frequency should be greater than your minimum frequency."); }
    for o_ in c.todos::<PitchTier>() {
    let me = &mut *cambia::<PitchTier>(&o_.0);
    PitchTier_draw(me, GRAPHICS, fromTime, toTime, fromFrequency, toFrequency, garnish, "lines and speckles");
    }
    Ok(())
}
pub fn o_GRAPHICS_PitchTier_draw(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut garnish = a.b("garnish");
    let mut drawingMethod = a.s("drawingMethod");
    if !(toFrequency > fromFrequency) { return throw("Your maximum frequency should be greater than your minimum frequency."); }
    for o_ in c.todos::<PitchTier>() {
    let me = &mut *cambia::<PitchTier>(&o_.0);
    PitchTier_draw(me, GRAPHICS, fromTime, toTime, fromFrequency, toFrequency, garnish, drawingMethod);
    }
    Ok(())
}
pub fn o_GRAPHICS_PointProcess_draw(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<PointProcess>() {
    let me = &mut *cambia::<PointProcess>(&o_.0);
    PointProcess_draw(me, GRAPHICS, fromTime, toTime, garnish);
    }
    Ok(())
}
pub fn o_GRAPHICS_old_SpectrumTier_draw(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut fromPower = a.r("fromPower");
    let mut toPower = a.r("toPower");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<SpectrumTier>() {
    let me = &mut *cambia::<SpectrumTier>(&o_.0);
    SpectrumTier_draw(me, GRAPHICS, fromFrequency, toFrequency, fromPower, toPower, garnish, "lines and speckles");
    }
    Ok(())
}
pub fn o_GRAPHICS_SpectrumTier_draw(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut fromPower = a.r("fromPower");
    let mut toPower = a.r("toPower");
    let mut garnish = a.b("garnish");
    let mut drawingMethod = a.s("drawingMethod");
    for o_ in c.todos::<SpectrumTier>() {
    let me = &mut *cambia::<SpectrumTier>(&o_.0);
    SpectrumTier_draw(me, GRAPHICS, fromFrequency, toFrequency, fromPower, toPower, garnish, drawingMethod);
    }
    Ok(())
}
pub fn o_GRAPHICS_Cochleagram_paint(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Cochleagram>() {
    let me = &mut *cambia::<Cochleagram>(&o_.0);
    Cochleagram_paint(me, GRAPHICS, fromTime, toTime, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_Excitation_draw(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut minimum = a.r("minimum");
    let mut maximum = a.r("maximum");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Excitation>() {
    let me = &mut *cambia::<Excitation>(&o_.0);
    Excitation_draw(me, GRAPHICS, fromFrequency, toFrequency, minimum, maximum, garnish);
    }
    Ok(())
}
pub fn o_GRAPHICS_Formant_drawSpeckles(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut maximumFrequency = a.r("maximumFrequency");
    let mut dynamicRange = a.r("dynamicRange");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Formant>() {
    let me = &mut *cambia::<Formant>(&o_.0);
    Formant_drawSpeckles(me, GRAPHICS, fromTime, toTime, maximumFrequency, dynamicRange, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_Formant_drawTracks(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut maximumFrequency = a.r("maximumFrequency");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Formant>() {
    let me = &mut *cambia::<Formant>(&o_.0);
    Formant_drawTracks(me, GRAPHICS, fromTime, toTime, maximumFrequency, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_Formant_scatterPlot(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut horizontalFormantNumber = a.i("horizontalFormantNumber");
    let mut left = a.r("left");
    let mut right = a.r("right");
    let mut verticalFormantNumber = a.i("verticalFormantNumber");
    let mut bottom = a.r("bottom");
    let mut top = a.r("top");
    let mut markSize = a.r("markSize");
    let mut garnish = a.b("garnish");
    let mut markString = a.s("markString");
    for o_ in c.todos::<Formant>() {
    let me = &mut *cambia::<Formant>(&o_.0);
    Formant_scatterPlot(me, GRAPHICS, fromTime, toTime, horizontalFormantNumber, left, right, verticalFormantNumber, bottom, top, markSize, markString, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_Harmonicity_draw(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut minimum = a.r("minimum");
    let mut maximum = a.r("maximum");
    for o_ in c.todos::<Harmonicity>() {
    let me = &mut *cambia::<Harmonicity>(&o_.0);
    Matrix_drawRows(me, GRAPHICS, fromTime, toTime, 0.0, 0.0, minimum, maximum);
    }
    Ok(())
}
pub fn o_GRAPHICS_Intensity_draw(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut minimum = a.r("minimum");
    let mut maximum = a.r("maximum");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Intensity>() {
    let me = &mut *cambia::<Intensity>(&o_.0);
    Intensity_draw(me, GRAPHICS, fromTime, toTime, minimum, maximum, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_Pitch_Intensity_draw(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut fromIntensity = a.r("fromIntensity");
    let mut toIntensity = a.r("toIntensity");
    let mut garnish = a.b("garnish");
    let mut drawingMethod = a.i("drawingMethod");
    let o_me = c.n_esimo::<Pitch>(0);
    let o_you = c.n_esimo::<Intensity>(0);
    let me = &mut *cambia::<Pitch>(&o_me.0);
    let you = &*ver::<Intensity>(&o_you.0);
    Pitch_Intensity_draw(me, you, GRAPHICS, fromFrequency, toFrequency, fromIntensity, toIntensity, garnish, drawingMethod)?;
    Ok(())
}
pub fn o_GRAPHICS_old_Ltas_draw(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut fromPower = a.r("fromPower");
    let mut toPower = a.r("toPower");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Ltas>() {
    let me = &mut *cambia::<Ltas>(&o_.0);
    Ltas_draw(me, GRAPHICS, fromFrequency, toFrequency, fromPower, toPower, garnish, "Bars");
    }
    Ok(())
}
pub fn o_GRAPHICS_Ltas_draw(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut fromPower = a.r("fromPower");
    let mut toPower = a.r("toPower");
    let mut garnish = a.b("garnish");
    let mut drawingMethod = a.s("drawingMethod");
    for o_ in c.todos::<Ltas>() {
    let me = &mut *cambia::<Ltas>(&o_.0);
    Ltas_draw(me, GRAPHICS, fromFrequency, toFrequency, fromPower, toPower, garnish, drawingMethod);
    }
    Ok(())
}
pub fn o_GRAPHICS_ParamCurve_draw(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut tmin = a.r("tmin");
    let mut tmax = a.r("tmax");
    let mut step = a.r("step");
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<ParamCurve>() {
    let me = &mut *cambia::<ParamCurve>(&o_.0);
    ParamCurve_draw(me, GRAPHICS, tmin, tmax, step, xmin, xmax, ymin, ymax, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_Pitch_draw(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut garnish = a.b("garnish");
    if toFrequency <= fromFrequency {
        return throw("Maximum frequency must be greater than minimum frequency.");
    }
    for o_ in c.todos::<Pitch>() {
    let me = &mut *cambia::<Pitch>(&o_.0);
    Pitch_draw(me, GRAPHICS, fromTime, toTime, fromFrequency, toFrequency, garnish, Pitch_speckle_NO, kPitch_unit::HERTZ)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_Pitch_drawErb(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Pitch>() {
    let me = &mut *cambia::<Pitch>(&o_.0);
    Pitch_draw(me, GRAPHICS, fromTime, toTime, fromFrequency, toFrequency, garnish, Pitch_speckle_NO, kPitch_unit::ERB)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_Pitch_drawLogarithmic(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut garnish = a.b("garnish");
    if toFrequency <= fromFrequency {
        return throw("Maximum frequency must be greater than minimum frequency.");
    }
    for o_ in c.todos::<Pitch>() {
    let me = &mut *cambia::<Pitch>(&o_.0);
    Pitch_draw(me, GRAPHICS, fromTime, toTime, fromFrequency, toFrequency, garnish, Pitch_speckle_NO, kPitch_unit::HERTZ_LOGARITHMIC)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_Pitch_drawMel(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Pitch>() {
    let me = &mut *cambia::<Pitch>(&o_.0);
    Pitch_draw(me, GRAPHICS, fromTime, toTime, fromFrequency, toFrequency, garnish, Pitch_speckle_NO, kPitch_unit::MEL)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_Pitch_drawSemitones100(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Pitch>() {
    let me = &mut *cambia::<Pitch>(&o_.0);
    Pitch_draw(me, GRAPHICS, fromTime, toTime, fromFrequency, toFrequency, garnish, Pitch_speckle_NO, kPitch_unit::SEMITONES_100)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_Pitch_drawSemitones200(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Pitch>() {
    let me = &mut *cambia::<Pitch>(&o_.0);
    Pitch_draw(me, GRAPHICS, fromTime, toTime, fromFrequency, toFrequency, garnish, Pitch_speckle_NO, kPitch_unit::SEMITONES_200)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_Pitch_drawSemitones440(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Pitch>() {
    let me = &mut *cambia::<Pitch>(&o_.0);
    Pitch_draw(me, GRAPHICS, fromTime, toTime, fromFrequency, toFrequency, garnish, Pitch_speckle_NO, kPitch_unit::SEMITONES_440)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_Pitch_speckle(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut garnish = a.b("garnish");
    if toFrequency <= fromFrequency {
        return throw("Maximum frequency should be greater than minimum frequency.");
    }
    for o_ in c.todos::<Pitch>() {
    let me = &mut *cambia::<Pitch>(&o_.0);
    Pitch_draw(me, GRAPHICS, fromTime, toTime, fromFrequency, toFrequency, garnish, Pitch_speckle_YES, kPitch_unit::HERTZ)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_Pitch_speckleErb(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Pitch>() {
    let me = &mut *cambia::<Pitch>(&o_.0);
    Pitch_draw(me, GRAPHICS, fromTime, toTime, fromFrequency, toFrequency, garnish, Pitch_speckle_YES, kPitch_unit::ERB)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_Pitch_speckleLogarithmic(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut garnish = a.b("garnish");
    if toFrequency <= fromFrequency {
        return throw("Maximum frequency must be greater than minimum frequency.");
    }
    for o_ in c.todos::<Pitch>() {
    let me = &mut *cambia::<Pitch>(&o_.0);
    Pitch_draw(me, GRAPHICS, fromTime, toTime, fromFrequency, toFrequency, garnish, Pitch_speckle_YES, kPitch_unit::HERTZ_LOGARITHMIC)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_Pitch_speckleMel(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Pitch>() {
    let me = &mut *cambia::<Pitch>(&o_.0);
    Pitch_draw(me, GRAPHICS, fromTime, toTime, fromFrequency, toFrequency, garnish, Pitch_speckle_YES, kPitch_unit::MEL)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_Pitch_speckleSemitones100(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Pitch>() {
    let me = &mut *cambia::<Pitch>(&o_.0);
    Pitch_draw(me, GRAPHICS, fromTime, toTime, fromFrequency, toFrequency, garnish, Pitch_speckle_YES, kPitch_unit::SEMITONES_100)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_Pitch_speckleSemitones200(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Pitch>() {
    let me = &mut *cambia::<Pitch>(&o_.0);
    Pitch_draw(me, GRAPHICS, fromTime, toTime, fromFrequency, toFrequency, garnish, Pitch_speckle_YES, kPitch_unit::SEMITONES_200)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_Pitch_speckleSemitones440(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Pitch>() {
    let me = &mut *cambia::<Pitch>(&o_.0);
    Pitch_draw(me, GRAPHICS, fromTime, toTime, fromFrequency, toFrequency, garnish, Pitch_speckle_YES, kPitch_unit::SEMITONES_440)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_old_PitchTier_Pitch_draw(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut lineTypeForNonperiodicIntervals = a.i("lineTypeForNonperiodicIntervals");
    let mut garnish = a.b("garnish");
    let o_me = c.n_esimo::<PitchTier>(0);
    let o_you = c.n_esimo::<Pitch>(0);
    let me = &mut *cambia::<PitchTier>(&o_me.0);
    let you = &*ver::<Pitch>(&o_you.0);
    PitchTier_Pitch_draw(me, you, GRAPHICS, fromTime, toTime, fromFrequency, toFrequency, lineTypeForNonperiodicIntervals, garnish, "lines and speckles")?;
    Ok(())
}
pub fn o_GRAPHICS_PitchTier_Pitch_draw(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut lineTypeForNonperiodicIntervals = a.i("lineTypeForNonperiodicIntervals");
    let mut garnish = a.b("garnish");
    let mut drawingMethod = a.s("drawingMethod");
    let o_me = c.n_esimo::<PitchTier>(0);
    let o_you = c.n_esimo::<Pitch>(0);
    let me = &mut *cambia::<PitchTier>(&o_me.0);
    let you = &*ver::<Pitch>(&o_you.0);
    PitchTier_Pitch_draw(me, you, GRAPHICS, fromTime, toTime, fromFrequency, toFrequency, lineTypeForNonperiodicIntervals, garnish, drawingMethod)?;
    Ok(())
}
pub fn o_GRAPHICS_Polygon_draw(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    for o_ in c.todos::<Polygon>() {
    let me = &mut *cambia::<Polygon>(&o_.0);
    Polygon_draw(me, GRAPHICS, xmin, xmax, ymin, ymax);
    }
    Ok(())
}
pub fn o_GRAPHICS_Polygon_drawCircles(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut diameter = a.r("diameter");
    for o_ in c.todos::<Polygon>() {
    let me = &mut *cambia::<Polygon>(&o_.0);
    Polygon_drawCircles(me, GRAPHICS, xmin, xmax, ymin, ymax, diameter);
    }
    Ok(())
}
pub fn o_GRAPHICS_Polygon_drawClosed(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    for o_ in c.todos::<Polygon>() {
    let me = &mut *cambia::<Polygon>(&o_.0);
    Polygon_drawClosed(me, GRAPHICS, xmin, xmax, ymin, ymax);
    }
    Ok(())
}
pub fn o_GRAPHICS_Polygons_drawConnection(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut arrow = a.b("arrow");
    let mut relativeLength = a.r("relativeLength");
    let o_me = c.n_esimo::<Polygon>(0);
    let o_you = c.n_esimo::<Polygon>(1);
    let me = &mut *cambia::<Polygon>(&o_me.0);
    let you = &*ver::<Polygon>(&o_you.0);
    Polygons_drawConnection(me, you, GRAPHICS, xmin, xmax, ymin, ymax, arrow, relativeLength);
    Ok(())
}
pub fn o_GRAPHICS_Polygon_paint(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut colour = color(a.c("colour"));
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    for o_ in c.todos::<Polygon>() {
    let me = &mut *cambia::<Polygon>(&o_.0);
    Polygon_paint(me, GRAPHICS, colour, xmin, xmax, ymin, ymax);
    }
    Ok(())
}
pub fn o_GRAPHICS_Polygon_paintCircles(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut xmin = a.r("xmin");
    let mut xmax = a.r("xmax");
    let mut ymin = a.r("ymin");
    let mut ymax = a.r("ymax");
    let mut diameter = a.r("diameter");
    for o_ in c.todos::<Polygon>() {
    let me = &mut *cambia::<Polygon>(&o_.0);
    Polygon_paintCircles(me, GRAPHICS, xmin, xmax, ymin, ymax, diameter);
    }
    Ok(())
}
pub fn o_GRAPHICS_Spectrogram_paint(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut maximum = a.r("maximum");
    let mut autoscaling = a.b("autoscaling");
    let mut dynamicRange = a.r("dynamicRange");
    let mut preEmphasis = a.r("preEmphasis");
    let mut dynamicCompression = a.r("dynamicCompression");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Spectrogram>() {
    let me = &mut *cambia::<Spectrogram>(&o_.0);
    Spectrogram_paint(me, GRAPHICS, fromTime, toTime, fromFrequency, toFrequency, maximum, autoscaling, dynamicRange, preEmphasis, dynamicCompression, kSpectrogram_colourMap::GREY, false, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_Spectrum_draw(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut minimumPower = a.r("minimumPower");
    let mut maximumPower = a.r("maximumPower");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Spectrum>() {
    let me = &mut *cambia::<Spectrum>(&o_.0);
    Spectrum_draw(me, GRAPHICS, fromFrequency, toFrequency, minimumPower, maximumPower, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_Spectrum_drawLogFreq(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromFrequency = a.r("fromFrequency");
    let mut toFrequency = a.r("toFrequency");
    let mut minimumPower = a.r("minimumPower");
    let mut maximumPower = a.r("maximumPower");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Spectrum>() {
    let me = &mut *cambia::<Spectrum>(&o_.0);
    Spectrum_drawLogFreq(me, GRAPHICS, fromFrequency, toFrequency, minimumPower, maximumPower, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_Transition_drawAsNumbers(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut format = a.i("format");
    let mut precision = a.i("precision");
    for o_ in c.todos::<Transition>() {
    let me = &mut *cambia::<Transition>(&o_.0);
    Transition_drawAsNumbers(me, GRAPHICS, format, precision)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__Network_draw(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut useColour = a.b("useColour");
    for o_ in c.todos::<Network>() {
    let me = &mut *cambia::<Network>(&o_.0);
    Network_draw(me, GRAPHICS, useColour)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__OTGrammar_drawTableau(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut inputString = a.s("inputString");
    for o_ in c.todos::<OTGrammar>() {
    let me = &mut *cambia::<OTGrammar>(&o_.0);
    OTGrammar_drawTableau(me, GRAPHICS, false, inputString)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__OTGrammar_drawTableau_narrowly(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut inputString = a.s("inputString");
    for o_ in c.todos::<OTGrammar>() {
    let me = &mut *cambia::<OTGrammar>(&o_.0);
    OTGrammar_drawTableau(me, GRAPHICS, true, inputString)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__OTMulti_drawTableau(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut partialForm1 = a.s("partialForm1");
    let mut partialForm2 = a.s("partialForm2");
    let mut showDisharmonies = a.b("showDisharmonies");
    for o_ in c.todos::<OTMulti>() {
    let me = &mut *cambia::<OTMulti>(&o_.0);
    OTMulti_drawTableau(me, GRAPHICS, partialForm1, partialForm2, false, showDisharmonies)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__OTMulti_drawTableau_narrowly(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut partialForm1 = a.s("partialForm1");
    let mut partialForm2 = a.s("partialForm2");
    let mut showDisharmonies = a.b("showDisharmonies");
    for o_ in c.todos::<OTMulti>() {
    let me = &mut *cambia::<OTMulti>(&o_.0);
    OTMulti_drawTableau(me, GRAPHICS, partialForm1, partialForm2, true, showDisharmonies)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_NoulliGrid_paint(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<NoulliGrid>() {
    let me = &mut *cambia::<NoulliGrid>(&o_.0);
    NoulliGrid_paint(me, GRAPHICS, fromTime, toTime, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_CubeGrid_paint(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromTime = a.r("fromTime");
    let mut toTime = a.r("toTime");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<CubeGrid>() {
    let me = &mut *cambia::<CubeGrid>(&o_.0);
    CubeGrid_paint(me, GRAPHICS, fromTime, toTime, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__LogisticRegression_drawBoundary(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut horizontalFactor = a.s("horizontalFactor");
    let mut fromHorizontal = a.r("fromHorizontal");
    let mut toHorizontal = a.r("toHorizontal");
    let mut verticalFactor = a.s("verticalFactor");
    let mut fromVertical = a.r("fromVertical");
    let mut toVertical = a.r("toVertical");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<LogisticRegression>() {
    let me = &mut *cambia::<LogisticRegression>(&o_.0);
    let xfactor = Regression_getFactorIndexFromFactorName_e(me, horizontalFactor)?;
    let yfactor = Regression_getFactorIndexFromFactorName_e(me, verticalFactor)?;
    LogisticRegression_drawBoundary(me, GRAPHICS, xfactor, fromHorizontal, toHorizontal, yfactor, fromVertical, toVertical, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__Table_scatterPlot(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut horizontalColumnName = a.s("horizontalColumnName");
    let mut fromHorizontal = a.r("fromHorizontal");
    let mut toHorizontal = a.r("toHorizontal");
    let mut verticalColumnName = a.s("verticalColumnName");
    let mut fromVertical = a.r("fromVertical");
    let mut toVertical = a.r("toVertical");
    let mut marksColumnName = a.s("marksColumnName");
    let mut fontSize = a.r("fontSize");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Table>() {
    let me = &mut *cambia::<Table>(&o_.0);
    let horizontalColumnNumber = alg::Table_columnNameToNumber_e(me, horizontalColumnName)?;
    let verticalColumnNumber = alg::Table_columnNameToNumber_e(me, verticalColumnName)?;
    let marksColumnNumber = alg::Table_columnNameToNumber_e(me, marksColumnName)?;
    Table_scatterPlot(me, GRAPHICS, horizontalColumnNumber, verticalColumnNumber, fromHorizontal, toHorizontal, fromVertical, toVertical, marksColumnNumber, fontSize, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__Table_scatterPlot_mark(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut horizontalColumnName = a.s("horizontalColumnName");
    let mut fromHorizontal = a.r("fromHorizontal");
    let mut toHorizontal = a.r("toHorizontal");
    let mut verticalColumnName = a.s("verticalColumnName");
    let mut fromVertical = a.r("fromVertical");
    let mut toVertical = a.r("toVertical");
    let mut markSize = a.r("markSize");
    let mut garnish = a.b("garnish");
    let mut markString = a.s("markString");
    for o_ in c.todos::<Table>() {
    let me = &mut *cambia::<Table>(&o_.0);
    let horizontalColumnNumber = alg::Table_columnNameToNumber_e(me, horizontalColumnName)?;
    let verticalColumnNumber = alg::Table_columnNameToNumber_e(me, verticalColumnName)?;
    Table_scatterPlot_mark(me, GRAPHICS, horizontalColumnNumber, verticalColumnNumber, fromHorizontal, toHorizontal, fromVertical, toVertical, markSize, markString, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_EACH__Table_drawEllipse(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut horizontalColumnName = a.s("horizontalColumnName");
    let mut fromHorizontal = a.r("fromHorizontal");
    let mut toHorizontal = a.r("toHorizontal");
    let mut verticalColumnName = a.s("verticalColumnName");
    let mut fromVertical = a.r("fromVertical");
    let mut toVertical = a.r("toVertical");
    let mut numberOfSigmas = a.r("numberOfSigmas");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<Table>() {
    let me = &mut *cambia::<Table>(&o_.0);
    let horizontalColumnNumber = alg::Table_columnNameToNumber_e(me, horizontalColumnName)?;
    let verticalColumnNumber = alg::Table_columnNameToNumber_e(me, verticalColumnName)?;
    Table_drawEllipse_e(me, GRAPHICS, horizontalColumnNumber, verticalColumnNumber, fromHorizontal, toHorizontal, fromVertical, toVertical, numberOfSigmas, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_TableOfReal_drawAsNumbers(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromRow = a.i("fromRow");
    let mut toRow = a.i("toRow");
    let mut format = a.i("format");
    let mut precision = a.i("precision");
    for o_ in c.todos::<TableOfReal>() {
    let me = &mut *cambia::<TableOfReal>(&o_.0);
    TableOfReal_drawAsNumbers(me, GRAPHICS, fromRow, toRow, format, precision)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_TableOfReal_drawAsNumbers_if(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromRow = a.i("fromRow");
    let mut toRow = a.i("toRow");
    let mut format = a.i("format");
    let mut precision = a.i("precision");
    let mut condition = a.s("condition");
    for o_ in c.todos::<TableOfReal>() {
    let me = &mut *cambia::<TableOfReal>(&o_.0);
    TableOfReal_drawAsNumbers_if(me, GRAPHICS, fromRow, toRow, format, precision, condition, c.p)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_TableOfReal_drawAsSquares(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromRow = a.i("fromRow");
    let mut toRow = a.i("toRow");
    let mut fromColumn = a.i("fromColumn");
    let mut toColumn = a.i("toColumn");
    let mut garnish = a.b("garnish");
    for o_ in c.todos::<TableOfReal>() {
    let me = &mut *cambia::<TableOfReal>(&o_.0);
    TableOfReal_drawAsSquares(me, GRAPHICS, fromRow, toRow, fromColumn, toColumn, garnish)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_TableOfReal_drawHorizontalLines(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromRow = a.i("fromRow");
    let mut toRow = a.i("toRow");
    for o_ in c.todos::<TableOfReal>() {
    let me = &mut *cambia::<TableOfReal>(&o_.0);
    TableOfReal_drawHorizontalLines(me, GRAPHICS, fromRow, toRow)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_TableOfReal_drawLeftAndRightLines(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromRow = a.i("fromRow");
    let mut toRow = a.i("toRow");
    for o_ in c.todos::<TableOfReal>() {
    let me = &mut *cambia::<TableOfReal>(&o_.0);
    TableOfReal_drawLeftAndRightLines(me, GRAPHICS, fromRow, toRow)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_TableOfReal_drawTopAndBottomLines(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromRow = a.i("fromRow");
    let mut toRow = a.i("toRow");
    for o_ in c.todos::<TableOfReal>() {
    let me = &mut *cambia::<TableOfReal>(&o_.0);
    TableOfReal_drawTopAndBottomLines(me, GRAPHICS, fromRow, toRow)?;
    }
    Ok(())
}
pub fn o_GRAPHICS_TableOfReal_drawVerticalLines(c: &mut Ctx) -> R<()> {
    let a = std::mem::take(&mut c.a);
    let mut pic_ = dibujo(c); let GRAPHICS = pic_.praat_picture_open();
    let mut fromRow = a.i("fromRow");
    let mut toRow = a.i("toRow");
    for o_ in c.todos::<TableOfReal>() {
    let me = &mut *cambia::<TableOfReal>(&o_.0);
    TableOfReal_drawVerticalLines(me, GRAPHICS, fromRow, toRow)?;
    }
    Ok(())
}
