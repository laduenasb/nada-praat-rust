// SPDX-License-Identifier: GPL-3.0-or-later
//! gram/OTMulti.cpp. Copyright (C) 2005-2025 Paul Boersma
use crate::comun::*;

pub fn OTMulti_crucialCell(me: &OTMulti, icand: i64, iwinner: i64, numberOfOptimalCandidates: i64, form1: &str, form2: &str) -> i64 {
    if me.numberOfCandidates < 2 {
        return 0;
    }
    if alg::OTMulti_compareCandidates(me, icand, iwinner) as i64 == 0 {
        if numberOfOptimalCandidates > 1 {} else {
            let mut secondBest = 0;
            for jcand in 1..=me.numberOfCandidates {
                if alg::OTMulti_candidateMatches(me, jcand, form1, form2) && alg::OTMulti_compareCandidates(me, jcand, iwinner) as i64 != 0 {
                    if secondBest == 0 {
                        secondBest = jcand;
                    } else if (alg::OTMulti_compareCandidates(me, jcand, secondBest) as i64) < 0 {
                        secondBest = jcand;
                    }
                }
            }
            if secondBest == 0 {
                return 0;
            }
            return OTMulti_crucialCell(me, secondBest, iwinner, 1, form1, form2);
        }
    } else {
        let candidateMarks = &me.candidates[u(icand)].marks;
        let winnerMarks = &me.candidates[u(iwinner)].marks;
        for icons in 1..=me.numberOfConstraints {
            let numberOfCandidateMarks = candidateMarks[u(me.index[u(icons)])];
            let numberOfWinnerMarks = winnerMarks[u(me.index[u(icons)])];
            if numberOfCandidateMarks > numberOfWinnerMarks {
                return icons;
            }
        }
    }
    me.numberOfConstraints
}
pub fn OTMulti_constraintWidth(g: &mut Graphics, constraint: &OTConstraint, showDisharmony: bool) -> R<f64> {
    let mut maximumWidth = (if showDisharmony { 0.8 * g.Graphics_textWidth(&format!("{}", ftoa::fixed(constraint.disharmony, 1)))? } else { 0.0 });
    let text = Melder_sprint(100, s(&constraint.name));
    for linea in text.splitn(2, '\n') { let w = g.Graphics_textWidth(linea)?; if w > maximumWidth { maximumWidth = w; } }
    Ok(maximumWidth)
}
pub fn OTMulti_drawTableau(me: &mut OTMulti, g: &mut Graphics, form1: &str, form2: &str, vertical: bool, showDisharmonies: bool) -> R<()> {
    let mut winner = 0;
    let mut winner1 = 0;
    let mut winner2 = 0;
    let mut x = 0.0;
    let mut y = 0.0;
    let fontSize = g.Graphics_inqFontSize();
    let colour = g.Graphics_inqColour();
    let bidirectional = car(form1, 0) != '\0' && car(form2, 0) != '\0';
    if let Ok(w) = alg::OTMulti_getWinner(me, form1, form2) { winner = w } else {
        g.Graphics_setWindow(0.0, 1.0, 0.0, 1.0)?;
        g.Graphics_setTextAlignment(H::Left, V::Half);
        g.Graphics_rectangle(0.0, 1.0, 0.0, 1.0);
        g.Graphics_text(0.0, 0.5, "(no matching candidates)");
        return Ok(());
    }
    if bidirectional {
        winner1 = alg::OTMulti_getWinner(me, form1, "")?;
        winner2 = alg::OTMulti_getWinner(me, form2, "")?;
    }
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
                headerHeight = fma(0.7, rowHeight, headerHeight);
                break;
            }
        }
    }
    let mut candWidth = g.Graphics_textWidth_ps(form1, true) + g.Graphics_textWidth_ps(form2, true);
    let mut numberOfMatchingCandidates = 0;
    let mut numberOfOptimalCandidates = 0;
    let mut numberOfOptimalCandidates1 = 0;
    let mut numberOfOptimalCandidates2 = 0;
    for icand in 1..=me.numberOfCandidates {
        if (car(form1, 0) != '\0' && alg::OTMulti_candidateMatches(me, icand, form1, "")) || (car(form2, 0) != '\0' && alg::OTMulti_candidateMatches(me, icand, form2, "")) || (car(form1, 0) == '\0' && car(form2, 0) == '\0') {
            let mut width = g.Graphics_textWidth_ps(s(&me.candidates[u(icand)].string), true);
            if width > candWidth {
                candWidth = width;
            }
            numberOfMatchingCandidates += 1;
            if alg::OTMulti_compareCandidates(me, icand, winner) as i64 == 0 {
                numberOfOptimalCandidates += 1;
            }
            if winner1 != 0 && alg::OTMulti_compareCandidates(me, icand, winner1) as i64 == 0 {
                numberOfOptimalCandidates1 += 1;
            }
            if winner2 != 0 && alg::OTMulti_compareCandidates(me, icand, winner2) as i64 == 0 {
                numberOfOptimalCandidates2 += 1;
            }
        }
    }
    candWidth += fma(fingerWidth, (if bidirectional { 3 } else { 1 }) as f64, margin * 3.0);
    let mut tableauWidth = Largo::from(candWidth + doubleLineDx);
    if vertical {
        tableauWidth += Largo::from(rowHeight * me.numberOfConstraints as f64 / worldAspectRatio);
    } else {
        for icons in 1..=me.numberOfConstraints {
            let constraint = &me.constraints[u(icons)];
            tableauWidth += Largo::from(OTMulti_constraintWidth(g, constraint, showDisharmonies)?);
        }
        tableauWidth += Largo::from(margin * 2.0 * me.numberOfConstraints as f64);
    }
    x = doubleLineDx;
    y = 1.0 - doubleLineDy;
    if showDisharmonies {
        y = fma(-0.6, rowHeight, y);
    }
    g.Graphics_rectangle(x, (Largo::from(x) + tableauWidth).f64(), fma(-(numberOfMatchingCandidates as f64), rowHeight, y - headerHeight) - doubleLineDy, y);
    y -= headerHeight;
    g.Graphics_setTextAlignment(H::Centre, V::Half);
    g.Graphics_text(fma(0.5, candWidth, x), fma(0.5, headerHeight, y), &format!("{}{}", form1, form2));
    g.Graphics_rectangle(x, x + candWidth, y, y + headerHeight);
    x += candWidth + doubleLineDx;
    if vertical {
        g.Graphics_setTextRotation(90.0);
    }
    for icons in 1..=me.numberOfConstraints {
        let constraint = &me.constraints[u(me.index[u(icons)])];
        let mut width = (if vertical { rowHeight / worldAspectRatio } else { fma(margin, 2.0, OTMulti_constraintWidth(g, constraint, showDisharmonies)?) });
        if s(&constraint.name).contains('\n') && !vertical {
            let texto = Melder_sprint(200, s(&constraint.name)); let (text, detras) = texto.split_once('\n').unwrap_or((&texto, ""));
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
        if showDisharmonies {
            g.Graphics_setFontSize(0.8 * fontSize);
            if vertical {
                g.Graphics_setTextAlignment(H::Left, V::Half);
            } else {
                g.Graphics_setTextAlignment(H::Centre, V::Bottom);
            }
            g.Graphics_text(fma(0.5, width, x), y + headerHeight, &format!("{}", ftoa::fixed(constraint.disharmony, 1)));
            g.Graphics_setFontSize(fontSize);
        }
        g.Graphics_line(x, y, x, y + headerHeight);
        g.Graphics_line(x, y, x + width, y);
        x += width;
    }
    if vertical {
        g.Graphics_setTextRotation(0.0);
    }
    y -= doubleLineDy;
    for icand in 1..=me.numberOfCandidates {
        if (car(form1, 0) != '\0' && alg::OTMulti_candidateMatches(me, icand, form1, "")) || (car(form2, 0) != '\0' && alg::OTMulti_candidateMatches(me, icand, form2, "")) || (car(form1, 0) == '\0' && car(form2, 0) == '\0') {
            let crucialCell = OTMulti_crucialCell(me, icand, winner, numberOfOptimalCandidates, form1, form2);
            let candidateIsOptimal = (alg::OTMulti_compareCandidates(me, icand, winner) as i64 == 0);
            let candidateIsOptimal1 = (winner1 != 0 && alg::OTMulti_compareCandidates(me, icand, winner1) as i64 == 0);
            let candidateIsOptimal2 = (winner2 != 0 && alg::OTMulti_compareCandidates(me, icand, winner2) as i64 == 0);
            x = doubleLineDx;
            y -= rowHeight;
            g.Graphics_setTextAlignment(H::Right, V::Half);
            g.Graphics_text(x + candWidth - margin, y + descent, s(&me.candidates[u(icand)].string));
            if candidateIsOptimal {
                g.Graphics_setTextAlignment(H::Left, V::Half);
                g.Graphics_setFontSize((if bidirectional { 1.2 } else { 1.5 }) * fontSize);
                if numberOfOptimalCandidates > 1 {
                    g.Graphics_setColour(Melder_RED);
                }
                g.Graphics_text(x + margin, y + descent - g.Graphics_dyMMtoWC(0.5) * fontSize / 12.0, if bidirectional { "\\Vr" } else { "\\pf" });
                g.Graphics_setColour(colour);
                g.Graphics_setFontSize(fontSize);
            }
            if candidateIsOptimal1 {
                g.Graphics_setTextAlignment(H::Left, V::Half);
                g.Graphics_setFontSize(1.5 * fontSize);
                if numberOfOptimalCandidates1 > 1 {
                    g.Graphics_setColour(Melder_RED);
                }
                g.Graphics_text(x + margin + fingerWidth, y + descent - g.Graphics_dyMMtoWC(0.5) * fontSize / 12.0, "\\pf");
                g.Graphics_setColour(colour);
                g.Graphics_setFontSize(fontSize);
            }
            if candidateIsOptimal2 {
                g.Graphics_setTextAlignment(H::Right, V::Half);
                g.Graphics_setFontSize(1.5 * fontSize);
                if numberOfOptimalCandidates2 > 1 {
                    g.Graphics_setColour(Melder_RED);
                }
                g.Graphics_setTextRotation(180.0);
                g.Graphics_text(fma(fingerWidth, 2.0, x + margin), y + descent - g.Graphics_dyMMtoWC(0.0) * fontSize / 12.0, "\\pf");
                g.Graphics_setTextRotation(0.0);
                g.Graphics_setColour(colour);
                g.Graphics_setFontSize(fontSize);
            }
            g.Graphics_rectangle(x, x + candWidth, y, y + rowHeight);
            if !bidirectional && me.decisionStrategy == kOTGrammar_decisionStrategy::OPTIMALITY_THEORY {
                x = fma(2.0, doubleLineDx, candWidth);
                g.Graphics_setGrey(0.9);
                for icons in 1..=me.numberOfConstraints {
                    let mut index = me.index[u(icons)];
                    let constraint = &me.constraints[u(index)];
                    let mut width = (if vertical { rowHeight / worldAspectRatio } else { fma(margin, 2.0, OTMulti_constraintWidth(g, constraint, showDisharmonies)?) });
                    if icons > crucialCell {
                        g.Graphics_fillRectangle(x, x + width, y, y + rowHeight);
                    }
                    x += width;
                }
                g.Graphics_setColour(colour);
            }
            x = fma(2.0, doubleLineDx, candWidth);
            g.Graphics_setTextAlignment(H::Centre, V::Half);
            for icons in 1..=me.numberOfConstraints {
                let index = me.index[u(icons)];
                let constraint = &me.constraints[u(index)];
                let width = (if vertical { rowHeight / worldAspectRatio } else { fma(margin, 2.0, OTMulti_constraintWidth(g, constraint, showDisharmonies)?) });
                let mut markString = String::new();
                if bidirectional && me.candidates[u(icand)].marks[u(index)] > 0 {
                    if (candidateIsOptimal1 || candidateIsOptimal2) && !candidateIsOptimal {
                        markString.push_str("\\<-");
                    }
                }
                if bidirectional && me.candidates[u(icand)].marks[u(index)] < 0 {
                    if candidateIsOptimal && !candidateIsOptimal1 {
                        markString.push_str("\\<-");
                    }
                    if candidateIsOptimal && !candidateIsOptimal2 {
                        markString.push_str("\\<-");
                    }
                }
                if !bidirectional && icons == crucialCell && !candidateIsOptimal && me.decisionStrategy == kOTGrammar_decisionStrategy::OPTIMALITY_THEORY {
                    let winnerMarks = me.candidates[u(winner)].marks[u(index)];
                    if winnerMarks + 1 > 5 {
                        markString.push_str(&ftoa::integer(winnerMarks + 1));
                    } else {
                        for imark in 1..=winnerMarks + 1 {
                            markString.push_str("*");
                        }
                    }
                    for imark in me.candidates[u(icand)].marks[u(index)]..0 {
                        markString.push_str("+");
                    }
                    markString.push_str("!");
                    if me.candidates[u(icand)].marks[u(index)] - (winnerMarks + 2) + 1 > 5 {
                        markString.push_str(&ftoa::integer(me.candidates[u(icand)].marks[u(index)] - (winnerMarks + 2) + 1));
                    } else {
                        for imark in winnerMarks + 2..=me.candidates[u(icand)].marks[u(index)] {
                            markString.push_str("*");
                        }
                    }
                } else {
                    if me.candidates[u(icand)].marks[u(index)] > 5 {
                        markString.push_str(&ftoa::integer(me.candidates[u(icand)].marks[u(index)]));
                    } else {
                        for imark in 1..=me.candidates[u(icand)].marks[u(index)] {
                            markString.push_str("*");
                        }
                        for imark in me.candidates[u(icand)].marks[u(index)]..0 {
                            markString.push_str("+");
                        }
                    }
                }
                if bidirectional && me.candidates[u(icand)].marks[u(index)] > 0 {
                    if candidateIsOptimal && !candidateIsOptimal1 {
                        markString.push_str("\\->");
                    }
                    if candidateIsOptimal && !candidateIsOptimal2 {
                        markString.push_str("\\->");
                    }
                }
                if bidirectional && me.candidates[u(icand)].marks[u(index)] < 0 {
                    if (candidateIsOptimal1 || candidateIsOptimal2) && !candidateIsOptimal {
                        markString.push_str("\\->");
                    }
                }
                g.Graphics_text(fma(0.5, width, x), y + descent, &markString);
                g.Graphics_setColour(colour);
                g.Graphics_line(x, y, x, y + rowHeight);
                g.Graphics_line(x, y + rowHeight, x + width, y + rowHeight);
                x += width;
            }
        }
    }
    x = doubleLineDx;
    y = 1.0 - doubleLineDy;
    if showDisharmonies {
        y = fma(-0.6, rowHeight, y);
    }
    g.Graphics_rectangle(x, (Largo::from(x) + tableauWidth).f64(), fma(-(numberOfMatchingCandidates as f64), rowHeight, y - headerHeight) - doubleLineDy, y);
    Ok(())
}
