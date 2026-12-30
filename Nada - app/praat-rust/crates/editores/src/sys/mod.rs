// SPDX-License-Identifier: GPL-3.0-or-later
//! Los editores de sys/.
// Los módulos no se pueden llamar como los tipos que tienen dentro.
macro_rules! archivos { ($($m:ident $f:literal)*) => { $(#[path = $f] mod $m; pub use $m::*;)* } }
archivos!(m_DataGui "DataGui.rs" m_Editor "Editor.rs" m_EditorM "EditorM.rs" m_TextEditor "TextEditor.rs" m_InfoEditor "InfoEditor.rs" m_ScriptEditor "ScriptEditor.rs" m_HyperPage "HyperPage.rs" m_Manual "Manual.rs" m_NotebookEditor "NotebookEditor.rs"
    m_ButtonEditor "ButtonEditor.rs" m_StringsEditor "StringsEditor.rs" m_ArtwordEditor "ArtwordEditor.rs" m_TableEditor "TableEditor.rs" m_CategoriesEditor "CategoriesEditor.rs" m_OTGrammarEditor "OTGrammarEditor.rs" m_OTMultiEditor "OTMultiEditor.rs" m_DemoEditor "DemoEditor.rs" m_VowelEditor "VowelEditor.rs" m_DataEditor "DataEditor.rs");
