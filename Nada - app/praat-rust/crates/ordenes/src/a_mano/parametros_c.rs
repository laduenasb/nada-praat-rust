// SPDX-License-Identifier: GPL-3.0-or-later
//! Escritura de parámetros de UiForm_info (-1) y UiField_api_header_C (sys/Ui.cpp, Praat 7.0.04).
use crate::registro::{calculado, registro, Campo, Funcion, Tipo};
use std::{collections::HashMap, sync::OnceLock};
use std::fmt::Write;

// UiForm_info conserva la posición de los comentarios entre argumentos.
fn comentarios(nombre: &str) -> &'static [(usize, &'static str)] {
    type Indice = HashMap<&'static str, Vec<(usize, &'static str)>>;
    static TABLA: OnceLock<Indice> = OnceLock::new();
    TABLA.get_or_init(|| {
        let mut tabla = Indice::new();
        let mut funcion = "";
        let mut posicion = 0;
        let mut pendiente: Option<&str> = None;
        for linea in include_str!("../../../ventanas/src/formularios.txt").lines().chain(["F\t"]) {
            let mut partes = linea.split('\t');
            let Some(clase @ ("F" | "f")) = partes.next() else { continue };
            let tipo = partes.next().unwrap_or("");
            if let Some(texto) = pendiente.take() {
                let ancho = clase == "f" && matches!(tipo, "TEXT" | "FORMULA" | "INFILE" |
                    "OUTFILE" | "FOLDER" | "REALMATRIX" | "STRINGARRAY");
                if !(ancho && texto.ends_with(':')) {
                    tabla.entry(funcion).or_default().push((posicion, texto));
                }
            }
            if clase == "F" {
                funcion = tipo;
                posicion = 0;
            } else if matches!(tipo, "COMMENT" | "HEADING" | "CAPTION") {
                pendiente = partes.nth(1);
            } else {
                posicion += 1;
            }
        }
        tabla
    }).get(nombre).map(Vec::as_slice).unwrap_or_default()
}

fn nombre_c(etiqueta: &str) -> String {
    let mut letras = etiqueta.chars();
    let mut nombre = letras.next().map(|x| x.to_lowercase().to_string()).unwrap_or_default();
    let mut mayuscula = false;
    for letra in letras {
        match letra {
            '(' => break,
            '\'' => (),
            ' ' | '-' => mayuscula = true,
            '*' => nombre.push_str("Star"),
            _ if mayuscula => {
                nombre.extend(letra.to_uppercase());
                mayuscula = false;
            }
            _ => nombre.push(letra),
        }
    }
    nombre
}

pub(super) fn parametros(f: &Funcion) -> String {
    use Tipo::*;
    let mut salida = String::new();
    let mut notas = comentarios(&f.nombre).iter().copied().peekable();
    for i in 0..=f.campos.len() {
        while let Some((_, texto)) = notas.next_if(|(pos, _)| *pos == i) {
            let valor = if let Some(expr) = texto.strip_prefix('=') {
                calculado(expr)
            } else {
                crate::registro::deshaz(texto)
            };
            let _ = writeln!(salida, "\t/* {valor} */");
        }
        let Some(campo) = f.campos.get(i) else { break };
        let tipo_c = match campo.tipo {
            Real | RealOrUndefined | Nonnegative | Positive => "double ",
            Integer | Natural0 | Natural1 | Channel => "int64_t ",
            Word | Sentence | Text | Formula | Infile | Outfile | Folder | Colour | List | Choice => "const char *",
            Boolean => "int32_t ",
            RealVector | PositiveVector | IntegerVector | Natural0Vector | Natural1Vector | RealMatrix | StringArray => "",
        };
        let variable = if campo.tipo == List && campo.fuera_de_lista {
            campo.variable.split_whitespace().last().unwrap_or("")
        } else {
            &campo.variable
        };
        let suplente;
        let variable = if variable.is_empty() {
            suplente = nombre_c(&campo.etiqueta);
            &suplente
        } else { variable };
        let coma = if i + 1 == f.campos.len() { "" } else { "," };
        let _ = write!(salida, "\t{tipo_c}{variable}{coma}");
        match campo.tipo {
            Boolean => {
                if let Ok(valor) = campo.omision.parse::<i64>() {
                    let estado = if valor == 0 { "false" } else { "true" };
                    let _ = write!(salida, "   // boolean, e.g. {valor} ({estado})");
                }
            }
            Choice => opciones(&mut salida, campo),
            List | RealMatrix | StringArray => {}
            _ if !campo.omision.is_empty() => {
                let valor = match campo.omision.strip_prefix('=') {
                    Some(expr) if expr == "defaultGlob" || expr.starts_with("U\"\" stringize") => calculado(expr),
                    Some(_) => String::new(),
                    None => campo.omision.clone(),
                };
                if !valor.is_empty() { ejemplo(&mut salida, campo, tipo_c == "const char *", &valor); }
            }
            _ => {}
        }
        salida.push('\n');
    }
    salida
}

fn ejemplo(salida: &mut String, campo: &Campo, texto: bool, ejemplo: &str) {
    let unidades = campo.etiqueta.split_once('(').map_or("", |(_, resto)| {
        resto.split_once(')').map_or(resto, |(unidades, _)| unidades)
    });
    let intervalo = unidades.contains('-');
    let (mut valor, mut comentario) = (ejemplo, "");
    if !unidades.is_empty() {
        if let Some(indice) = valor.find('(') {
            let mut prefijo = valor[..indice].char_indices();
            if let Some((ultimo, _)) = prefijo.next_back() {
                if ultimo > 0 {
                    comentario = &valor[indice..];
                    valor = &valor[..ultimo];
                }
            }
        }
    }
    salida.push_str("   // ");
    match campo.tipo {
        Tipo::Nonnegative | Tipo::Natural0 => salida.push_str("nonnegative, "),
        Tipo::Positive | Tipo::Natural1 => salida.push_str("positive, "),
        _ => {}
    }
    if intervalo {
        let _ = write!(salida, "{unidades}, ");
    }
    let comillas = if texto { "\"" } else { "" };
    let _ = write!(salida, "e.g. {comillas}{valor}{comillas}");
    if !unidades.is_empty() && !intervalo {
        let _ = write!(salida, " {unidades}");
    }
    if !comentario.is_empty() {
        let _ = write!(salida, " {comentario}");
    }
}

fn opciones(salida: &mut String, campo: &Campo) {
    let Ok(valor) = campo.omision.parse::<i64>() else { return };
    let (valores, indice) = if let Some(nombre) = &campo.enumeracion {
        let Some(enumeracion) = registro().enumeraciones.get(nombre) else { return };
        let Some(maximo) = enumeracion.valores.iter().filter(|v| !v.2).map(|v| v.0).max() else { return };
        let valores = (enumeracion.min..=maximo).map(|v| enumeracion.texto(v).to_owned()).collect();
        (valores, valor - enumeracion.min)
    } else {
        let valores = campo.opciones_de.as_deref().and_then(|e| crate::anfitrion::lista_de(e).ok())
            .unwrap_or_else(|| campo.opciones.clone());
        (valores, valor - 1)
    };
    let Ok(indice) = usize::try_from(indice) else { return };
    let Some(omision) = valores.get(indice) else { return };
    let plural = if valores.len() > 2 { "s" } else { "" };
    let _ = write!(salida, "   // e.g. \"{omision}\"; other choice{plural}:");
    let mut separador = "";
    for (i, opcion) in valores.iter().enumerate() {
        if i != indice {
            let _ = write!(salida, "{separador} \"{opcion}\"");
            separador = ",";
        }
    }
}
