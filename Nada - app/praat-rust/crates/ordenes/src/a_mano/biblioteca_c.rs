// SPDX-License-Identifier: GPL-3.0-or-later
// sys/praat_library.cpp, praat_menuCommands.cpp y praat_actions.cpp.
// Copyright (C) 2016, 2018, 2021, 2024 Paul Boersma.
use super::{parametros_c::parametros, Ctx, R};
use crate::registro::registro;
use std::{collections::HashMap, fmt::Write};

fn retorno(nombre: &str) -> &'static str {
    if nombre.starts_with("READ_ONE__") { return "PraatObject"; }
    match nombre.split_once('_').map(|x| x.0) {
        Some("NEW1") => "PraatObject",
        Some("REAL") => "double",
        Some("INTEGER") => "int64_t",
        Some("STRING" | "REPORT" | "LIST" | "INFO" | "HINT") => "char *",
        _ => "void",
    }
}

// El registro del intérprete conserva el orden de las entradas. El de
// ventanas conserva también GuiMenu_NO_API, FORCE_API y DEPRECATED.
fn banderas() -> HashMap<(bool, &'static str, &'static str), u32> {
    let mut tabla = HashMap::new();
    for fila in include_str!("../../../ventanas/src/menus.txt").lines() {
        let campos: Vec<_> = fila.split('\t').collect();
        let (accion, titulo, bits, nombre) = match campos.as_slice() {
            ["M", _, _, t, _, b, n, ..] => (false, *t, *b, *n),
            ["A", t, _, b, n, ..] => (true, *t, *b, *n),
            _ => continue,
        };
        for alias in titulo.split(" || ") {
            tabla.insert((accion, nombre, alias), bits.parse().unwrap_or(0));
        }
    }
    tabla
}

pub(super) fn crear(c: &mut Ctx) -> R<()> {
    let opciones = [
        ("WINDOW_", "includeWindowAPI"), ("HELP_", "includeHelpAPI"),
        ("GRAPHICS_", "includeDrawAPI"), ("PLAY_", "includePlayAPI"),
        ("RECORD_", "includeRecordAPI"), ("READ_", "includeReadAPI"),
        ("NEW1_", "includeCreateAPI"), ("SAVE_", "includeSaveAPI"),
        ("QUERY_", "includeQueryAPI"), ("MODIFY_", "includeModifyAPI"),
        ("CONVERT_", "includeToAPI"),
    ];
    let flags = banderas();
    // praat_library_createC pasa true a ambos escritores y omite includeDemoAPI.
    let mut salida = String::from("/* praatlib.h
 *
 * Copyright (C) 2016-2018 Paul Boersma and David Weenink
 *
 * This code is free software; you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation; either version 3 of the License, or (at
 * your option) any later version.
 *
 * This code is distributed in the hope that it will be useful, but
 * WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.
 * See the GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with this work. If not, see <http://www.gnu.org/licenses/>.
 */
/* C API, version December 23, 2026 */
");
    for (accion, lista) in [(false, &c.h.menus), (true, &c.h.acciones)] {
        for orden in lista.borrow().iter() {
            let (Some(nombre), Some(titulo)) = (orden.funcion.as_deref(), orden.titulo.as_deref()) else { continue };
            if orden.donde.is_empty() { continue; }
            let Some(pos) = nombre.find('_') else { continue };
            let bits = flags.get(&(accion, nombre, titulo)).copied().unwrap_or(0);
            let anio = if bits & 0x88_0000 == 0x88_0000 { 2000 + (bits >> 24) } else { 0 };
            let obsoleta = anio != 0 && anio < (if accion { 2017 } else { 2023 });
            let oculta = (orden.oculta && anio == 0) || obsoleta || bits & 0x20_0000 != 0
                || opciones.iter().enumerate().any(|(i, (prefijo, opcion))| {
                    (i < 4 || accion == (i >= 7)) && nombre.starts_with(*prefijo) && !c.a.b(opcion)
                });
            if oculta && bits & 0x40_0000 == 0 { continue; }
            let clase = if accion { "Action" } else { "Menu" };
            let fecha = if anio == 0 { String::new() } else { format!(", deprecated {anio}") };
            writeln!(salida, "\n/* {clase} command \"{titulo}\"{fecha} */").unwrap();
            writeln!(salida, "{} Praat{} (", retorno(nombre), &nombre[pos..]).unwrap();
            if titulo.contains("...") {
                if let Some(f) = registro().funciones.get(nombre) {
                    salida.push_str(&parametros(f));
                }
            }
            if nombre.starts_with("READ_ONE__") || nombre.starts_with("SAVE_") {
                salida.push_str("\tconst char *fileName\n");
            }
            salida.push_str(");\n");
        }
    }
    c.informa(&salida);
    Ok(())
}
