# Particularidades de Praat conservadas y mejoras por decidir

La traducción es fiel primero. Aquí se anota lo que parece un fallo o puede mejorar; nada de esto está aplicado.

| Dónde | Qué hace Praat | Posible mejora |
|---|---|---|
| Sound_to_SPINET.cpp, Sound_createGammaTone | Recibe `b` (1,02) como frecuencia y `f[i]` como ancho de banda: los argumentos parecen cambiados respecto a la declaración | Banco gammatone con la frecuencia y el ancho en su sitio |
| Sound_to_Pitch2.cpp | SHS y SPINET usan solo el primer canal | Mezclar los canales |
| SlopeSelector.cpp, getKth_TheilSen | CPPS con Robust slow depende del azar y del cuadro anterior | Mediana exacta. **Única excepción ya aplicada**, porque el original no es reproducible |
| SlopeSelector.cpp, getSlope_Siegel | La última mediana no entra en el cálculo | Incluirla |
