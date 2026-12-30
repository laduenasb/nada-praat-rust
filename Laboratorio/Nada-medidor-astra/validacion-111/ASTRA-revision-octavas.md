**Veredicto: no lo integraría todavía.** La estrategia es razonable, pero permite correcciones con evidencia insuficiente y puede borrar discrepancias legítimas entre medidores.

### Fallos confirmados

- **L. 136.** La mediana admite entre uno y cinco puntos. Un único valor de −20 dB, con contexto alto suficiente, puede disparar la corrección. Además, rechaza exactamente −16 dB, aunque cumple «al menos 16».
- **L. 127–132.** No siempre compara los seis armónicos exigidos. A 600 Hz, el corte estricto de 3600 Hz deja solamente 3,5 frente a 2,4.
- **L. 134–137.** Usa la mediana superior. Con cinco vecinos a +800 y cinco a +1000 cents, obtiene +1000 y corrige, aunque la mediana convencional es +900.
- **L. 139–140, 211.** La propagación alcanza cuadros `es=3`. Por ejemplo, un vecino a 30 cents del candidato pasa a `es=2` y pierde `alt`, aunque persista la discrepancia. `contraste` conserva la segunda lectura.

### Comprobaciones sin fallo

- **L. 123–130.** No encuentro accesos fuera de rango en audio corto ni bordes. Los NaN vecinos tienen sustitución y las diferencias NaN quedan excluidas.
- **L. 24–31, 129.** Ambas ventanas están centradas en `i*H`. No hay desfase de 5 ms.
- **L. 192–209.** `octavas_breves` precede al cambio y sus correcciones no son candidatos firmes, aunque pueden recibir propagación. Se recalcula `fuerza` y se comprueba el límite JSON antes de restaurar el Sa.

### Riesgos musicales y coste

El **umbral más frágil es −16 dB**. Depende del timbre, la captación y el acompañamiento. Una incursión auténtica en mandra saptak de dhrupad, una bansuri suave o resonancias selectivas de sarangi y sitar podrían satisfacer ambas condiciones. Son hipótesis pendientes de validación.

El coste adicional es lineal, con hasta 90.000 ventanas por hora y 86,4 millones de evaluaciones `sin_cos`, además de ordenaciones y asignaciones temporales.

**Alcance:** revisión estática del diff y del archivo completo, sin ejecutar pruebas ni modificar archivos.