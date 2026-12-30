# Pendiente en praat-numeros

## Sin traducir (devuelven `throw ("Pendiente de traducir: …")`)
- `glp_simplex` y lo que necesita de GLPK (external/glpk): `NUMlinprog_run`, `NUMlinprog_getPrimalValue`. La lista de variables y restricciones sí se guarda. Solo lo usa Optimality Theory (gram/OTGrammar.cpp).
- `gsl_sf_hyperg_2F1_e`: `NUMincompleteBeta` con `a` o `b` no positivos.

## Traducido, pero sin envoltorio
- `dstevr_` y `dggsvd_` están en `src/lapack/gen.rs`; hará falta una función segura cuando se traduzcan `Eigen` y `GSVD` (dwsys/Eigen.cpp, SVD.cpp).

## No incluido
- `Melder_debug` 28 y 29 (otras fórmulas de `fisherQ` e `invFisherQ`, solo para depurar).
- Declaradas en las cabeceras de Praat, pero sin definición en la fuente: `MATmul3`, `NUMhertzToBark2`, `NUMbarkToHertz2`, `NUMregexp_compile`, `newMATsymmetric_inverse`.
- `timeMedian` (NUMselect.cpp): mide tiempos.
- La zona horaria local fuera de Windows (`src/time.rs`).

## Diferencias que quedan con Praat.exe
- `norm` con potencia distinta de 1 y 2: 6 de 1376 vectores y 2 de 220 matrices difieren en la última cifra (2e-16 como mucho). El `powl` de mingw que lleva Praat.exe comete sus propios errores de redondeo; aquí `powl` está bien redondeado. Total: 57 964 de 57 972 resultados idénticos.

## Añadido después, al hacer `algoritmos` (largo.rs)
- Corregida la división de 80 bits emulada: a veces redondeaba mal (faltaba un bit de guarda).
- `hilo_de_53_bits(bool)`: en Praat.exe de Windows los hilos secundarios de MelderThread trabajan con el coprocesador a 53 bits; solo el hilo principal usa 64. Con esto se imita, por hilo.
- **Punto 1 acabado (27-12-2026), para comprobar:** std::sort de libc++, `Minimizer.numberOfFunctionCalls` y coprocesador. numeros: `cargo test` 8 de 8; `pruebas/comparar.py` 57 964 de 57 972 y errores 66 de 66 (igual que antes). algoritmos, pase entero: 35 933 de 35 933 idénticos (los 35 927 de antes y 6 casos nuevos con medias empatadas) y 2465 de 2465 errores.
- `src/std_sort.rs`: std::sort de libc++ 21, movido desde `interprete`, que puede quitar el suyo y poner `pub use praat_numeros::std_sort;`. Con él desaparece de `algoritmos` la diferencia en el orden de las medias empatadas (Table_sortRows_a).
- `largo.rs` usa el coprocesador de verdad en x86_64 (`X87`, con las mismas órdenes de precisión de 64 y 53 bits) y la emulación (`Emulado`) en lo demás; la prueba `coprocesador_como_emulado` comprueba que dan los mismos bits.
- `cosl` y `sinl`: instrucciones fcos y fsin del procesador; fuera de x86_64, con precisión de f64.

## Traducido sin comparar con Praat.exe
Ningún guion llega a ello directamente. Lo marcado con * tiene una prueba matemática propia (`cargo test`), que no es una comparación.
- num2: regresión monótona*, inversas y Cholesky*, Mahalanobis, vector propio dominante, NUMeigencmp22*, Procrustes*, splines cúbicos*, M e I, biarmónicos, Burg, filterInverse, transformada de cosenos*, rc/lpc/área*, rectas de mínimos cuadrados y Theil*, NUMnrbis*, rectángulo* y elipse, medias móviles, suavizado gaussiano, kurtosis, Wilks, regresión cuadrática con restricciones, NUMpolynomial_recurrence, NUMfixIndicesInRange, dBs, trazas*.
- svd: vectores propios*, pseudoinversa*, componentes principales, y las consultas de SVD.
- lapack: `dtrtri`*, `dtrti2`, `dsytrf`, `dsytri`, `dsyev`*, `dgeev`, `dhseqr`. (`dgesvd` y `dpotf2` sí se comparan, a través de `solve#`… y `Get ln(determinant)`.)
- fft: el sentido inverso y NUMrealft (con prueba de ida y vuelta).
- numcomplex: respuesta del filtro gammatone y NUMextrema.
- numinterpol: mínimos, Viterbi; numfilter y nummetrics completos.
- numspecfunc y numear: lo que Formula.cpp no usa (filtros auditivos, mel2, mel3, Traunmüller, logNormal, NUMlngamma_complex).
- numrandom: Weibull.
