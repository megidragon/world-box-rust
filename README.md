# Orbis

Sandbox de simulación divina en pixel-art, escrito en Rust. Moldea continentes,
siembra la vida y observa cómo surgen aldeas, reinos, guerras y rebeliones sin
que nadie las programe una a una: todo emerge de criaturas con necesidades,
oficios y lealtades.

Juego original del género de los simuladores de dios: mundo, especies, pixel-art,
fuente e interfaz son propios.

## Qué hay en el mundo

- **Mundos procedurales**: continentes, pangea o archipiélago, en tres tamaños, con
  relieve, costas, colinas, montañas nevadas y cuatro biomas (templado, árido,
  frío y frondoso).
- **Ecología viva**: la hierba crece y se espesa, los bosques se extienden y
  envejecen, los arbustos dan bayas. El fuego se propaga según la vegetación y el
  clima (los bosques arden, las praderas húmedas lo frenan). La lava fluye ladera
  abajo y se enfría en roca que vuelve a ser suelo con el tiempo.
- **Cuatro pueblos**, cada uno con su forma de vivir:
  - *Humanos*: versátiles; cultivan y construyen con madera.
  - *Silvanos*: longevos y pacíficos; cuidan huertos de bayas y replantan lo que talan.
  - *Pétreos*: robustos; construyen con piedra y cultivan en terrazas sobre las colinas.
  - *Saurios*: belicosos y prolíficos; prefieren las tierras cálidas.
- **Fauna**: ovejas y conejos pastan; lobos y osos cazan (los osos también comen
  bayas). Las poblaciones se regulan solas.
- **Ciudades**: crecen de campamento a aldea, pueblo y ciudad. Reparten oficios
  (granjeros, recolectores que también pescan y cazan, leñadores, mineros,
  constructores, guerreros) según lo que les falta, levantan casas, aran campos
  y reclaman territorio.
- **Reinos**: tienen soberano y línea de sucesión. Envían colonos a fundar
  ciudades, declaran guerras a sus vecinos, asedian y conquistan ciudades y
  firman la paz. Los imperios demasiado grandes sufren rebeliones.
- **Poderes divinos**:
  - *Terreno*: elevar, hundir, pintar océano, aguas, arena, tierra, colinas,
    montaña o cumbre, y lava.
  - *Naturaleza*: bosque, fertilizar, lluvia y arrasar.
  - *Criaturas*: generar cualquiera de las 8 especies.
  - *Catástrofes*: fuego, rayo, meteorito y terremoto.
  - *Reinos*: sembrar discordia o imponer la paz.
- **Interfaz**:
  - *Crónica*: acontecimientos clicables para ir al lugar.
  - *Inspector*: de criaturas y ciudades.
  - *Lista de reinos*.
  - *Etiquetas* de ciudad.
  - *Zoom pixel-perfect*: con vista general del mapa al alejarse.

## Cómo jugar

Necesitas Rust estable (1.85 o superior; el proyecto usa la edición 2024). En
Linux hacen falta las bibliotecas de X11 y OpenGL (`libGL`, `libX11`, `libXi`),
presentes en cualquier escritorio.

```bash
cargo run --release
```

Opciones útiles (`cargo run --release -- --help` las muestra todas):

| Opción | Efecto |
| --- | --- |
| `--seed N` | Semilla del mundo |
| `--size small\|medium\|large` | Tamaño del mapa |
| `--shape continents\|pangea\|archipelago` | Forma de las tierras |
| `--empty` | Mundo sin pueblos iniciales (solo fauna) |
| `--years N` | Simula N años antes de empezar |
| `--apply PODER:X,Y[:R]` | Aplica un poder al arrancar (útil para pruebas) |
| `--screenshot RUTA --frames N` | Guarda una captura tras N fotogramas y sale |

### Controles

| Entrada | Acción |
| --- | --- |
| Clic izquierdo | Usar el poder elegido (mantener pulsado para pintar) |
| Clic derecho o rueda pulsada + arrastrar | Mover la cámara |
| Rueda, `Q` / `E` | Zoom |
| `WASD` / flechas | Desplazarse |
| `Espacio` | Pausa |
| `1` – `6` | Velocidad del tiempo (x1 a x32) |
| `[` / `]` | Tamaño del pincel |
| `Tab` | Siguiente categoría de poderes |
| `K` | Mostrar u ocultar fronteras |
| `R` | Lista de reinos |
| `F` | Seguir a la criatura seleccionada |
| `N` | Nuevo mundo |
| `Esc` | Herramienta de inspección / cerrar paneles |
| `H` / `F1` | Ayuda |
| `F12` | Captura de pantalla |

## Arquitectura

```
crates/
  sim/    orbis-sim: simulación sin gráficos, determinista a partir de la semilla
  game/   orbis: cliente con macroquad (render, interfaz, entrada)
```

**`orbis-sim`** no depende de nada externo:

- `worldgen`: relieve por ruido fractal con distribución por rangos, clima y
  vegetación.
- `grid`: el mapa en estructura de arrays.
- `ecology`: crecimiento por *random ticks*, fuego y lava.
- `ai`: percepción, decisiones y tareas de cada criatura.
- `path`: A* con presupuesto de nodos por tick y atajo en línea recta.
- `spatial`: rejilla de cubos para consultas de vecindad.
- `civ`: ciudades, oficios, construcción, reinos, diplomacia, asedios y rebeliones.
- `powers`: poderes divinos.

Un tick equivale a un día; un año son 360 ticks.

**`orbis`** genera todo su arte al arrancar a partir de sprites definidos como
texto, empaquetados en un único atlas:

- *Terreno*: se hornea en texturas por bloques de 32×32 casillas (4 texels por
  casilla) que solo se rehacen cuando cambian. Además hay un mapa general de 1
  texel por casilla y capas translúcidas con los territorios.
- *Objetos*: se dibujan fila a fila para que lo cercano tape a lo lejano.
- *Interfaz*: es de modo inmediato, con una fuente bitmap propia de 5×7 con
  tildes y eñes.

### Tests y herramientas

```bash
cargo test --workspace
# Simula sin ventana e imprime un resumen cada 5 años: años y semilla
cargo run --release -p orbis-sim --example headless -- 100 7
# CITIES=1 añade el detalle de cada ciudad; NOCIV=1 genera un mundo sin pueblos
CITIES=1 cargo run --release -p orbis-sim --example headless -- 40 7
```

## Hoja de ruta

- Guardar y cargar mundos.
- Sonido y música.
- Ciclo de día y noche y estaciones.
- Barcos, pesca en alta mar y migración entre islas.
- Más edificios (murallas, torres, puertos, templos) y progreso por eras.
- Rasgos individuales, familias y cultura.
- Más criaturas, monstruos, plagas y enfermedades.
- Diplomacia más rica: alianzas, vasallaje y tributos.
- Minimapa, estadísticas e historial con gráficas.
- Versión web (WASM), que macroquad ya soporta.
