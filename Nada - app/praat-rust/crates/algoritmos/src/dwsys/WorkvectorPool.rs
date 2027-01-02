// SPDX-License-Identifier: GPL-3.0-or-later
//! dwsys/WorkvectorPool.cpp (David Weenink) y `StoredData_create` de dwsys/DataStore.cpp. En Praat no los llama nadie.
use crate::comun::*;
use praat_objetos::{clases::*, thing::Data};

pub fn WorkvectorPool_create(vectorSizes: &[integer], reusable: bool) -> R<WorkvectorPool> {
    (|| {
        // Praat lo comprueba con Melder_assert.
        require(!vectorSizes.is_empty() && vectorSizes.iter().all(|s| *s > 0), || "The vector sizes should all be positive.".into())?;
        let mut me = WorkvectorPool::default();
        me.numberOfVectors = vectorSizes.len() as integer;
        me.reusable = reusable;
        let mut vecstart = 1;
        for s in vectorSizes { me.vectorStart.push(vecstart); vecstart += s }
        me.poolMemorySize = vecstart - 1;
        me.vectorSizes = vectorSizes.to_vec();
        me.inuse = vec![false; vectorSizes.len()];
        me.memoryPool = vec![0.0; me.poolMemorySize as usize];
        Ok(me)
    })().context(|| "WorkvectorPool not created.".into())
}
/// `structStoredData`: una copia de los datos con su descripción.
pub struct StoredData { pub data: Box<dyn Data>, pub description: SimpleString }
pub fn StoredData_create(data: &dyn Data, description: &str) -> StoredData {
    StoredData { data: data.data_copy(), description: SimpleString { string: Some(description.into()), ..Default::default() } }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn reparte_el_espacio() {
        let p = WorkvectorPool_create(&[3, 1, 5], true).unwrap();
        assert_eq!((p.numberOfVectors, p.poolMemorySize, p.memoryPool.len()), (3, 9, 9));
        assert_eq!(p.vectorStart, [1, 4, 5]);
        assert!(WorkvectorPool_create(&[], false).is_err());
        assert!(WorkvectorPool_create(&[2, 0], false).is_err());
        let s = StoredData_create(&p, "uno");
        assert!(praat_objetos::thing::data_equal(&*s.data, &p));
        assert_eq!(s.description.string.as_deref(), Some("uno"));
    }
}
