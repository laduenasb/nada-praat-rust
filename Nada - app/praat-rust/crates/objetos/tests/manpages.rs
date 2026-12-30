// SPDX-License-Identifier: GPL-3.0-or-later
use praat_objetos::{data::read_from_text, manual::Paginas, thing::Collection};

const PAGINA: &str = "\
\"Manual sintético\"
\"Astra\"
20261229
0.5
<normal>
\"Contenido sintético.\"
";

#[test]
fn lee_manpages_en_coleccion() {
    let moderna = "\
File type = \"ooTextFile\"
Object class = \"Collection\"

size = 1
item []:
    item [1]:
        class = \"ManPages\"
        name = \"prueba\"
";
    let antigua = "CollectionTextFile\n1\nObject 1: class ManPages name prueba\n";

    for cabecera in [moderna, antigua] {
        let datos = read_from_text(format!("{cabecera}{PAGINA}").as_bytes()).unwrap();
        let coleccion = datos.as_any().downcast_ref::<Collection>().unwrap();
        assert_eq!(coleccion.items.len(), 1);
        let objeto = coleccion.items[0].as_any().downcast_ref::<Paginas>().unwrap();
        assert_eq!(objeto.name.as_deref(), Some("prueba"));
        let manual = objeto.paginas.borrow();
        assert!(manual.dynamic);
        assert_eq!(manual.pages.len(), 1);
        let pagina = &manual.pages[0];
        assert_eq!(pagina.title, "Manual sintético");
        assert_eq!(pagina.signature, "© Astra 20261229");
        assert_eq!(pagina.recordingTime, 0.5);
        assert_eq!(pagina.paragraphs.len(), 1);
        assert_eq!(pagina.paragraphs[0].text.as_deref(), Some("Contenido sintético."));
    }
}
