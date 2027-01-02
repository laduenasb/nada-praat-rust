// SPDX-License-Identifier: GPL-3.0-or-later
//! Escritura de parámetros de UiForm_info (-1) y UiField_api_header_C (sys/Ui.cpp, Praat 7.0.04).
use crate::registro::{registro, Campo, Funcion, Tipo};
use std::fmt::Write;

pub(super) fn parametros(f: &Funcion) -> String {
    use Tipo::*;
    let mut salida = String::new();
    for (i, campo) in f.campos.iter().enumerate() {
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
            _ if !campo.omision.is_empty() && !campo.omision.starts_with('=') => {
                ejemplo(&mut salida, campo, tipo_c == "const char *");
            }
            _ => {}
        }
        salida.push('\n');
    }
    salida
}

fn ejemplo(salida: &mut String, campo: &Campo, texto: bool) {
    let unidades = campo.etiqueta.split_once('(').map_or("", |(_, resto)| {
        resto.split_once(')').map_or(resto, |(unidades, _)| unidades)
    });
    let intervalo = unidades.contains('-');
    let (mut valor, mut comentario) = (campo.omision.as_str(), "");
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
