# µSim

Simulador de circuitos con estilo de cuaderno y un asistente de IA que corre en la computadora, sin internet y sin tarjeta gráfica.

![Circuito con potenciómetro y LED simulándose en µSim](docs/capturas/lienzo.png)

Le tomas foto a un circuito dibujado a mano, µSim lo pasa al lienzo, lo simula con ngspice y le puedes pedir cosas en palabras:

- "¿Este LED se quema?"
- "Que por D1 pasen 15 mA"
- "Agrega un LED verde en paralelo a R2"
- "Hazlo pasa bajos con corte en 500 Hz"

## El problema

Cuando estás aprendiendo electrónica dibujas un circuito en el cuaderno y no sabes si va a funcionar. Para eso existen los simuladores, pero hay que capturar el circuito pieza por pieza y aprender cómo funciona cada programa.

Preguntarle a una IA tampoco basta. Un modelo pequeño se equivoca con las cuentas y aun así contesta como si estuviera seguro.

## La idea

Cada parte hace una sola cosa:

| Parte | Qué hace | Por qué |
|---|---|---|
| Visión (OpenCV) | Pasa la foto a una netlist | El modelo de lenguaje nunca ve la imagen, solo un texto corto |
| ngspice | Simula el circuito | Es el simulador estándar, no tiene caso hacer otro |
| Herramientas en Rust | Hacen las cuentas y los cambios | Los números salen del simulador, no de la memoria del modelo |
| Qwen (Ollama) | Entiende la petición, elige herramientas y explica | Es lo que el código solo no puede hacer |
| Pocket TTS | Lee la respuesta en voz alta | Para usarlo sin estar viendo la pantalla |
| Lcapy | Calcula H(s), polos y ceros | Álgebra simbólica del circuito |
| Markdown y Mermaid | Reporte con el diagrama del circuito | Se puede leer en cualquier lado |

```mermaid
flowchart LR
    F[Foto del circuito] --> V[Visión<br/>OpenCV]
    V --> L[Lienzo]
    U[Usuario] --> L
    L --> N[Netlist]
    N --> S[ngspice]
    S --> G[Osciloscopio, valores<br/>y qué se quema]
    P[Petición en palabras] --> Q[Qwen]
    N -- mapa en JSON --> Q
    Q -- usa --> H[Herramientas]
    H -- netlist nueva --> L
    Q --> E[Explicación]
    E --> T[Voz<br/>Pocket TTS]
    O[Otra IA<br/>OpenCode, Codex] -- MCP --> H
    H -- simula con --> S
    N --> R[Reporte Markdown<br/>+ Mermaid]
```

El diseño completo está en [`docs/diseño.md`](docs/diseño.md).

## Qué hace

**Lienzo**
- Piezas dibujadas a mano que se mueven como trazos de pluma.
- Biblioteca por categorías: pasivos, fuentes, semiconductores, interruptores y protección, medición y lógica.
- Modos de mover, seleccionar con recuadro y borrar.
- El botón de acomodar, junto a los modos del lienzo, reacomoda la hoja: las piezas se deslizan a su lugar y cada nodo queda con sus cables sin encimarse con otros.
- Doble clic en un cable le pone un nodo para sacar otro cable. Al dibujar un cable también se puede terminar en medio de otro. Borrar un nodo con dos cables los une en uno.
- Si sueltas una pieza sobre una patita o un cable, se conecta sola.
- Deshacer y rehacer con animación de borrador y pluma.
- Varias hojas. Al cambiar de hoja se pasa la página, y al reiniciar la hoja se arruga.
- Cada pieza tiene su nota: valor, color del LED, modelo del diodo, potencia de la resistencia (¼ a 5 W) y voltaje máximo de los capacitores.
- Al pasar el mouse sobre un valor de abajo, su pieza o su nodo se marca con lápiz rojo en el lienzo.
- Snapshots: la hoja se dobla y se va al botón µ. Se puede regresar a cualquiera.
- Guardar y abrir el cuaderno completo en la carpeta que elijas: todas las hojas con su dominio, la hoja actual y los snapshots.

**Netlist**
- Editable a mano. Cualquier pieza se escribe como `NOMBRE nodos valor` y aparece conectada en el lienzo, por ejemplo `LP1 n1 0 12 5` (foco), `T1 n1 0 n2 0 200:100` (transformador) o `SW1 n1 n2 cerrado`.
- Autocompletado: tipos con el siguiente número libre, los nodos que existen en el circuito y los valores de cada tipo. Tab acepta la primera sugerencia.

**Simulación**
- Voltajes, corrientes y aviso de qué componente se quema.
- Osciloscopio en el tiempo y en frecuencia, abajo o en una ventana flotante. La rueda del mouse acerca el tiempo, Shift con la rueda acerca el voltaje, se arrastra para moverse y doble clic regresa a la vista completa. Mientras se simula el tiempo sigue corriendo como en un osciloscopio real, al abrir o cerrar un interruptor la gráfica continúa sin reiniciarse, y al cambiar de hoja se pausa.
- Fusibles que se funden, focos y capacitores que se queman, electrolíticos al revés y aviso si un instrumento está mal conectado.

**Dominios**
- Tiempo, frecuencia compleja (*s*) y fasores (*jω*).
- Al cambiar de dominio un borrador quita los símbolos y una pluma escribe las impedancias.
- Pestaña de fórmulas con H(s), polos, ceros y fasores. H(s) también sale con amplificadores operacionales ideales.
- Cada hoja guarda su dominio. Con Ctrl+clic en varias hojas cambian juntas.

**Visión**
- Fuentes DC y senoidales, resistencias, capacitores, LED, diodos, zener, interruptores, potenciómetros, transistores, inductores y tierra.
- Compuertas AND, NAND, OR y NOT, cuadritos con 0 o 1 como entradas lógicas, fusibles (rectángulo vacío o con el cable atravesándolo), focos (círculo con X) y electrolíticos (placa rectangular hueca y placa curva). Un cuadrito al final del circuito se vuelve la sonda para ver el resultado.
- Ignora lo que queda fuera de la hoja y corrige fotos con poca luz.

**Qwen**

| Herramienta | Qué hace |
|---|---|
| `punto_de_operacion` | Voltaje de cada nodo y corriente de cada componente |
| `revisar_limites` | Qué se quema y por cuánto |
| `cambiar_valor` | Cambia el valor de un componente |
| `ajustar_valor` | Busca con el simulador el valor para que una medida llegue a un objetivo |
| `evitar_que_se_queme` | Busca el valor que protege a otro componente |
| `ajustar_pasa_bajos` y `calcular_rc_pasa_bajos` | Filtro RC a una frecuencia de corte |
| `quitar_componente` | Quita una pieza y sus cables |
| `agregar_componente` | Agrega cualquier pieza, desde una resistencia hasta un transformador, en paralelo a otra o entre nodos del mapa, y aparece conectada en el lienzo |
| `cambiar_dominio` | Pasa el lienzo a tiempo, *s* o fasores. En fasores regresa el voltaje de cada nodo |
| `comparar_con_snapshot` | Qué valores y piezas cambiaron, cómo cambiaron los voltajes y corrientes, y qué se quema ahora |

La pestaña **Rápidas** del Taller usa estas mismas herramientas sin pasar por el modelo, así que responde al instante.

**MCP**

Las mismas herramientas se pueden usar desde otro cliente de IA, como OpenCode o Claude Desktop. Hay dos formas:

| Forma | Cómo | Qué ve el cliente |
|---|---|---|
| En vivo | **Herramientas → Activar servidor MCP**. Abre `http://127.0.0.1:8770/mcp`. Ya encendido, **Copiar configuración MCP** la copia para `opencode.json` | El circuito que está en pantalla. Lo que cambie aparece en el lienzo con su animación |
| Aparte | `musim --mcp`, con un circuito propio | Un circuito propio. Se pasan circuitos con **Archivo → Abrir circuito** |

El servidor en vivo solo escucha en la propia computadora.

Además de las herramientas de Qwen, el servidor tiene `lista_de_circuitos`, `abrir_circuito`, `escribir_netlist`, `ver_circuito`, `acomodar_circuito`, `tomar_snapshot`, `ver_hojas`, `cambiar_hoja` y `guardar_circuito`. En vivo, `comparar_con_snapshot` usa los snapshots de la ventana. Aparte, usa los circuitos guardados.

## Estructura

```
src/
  main.rs        arranque: ventana o servidor MCP (--mcp)
  app/           la ventana: menú, panel de abajo, lienzo, hojas, archivos, simulación y asistentes
  circuito/      el circuito, su netlist, ngspice y los dominios
  lienzo/        dibujo del papel, símbolos y animaciones de hojas
  ia/            Qwen, sus herramientas y la voz
  mcp/           protocolo MCP y servidor HTTP local
  vision/        foto a circuito y cámara
vision/          scripts de Python: OpenCV y Lcapy
docs/            diseño y guion de demostración
```

## Tecnologías

| Componente | Tecnología |
|---|---|
| Lenguaje | Rust |
| Interfaz | [egui](https://github.com/emilk/egui) / eframe y egui_plot |
| Simulación | [ngspice](https://ngspice.sourceforge.io) |
| Modelo de lenguaje | [Ollama](https://ollama.com) con `qwen3.5:2b-q4_K_M` |
| Visión | [OpenCV](https://opencv.org) en Python |
| Análisis simbólico | [Lcapy](https://github.com/mph-/lcapy) |
| Voz | Pocket TTS |
| Letra | Patrick Hand (OFL) |

## Requisitos

- Linux
- [Rust](https://rustup.rs)
- ngspice: `sudo apt install ngspice`
- [Ollama](https://ollama.com) y el modelo: `ollama pull qwen3.5:2b-q4_K_M`
- Python 3 para visión y Lcapy:

```sh
python3 -m venv vision/.venv
vision/.venv/bin/pip install -r vision/requirements.txt
```

- [Pocket TTS](https://pypi.org/project/pocket-tts/) para la voz (opcional). µSim lo busca en el PATH, y otra ruta se indica con `MUSIM_TTS`:

```sh
pipx install pocket-tts
```

Si Ollama o Pocket TTS no están abiertos, µSim los abre y los cierra al terminar. El modelo se cambia con `MUSIM_MODELO`.

## Uso

```sh
cargo run --release
```

1. Arrastra piezas desde la biblioteca, o abre el botón **µ** y toma una foto en **Cámara**.
2. Une patitas para hacer cables. Clic derecho en una patita pone la sonda.
3. Dale a **Simular**.
4. En **Chat con Qwen** escribe lo que quieres y dale a **Pedir**.

## Pruebas

```sh
cargo test                      # pruebas sin IA
cargo test -- --ignored         # pruebas con Qwen
vision/.venv/bin/python vision/probar.py   # fotos de prueba de visión
```

## Rendimiento

En una laptop con Ryzen 3 3250U (2 núcleos, 4 hilos), 9.6 GiB de RAM y sin GPU:

- La app ocupa poca memoria y casi nada de CPU cuando está quieta.
- Una petición a Qwen que usa una o dos herramientas tarda entre uno y tres minutos, porque cada vuelta del modelo corre en el procesador.
- La conversación se corta si el modelo repite la misma llamada, para no esperar de más.

## Licencia

Código bajo licencia [MIT](LICENSE). La letra Patrick Hand está bajo la [SIL Open Font License](assets/OFL.txt).
