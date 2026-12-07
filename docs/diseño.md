# Diseño de µSim

## La IA decide y el código calcula

Un modelo de 2 mil millones de parámetros corre en una laptop sin GPU, pero no es bueno haciendo cuentas ni recordando datos exactos. Por eso µSim nunca le pide un número al modelo. El modelo elige una herramienta, el código hace la cuenta con ngspice y el modelo recibe el resultado para explicarlo.

Si el modelo se equivoca, el error está en qué herramienta eligió, y eso se ve en la lista de pasos que muestra la app.

## La netlist

Todo el circuito se escribe en formato SPICE, una línea por componente:

```
V1 n1 0 25
D1 n1 n2 LED_ROJO
R1 n2 0 330
```

Se usa el mismo formato para todo:

- ngspice la simula tal cual. Los modelos de LED, diodos, zener y transistores se agregan solos según lo que aparezca.
- La visión la genera a partir de la foto.
- El usuario la puede leer y corregir en la pestaña Netlist. Una línea nueva aparece como pieza conectada en el lienzo.
- Qwen recibe un **mapa** en JSON hecho a partir de ella: nombre, qué es, valor, entre qué nodos está, cuánto aguanta y si se puede cambiar. Así no tiene que adivinar qué significa cada línea.

Las piezas que SPICE no tiene se arman con lo que sí tiene:

| Pieza | Cómo se simula |
|---|---|
| Amperímetro | Fuente de 0 V que mide la corriente |
| Voltímetro | Resistencia de 1 GΩ |
| Foco | Resistencia de V² / P. Se quema arriba del doble de su potencia |
| Fusible | Resistencia de 50 mΩ, o 1 GΩ cuando se funde |
| Compuertas lógicas | Fuente B con `u(V(x) - 2.5)` |
| Relé | Bobina de 100 Ω y un interruptor controlado por voltaje |
| Transformador | Dos inductores acoplados con k = 0.999 |
| LED de color | Modelo de diodo calculado para que caiga el voltaje de cada color a 10 mA |
| Amplificador operacional | Fuente B con ganancia de 100k limitada a sus rieles |

La corriente de cada diodo y LED se mide con una fuente de 0 V en serie (`vs_D1`). El valor interno `@d1[id]` de ngspice sale hasta 10 % arriba de la corriente real.

Lo que SPICE no guarda, como la potencia de una resistencia, el voltaje máximo de un capacitor, la potencia de un foco o la corriente de un fusible, viaja como comentario que ngspice ignora: `* aguanta R1 1`. Así lo leen también Qwen, el MCP y el editor de texto.

Con fuentes senoidales, "¿se quema?" se revisa con el equivalente RMS: cada senoidal se cambia por una fuente de DC con su offset más amplitud / √2, que da la misma potencia promedio en una resistencia.

Todos los símbolos de tierra son el nodo 0. El "−" de cada batería también cuenta como tierra, para que un circuito sin símbolo de tierra se pueda simular.

Cualquier pieza se puede escribir a mano con el formato `NOMBRE nodos valor`. El prefijo dice el tipo (`R`, `C`, `CE`, `L`, `V`, `D`, `SW`, `F`, `LP`, `AM`, `VM`, `RV`, `Q`, `U`, `AND`, `NAND`, `OR`, `NOT`, `K`, `T`) y las patitas van en el orden que muestra su nota. Una línea nueva aparece junto a la pieza vecina con todas sus patitas conectadas. Si el texto cambia la forma del circuito, se rehace con un acomodo automático por ramas.

## Cómo se atiende una petición

```mermaid
sequenceDiagram
    actor U as Usuario
    participant A as µSim
    participant Q as Qwen (Ollama)
    participant H as Herramientas
    participant S as ngspice

    U->>A: Agrega un LED verde en paralelo a R2
    A->>Q: mapa + petición + herramientas
    Q->>A: agregar_componente(led, verde, R2)
    A->>H: agregar_componente
    H-->>A: netlist con D2
    A->>Q: agregué D2 entre n2 y 0
    Q->>A: revisar_limites()
    A->>S: simular
    S-->>A: corrientes
    A->>Q: D2 no se quema
    Q-->>A: explicación
    A-->>U: pieza en el lienzo, explicación, pasos y voz
```

- La conversación tiene un máximo de 6 vueltas. Se corta antes si el modelo repite la misma llamada.
- Si se acaban las vueltas pero el circuito cambió, los cambios se conservan.
- Si el modelo pide una herramienta que no existe o manda datos mal, se le regresa el error para que lo corrija.
- Los nombres se aceptan aunque vengan en minúsculas o con unidades pegadas, por ejemplo `r2` o `10k Ω`.
- Solo se ofrecen las herramientas que tienen sentido para el circuito. Por ejemplo, las de filtro RC solo aparecen si hay un capacitor.
- La consulta corre en otro hilo, así la ventana no se congela. Al terminar, el modelo se saca de la memoria.

## Herramientas

| Herramienta | Qué hace |
|---|---|
| `punto_de_operacion()` | Análisis DC: voltaje de cada nodo y corriente de cada componente |
| `revisar_limites()` | Compara corrientes y potencias con lo que aguanta cada pieza (LED ~20 mA, resistencia de ¼ W) |
| `cambiar_valor(componente, valor)` | Cambia un valor y revisa que sea válido |
| `ajustar_valor(componente, medida, objetivo)` | Barrido logarítmico y bisección con ngspice hasta que la medida llega al objetivo |
| `evitar_que_se_queme(cambiar, proteger)` | Igual que el anterior, con el límite de la pieza que se protege |
| `ajustar_pasa_bajos(frecuencia_hz)` | R = 1 / (2π f C) con el capacitor del circuito, y lo aplica |
| `calcular_rc_pasa_bajos(frecuencia_hz)` | La misma cuenta sin aplicarla |
| `agregar_componente(tipo, valor, en_paralelo_a o nodos)` | Agrega cualquiera de los 24 tipos de pieza. El resultado trae las líneas de SPICE para simular y un comentario `* pieza T1 n1 0 n2 0 200:100` para que la ventana dibuje la pieza correcta |
| `cambiar_dominio(dominio, frecuencia_hz)` | Cambia el lienzo a tiempo, *s* o fasores, con la misma animación que los botones |
| `comparar_con_snapshot(snapshot)` | Diferencias de valores, piezas, voltajes, corrientes y piezas quemadas contra un snapshot. En el MCP compara contra los circuitos guardados |

La pestaña Rápidas del Taller llama a estas funciones directamente, sin el modelo, para las preguntas comunes.

Las herramientas viven en una sola función, `ia::usar_herramienta`. La usan el chat con Qwen y el servidor MCP (`musim --mcp`), así que cualquier cliente MCP obtiene exactamente los mismos resultados. El modo aparte habla JSON-RPC por la entrada y salida estándar, una línea por mensaje. El modo en vivo es un servidor HTTP mínimo en `127.0.0.1:8770` que corre en otro hilo. Cada mensaje viaja a la ventana por un canal junto con otro canal para la respuesta, la ventana lo procesa con el circuito real y contesta. Así el lienzo nunca se toca desde dos hilos a la vez.

Para que la voz se entienda, antes de leer la respuesta los nombres se cambian por palabras ("R2" se lee "resistencia 2") y las unidades también ("10kΩ" se lee "10 kiloohms").

## Dominios del circuito

| Dominio | Cómo se ven las piezas | Qué se calcula |
|---|---|---|
| Tiempo | Símbolos normales con sus valores | Voltajes y corrientes, osciloscopio (`.tran`) |
| Frecuencia compleja *s* | R, C, L y similares se vuelven una caja Z. Las fuentes se vuelven fuentes independientes | H(s) simbólica y numérica, polos y ceros con Lcapy. El amplificador operacional se manda como ideal, con ganancia que tiende a infinito |
| Fasores *jω* | Igual que *s*, a una frecuencia | Magnitud y ángulo de cada voltaje con un análisis AC de un solo punto |

Al cambiar de dominio un borrador pasa sobre cada símbolo y una pluma escribe el nuevo, uno tras otro. La pestaña Fórmulas muestra las impedancias, H(s) y los fasores.

Cada hoja guarda su dominio y su frecuencia. Con Ctrl+clic se marcan varias hojas para cambiarlas juntas.

## De la foto a la netlist

```mermaid
flowchart LR
    A[Foto] --> B[Recortar la hoja<br/>y corregir la luz]
    B --> C[Trazos de tinta]
    C --> D[Símbolos especiales<br/>círculos, flechas, placas]
    C --> E[Cables y cruces<br/>= nodos]
    D --> F[Clasificar cada símbolo]
    E --> G[Netlist]
    F --> G
    G --> H[El usuario revisa<br/>y pone los valores]
```

- Primero se busca la hoja y se ignora lo de afuera, como la mesa o el teclado.
- La luz solo se corrige si la foto está oscura, para no dañar fotos buenas.
- Las compuertas y los cuadritos 0/1 se reconocen antes que los cables por la forma de su hueco interior: un triángulo con bolita es NOT, una D convexa es AND (NAND con bolita), un escudo cóncavo con punta es OR y un rectángulo con un dígito adentro es una entrada lógica. Después se borran de la tinta para que sus lados rectos no se confundan con cables. El dígito se lee por su centro: el 0 lo tiene vacío y el 1 no.
- Los símbolos con círculo (fuentes senoidales, transistores) se reconocen y se quitan antes de buscar cables, para que no unan nodos que no van juntos.
- Las placas de baterías y capacitores se distinguen por su largo y separación.
- Leer valores escritos a mano no es confiable. La foto da la forma del circuito y los valores se ponen haciendo clic en cada pieza.
- La visión corre como un programa aparte en Python que recibe la imagen y regresa JSON.

## Animaciones

El estilo es de cuaderno, así que todo se dibuja como si fuera a mano:

- Cada trazo de las piezas tiembla un poco, 6 veces por segundo, como en una animación dibujada cuadro por cuadro.
- Al deshacer o rehacer, un borrador quita lo que se fue y una pluma dibuja lo que llegó.
- Al reiniciar, la hoja se dobla, se hace bolita y sale aventada. Al cambiar de hoja se pasa la página.
- Al tomar un snapshot, la hoja se dobla en tres a lo ancho y a la mitad, y vuela en arco hasta el botón µ, que tiembla al recibirla.
- Las flechas de corriente van en tinta azul. El rojo queda solo para lo que se quema.

Las animaciones de la hoja usan una captura de la pantalla como textura sobre una malla 3D de 18 × 22 puntos, con perspectiva, luz por cara y orden por profundidad. Los botones flotantes se tapan en la captura y la hoja se dibuja debajo de ellos, así nunca desaparecen.

Cuando no hay nada animándose, la app solo se redibuja 6 veces por segundo si hay piezas, y nada si la hoja está vacía.

## Rendimiento

- ngspice solo se vuelve a correr si cambió el netlist, la sonda o los cables. Seleccionar o mover una pieza sin cambiar conexiones no simula de nuevo.
- El barrido en frecuencia solo corre cuando su gráfica está a la vista.
- La rueda sobre un potenciómetro mueve el dibujo al instante y simula una sola vez al dejar de girar.
- En el dominio *s* solo hay un cálculo de Lcapy a la vez. Si el circuito cambió mientras tanto, se recalcula al terminar.

## Archivos

Guardar escribe el cuaderno completo en `~/Documentos/µSim/circuitos/`: todas las hojas con su circuito, dominio y frecuencia, la hoja actual, los snapshots y el lado de la espiral. Los archivos de un solo circuito de versiones anteriores se siguen abriendo.

## Riesgos

| Riesgo | Qué se hace |
|---|---|
| Reconocer dibujos a mano | Reglas por tipo de símbolo, pruebas con fotos reales y corrección a mano |
| Trazos muy gruesos, como un inductor hecho con plumón | Todavía no se reconocen bien. Se agrega a mano |
| El modelo tarda en CPU | Mapa corto, solo las herramientas útiles, sin modo de razonamiento y corte si se repite |
| El modelo elige mal la herramienta | Lista de pasos visible y errores que se le regresan |
| Pedirle algo que no puede hacer, como mover piezas | Se le dice desde el inicio que eso se hace a mano |

## Pendientes

- Agregar piezas en serie desde Qwen.
- Correr ngspice en otro hilo para que circuitos grandes no detengan la ventana un instante.
- Reconocer en fotos las piezas nuevas: instrumentos, foco, fusible, compuertas, relé y transformador.
