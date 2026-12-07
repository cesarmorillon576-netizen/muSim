# Guion de demostración

Recorrido de unos 10 minutos que muestra las cuatro partes de IA: visión con OpenCV, Qwen con herramientas, voz con Pocket TTS y el servidor MCP para que otra IA use µSim.

## Antes de empezar

- [ ] `ollama list` muestra `qwen3.5:2b-q4_K_M`.
- [ ] Ya se le hizo una petición de prueba a Qwen, para confirmar que el modelo carga.
- [ ] La voz está encendida (bocina del Taller en amarillo) y suena.
- [ ] Los dibujos están a la mano: el de compuertas y el del circuito LC. Con pluma, una hoja blanca detrás y el cuaderno sobre la mesa.
- [ ] La luz no deja la sombra del celular sobre el dibujo. Si hace falta, la linterna del celular.
- [ ] La ventana se ve completa en el proyector. Con 1024 × 768 todo cabe.
- [ ] OpenCode tiene la configuración de **Herramientas → Iniciar servidor MCP en vivo** en su `opencode.json`.

## Recorrido

### 1. El problema (1 min)

Abrir µSim y dejar que termine la bienvenida. Cargar **Archivo → Ejemplos → LED con 25 V** y darle a **Simular**.

- D1 y R1 se ponen rojos y echan humo.
- Abajo, en **Valores**, la columna "¿Se quema?" dice cuánto llevan y cuánto aguantan.
- Pasar el mouse sobre "D1" en esa lista: el lienzo lo marca con lápiz rojo.

### 2. Respuesta al instante (1 min)

Abrir el Taller con **µ**, pestaña **Rápidas**, y darle a **¿Qué se quema?**. La respuesta sale en el chat en ese momento, con los números de ngspice.

### 3. Qwen con herramientas (3 min, mientras corre se muestra lo demás)

En **Chat con Qwen** pedir: *"que no se queme el LED"*.

- Qwen elige `evitar_que_se_queme`, el simulador busca el valor de R1 y el circuito cambia solo.
- La respuesta se lee en voz alta con los números en palabras.
- En **ver pasos** se ve qué herramienta usó y qué le contestó ngspice.

Qwen corre en el procesador y puede tardar uno o dos minutos. Mientras tanto se puede seguir con el paso 4.

### 4. Del cuaderno al simulador (2 min)

En el Taller, pestaña **Cámara**, tomarle foto al dibujo de compuertas. OpenCV encuentra la hoja, los cables, las compuertas y los cuadritos 0/1, y el circuito aparece en una hoja nueva. Clic en un cuadrito lo cambia de 0 a 1 y la sonda muestra el resultado. Con las tres entradas en 0 la salida es 5 V, porque la NOT invierte. Con el dibujo LC salen la batería, el electrolítico, la bobina, la resistencia y el LED. Los valores se ponen haciendo clic en cada pieza, o desde la pestaña **Netlist** con autocompletado.

### 5. El mismo circuito en tres dominios (2 min)

Cargar **Filtro RC pasa bajos**.

- Botón **s**: un borrador quita cada símbolo y una pluma escribe su impedancia. En **Fórmulas** salen H(s), el polo y la ganancia en DC, calculados con Lcapy.
- Botón **jω**: a la frecuencia de corte, la salida es 0.707 con −45°, justo lo que dice la teoría.
- Osciloscopio, pestaña **En frecuencia**: el corte medido coincide con 1 / 2πRC.

### 6. Snapshot y comparación (1 min)

**Herramientas → Tomar snapshot**: la hoja se dobla y se guarda en µ. Cambiar el valor de R1 y, en **Rápidas**, darle a **¿Qué cambió desde el último snapshot?**.

### 7. Reporte (30 s)

**Exportar → Reporte**: se abre un Markdown con el diagrama del circuito en Mermaid, los valores y la conversación con Qwen.

### 8. Otra IA usando las mismas herramientas (1 min)

Con el servidor MCP en vivo, pedirle a OpenCode: *"agrega un LED verde en paralelo a R1 y dime si se quema"*. La pieza aparece en el lienzo con su animación, en un lugar libre afuera del circuito, y en la esquina se ve qué herramienta usó. Si OpenCode escribe una netlist completa con potenciómetro, transistor o compuertas, µSim la acomoda por columnas como un esquemático.

### 9. Cierre (30 s)

Pasar a otra hoja (la página da vuelta) y **Reiniciar** (la hoja se arruga y sale aventada). **Archivo → Guardar cuaderno** abre el selector de archivos y guarda todas las hojas y los snapshots en la carpeta que se elija.

## Si algo falla

| Falla | Qué hacer |
|---|---|
| Qwen tarda demasiado | Usar la pestaña Rápidas, que da los mismos números al instante |
| La foto no se lee bien | Cuaderno sobre la mesa, sin sombra del celular y con la hoja completa en la toma. También se puede escribir el circuito en Netlist |
| No suena la voz | Revisar el botón de bocina del Taller. El texto queda en el chat de todos modos |
| OpenCode no se conecta | Volver a darle a **Iniciar servidor MCP en vivo** después de abrir µSim |
