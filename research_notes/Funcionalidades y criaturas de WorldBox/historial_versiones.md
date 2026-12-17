# Historial de versiones de WorldBox – God Simulator (ene-2024 → dic-2026) y funcionalidades meta del juego

> Fecha de corte: 15-dic-2026. Fuentes autoritativas (indicadas por el usuario): el changelog oficial ([superworldbox.com/changelog](https://www.superworldbox.com/changelog)) y los posts de actualización de Steam, leídos completos mediante la [Steam News API](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=1206560&count=100&maxlength=0&format=json) (66 posts en total; el último es del 7-jun-2026) y el [RSS de Steam](https://store.steampowered.com/feeds/news/app/1206560/). Las horas de Steam y App Store están en UTC; el changelog usa la fecha local del estudio, por lo que a veces difiere en un día. Los nombres de updates y de features se mantienen en inglés.

## 1. ¿Qué actualizaciones se publicaron entre enero de 2024 y diciembre de 2026 (versión, fecha, nombre, novedades, reworks y eliminaciones)?

### Takeaway
En 2024 no salió ninguna versión: solo hubo avances "SneakBox" de la mega-actualización. Todo el contenido nuevo llegó en 2025. Primero llegó 0.50 "Monolith Awakens": beta abierta en Steam el 1-abr-2025 y lanzamiento general en PC y móvil con 0.50.5 el 12-jun-2025. Después llegaron 0.50.6 (1-jul-2025) y 0.51 "ArmyBox" (11-sep-2025, con hotfixes hasta 0.51.2). En 2026 solo hubo dos parches de mantenimiento para móvil, 0.51.3 "StableBox" (15-may) y 0.51.4 "SteadyBox" (25-may), más un dev update (7-jun-2026) que anuncia "Meta Control" y "ChessBox" (ver pregunta 3).

### Cited Findings

#### Contexto breve (antes de 2024)
- La última actualización de contenido antes del hiato fue 0.22.0.19372023 "The Grand NK-86 Memorybox" (post de Steam del 5-jun-2023). Trajo un rework de rendimiento y memoria, la opción de bloquear a 30 FPS, nuevos nameplates y printer powers. En PC hubo hotfixes hasta 0.22.9 "Memorybox boatfixes" (22-jun-2023). — [Steam News API](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=1206560&count=100&maxlength=0&format=json); [Changelog oficial](https://www.superworldbox.com/changelog)
- Entre agosto y noviembre de 2023 solo hubo parches para móvil (0.22.10 a 0.22.21), marcados con iconos de Android/iOS en el changelog. El último, 0.22.21 "Premium update" (9-nov-2023), corrigió la opción de depuración "disable premium". La App Store lo fecha el 8-nov-2023 a las 06:51 UTC. — [Changelog oficial](https://www.superworldbox.com/changelog#02221---november-9th-2023); [App Store – historial de versiones](https://apps.apple.com/us/app/worldbox-god-sandbox/id1450941371)
- Avances de 2023 del gran update:
  - "Update Status" (21-sep-2023): todavía sin fecha.
  - "Species, Subspecies, Biomes and you!" (4-dic-2023): subespecies que suben de nivel y adquieren rasgos genéticos, bioma Rocklands y gráficos.
  - "Families, Genealogy, Graphs" (26-dic-2023): familias con genealogía, pestaña Graphs para todos los meta-objetos y pestaña "Interesting Units".

  Fuentes: [Steam: Species, Subspecies, Biomes and you!](https://store.steampowered.com/news/app/1206560/view/3905246507035128778); [Steam: Families, Genealogy, Graphs](https://store.steampowered.com/news/app/1206560/view/3890611710917417278); [Steam News API](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=1206560&count=100&maxlength=0&format=json)

#### 2024: ninguna versión publicada, solo avances "SneakBox"
- El changelog oficial pasa de 0.22.21 (9-nov-2023) directamente a 0.50.0 (1-abr-2025). No hay ninguna entrada fechada en 2024 y no existen versiones 0.23–0.49. — [Changelog oficial](https://www.superworldbox.com/changelog#0500---april-1st-2025)
- El historial de la App Store (EE. UU.) confirma el hueco en iOS: tras 0.22.21 (8-nov-2023) la siguiente versión es 0.50.5 (12-jun-2025). — [App Store – historial de versiones](https://apps.apple.com/us/app/worldbox-god-sandbox/id1450941371)
- Los únicos posts de Steam de 2024 son tres avances "SneakBox", ninguno con patch notes. — [Steam News API](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=1206560&count=100&maxlength=0&format=json)
  - **12-ago-2024 — "SneakBox: Cultures and Subspecies traits, genes, new ui, and some gifs".** Mostró:
    - un editor de rasgos de subespecie;
    - culturas reworked con editor de rasgos propio, representadas con alfombras de color;
    - una nueva Unit Window;
    - pirámides de población y más gráficos;
    - un editor de genes (WIP);
    - reyes y líderes que participan en reclamar tierras;
    - el nuevo poder "clone rain" y trabajadores especializados.

    El estudio daba el update al ~80 % y con fecha por anunciar. — [Steam](https://store.steampowered.com/news/app/1206560/view/4372517795037234444)
  - **15-oct-2024 — "SneakBox: Royal Clans and their bloody business!"** Presentó:
    - una nueva UI de Royal Clans;
    - un Clan trait editor, con rasgos que dependen de la especie y del bioma de nacimiento;
    - leyes de sucesión definidas por rasgos culturales, que sustituyen al antiguo sistema de primogenitura única (rework);
    - clanes ligados a una mecánica aún no revelada.

    — [Steam](https://steamcommunity.com/games/1206560/announcements/detail/4545912358019453883)
  - **1-dic-2024 — "SneakBox: Languages, books, small talk and learning".** Presentó:
    - Languages como nuevo meta-object;
    - un rework del progreso de las unidades: antes los atributos (Warfare, Diplomacy, Intelligence, Stewardship) se ganaban al azar con la edad; ahora los miembros de clanes escriben libros que dan experiencia a quien los lee;
    - rasgos que se transmiten por libros y "small talk";
    - un Language Trait Editor y una ligera subida del level cap.

    El objetivo de salida era finales del Q1 de 2025. — [Steam](https://steamcommunity.com/games/1206560/announcements/detail/4453592738017838143)
- Contexto de modding: la comunidad siguió sacando versiones de NeoModLoader para 0.22 durante 2024 (1.0.8.2 el 8-feb, 1.0.9 el 12-ago, 1.0.10 el 23-dic). — [NML releases (GitHub)](https://github.com/WorldBoxOpenMods/ModLoader/releases)

#### 2025: 0.50 "Monolith Awakens" y 0.51 "ArmyBox"
- **5-feb-2025 — "SneakBox: Religions, Naps, Divine Power, and GMO Fire Turtles?"** Presentó:
  - Religions como meta-object, que se propagan por conversación, libros y otros medios;
  - el requisito del rasgo de subespecie "Advanced Hippocampus" para que una especie desarrolle religión;
  - rasgos pasivos, hechizos y "rites" (nuevos plots), algunos con magia devastadora;
  - magia reservada sobre todo a los de sangre divina (gobernantes), que el jugador puede retirarles;
  - especies mágicas creadas mediante genes ("GMO").

  Ese mismo post lanzó la newsletter oficial. — [Steam](https://steamcommunity.com/games/1206560/announcements/detail/503942206557519978)
- **12-mar-2025 — anuncio "WorldBox Update — 0.50: Monolith Awakens. Open Steam Beta Starts April 1".** Presentó:
  - Monolitos que alteran genes y rasgos de especie, pueden dar consciencia (sapiencia) a especies que no la tenían y así hacer surgir nuevas civilizaciones;
  - un conjunto propio de rasgos de clan, cultura, idioma y religión para cada especie sapiente;
  - nuevas civilizaciones: Ribbits, Coolbeaks (bioma permafrost) y Druids;
  - una nueva IA "Brain" basada en neuronas, con una "Brain Screen" para observarlas y silenciarlas;
  - un sistema de felicidad (tristeza, ira, berrinches, llanto por familiares muertos);
  - World Ages que se pueden ordenar como estaciones;
  - ítems que se pueden marcar como favoritos y rastrear;
  - "Loot rain";
  - la pestaña "Onomastics" en culturas, con plantillas de nombres para unidades, familias, clanes y ciudades;
  - el bioma Paradox.

  En móvil habría una beta cerrada en paralelo; no podía ser abierta por restricciones de plataforma. — [Steam](https://steamcommunity.com/games/1206560/announcements/detail/509574242369537673)
- **30-mar-2025** — recordatorio "Open Steam Beta Starts April 1. 2 days left!" — [Steam](https://steamcommunity.com/games/1206560/announcements/detail/523086940514289107)

**Tabla de versiones 2025–2026**

| Versión | Nombre | Changelog oficial | Post de Steam (UTC) | iOS App Store (UTC) | Tipo |
|---|---|---|---|---|---|
| 0.50.0 | Monolith Awakens (post: "Awakening the Monolith") | 1-abr-2025 | 1-abr-2025 16:03 | — | Beta abierta de Steam (rama "betalith") |
| 0.50.1 | when when | 5-abr-2025 | 4-abr-2025 20:23 ("Monolith fix 1") | — | Fix de beta |
| 0.50.2 | Handsomelith | 6-abr-2025 | 5-abr-2025 23:05 | — | Fix de beta |
| 0.50.3 | Xenolith | 8-abr-2025 | 7-abr-2025 22:39 | — | Fix de beta |
| 0.50.4 | Metalith | 14-abr-2025 | 14-abr-2025 11:58 | — | Fix de beta |
| 0.50.5 | Monoliths have awakened! | 12-jun-2025 | 12-jun-2025 14:30 | 12-jun-2025 13:51 | Lanzamiento general (PC y móvil) |
| 0.50.6 | Stone Polish (en Steam: "Stone Polishing") | 1-jul-2025 | 1-jul-2025 01:58 | 1-jul-2025 02:02 | Parche |
| 0.51.0 | ArmyBox | 11-sep-2025 | 11-sep-2025 14:12 | — | Actualización de contenido (Steam) |
| 0.51.1 | ArmyBoxes | 12-sep-2025 | 12-sep-2025 11:07 | — | Hotfix |
| 0.51.2 | ArmyBoxing | 12-sep-2025 | 13-sep-2025 04:39 | 16-sep-2025 10:08 (agrupa 0.51.0–0.51.2) | Hotfix |
| 0.51.3 | StableBox | 15-may-2026 | — (no salió en Steam) | — (no figura) | Parche móvil (plataforma exacta sin confirmar) |
| 0.51.4 | SteadyBox | 25-may-2026 | — (no salió en Steam) | 25-may-2026 19:15 | Parche móvil |

Fuentes de la tabla: [Changelog oficial](https://www.superworldbox.com/changelog); posts de Steam ([0.50.1](https://store.steampowered.com/news/app/1206560/view/523087574772744923), [0.50.2](https://store.steampowered.com/news/app/1206560/view/523087574772745036), [0.50.3](https://store.steampowered.com/news/app/1206560/view/523087574772745263), [0.50.4](https://store.steampowered.com/news/app/1206560/view/592894082264597520), [0.50.5](https://store.steampowered.com/news/app/1206560/view/523093274068519300), [0.50.6](https://store.steampowered.com/news/app/1206560/view/523095184762733159), [0.51.0](https://store.steampowered.com/news/app/1206560/view/523101526048114583), [0.51.1](https://store.steampowered.com/news/app/1206560/view/756163623174275154), [0.51.2](https://store.steampowered.com/news/app/1206560/view/756163623174275454), [beta 0.50](https://steamcommunity.com/games/1206560/announcements/detail/523086940514289535)); [App Store – historial de versiones](https://apps.apple.com/us/app/worldbox-god-sandbox/id1450941371)

**Detalle por versión**

- **0.50.0 "Monolith Awakens" (1-abr-2025, beta abierta en Steam).**
  - La entrada del changelog solo enumera titulares: Subspecies, Genes, Languages, Religions, Families, muchos poderes y unidades nuevos, nuevos sonidos, "Ages upgrade", Clan traits, nueva UI, Graphs, "More saves", "Unit possession!", nuevos biomas, Walls, nuevos ajustes, nuevas ilustraciones, easter eggs, nuevos logros y un ítem "[HIDDEN]". Añade que el update llevó más de 2 años de desarrollo. — [Changelog oficial](https://www.superworldbox.com/changelog#0500---april-1st-2025)
  - Acceso: Propiedades → Betas en Steam, rama "betalith", con una contraseña publicada en el propio post. Se pedía quitar todos los mods. El contenido nuevo estaba al principio solo en inglés y las traducciones llegarían durante la beta; los bugs se reportaban en Discord. — [Steam: Awakening the Monolith – Open Beta 0.50 is live!](https://steamcommunity.com/games/1206560/announcements/detail/523086940514289535)
  - Biomas nuevos citados en notas oficiales:
    - Paradox — [Steam 12-mar-2025](https://steamcommunity.com/games/1206560/announcements/detail/509574242369537673)
    - Permafrost — [Steam 12-mar-2025](https://steamcommunity.com/games/1206560/announcements/detail/509574242369537673)
    - Rocklands — [Steam dic-2023](https://store.steampowered.com/news/app/1206560/view/3905246507035128778)
    - Clover, Rockland y Celestial — [Steam 0.50.4](https://store.steampowered.com/news/app/1206560/view/592894082264597520)
- **0.50.1 "when when".**
  - Añadidos:
    - lanzar semillas de bioma sobre unidades da a su subespecie la adaptación a ese bioma;
    - los nameplates muestran tooltips de meta y abren la ventana del meta al hacer clic;
    - se pueden activar por separado los nombres y las zonas de los metas;
    - una world law para activar o desactivar los magic rites.
  - Cambios:
    - las muertes por vejez se reparten a lo largo del año;
    - la plaga de ratas requiere desastres naturales activos y 20 ratas;
    - las unidades transformadas (zombi, evolución…) conservan genealogía, botín y nivel.
  - **Eliminado:** el rasgo de adaptación a la arena.

  — [Steam](https://store.steampowered.com/news/app/1206560/view/523087574772744923); [Changelog oficial](https://www.superworldbox.com/changelog#0501---april-5th-2025)
- **0.50.2 "Handsomelith".**
  - Añadidos: "forbidden setting", estado "motivated", world laws "bad news" y "handsome", ver los recursos que lleva una unidad, y la unidad poseída insulta si no le gusta.
  - Cambios:
    - vuelven los huevos de ángel;
    - los reyes niños pueden reclamar tierra;
    - el botín de recursos es proporcional al peso de la unidad.
  - Corregido: el progreso de desbloqueos no se transfería entre PCs.

  — [Steam](https://store.steampowered.com/news/app/1206560/view/523087574772745036)
- **0.50.3 "Xenolith".**
  - Rework: solo las culturas xenófobas matan a otras especies y destruyen ciudades; las demás capturan ciudades.
  - Otros cambios:
    - límite de nameplates visibles al alejar la cámara;
    - quien mata a una unidad se queda con todos sus recursos;
    - no hay escisiones de cultura, religión o idioma en las capitales;
    - penalización de lealtad de −40 con líderes xenófobos si la especie difiere.
  - **Eliminado:** la pestaña auto-tester del menú debug en las builds.

  — [Steam](https://store.steampowered.com/news/app/1206560/view/523087574772745263)
- **0.50.4 "Metalith".**
  - World laws nuevas: Gene Spaghetti, Mutant Box, Glitched Noosphere, Drop of Thoughts y Grin Reaper, más una nueva categoría de world laws, "Spawn".
  - Otros añadidos:
    - rasgo de subespecie Grin Mark;
    - Border brush;
    - las guerras acumulan "renown" y se pueden ordenar por varios criterios;
    - los esqueletos tienen subespecie;
    - los metas reciben algunos rasgos aleatorios al crearse;
    - las ventanas de meta muestran el porcentaje de cada subespecie.
  - Cambios:
    - los magic rites cuestan mucho más oro;
    - todos los recién nacidos heredan los metas de sus padres;
    - rework del rasgo cultural "Ancestral Knowledge".
  - Corregido: el guardado en la nube del progreso entre PCs.

  — [Steam](https://store.steampowered.com/news/app/1206560/view/592894082264597520)
- **0.50.5 "Monoliths have awakened!" (12-jun-2025): lanzamiento general en PC y móvil.**
  - El post repite los titulares de Monolith y publica el registro de cambios final de la beta "Betalith". — [Steam](https://store.steampowered.com/news/app/1206560/view/523093274068519300)
  - Añadidos:
    - "planes" (término ambiguo, ver Gaps);
    - "hypercube";
    - bees y Dunglords;
    - varios fenotipos por subespecie;
    - reordenar ages y world laws arrastrando y soltando;
    - convertir criaturas en "mindless" con un clic;
    - escalas de 50.000 y 100.000 años en los gráficos;
    - estadísticas de renown y de dinero;
    - ganadores y perdedores de guerras en los estandartes;
    - listas de reyes y líderes pasados;
    - nuevos cursores.
  - Cambios:
    - nueva fórmula de herencia de rasgos (los bebés ya no heredan casi todos los rasgos de los padres);
    - las escisiones de meta son más raras;
    - las alianzas exigen 60 de renown y las guerras nuevas 50;
    - todas las civilizaciones animales pueden construir el set completo de edificios.
  - **Eliminado:** los contadores mensuales de muertes, kills y nacimientos en los gráficos, sustituidos por totales; la evolución deja de contar como tipo de muerte.
  - Móvil gratis: los autosaves y más ranuras de guardado pasan a ser gratis, y el control del tiempo se desbloquea durante 12 horas.
  - Modding: se añaden datos de guardado personalizados a las estadísticas del mapa.
  - El estudio describe Monolith como la base de lo que viene y estima que va aproximadamente por la mitad de los sistemas centrales.

  — [Steam](https://store.steampowered.com/news/app/1206560/view/523093274068519300); [Changelog oficial](https://www.superworldbox.com/changelog#0505---june-12th-2025)
- **0.50.6 "Stone Polish" (Steam: "Stone Polishing").**
  - Añadidos:
    - 4 opciones para precargar assets, que consumen más RAM y vienen desactivadas por defecto en móvil y en dispositivos con menos de 3 GB;
    - ajustes para desactivar autosaves y gráficos;
    - en móvil, una ventana informativa al pulsar "restore purchases";
    - edificios y barcos de las hadas;
    - sprites de zombi para las unidades nuevas;
    - el porcentaje de traducción en la pestaña de idioma.
  - Correcciones:
    - el monolito no afectaba a los mobs humanoides;
    - crashes en Android 15+ con páginas de memoria de 16 KB;
    - Bubble Shield solo reducía el daño un 5 % (ahora un 90 %).
  - Cambios:
    - menor tasa de mutación de rasgos;
    - Strong Minded e Iron Will ya no bloquean la posesión;
    - los Dunglords nacen con exoesqueleto.
  - **Eliminado:** la metamorfosis de mariposa de los rinocerontes.

  — [Steam](https://store.steampowered.com/news/app/1206560/view/523095184762733159); [Changelog oficial](https://www.superworldbox.com/changelog#0506---july-1st-2025)
- **0.51.0 "ArmyBox" (11-sep-2025; el post dice que ya está disponible en Steam).**
  - Ejércitos:
    - Armies pasan a ser un meta-object que se puede marcar como favorito, seleccionar y consultar;
    - los capitanes reagrupan mejor a sus tropas.
  - Nuevas criaturas y civilizaciones:
    - las focas pueden evolucionar a Navy Seals;
    - Ghosty Ghosts: los fantasmas pueden formar civilizaciones;
    - Punkcorns.
  - Zonas, metas y selección:
    - "Multi Switches" para cambiar la vista de zonas de cada meta;
    - modo de estandarte completo o mínimo;
    - desgloses de población por subespecie, idioma, cultura y religión;
    - tareas de la unidad visibles en tiempo real;
    - seleccionar metas directamente desde el mapa, con "power tabs" por meta;
    - atajos de selección (ver la discrepancia en Inferences);
    - una capa de iconos de especie en el minimapa;
    - una pestaña Multi-Units;
    - listas de líderes y jefes pasados;
    - historial de selección con botón de volver.
  - Interfaz y comodidad:
    - la ventana de patchlog del juego mejora y muestra todas las actualizaciones;
    - al guardar un mapa se recuerdan el zoom y la posición;
    - botones de guardar y autoguardar en el menú de salida;
    - en móvil: autorrotación, soporte boca abajo y tamaño de tooltip;
    - inercia de cámara.
  - Archivos: en iOS la carpeta de WorldBox es accesible desde la app Archivos y por iTunes, lo que permite copiar mapas de entrada y salida.
  - Jugabilidad:
    - los reyes intentan huir de las ciudades que caen;
    - nuevos estados: "drowning" y "handsome migrant";
    - colores preferidos por especie;
    - los cambios de nombre quedan registrados en el historial.
  - Traducciones: árabe, chino (tradicional y simplificado), alemán, japonés, coreano, polaco, portugués (PT y BR), rumano, ruso, turco y ucraniano llegan al 100 %; otros idiomas suben parcialmente.
  - Cambios:
    - los muros aguantan más daño;
    - el monolito puede volver a evolucionar a criaturas ya evolucionadas;
    - el límite de libros de la biblioteca baja de 10 a 5;
    - la lluvia corrosiva destruye también los ítems eternos y favoritos;
    - las alianzas ganan renown con las guerras.
  - **Eliminado:**
    - la world law Grin Reaper (añadida en 0.50.4; el rasgo pasa al grupo Fate);
    - el hechizo de teletransporte del rasgo Chosen One;
    - la miel de las colmenas recién generadas.

  — [Steam](https://store.steampowered.com/news/app/1206560/view/523101526048114583); [Changelog oficial](https://www.superworldbox.com/changelog#0510---september-11th-2025); [Wiki – World Laws (tabla de versiones)](https://the-official-worldbox-wiki.fandom.com/wiki/World_Laws)
- **0.51.1 "ArmyBoxes".**
  - Añadidos: "Minds Awakening" y "Rite of Fractured Minds" para los aliens, y el rasgo "metamorphed" cuando una unidad se transforma en demonio durante la Age of Chaos.
  - Cambios: más vida para aliens y UFOs.
  - Correcciones varias.

  — [Steam](https://store.steampowered.com/news/app/1206560/view/756163623174275154)
- **0.51.2 "ArmyBoxing".**
  - Pequeñas mejoras de rendimiento y traducciones actualizadas.
  - Fechas en las patch notes.
  - Correcciones: problemas de premium en Android y carga de guardados antiguos.
  - iOS recibió el bloque ArmyBox (0.51.0–0.51.2) el 16-sep-2025.

  — [Steam](https://store.steampowered.com/news/app/1206560/view/756163623174275454); [App Store](https://apps.apple.com/us/app/worldbox-god-sandbox/id1450941371)

#### 2026: solo mantenimiento móvil y un dev update
- **0.51.3 "StableBox" (15-may-2026).**
  - Actualización de seguridad, sin más detalle.
  - Traducciones que llegan al 100 %: italiano, español, griego, francés, neerlandés, vietnamita y croata.
  - Otras suben: húngaro 86 %, hindi 84 %, indonesio 83 %, eslovaco 72 %, tailandés 68 %, checo 65 %, hebreo 60 %, finés 57 %, persa 56 %, danés 53 %, filipino 47 %, sueco 43 % y lituano 22 %.

  — [Changelog oficial](https://www.superworldbox.com/changelog#0513---may-15th-2026)
- **0.51.4 "SteadyBox" (25-may-2026).**
  - Correcciones varias y mejoras de estabilidad.
  - En iOS se publicó el 25-may-2026 a las 19:15 UTC; sus notas agrupan ArmyBox, ArmyBoxes, ArmyBoxing y SteadyBox.
  - Google Play muestra la versión 0.51.4, actualizada el 25-may-2026.

  — [Changelog oficial](https://www.superworldbox.com/changelog#0514---may-25th-2026); [App Store](https://apps.apple.com/us/app/worldbox-god-sandbox/id1450941371); [Google Play](https://play.google.com/store/apps/details?id=com.mkarpenko.worldbox)
- **7-jun-2026 — "Dev Update: Meta Control and ChessBox".** Es un avance, no una versión (ver pregunta 3). Después de esa fecha no hay más posts de Steam hasta el 15-dic-2026. — [Steam](https://store.steampowered.com/news/app/1206560/view/669491979075191189); [RSS de Steam](https://store.steampowered.com/feeds/news/app/1206560/)

### Inferences
- 2024 fue un año de desarrollo puro: 0.50 tardó más de 2 años según el changelog, y la comunicación se limitó a los posts SneakBox, Twitter/X y Discord.
- El ciclo de 2025 siguió este patrón:
  1. beta abierta en Steam con hotfixes muy seguidos (0.50.0 a 0.50.4 en dos semanas);
  2. lanzamiento general junto con móvil (0.50.5);
  3. updates de contenido en Steam que llegan a iOS días después (0.51.2 en iOS 3 días más tarde).
- Para hablar del "lanzamiento" de Monolith conviene usar el 12-jun-2025 (0.50.5). El changelog fecha 0.50.0 el 1-abr-2025, pero esa versión solo existió en la beta de Steam.
- Las diferencias de un día entre el changelog y Steam (0.50.1–0.50.3, 0.51.2) parecen deberse a la zona horaria (sin confirmar).
- Un community manager mencionó en agosto de 2025 que "0.50.7" llegaría pronto ([devtrackers](https://devtrackers.gg/worldbox), año inferido). Ese número nunca se publicó y la siguiente versión fue 0.51.0, por lo que probablemente se renombró (sin confirmar).
- Discrepancia menor sobre los atajos de 0.51.0: el texto del post de Steam habla de Ctrl+0-9, mientras que la lista del patch dice [Ctrl]+[1-9] para recordar selecciones y [1-9] para saltar a ellas ([Steam 0.51.0](https://store.steampowered.com/news/app/1206560/view/523101526048114583)). La wiki documenta 10 ranuras (0 a 9) ([Wiki – Hotkeys](https://the-official-worldbox-wiki.fandom.com/wiki/Hotkeys)).
- Discrepancia de nombre: "Stone Polish" en el changelog frente a "Stone Polishing" en Steam.

### Gaps
- Fechas exactas de Android para 0.50.5–0.51.4: Google Play no muestra historial y APKMirror/APKPure bloquearon el acceso.
- 0.51.3 no aparece en el historial de iOS ni en Steam. No se pudo confirmar si salió solo en Android.
- SteamDB (patchnotes y depots) devolvió 403, así que no se pudieron verificar posibles builds silenciosas en 2024. La SteamCMD API sí confirma que la rama pública no cambia desde el 13-sep-2025 (ver pregunta 2).
- La entrada 0.50.0 del changelog es solo una lista de titulares, sin un changelog exhaustivo de la beta.
- "planes" (0.50.5) es ambiguo: podría referirse a los encabezados "planes" de la ventana de guardado que describe la wiki ([Wiki – Map Creation](https://the-official-worldbox-wiki.fandom.com/wiki/Map_Creation)) o a otra cosa (sin confirmar).

## 2. ¿Cuál es la última versión publicada (diciembre de 2026) en PC y en móvil, y existe una beta o rama de pruebas pública con contenido más nuevo?

### Takeaway
A 15-dic-2026 el PC (Steam en Windows, macOS y Linux) sigue en **0.51.2 "ArmyBoxing"**, publicada el 12/13-sep-2025. Android e iOS están en **0.51.4 "SteadyBox"** (25-may-2026), que solo añade mantenimiento, traducciones y seguridad respecto a 0.51.2. No existe ninguna rama beta pública con contenido más nuevo: las ramas extra de Steam son versiones antiguas para volver atrás. La única beta pública del periodo fue "betalith" (0.50, abril–junio de 2025).

### Cited Findings
- La tabla de estado del changelog oficial indica Android 0.51.4, iOS 0.51.4, PC (Steam) 0.51.2, macOS (Steam) 0.51.2 y Linux (Steam) 0.51.2. El título de la página es "Changelog and Game Updates (0.51.4)". — [Changelog oficial](https://www.superworldbox.com/changelog)
- La página "Version History" de la wiki oficial (editada el 2-sep-2026) muestra la misma tabla. Su resumen de 2025 incluye el lanzamiento de Monolith (la mayor actualización hasta la fecha), el de Armybox y que el Discord alcanzó los 600 000 miembros. — [Wiki – Version History](https://the-official-worldbox-wiki.fandom.com/wiki/Version_History)
- En la App Store (EE. UU.), "WorldBox - God Sandbox" está en la versión 0.51.4 desde el 25-may-2026, requiere iOS 15.0 y es gratuita. — [App Store](https://apps.apple.com/us/app/worldbox-god-sandbox/id1450941371)
- En Google Play (com.mkarpenko.worldbox) está en 0.51.4, actualizada el 25-may-2026, con anuncios y compras dentro de la app y más de 50 millones de descargas. — [Google Play](https://play.google.com/store/apps/details?id=com.mkarpenko.worldbox)
- Ramas de Steam según la SteamCMD API:
  - "public": build 19962337, actualizada el 13-sep-2025 a las 04:35 UTC, lo que coincide con el post del hotfix 0.51.2 (04:39 UTC).
  - Ramas antiguas sin contraseña: "0.14" (EVERYTHINGBOX), "0.21" (MEGABOX), "0.22" (MEMORYBOX, 22-jun-2023) y "0.50" (MONOLITHBOX, 1-abr-2025; actualizada el 25-ago-2025).
  - No hay ninguna rama beta con una build posterior a la pública.

  — [SteamCMD API](https://api.steamcmd.net/v1/info/1206560)
- Después del hotfix 0.51.2 (13-sep-2025) el único post de Steam es el dev update del 7-jun-2026; no hay ningún post de "beta" en 2026. — [Steam News API](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=1206560&count=100&maxlength=0&format=json); [RSS de Steam](https://store.steampowered.com/feeds/news/app/1206560/)
- Beta pública del periodo: "betalith" (0.50), abierta el 1-abr-2025, con contraseña publicada en el post y acceso desde la pestaña Betas de Steam. En móvil solo hubo beta cerrada, porque las tiendas no permiten betas abiertas. — [Steam: beta 0.50 live](https://steamcommunity.com/games/1206560/announcements/detail/523086940514289535); [Steam: anuncio 0.50](https://steamcommunity.com/games/1206560/announcements/detail/509574242369537673)
- No se anunció beta para 0.51: el post presenta ArmyBox directamente como disponible en Steam. — [Steam 0.51.0](https://store.steampowered.com/news/app/1206560/view/523101526048114583)
- Steam sigue listando el juego dentro del género "Early Access" (salida el 2-dic-2021, 19,99 USD). La FAQ oficial (actualizada en julio de 2025) también dice que está en Early Access. — [Steam appdetails](https://store.steampowered.com/api/appdetails?appids=1206560); [FAQ oficial](https://www.superworldbox.com/faq)

### Inferences
- La versión de PC lleva unos 15 meses sin actualizarse y va por detrás de móvil en dos parches de mantenimiento. Las mejoras de traducción de 0.51.3 (por ejemplo, el español al 100 %) probablemente no estén en la build de Steam, aunque podrían distribuirse por otra vía (sin confirmar).
- La rama "0.50" de Steam sirve para jugar Monolith sin ArmyBox, por ejemplo por compatibilidad de mods o partidas; no es una rama de pruebas.

### Gaps
- No se pudo consultar el Discord oficial, donde se anuncian betas cerradas y testers de móvil, ni X/Twitter (@Mixamko). Reddit bloqueó el acceso automatizado. Tampoco se pudo verificar si hay betas cerradas de la próxima actualización.
- No se pudo comprobar en SteamDB (403) el historial de builds de las ramas.

## 3. ¿Qué funcionalidades se han anunciado o insinuado oficialmente pero aún no se han publicado (roadmap)?

### Takeaway
La próxima actualización, anunciada el 7-jun-2026 y entonces al ~85 %, no tiene número de versión ni fecha y no había salido a 15-dic-2026. Traerá:
- **Meta Control:** controlar un meta entero (reino, ciudad, cultura, religión, idioma, clan, subespecie, ejército, alianza, familia) con fog of war.
- **ChessBox Mode:** una world law que limita los poderes divinos durante el control.
- Fog of war aplicada a la diplomacia, un rework de las granjas, cadáveres que se pudren y se pueden resucitar, y mejoras de la posesión.

Para la actualización posterior a esa se insinúan nuevos metas. El Trello oficial añade ideas pendientes (comercio, carreteras, más logros, soporte oficial de mods, Valhalla…). Multijugador y un "Modern Update" están descartados.

### Cited Findings
- **Dev Update "Meta Control and ChessBox" (7-jun-2026):**
  - el update está terminado en ~85 %, aunque el último 15 % cuesta tanto como el resto;
  - **Meta Control:** "fijarse" en un tipo de meta (reinos, ciudades, culturas, religiones, idiomas, clanes, subespecies, ejércitos, alianzas, familias, y metas futuros previstos para la actualización siguiente a esa);
  - en modo control desaparece la fog of war alrededor de las unidades y ciudades de ese meta, y solo se puede dar órdenes a esas unidades: moverlas, construir estructuras, talar árboles, etc.;
  - se puede jugar como un reino, una ciudad, una manada de lobos, una horda de zombis o esqueletos, una religión o un idioma;
  - **ChessBox Mode:** una world law que restringe algunos poderes divinos en modo control;
  - la fog of war afecta a la diplomacia: los reinos tienen que conocerse antes de entrar en guerra;
  - se puede ver lo que ven las unidades de un meta sin fijarse en él;
  - rework de las granjas;
  - los cadáveres se pudren y se pueden resucitar;
  - mejoras de la posesión.

  — [Steam](https://store.steampowered.com/news/app/1206560/view/669491979075191189)
- No se ha anunciado número de versión ni fecha. A 15-dic-2026 no había nueva versión ni en el changelog (la última es 0.51.4) ni en la rama pública de Steam (13-sep-2025). — [Changelog oficial](https://www.superworldbox.com/changelog); [SteamCMD API](https://api.steamcmd.net/v1/info/1206560)
- La FAQ remite al Trello como lista oficial de ideas y funcionalidades previstas, y dice que no se sabe cuándo llegará el siguiente update. — [FAQ oficial](https://www.superworldbox.com/faq)
- **Trello oficial** ("WorldBox - Super Development", última actividad el 23-sep-2026). Varias listas llevan una tarjeta que avisa de que ya apenas se usan. — [Trello](https://trello.com/b/IyzuF6Na/super-worldbox)
  - **To Do:**
    - Trading between cities and kingdoms;
    - Roads between cities;
    - More Achievements;
    - Modding support;
    - una herramienta para visualizar plagas y densidad de población;
    - Valhalla for units;
    - fondo para la zona exterior del mapa.
  - **Doing:** "New Powers", una lista de ideas de poderes sin garantía.
  - **Idea-Box (sin garantía):**
    - bridges y rivers en los mapas generados;
    - Kraken, Scouts y Tsunami/floods;
    - poderes de "Electrical Engineering";
    - mejor física de líquidos;
    - dragones que duermen sobre oro;
    - un editor de estandartes pixel a pixel;
    - una ventana para inspeccionar edificios;
    - búsqueda de criaturas por nombre;
    - Event editor y Pandora's box;
    - una plantilla con el mapa de la Tierra;
    - integración con Google Play Games.
- Otras promesas del estudio:
  - Monolith se describió como cimiento, con los sistemas centrales aproximadamente a la mitad y mecánicas y UI que se seguirán refinando. — [Steam 0.50.5](https://store.steampowered.com/news/app/1206560/view/523093274068519300)
  - En 2025 (año inferido) el equipo dijo que añadiría los nuevos logros a Steam tras ajustar algunos. También comentó que un sistema más interesante sustituirá al "knowledge tracker", que no llegó a entrar en Monolith. — [devtrackers.gg](https://devtrackers.gg/worldbox)
- **Descartado o no previsto:**
  - multijugador: el juego se concibió para un jugador y no hay planes de añadirlo — [FAQ oficial](https://www.superworldbox.com/faq);
  - "Modern Update" (era moderna): Maxim ha dicho que nunca habrá uno y que el juego seguirá en fantasía medieval — [Wiki – Modern Update](https://the-official-worldbox-wiki.fandom.com/wiki/Modern_Update);
  - mods en móvil: no tienen soporte oficial — [FAQ oficial](https://www.superworldbox.com/faq).

### Inferences
- Meta Control se apoya en lo que añadieron 0.50 (posesión, metas) y 0.51 (los ejércitos como meta y la selección de metas desde el mapa). Por eso parece la continuación natural del ciclo "Monolith/ArmyBox".
- Por el patrón de numeración, la próxima versión probablemente sea 0.52 (sin confirmar). Tampoco se sabe si habrá beta abierta en Steam como con 0.50 (sin confirmar).
- Que Steam siga mostrando 54 logros (ver pregunta 4) sugiere que la promesa de llevar los nuevos logros a Steam seguía pendiente en diciembre de 2026.

### Gaps
- No se sabe la fecha, el número de versión, el nombre definitivo ni el plan de beta del update Meta Control.
- No se sabe qué metas futuros se añadirán en la actualización posterior a Meta Control.
- Tampoco consta si la pestaña "Interesting Units", anunciada en dic-2023, llegó a publicarse.
- El Trello se usa poco (así lo indica el propio tablero) y puede no reflejar las prioridades reales.
- Una búsqueda de "ChessBox" devuelve otro juego sin relación con el mismo nombre: no hay que mezclarlo con el modo de WorldBox.

## 4. Funcionalidades meta del juego: guardado, compartir mapas, logros, gratis frente a premium, ajustes, estadísticas/historia/conocimiento, cámara, tiempo, modding, multijugador, plataformas e idiomas

### Takeaway
WorldBox es un sandbox para un solo jugador.
- **Guardado:** 60 ranuras de guardado manual en 4 "planes", autosaves automáticos y archivos .wbox que se pueden compartir.
- **Mapas:** se comparten por Steam Workshop en PC y copiando archivos en móvil; no hay servicio de mapas multiplataforma integrado.
- **Logros:** 96 en el juego (86 en móvil) frente a 54 en Steam.
- **Modelo de negocio:** gratis con anuncios más premium único en móvil; pago único en PC.
- **Ventanas de consulta:** estadísticas, World History, gráficos y Knowledge.
- **Cámara y tiempo:** seguimiento y posesión de unidades; control del tiempo con el reloj o atajos.
- **Mods:** solo comunitarios en PC (NML, BepInEx, carpeta de mods nativa).

### Cited Findings

#### Guardado y carga
- Se guarda con el botón del disquete en la pestaña principal. Hay 60 ranuras (0.22 tenía 30), agrupadas en cuatro encabezados de 15 llamados "planes": The Mortal Plane, The Eternal Plane, The High Plane y The Celestial Plane. — [Wiki – Map Creation](https://the-official-worldbox-wiki.fandom.com/wiki/Map_Creation)
- Autosaves:
  - se crean cada 5 minutos y al cargar otro mundo;
  - hay 30 ranuras en total, con un máximo de 5 por mundo;
  - se pueden desactivar y se desactivan solos si falta memoria.

  — [Wiki – Map Creation](https://the-official-worldbox-wiki.fandom.com/wiki/Map_Creation); [Steam 0.50.6](https://store.steampowered.com/news/app/1206560/view/523095184762733159)
- En 2025 el equipo explicó que en dispositivos con poca memoria los autosaves se desactivan para evitar crashes en mapas grandes. — [devtrackers.gg](https://devtrackers.gg/worldbox)
- Formatos de archivo:
  - map.wbox: JSON comprimido con zlib;
  - map.wbax: el autosave, sin comprimir;
  - map.meta y las imágenes de vista previa: opcionales;
  - map.json: formato antiguo, anterior a 0.7.0.

  — [Wiki – Map Creation](https://the-official-worldbox-wiki.fandom.com/wiki/Map_Creation)
- Rutas de los guardados:
  - Windows: %AppData%\..\LocalLow\mkarpenko\WorldBox\saves
  - macOS: ~/Library/Application Support/mkarpenko/WorldBox/saves
  - Linux: ~/.config/unity3d/mkarpenko/WorldBox/saves

  — [Wiki – Map Installation and Uploading](https://the-official-worldbox-wiki.fandom.com/wiki/Map_Installation_and_Uploading)
- Novedades de guardado en 2025:
  - 0.51.0: guardar recuerda el zoom y la posición de la cámara, y el menú de salida incluye botones de guardar y autoguardar;
  - 0.50.5: autosaves y más ranuras pasan a ser gratis en móvil.

  — [Steam 0.51.0](https://store.steampowered.com/news/app/1206560/view/523101526048114583); [Steam 0.50.5](https://store.steampowered.com/news/app/1206560/view/523093274068519300)
- La versión de Steam tiene Steam Cloud. Los parches 0.50.2 y 0.50.4 corrigieron la sincronización del progreso de desbloqueos entre PCs. — [Steam appdetails](https://store.steampowered.com/api/appdetails?appids=1206560); [Steam 0.50.2](https://store.steampowered.com/news/app/1206560/view/523087574772745036); [Steam 0.50.4](https://store.steampowered.com/news/app/1206560/view/592894082264597520)

#### Compartir mapas
- Steam Workshop existe desde 0.13.0 "Santa's Workshop" (dic-2021). En la pestaña principal hay un botón "Steam Workshop" para compartir mapas, solo en la versión de Steam. — [Changelog oficial](https://www.superworldbox.com/changelog); [Wiki – Powers](https://the-official-worldbox-wiki.fandom.com/wiki/Powers)
- Sin la versión de Steam no se puede subir a la Workshop. Los mapas .wbox circulan sobre todo por el Discord oficial y GameBanana, y se instalan copiándolos en una carpeta saveN. — [Wiki – Map Installation and Uploading](https://the-official-worldbox-wiki.fandom.com/wiki/Map_Installation_and_Uploading)
- Desde 0.51.0 en iOS se accede a la carpeta de WorldBox desde la app Archivos o por iTunes/Apple Devices, para exportar e importar mapas. En Android hacen falta gestores de archivos o métodos como Shizuku. — [Steam 0.51.0](https://store.steampowered.com/news/app/1206560/view/523101526048114583); [Wiki – Map Installation and Uploading](https://the-official-worldbox-wiki.fandom.com/wiki/Map_Installation_and_Uploading)
- La FAQ oficial remite a un tutorial de Reddit para compartir mapas. — [FAQ oficial](https://www.superworldbox.com/faq)
- No se encontró ningún servicio integrado tipo "WorldNet" para compartir mapas entre plataformas en las fuentes consultadas: changelog, FAQ y wiki.
- El botón "WorldBox Community" del juego enlaza con la comunidad. — [Wiki – Powers](https://the-official-worldbox-wiki.fandom.com/wiki/Powers)

#### Logros
- En el juego hay 96 logros (86 en móvil), en categorías como Creation, Worlds, Civilizations, Creatures, Destruction, Nature, Experiments, Collection, Exploration, Forbidden, Miscellaneous y Save Files.
- Muchos desbloquean recompensas: por ejemplo, colocar 10 000 criaturas da el rasgo "High Fecundity".
- Los logros de subir y bajar mapas de la Workshop solo existen en Steam.

  — [Wiki – Achievements](https://the-official-worldbox-wiki.fandom.com/wiki/Achievements)
- Steam lista 54 logros. Los logros de Steam se añadieron en 0.14.0 (may-2022). — [Steam appdetails](https://store.steampowered.com/api/appdetails?appids=1206560); [Changelog oficial](https://www.superworldbox.com/changelog)
- Cambios de 0.50.5 en logros: el popup de logro muestra lo que se desbloquea, el icono se vuelve dorado al completarlos todos y se revelan secretos ocultos tras logros. — [Steam 0.50.5](https://store.steampowered.com/news/app/1206560/view/523093274068519300)
- "Forbidden Knowledge" es un interruptor de las world laws que desbloquea todo en un mundo, pero bloquea los logros y desbloqueos mientras está activo. Para activarlo hay que sacrificar más de 314 elfos en lava, y en móvil exige premium. — [Wiki – World Laws](https://the-official-worldbox-wiki.fandom.com/wiki/World_Laws)
- Abrir el menú debug, desde Game Settings, da el logro "God Mode". — [Wiki – Debug Menu](https://the-official-worldbox-wiki.fandom.com/wiki/Debug_Menu)

#### Gratis frente a premium
- En iOS y Android el juego es gratis: la mayoría se puede jugar sin pagar y los poderes se desbloquean viendo anuncios. El premium es una compra única que desbloquea todos los poderes, cuesta 7,99 USD e incluye todos los updates futuros. — [FAQ oficial](https://www.superworldbox.com/faq)
- El premium no se transfiere entre Android e iOS. En PC, Mac y Linux el juego se paga en Steam (19,99 USD) y no hay sincronización de compras entre plataformas. — [FAQ oficial](https://www.superworldbox.com/faq); [Steam appdetails](https://store.steampowered.com/api/appdetails?appids=1206560)
- Cambios en la versión gratis de 0.50.5: autosaves gratis, más ranuras gratis y control del tiempo desbloqueable durante 12 horas. — [Steam 0.50.5](https://store.steampowered.com/news/app/1206560/view/523093274068519300)
- Otros cambios ligados al premium:
  - 0.50.6: ventana informativa al pulsar "restore purchases";
  - 0.51.2: arreglos de premium en Android.

  — [Steam 0.50.6](https://store.steampowered.com/news/app/1206560/view/523095184762733159); [Steam 0.51.2](https://store.steampowered.com/news/app/1206560/view/756163623174275454)
- Google Play indica que la app tiene anuncios y compras dentro de la app. — [Google Play](https://play.google.com/store/apps/details?id=com.mkarpenko.worldbox)

#### Ajustes y opciones gráficas
- Añadidos en 2025–2026:
  - 0.50.0: "New settings";
  - 0.50.2: "forbidden setting";
  - 0.50.6: 4 opciones de precarga de assets, interruptores de autosave y de gráficos, y porcentaje de traducción en la pestaña de idioma;
  - 0.51.0: en móvil, autorrotación, orientación boca abajo y tamaño de tooltip; nuevo arte de ajustes; modo de estandarte completo o mínimo.

  — [Changelog oficial](https://www.superworldbox.com/changelog#0500---april-1st-2025); [Steam 0.50.2](https://store.steampowered.com/news/app/1206560/view/523087574772745036); [Steam 0.50.6](https://store.steampowered.com/news/app/1206560/view/523095184762733159); [Steam 0.51.0](https://store.steampowered.com/news/app/1206560/view/523101526048114583)
- Opciones anteriores, como contexto:
  - intensidad de noche y de color de las eras (0.21.1);
  - bloqueo a 30 FPS (0.22.0; en 0.22.5 pasó a estar desactivado por defecto en móvil);
  - opacidad y brillo de fronteras (0.22.5).

  — [Changelog oficial](https://www.superworldbox.com/changelog)
- Al final del menú de ajustes hay un interruptor "Experimental Mode", necesario para cargar mods con NML. — [Wiki – Modding](https://the-official-worldbox-wiki.fandom.com/wiki/Modding)
- Al menú debug se entra desde Game Settings → Settings, o con la tecla ~ en PC. — [Wiki – Debug Menu](https://the-official-worldbox-wiki.fandom.com/wiki/Debug_Menu)

#### Estadísticas, historia, conocimiento
- La pestaña principal incluye: Hourglass, World Statistics, Eye of Insight (revela criaturas con rasgos no descubiertos), World History, Game Statistics, Game Settings, Achievements, WorldBox Community y Steam Workshop (solo en Steam). Hay además una ventana "Compare Statistics" para comparar metas. — [Wiki – Powers](https://the-official-worldbox-wiki.fandom.com/wiki/Powers)
- World Statistics muestra datos del mundo actual (población, muertes por tipo, casas, aldeas…). Game Statistics recoge totales de todas las partidas: tiempo jugado, meteoritos, criaturas creadas, etc. — [Wiki – World and Game Statistics](https://the-official-worldbox-wiki.fandom.com/wiki/World_and_Game_Statistics)
- World History registra eventos (reyes, favoritos, ciudades, reinos, guerras, clanes, desastres) con filtros. En 0.50.6 se añadieron botones de filtro. — [Wiki – World History](https://the-official-worldbox-wiki.fandom.com/wiki/World_History); [Steam 0.50.6](https://store.steampowered.com/news/app/1206560/view/523095184762733159)
- Graphs (0.50) está disponible para todos los meta-objetos: guerras, alianzas, reinos, ciudades, culturas, familias, clanes, subespecies…. Desde 0.50.5 admite escalas de hasta 100 000 años. — [Steam dic-2023](https://store.steampowered.com/news/app/1206560/view/3890611710917417278); [Steam 0.50.5](https://store.steampowered.com/news/app/1206560/view/523093274068519300)
- **Knowledge** es el archivo personal de todo lo desbloqueado en todos los mundos. Tiene 774 desbloqueables:

  | Categoría | Desbloqueables |
  |---|---|
  | Unidades | 113 |
  | Ítems | 95 |
  | Genes | 45 |
  | Rasgos | 116 |
  | Rasgos de subespecie | 204 |
  | Rasgos de cultura | 78 |
  | Rasgos de idioma | 26 |
  | Rasgos de clan | 29 |
  | Rasgos de religión | 40 |
  | Plots | 28 |

  Incluye además un "knowledge cube" interactivo (un teseracto). — [Wiki – Knowledge](https://the-official-worldbox-wiki.fandom.com/wiki/Knowledge)
- Desde 0.51.0 hay una ventana de patchlog con todas las actualizaciones; desde 0.51.2 muestra fechas. — [Steam 0.51.0](https://store.steampowered.com/news/app/1206560/view/523101526048114583); [Steam 0.51.2](https://store.steampowered.com/news/app/1206560/view/756163623174275454)

#### Cámara: seguimiento, espectador y posesión
- La tecla F activa el modo espectador sobre la unidad más cercana al cursor; en ese modo no se puede hacer zoom. El modo espectador existe desde 0.8.0 "Civilization Update" (20-abr-2021): si la unidad seguida muere, la cámara pasa a seguir a su asesino. — [Wiki – Hotkeys](https://the-official-worldbox-wiki.fandom.com/wiki/Hotkeys); [Changelog oficial](https://www.superworldbox.com/changelog)
- Posesión ("Unit possession", 0.50):
  - la tecla G posee la unidad más cercana, y con selección múltiple se pueden poseer varias a la vez;
  - controles: Espacio salta, Shift esquiva, Ctrl retrocede, F insulta, Q roba y T habla.

  — [Wiki – Hotkeys](https://the-official-worldbox-wiki.fandom.com/wiki/Hotkeys); [Changelog oficial](https://www.superworldbox.com/changelog#0500---april-1st-2025)
- Mejoras de cámara y selección en 0.51.0:
  - inercia de cámara;
  - historial de selección con volver (Escape o botón);
  - atajos para recordar selecciones;
  - clic derecho para volver atrás en ventanas (PC);
  - las teclas X, Z y C recorren los tipos y estados de zona de meta.

  — [Steam 0.51.0](https://store.steampowered.com/news/app/1206560/view/523101526048114583); [Wiki – Hotkeys](https://the-official-worldbox-wiki.fandom.com/wiki/Hotkeys)
- Lo siguiente anunciado es Meta Control, con fog of war (ver pregunta 3). — [Steam dev update](https://store.steampowered.com/news/app/1206560/view/669491979075191189)

#### Control del tiempo
- El poder Hourglass cambia el flujo del tiempo; con el reloj seleccionado, Enter recorre sus velocidades. Ctrl o Meta más la rueda acelera o frena, y Espacio pausa. — [Wiki – Powers](https://the-official-worldbox-wiki.fandom.com/wiki/Powers); [Wiki – Hotkeys](https://the-official-worldbox-wiki.fandom.com/wiki/Hotkeys)
- Desde 0.21.0 un mes de juego dura 7 segundos a velocidad x1 (antes 3). — [Changelog oficial](https://www.superworldbox.com/changelog)
- El Trello marca como hecho un ajuste de cámara lenta al 50 %. — [Trello](https://trello.com/b/IyzuF6Na/super-worldbox)
- En la versión gratis de móvil el control del tiempo se desbloquea durante 12 horas (0.50.5). — [Steam 0.50.5](https://store.steampowered.com/news/app/1206560/view/523093274068519300)

#### Modding
- Los mods no son oficiales: los hace la comunidad. La FAQ enlaza a la guía de la wiki y a GameBanana, y aclara que en móvil no hay soporte oficial. — [FAQ oficial](https://www.superworldbox.com/faq)
- Los mods funcionan en Windows, macOS y Linux, no en móvil. Hay tres tipos según el cargador:
  - **NML (NeoModLoader):** el más usado; sustituye a NCMS y carga también mods de NCMS. Requiere activar "Experimental Mode" y copiar NeoModLoader.dll en StreamingAssets/mods.
  - **BepInEx:** cargador genérico para juegos de Unity.
  - **Mods "nativos":** se colocan directamente en la carpeta de mods del juego.

  Se descargan del Discord oficial, de GameBanana o de Steam Workshop; la Workshop no se recomienda por tener mods desactualizados. — [Wiki – Modding](https://the-official-worldbox-wiki.fandom.com/wiki/Modding)
- Las versiones de NML siguen a las del juego:
  - 1.1.0-BETA1 (1-abr-2025) para la beta 0.50;
  - 1.1.0 (12-jun-2025) para 0.50.5;
  - 1.1.3 (1-jul-2025) para 0.50.6;
  - 1.2.0 (11-sep-2025) para 0.51.0;
  - 1.2.1 "Mod Hub" (19-oct-2026).

  El repositorio seguía activo el 12-dic-2026. — [NML releases (GitHub)](https://github.com/WorldBoxOpenMods/ModLoader/releases)
- Apoyo oficial a los mods:
  - para la beta 0.50 se pidió desinstalar los mods;
  - 0.50.5 añadió datos de guardado personalizados a las estadísticas del mapa;
  - "Modding support" está en la lista To Do del Trello.

  — [Steam beta 0.50](https://steamcommunity.com/games/1206560/announcements/detail/523086940514289535); [Steam 0.50.5](https://store.steampowered.com/news/app/1206560/view/523093274068519300); [Trello](https://trello.com/b/IyzuF6Na/super-worldbox)

#### Multijugador
- No hay multijugador. La FAQ dice que el juego se diseñó para un jugador y que no hay planes de añadirlo; Steam solo lista la categoría "Single-player". — [FAQ oficial](https://www.superworldbox.com/faq); [Steam appdetails](https://store.steampowered.com/api/appdetails?appids=1206560)

#### Plataformas, precio, motor e idiomas
- Plataformas actuales y precio:
  - Android (Google Play) e iOS/iPadOS (App Store; requiere iOS 15+): gratis con premium opcional;
  - Windows, macOS y Linux por Steam: 19,99 USD.

  Steam lista estas categorías: Single-player, Steam Workshop, Steam Cloud, Includes level editor y Family Sharing. — [Steam appdetails](https://store.steampowered.com/api/appdetails?appids=1206560); [App Store](https://apps.apple.com/us/app/worldbox-god-sandbox/id1450941371); [FAQ oficial](https://www.superworldbox.com/faq)
- Fechas de salida, como contexto:
  - Google Play: 2018;
  - App Store: 2019 (iOS el 13-feb-2019 según Wikipedia);
  - PC por superworldbox.com/Humble: 2019;
  - Steam: Early Access desde el 2-dic-2021.

  — [Wiki – Version History](https://the-official-worldbox-wiki.fandom.com/wiki/Version_History); [Wikipedia](https://en.wikipedia.org/wiki/WorldBox); [Steam appdetails](https://store.steampowered.com/api/appdetails?appids=1206560)
- Está hecho en C# con Unity. Los requisitos mínimos que publica la FAQ son 2 GHz, 2 GB de RAM y 200 MB de disco. — [FAQ oficial](https://www.superworldbox.com/faq)
- Steam declara 27 idiomas: inglés, francés, italiano, alemán, español (España), japonés, coreano, portugués (Portugal y Brasil), ruso, chino simplificado y tradicional, turco, danés, neerlandés, polaco, sueco, tailandés, ucraniano, árabe, checo, finés, griego, húngaro, noruego, rumano y vietnamita. — [Steam appdetails](https://store.steampowered.com/api/appdetails?appids=1206560)
- La wiki (editada el 8-dic-2026) recoge 37 idiomas además del inglés, traducidos por voluntarios y con porcentajes de avance. Incluye idiomas que Steam no declara: bielorruso, croata, georgiano, hebreo, hindi, indonesio, persa, eslovaco, tagalo, lituano y luxemburgués. También hay idiomas de broma o de depuración ("Boat", "KEYS"), y la interfaz se pone de derecha a izquierda en persa, árabe y hebreo. — [Wiki – Game Languages](https://the-official-worldbox-wiki.fandom.com/wiki/Game_Languages)
- Disponibilidad regional, sin confirmar: un miembro del equipo dijo en un 24 de agosto (probablemente de 2025; la página no muestra el año) que el juego se retiró de las tiendas móviles de Vietnam por una nueva ley de licencias, sin saber si volverá. — [devtrackers.gg](https://devtrackers.gg/worldbox)
- Comunidad: el Discord oficial llegó a 600 000 miembros en 2025. Steam acumula 52 625 reseñas y la App Store de EE. UU. tiene una media de 4,74 sobre 78 225 valoraciones. — [Wiki – Version History](https://the-official-worldbox-wiki.fandom.com/wiki/Version_History); [Steam appdetails](https://store.steampowered.com/api/appdetails?appids=1206560); [iTunes Search API](https://itunes.apple.com/search?term=worldbox+god+simulator&entity=software&country=us&limit=5)

### Inferences
- La diferencia entre 54 logros en Steam y 96 en el juego indica que los logros añadidos con Monolith/ArmyBox no se han llevado a Steam: siguen siendo internos del juego.
- Los porcentajes de traducción de la wiki coinciden con los de 0.51.3, que solo salió en móvil. En PC (0.51.2) varios idiomas, español incluido, podrían estar por debajo de lo que indica la wiki (sin confirmar).
- Desde 0.50.5 el modelo gratuito de móvil es menos restrictivo (autosaves, ranuras y tiempo), pero Forbidden Knowledge y el desbloqueo permanente de poderes siguen ligados al premium.

### Gaps
- No se encontró la lista exacta de multiplicadores de velocidad del Hourglass (x1, x2…, cámara lenta) en fuentes oficiales.
- No se sabe cuántas ranuras de guardado tiene la versión gratuita de móvil frente a la premium después de 0.50.5, ni qué poderes concretos siguen bloqueados sin premium.
- No hay en las fuentes consultadas una lista oficial completa de las opciones del menú de ajustes; la wiki no tiene una página de "Settings".
- La retirada de Vietnam solo consta en un comentario de devtrackers sin año visible.
