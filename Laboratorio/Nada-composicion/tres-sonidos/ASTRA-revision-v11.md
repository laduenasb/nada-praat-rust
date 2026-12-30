## Fallos confirmados

**1. Bloqueante — La aplicación no arranca.**  
`solista.js:13` y `app.js:2`.

`const TR` del tracto vocal colisiona con `let TR=[]` de la interfaz. Ambos scripts comparten el ámbito global del HTML generado por `construir.cjs:3`.

Reproduje la carga en orden con `vm.runInContext` de Node. Al ejecutar `app.js`:

```text
SyntaxError: Identifier 'TR' has already been declared
```

Impide inicializar toda la interfaz, incluida la reproducción y exportación. Es una regresión de v11. Renombrar la constante del tracto resolvería la colisión.

**2. Clic al saltar durante la reproducción.**  
`sinte.js:26`, `solista.js:35`, `app.js:40,42,51`.

Caso reproducido con Bhairav, khayal, voz, 20 minutos, semilla `z0`, 44100 Hz. Aislé la voz, inicié en 10,58 s y ejecuté `ir(0)` tras 38 bloques de 128 muestras.

Las últimas muestras y la primera posterior al salto fueron:

```text
−0.183486 → −0.190429 → 0
```

`ir()` limpia inmediatamente el sintetizador mientras la ganancia del Worklet permanece abierta. Hay una discontinuidad de 0,19 en una muestra. El mecanismo ya existía en v10.

**3. Se pierde el final de una frase al buscar dentro de ella.**  
`sinte.js:26`.

Con la misma receta, la primera frase empieza en 10,58 s y dura 12,596126 s. Al ejecutar `ir(23)` todavía quedan 176 ms, pero la condición `n.t+n.d>t+.3` impide recuperar la frase. El cursor ya apunta a la siguiente. También es heredado de v10.

## Comprobaciones satisfactorias

- **Filtro.** Probé 29.999 bloques por frecuencia de muestreo, a 22050, 44100, 48000 y 96000 Hz, tamaños de 1 a 32 muestras, alternancia de 100 y 900 Hz, diez vocales/consonantes, silencios y `calla()`. Sin NaN ni divergencia.
- **Compatibilidad de audio.** Comparé muestras estéreo Float32 contra `v10-entregada` para recetas v6–v10 con gesto `calma`. Identidad bit a bit en los fragmentos comprobados.
- **Vocales.** 16.587 frases de 100 recetas khayal/dhrupad, sin tiempos desordenados ni fuera de duración.
- **Gestos.** 90 inserciones de `fuego` sin modificación de los eventos vocales anteriores al gesto.
- **Edición.** 32 sustituciones de frase aplicadas, conservando `vo` válido.
- **Worker.** Ejecuté su código de exportación en memoria con voz aislada y produjo PCM no nulo. Maestros utiliza los tres módulos de síntesis separados y conserva la ruta anterior cuando falta `vo`.

No probé exportaciones completas ni Maestros en navegador. No modifiqué archivos.