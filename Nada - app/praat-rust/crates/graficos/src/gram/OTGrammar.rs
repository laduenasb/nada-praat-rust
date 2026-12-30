// SPDX-License-Identifier: GPL-3.0-or-later
//! gram/OTGrammar.cpp. Copyright (C) 1997-2026 Paul Boersma
use crate::comun::*;

pub fn _OTGrammar_fillInHarmonies(me: &mut OTGrammar, itab: i64) {
    if me.decisionStrategy == kOTGrammar_decisionStrategy::OPTIMALITY_THEORY {
        return;
    }
    for icand in 1..=me.tableaus[u(itab)].numberOfCandidates {
        let marks = me.tableaus[u(itab)].candidates[u(icand)].marks.clone();
        let mut disharmony = Largo::from(0.0);
        if me.decisionStrategy == kOTGrammar_decisionStrategy::HARMONIC_GRAMMAR || me.decisionStrategy == kOTGrammar_decisionStrategy::MAXIMUM_ENTROPY {
            for icons in 1..=me.numberOfConstraints {
                disharmony += Largo::from(me.constraints[u(icons)].disharmony * marks[u(icons)] as f64);
            }
        } else if me.decisionStrategy == kOTGrammar_decisionStrategy::EXPONENTIAL_HG || me.decisionStrategy == kOTGrammar_decisionStrategy::EXPONENTIAL_MAXIMUM_ENTROPY {
            for icons in 1..=me.numberOfConstraints {
                disharmony += Largo::from(exp(me.constraints[u(icons)].disharmony) * marks[u(icons)] as f64);
            }
        } else if me.decisionStrategy == kOTGrammar_decisionStrategy::LINEAR_OT || me.decisionStrategy == kOTGrammar_decisionStrategy::NONNEGATIVE_MAXIMUM_ENTROPY {
            for icons in 1..=me.numberOfConstraints {
                if me.constraints[u(icons)].disharmony > 0.0 {
                    disharmony += Largo::from(me.constraints[u(icons)].disharmony * marks[u(icons)] as f64);
                }
            }
        } else if me.decisionStrategy == kOTGrammar_decisionStrategy::POSITIVE_HG {
            for icons in 1..=me.numberOfConstraints {
                let constraintDisharmony = max(me.constraints[u(icons)].disharmony, 1.0);
                disharmony += Largo::from(constraintDisharmony * marks[u(icons)] as f64);
            }
        } else {
            Melder_crash("_OTGrammar_fillInHarmonies: unimplemented decision strategy.");
        }
        me.tableaus[u(itab)].candidates[u(icand)].harmony = -disharmony.f64();
    }
}
pub fn OTGrammar_constraintWidth(g: &mut Graphics, name: &str) -> R<f64> {
    let text = Melder_sprint(100, name);
    if let Some((a, b)) = text.split_once('\n') { let (a, b) = (g.Graphics_textWidth(a)?, g.Graphics_textWidth(b)?); return Ok(if a > b { a } else { b }); }
    g.Graphics_textWidth(&text)
}
pub fn OTGrammar_drawTableau(me: &mut OTGrammar, g: &mut Graphics, vertical: bool, input: &str) -> R<()> {
    (|| -> R<()> {
        let fontSize = g.Graphics_inqFontSize();
        let colour = g.Graphics_inqColour();
        let itab = alg::OTGrammar_getTableau(me, input)?;
        _OTGrammar_fillInHarmonies(me, itab);
        let winner = alg::OTGrammar_getWinner(me, itab);
        g.Graphics_setWindow(0.0, 1.0, 0.0, 1.0)?;
        let margin = g.Graphics_dxMMtoWC(1.0);
        let fingerWidth = g.Graphics_dxMMtoWC(7.0) * fontSize / 12.0;
        let doubleLineDx = g.Graphics_dxMMtoWC(0.9);
        let doubleLineDy = g.Graphics_dyMMtoWC(0.9);
        let rowHeight = g.Graphics_dyMMtoWC(1.5 * fontSize * 25.4 / 72.0);
        let descent = rowHeight * 0.5;
        let worldAspectRatio = g.Graphics_dyMMtoWC(1.0) / g.Graphics_dxMMtoWC(1.0);
        let mut headerHeight = 0.0;
        if vertical {
            headerHeight = 0.0;
            for icons in 1..=me.numberOfConstraints {
                let constraint = &me.constraints[u(icons)];
                let constraintTextWidth = g.Graphics_textWidth(s(&constraint.name))?;
                if constraintTextWidth > headerHeight {
                    headerHeight = constraintTextWidth;
                }
            }
            headerHeight = fma(margin, 2.0, headerHeight);
            headerHeight *= worldAspectRatio;
        } else {
            headerHeight = rowHeight;
            for icons in 1..=me.numberOfConstraints {
                let constraint = &me.constraints[u(icons)];
                if s(&constraint.name).contains('\n') {
                    headerHeight *= 1.6;
                    break;
                }
            }
        }
        let mut candWidth = g.Graphics_textWidth(input)?;
        let tableau = &me.tableaus[u(itab)];
        let mut numberOfOptimalCandidates = 0;
        for icand in 1..=tableau.numberOfCandidates {
            let mut width = g.Graphics_textWidth(s(&tableau.candidates[u(icand)].output))?;
            if alg::OTGrammar_compareCandidates(me, itab, icand, itab, winner) as i64 == 0 {
                width += fingerWidth;
                numberOfOptimalCandidates += 1;
            }
            if width > candWidth {
                candWidth = width;
            }
        }
        candWidth = fma(margin, 3.0, candWidth);
        let mut tableauWidth = candWidth + doubleLineDx;
        if vertical {
            tableauWidth += rowHeight * me.numberOfConstraints as f64 / worldAspectRatio;
        } else {
            for icons in 1..=me.numberOfConstraints {
                let constraint = &me.constraints[u(icons)];
                tableauWidth += OTGrammar_constraintWidth(g, s(&constraint.name))?;
            }
            tableauWidth = fma(margin * 2.0, me.numberOfConstraints as f64, tableauWidth);
        }
        let mut x = doubleLineDx;
        let mut y = 1.0 - doubleLineDy;
        g.Graphics_rectangle(x, x + tableauWidth, fma(-(tableau.numberOfCandidates as f64), rowHeight, y - headerHeight) - doubleLineDy, y);
        y -= headerHeight;
        g.Graphics_setTextAlignment(H::Centre, V::Half);
        g.Graphics_text(fma(0.5, candWidth, x), fma(0.5, headerHeight, y), input);
        g.Graphics_rectangle(x, x + candWidth, y, y + headerHeight);
        x += candWidth + doubleLineDx;
        if vertical {
            g.Graphics_setTextRotation(90.0);
        }
        for icons in 1..=me.numberOfConstraints {
            let constraint = &me.constraints[u(me.index[u(icons)])];
            let mut width = if vertical { rowHeight / worldAspectRatio } else { fma(margin, 2.0, OTGrammar_constraintWidth(g, s(&constraint.name))?) };
            if s(&constraint.name).contains('\n') && !vertical {
                let (text, detras) = s(&constraint.name).split_once('\n').unwrap();
                g.Graphics_setTextAlignment(H::Centre, V::Top);
                g.Graphics_text(fma(0.5, width, x), y + headerHeight, text);
                g.Graphics_setTextAlignment(H::Centre, V::Bottom);
                g.Graphics_text(fma(0.5, width, x), y, detras);
            } else if vertical {
                g.Graphics_setTextAlignment(H::Left, V::Half);
                g.Graphics_text(fma(0.5, width, x), y + margin, s(&constraint.name));
            } else {
                g.Graphics_setTextAlignment(H::Centre, V::Half);
                g.Graphics_text(fma(0.5, width, x), fma(0.5, headerHeight, y), s(&constraint.name));
            }
            if constraint.tiedToTheLeft {
                g.Graphics_setLineType((1) as i32);
            }
            g.Graphics_line(x, y, x, y + headerHeight);
            g.Graphics_setLineType((0) as i32);
            g.Graphics_line(x, y, x + width, y);
            x += width;
        }
        if vertical {
            g.Graphics_setTextRotation(0.0);
        }
        y -= doubleLineDy;
        for icand in 1..=tableau.numberOfCandidates {
            let crucialCell = alg::OTGrammar_crucialCell(me, itab, icand, winner, numberOfOptimalCandidates);
            let candidateIsOptimal = alg::OTGrammar_compareCandidates(me, itab, icand, itab, winner) as i64 == 0;
            x = doubleLineDx;
            y -= rowHeight;
            g.Graphics_setTextAlignment(H::Right, V::Half);
            g.Graphics_text(x + candWidth - margin, y + descent, s(&tableau.candidates[u(icand)].output));
            if candidateIsOptimal {
                g.Graphics_setTextAlignment(H::Left, V::Half);
                g.Graphics_setFontSize(1.5 * fontSize);
                if numberOfOptimalCandidates > 1 {
                    g.Graphics_setColour(Melder_RED);
                }
                g.Graphics_text(x + margin, y + descent - g.Graphics_dyMMtoWC(1.0) * fontSize / 12.0, "☞");
                g.Graphics_setColour(colour);
                g.Graphics_setFontSize(fontSize);
            }
            g.Graphics_rectangle(x, x + candWidth, y, y + rowHeight);
            x = fma(2.0, doubleLineDx, candWidth);
            g.Graphics_setGrey(0.9);
            for icons in 1..=me.numberOfConstraints {
                let mut index = me.index[u(icons)];
                let constraint = &me.constraints[u(index)];
                let mut width = (if vertical { rowHeight / worldAspectRatio } else { fma(margin, 2.0, OTGrammar_constraintWidth(g, s(&constraint.name))?) });
                if icons > crucialCell {
                    g.Graphics_fillRectangle(x, x + width, y, y + rowHeight);
                }
                x += width;
            }
            g.Graphics_setColour(colour);
            x = fma(2.0, doubleLineDx, candWidth);
            g.Graphics_setTextAlignment(H::Centre, V::Half);
            for icons in 1..=me.numberOfConstraints {
                let index = me.index[u(icons)];
                let constraint = &me.constraints[u(index)];
                let width = if vertical { rowHeight / worldAspectRatio } else { fma(margin, 2.0, OTGrammar_constraintWidth(g, s(&constraint.name))?) };
                let mut markString = String::new();
                if me.decisionStrategy == kOTGrammar_decisionStrategy::OPTIMALITY_THEORY {
                    if icons == crucialCell && !candidateIsOptimal && !constraint.tiedToTheLeft && !constraint.tiedToTheRight {
                        let winnerMarks = tableau.candidates[u(winner)].marks[u(index)];
                        for imark in 1..=winnerMarks + 1 {
                            markString.push('*');
                        }
                        for imark in tableau.candidates[u(icand)].marks[u(index)]..0 {
                            markString.push('+');
                        }
                        markString.push('!');
                        for imark in winnerMarks + 2..=tableau.candidates[u(icand)].marks[u(index)] {
                            markString.push('*');
                        }
                    } else {
                        if !candidateIsOptimal && (constraint.tiedToTheLeft || constraint.tiedToTheRight) && crucialCell >= 1 && constraint.disharmony == me.constraints[u(me.index[u(crucialCell)])].disharmony {
                            g.Graphics_setColour(Melder_RED);
                        }
                        for imark in 1..=tableau.candidates[u(icand)].marks[u(index)] {
                            markString.push('*');
                        }
                        for imark in tableau.candidates[u(icand)].marks[u(index)]..0 {
                            markString.push('+');
                        }
                    }
                } else {
                    for imark in 1..=tableau.candidates[u(icand)].marks[u(index)] {
                        markString.push('*');
                    }
                    for imark in tableau.candidates[u(icand)].marks[u(index)]..0 {
                        markString.push('+');
                    }
                }
                g.Graphics_text(fma(0.5, width, x), y + descent, &markString);
                g.Graphics_setColour(colour);
                if constraint.tiedToTheLeft {
                    g.Graphics_setLineType((1) as i32);
                }
                g.Graphics_line(x, y, x, y + rowHeight);
                g.Graphics_setLineType((0) as i32);
                g.Graphics_line(x, y + rowHeight, x + width, y + rowHeight);
                x += width;
            }
            if me.decisionStrategy != kOTGrammar_decisionStrategy::OPTIMALITY_THEORY {
                g.Graphics_setTextAlignment(H::Left, V::Half);
                let value = tableau.candidates[u(icand)].harmony;
                if me.decisionStrategy == kOTGrammar_decisionStrategy::EXPONENTIAL_HG || me.decisionStrategy == kOTGrammar_decisionStrategy::EXPONENTIAL_MAXIMUM_ENTROPY {
                    g.Graphics_text(x, y + descent, &format!("{}", Melder_graphicalHalf(value)));
                } else {
                    g.Graphics_text(x, y + descent, &format!("{}", ftoa::fixed(value, 3)));
                }
            }
        }
        x = doubleLineDx;
        y = 1.0 - doubleLineDy;
        g.Graphics_rectangle(x, x + tableauWidth, fma(-(tableau.numberOfCandidates as f64), rowHeight, y - headerHeight) - doubleLineDy, y);
        Ok(())
    })().context(|| format!("{}: tableau not drawn.", messageName(me)))
}
