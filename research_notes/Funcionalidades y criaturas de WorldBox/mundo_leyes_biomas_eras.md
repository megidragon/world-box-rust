# WorldBox: sistemas del mundo (World Laws, generación de mapas, biomas y terreno, World Ages, desastres y dinámica ambiental), estado a diciembre de 2026

> Cómo leer estas notas. La fuente oficial principal es el [Changelog oficial superworldbox.com](https://www.superworldbox.com/changelog), que es la referencia autoritativa según el usuario, junto con los posts de Steam obtenidos de la [API pública de noticias de Steam](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=1206560&count=100&maxlength=0&format=json). Para listas completas, valores por defecto y parámetros que el changelog no detalla se usó el código C# del juego 0.51.x descompilado y publicado en GitHub ([hesitatesaaa/WorldBoxGameDecompiled](https://github.com/hesitatesaaa/WorldBoxGameDecompiled), importado el 2026-09-08). **Es una fuente no oficial.** Su contenido coincide con el changelog 0.51.x; por ejemplo, ya no tiene la ley Grin Reaper, que se eliminó en 0.51.0. El código da los IDs internos, y los nombres en inglés salen de los archivos de localización. Los nombres en inglés que no se pudieron confirmar se marcan como tales. La wiki oficial de Fandom (`the-official-worldbox-wiki.fandom.com`) bloqueó el acceso automatizado (HTTP 402/403), así que lo que se cita de ella viene de extractos de buscador y tiene menos fiabilidad. **No se encontró ninguna fuente con los nombres oficiales de la localización española.** Todos los nombres ES quedan "sin confirmar"; el detalle está en las secciones Gaps.

## 1. World Laws: lista completa por grupo, efecto y estado por defecto

### Takeaway
En la versión vigente (0.51.x) hay **49 World Laws** (IDs `world_law_*`). Se reparten en **14 grupos** en este orden: Harmony, Diplomacy, Civilizations, Units, Mobs, Spawn, Nature, Trees, Plants, Fungi, Biomes, Weather, Disasters y Other. A eso se suma una ley oculta, Cursed World, que no tiene grupo, es premium y no se puede desactivar. Por defecto **26 están activas y 23 inactivas**. La gran ampliación llegó con 0.50 (abril de 2025): se añadieron las leyes de flora (árboles, plantas y hongos), Gaia's Covenant, Clouds of Life, Terramorphing, Evolution Events y Rites, y el grupo Spawn en 0.50.4. En 0.51.0 se eliminó Grin Reaper y se renombró la ley de diplomacia.

### Cited Findings

#### Versión vigente a diciembre de 2026 (contexto para todo el documento)
- Versiones actuales por plataforma: Android e iOS **0.51.4** ("SteadyBox", 25-may-2026, solo correcciones de estabilidad); PC, Mac y Linux en Steam **0.51.2** ("ArmyBoxing", 12-sep-2025). La 0.51.3 ("StableBox", 15-may-2026) fue una actualización de seguridad y de traducciones; entre otras cosas, el español pasó del 92 % al 100 % — [Changelog oficial](https://www.superworldbox.com/changelog)
- La última gran actualización de contenido es **0.51.0 "ArmyBox"** (11-sep-2025). La anterior fue **0.50.0 "Monolith Awakens"** (1-abr-2025, beta abierta en Steam), con más de 2 años de desarrollo. Incluyó entre otras cosas "Ages upgrade", "New biomes" y "Walls" — [Changelog oficial](https://www.superworldbox.com/changelog)
- El post más reciente en Steam es "Dev Update: Meta Control and ChessBox" (7-jun-2026). Dice que la siguiente actualización está "about 85% done" y anuncia Meta Control, un **ChessBox Mode como World Law** (limita poderes divinos en modo control), niebla de guerra que también afecta a la diplomacia (los reinos deben conocerse antes de guerrear), un rework de granjas y cadáveres que se pudren. No hay notas de lanzamiento posteriores: el changelog termina en 0.51.4 — [Steam News, Dev Update 2026-06-07](https://store.steampowered.com/news/app/1206560/view/669491979075191189); [API de noticias de Steam](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=1206560&count=100&maxlength=0&format=json)

#### Estructura y metadatos
- Grupos y orden de definición: `harmony`, `diplomacy`, `civilizations`, `units`, `mobs`, `spawn`, `nature`, `trees`, `plants`, `fungi`, `biomes`, `weather`, `disasters`, `other`. Los títulos se localizan con las claves `world_laws_tab_*` — [WorldLawGroupLibrary.cs (código 0.51)](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/WorldLawGroupLibrary.cs)
- Nombres en inglés de grupos confirmados en un locale antiguo (≈0.21–0.22): "Civilizations", "Units", "Mobs", "Nature". Ese locale tenía también una pestaña "World" que ya no existe — [en.json antiguo copiado en el mod UnitsLogger](https://github.com/Jean-Antoine-de-Anglerais/UnitsLogger/blob/HEAD/UnitsLogger_BepInEx/Resources/en.json)
- Cada ley tiene `default_state`, `can_turn_off` y `requires_premium`. La ventana muestra un contador "activas/total" por grupo — [WorldLawLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/WorldLawLibrary.cs); [WorldLawCategory.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/WorldLawCategory.cs)
- Desde 0.50.5 las World Laws se pueden reordenar, y se añadió arte nuevo para ellas y para los iconos de las leyes nuevas — [Changelog oficial](https://www.superworldbox.com/changelog)
- Hay otra lista independiente de los 49 IDs, con los mismos valores por defecto, en herramientas de terceros que editan partidas: [HerzMapper default.txt](https://github.com/IgnizGitHub/HerzMapper/blob/HEAD/assets/worldlaws/default.txt) (45 IDs a 6-abr-2025, antes de las 4 leyes de 0.50.4) y [worldbox-suite edit.ts](https://github.com/Naftaliro/worldbox-suite/blob/HEAD/app/shared/wbox/edit.ts) (49 IDs)

#### Lista completa (ID interno; nombre EN; estado por defecto; efecto; versión)
El estado por defecto y el grupo salen de [WorldLawLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/WorldLawLibrary.cs) salvo que se indique otra fuente. Para todas las leyes, el nombre oficial en español está **sin confirmar**.

**Harmony**
- `world_law_civ_limit_population_100`: "100 people" (locale antiguo). **OFF**. Limita cada asentamiento a 100 habitantes; la ciudad deja de crecer al llegar a 100. Añadida en 0.14.0 — [City.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/City.cs); [en.json antiguo](https://github.com/Jean-Antoine-de-Anglerais/UnitsLogger/blob/HEAD/UnitsLogger_BepInEx/Resources/en.json); [Changelog](https://www.superworldbox.com/changelog)
- `world_law_gaias_covenant`: **"Gaia's Covenant"**. **OFF**. Las explosiones, el fuego y los desastres no dañan el mundo:
  - el fuego no se propaga;
  - la grey goo no se mueve (0.50.4);
  - los terremotos, tornados y la bomba de antimateria no dañan casillas (correcciones de 0.50.1 y 0.51.0);
  - el hechizo de unidades que siembra hierba no funciona (0.50.5);
  - impide que la lava golpeada por la lluvia se enfríe (corregido en 0.51.0). La wiki añade que solo con la ley desactivada los ritos religiosos transforman biomas.

  Fuentes: [Changelog](https://www.superworldbox.com/changelog); [WorldBehaviourActionFire.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/WorldBehaviourActionFire.cs); [Wiki World Laws (extracto de buscador)](https://the-official-worldbox-wiki.fandom.com/wiki/World_Laws)

**Diplomacy**
- `world_law_diplomacy`: antes "Diplomacy - Random Events" ("Kingdoms can declare wars and treaties"). **Se renombró en 0.51.0 y el nombre nuevo no está confirmado.** **ON**. Activa los eventos diplomáticos aleatorios de guerra y tratados. Historia:
  - 0.4.129: era "Forever peace";
  - 0.5.148: pasó a ser diplomacia;
  - 0.5.157: solo controla los eventos diplomáticos ALEATORIOS.

  Fuentes: [Changelog](https://www.superworldbox.com/changelog); [en.json antiguo](https://github.com/Jean-Antoine-de-Anglerais/UnitsLogger/blob/HEAD/UnitsLogger_BepInEx/Resources/en.json)
- `world_law_rites`: nombre EN sin confirmar. **ON**. Activa y desactiva los ritos mágicos (plots/rites). Añadida en 0.50.1 ("new world law to toggle magic rites") — [Changelog](https://www.superworldbox.com/changelog); [BehTryNewPlot.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/BehTryNewPlot.cs)
- `world_law_rebellions`: "Rebellions". **ON**. Las ciudades con baja lealtad pueden rebelarse; el locale antiguo dice "Only works if diplomacy is enabled". Añadida en 0.5.155 — [en.json antiguo](https://github.com/Jean-Antoine-de-Anglerais/UnitsLogger/blob/HEAD/UnitsLogger_BepInEx/Resources/en.json); [Changelog](https://www.superworldbox.com/changelog)
- `world_law_border_stealing`: "Stealing Borders" (locale antiguo). **ON**. Permite robar fronteras entre reinos en guerra. Añadida en 0.9.0; 0.51.0 corrigió que se siguiera robando con la ley desactivada — [Changelog](https://www.superworldbox.com/changelog); [en.json antiguo](https://github.com/Jean-Antoine-de-Anglerais/UnitsLogger/blob/HEAD/UnitsLogger_BepInEx/Resources/en.json)

**Civilizations**
- `world_law_glitched_noosphere`: **"Glitched Noosphere"**. **OFF**. Los clanes, culturas, idiomas y religiones nuevos reciben más rasgos aleatorios: el código usa randomInt(3,6) en lugar de (1,3), que equivale a 3–5 en vez de 1–2 si el máximo es exclusivo. La wiki dice "3–6 en vez de 1–3". Añadida en 0.50.4 — [MetaHelper.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/MetaHelper.cs); [Changelog](https://www.superworldbox.com/changelog); [Wiki (extracto)](https://the-official-worldbox-wiki.fandom.com/wiki/World_Laws)
- `world_law_terramorphing`: **"Terramorphing"**. **ON**. Los edificios de ciertas especies extienden su bioma natural: cada 8–16 s, en un radio de 2 casillas. La wiki indica que se añadió en 0.50.0 — [BuildingSpreadBiome.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/BuildingSpreadBiome.cs); [Wiki (extracto)](https://the-official-worldbox-wiki.fandom.com/wiki/World_Laws)
- `world_law_kingdom_expansion`: "Kingdom Expansion". **ON**. Los reinos envían colonos a fundar aldeas nuevas — [en.json antiguo](https://github.com/Jean-Antoine-de-Anglerais/UnitsLogger/blob/HEAD/UnitsLogger_BepInEx/Resources/en.json)
- `world_law_angry_civilians`: "Angry Villagers" en el locale antiguo; en 0.9.0 se llamaba "angry civilians". **OFF**. Los civiles también participan en guerras entre miembros de su misma raza. Añadida en 0.9.0 — [Changelog](https://www.superworldbox.com/changelog); [en.json antiguo](https://github.com/Jean-Antoine-de-Anglerais/UnitsLogger/blob/HEAD/UnitsLogger_BepInEx/Resources/en.json)
- `world_law_civ_babies`: "Civ Babies". **ON**. Nacen bebés en las aldeas. Introducida en 0.14.0; 0.50.5 la arregló porque no funcionaba. Su icono interno es `icon_lastofus` — [Changelog](https://www.superworldbox.com/changelog); [WorldLawLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/WorldLawLibrary.cs)
- `world_law_civ_migrants`: nombre EN sin confirmar; el changelog 0.50.2 la llama "new handsome world law". **ON**. Cada 80 s, ciudades al azar que tengan hoguera, ≤100 habitantes y ≥10 de comida reciben 1–3 "handsome migrants" de su subespecie principal, con los rasgos *attractive* y *soft_skin*, salvo que se haya llegado al límite de población de la subespecie — [WorldBehaviourActions.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/WorldBehaviourActions.cs); [Changelog](https://www.superworldbox.com/changelog)
- `world_law_civ_army`: "Armies". **ON**. Las civilizaciones tienen ejércitos y forman guerreros. Añadida en 0.14.0 — [en.json antiguo](https://github.com/Jean-Antoine-de-Anglerais/UnitsLogger/blob/HEAD/UnitsLogger_BepInEx/Resources/en.json); [Changelog](https://www.superworldbox.com/changelog)

**Units**
- `world_law_gene_spaghetti`: **"Gene Spaghetti"**. **OFF**. Al generar el genoma de una subespecie nueva, cada gen tiene un 77,7 % de probabilidad de cambiarse por un gen aleatorio. Añadida en 0.50.4 — [Nucleus.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/Nucleus.cs); [Changelog](https://www.superworldbox.com/changelog)
- `world_law_mutant_box`: **"Mutant Box"**. **OFF**. Cada subespecie nueva recibe 1–3 rasgos de subespecie aleatorios y cada nacimiento recibe 1–3 rasgos de un pool de mutación. Añadida en 0.50.4; desde 0.50.6 filtra algunos rasgos de unidad; desde 0.51.0 ya no aparece "chosen one" — [SubspeciesActorBirthTraits.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/SubspeciesActorBirthTraits.cs); [Subspecies.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/Subspecies.cs); [Changelog](https://www.superworldbox.com/changelog)
- `world_law_hunger`: "Hunger". **ON**. Todos necesitan comida para vivir. Desde 0.22.0, desactivarla también quita el límite de ejército por comida — [en.json antiguo](https://github.com/Jean-Antoine-de-Anglerais/UnitsLogger/blob/HEAD/UnitsLogger_BepInEx/Resources/en.json); [Changelog](https://www.superworldbox.com/changelog)
- `world_law_old_age`: "Old age". **ON**. Las criaturas pueden morir de vejez. Añadida en 0.4.141 — [Changelog](https://www.superworldbox.com/changelog)

**Mobs**
- `world_law_peaceful_monsters`: "Peaceful monsters". **OFF**. Los animales y otras criaturas no atacan a nadie — [en.json antiguo](https://github.com/Jean-Antoine-de-Anglerais/UnitsLogger/blob/HEAD/UnitsLogger_BepInEx/Resources/en.json)
- `world_law_animals_babies`: "Animal Babies". **ON**. Nacen crías de animales. Añadida en 0.14.0; 0.50.5 la arregló porque no funcionaba — [Changelog](https://www.superworldbox.com/changelog)
- `world_law_forever_tumor_creep`: "Forever Creep". **OFF**. Las casillas de creep (tumor, biomass, super pumpkin, cybercore) permanecen aunque muera su estructura base. Con la ley desactivada, el creep desconectado de un núcleo vivo se degrada. Añadida en 0.14.0 — [WorldBehaviourActionCreepDecay.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/WorldBehaviourActionCreepDecay.cs); [Changelog](https://www.superworldbox.com/changelog)

**Spawn** (categoría añadida en 0.50.4)
- `world_law_drop_of_thoughts`: **"Drop of Thoughts"**. **OFF**. Cuando una gota de vida de una nube (Clouds of Life) genera una criatura, hay un 50 % de probabilidad de que sea una especie **sapiente** del bioma (si está disponible) en vez de un animal. Añadida en 0.50.4 — [DropsLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/DropsLibrary.cs); [Changelog](https://www.superworldbox.com/changelog)
- `world_law_animals_spawn`: "Animal Spawn". **ON**. Aparecen animales al azar según el bioma: cada ~24,5–54,5 s, 2–4 ejemplares de la fauna del bioma si no se supera el máximo. Además, cada ~30–33 s salen 2–4 ratas de edificios en ruinas. Añadida en 0.5.155 — [WorldBehaviourActions.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/WorldBehaviourActions.cs); [WorldBehaviourLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/WorldBehaviourLibrary.cs); [Changelog](https://www.superworldbox.com/changelog)
- `world_law_clouds`: **"Clouds of Life"**. **ON**. Aparecen nubes normales que dejan caer "life seeds", que generan flora y fauna del bioma. Desde 0.51.0 también impide las nubes que producen los rasgos Gaia's Blood y Gaia's Roots — [CloudLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/CloudLibrary.cs); [WorldBehaviourClouds.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/WorldBehaviourClouds.cs); [Changelog](https://www.superworldbox.com/changelog)

**Nature**
- `world_law_vegetation_random_seeds`: "Random Seeds". **ON**. Aparecen árboles y plantas al azar en los biomas: cada 10–20 s, en 5 regiones. No ocurre en eras sin crecimiento de vegetación (Age of Sun). En 0.14.0 se renombró desde "auto spawn trees" — [WorldBehaviourActions.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/WorldBehaviourActions.cs); [Changelog](https://www.superworldbox.com/changelog)
- `world_law_roots_without_borders`: **"Roots Without Borders"**. **OFF**. Plantas y árboles pueden propagarse a cualquier bioma. La wiki la data en 0.50.0 — [Wiki (extracto)](https://the-official-worldbox-wiki.fandom.com/wiki/World_Laws); [BuildingManager.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/BuildingManager.cs)
- `world_law_grow_minerals`: "Minerals" en el locale antiguo ("Minerals will spawn in biomes randomly from the underground"). **ON**. Aparecen depósitos minerales según el bioma. Añadida en 0.14.0 — [en.json antiguo](https://github.com/Jean-Antoine-de-Anglerais/UnitsLogger/blob/HEAD/UnitsLogger_BepInEx/Resources/en.json); [Changelog](https://www.superworldbox.com/changelog)
- `world_law_erosion`: "Erosion". **ON**. Las casillas junto al agua pueden convertirse en arena. Añadida en 0.9.0 — [Changelog](https://www.superworldbox.com/changelog); [WorldBehaviourActionErosion.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/WorldBehaviourActionErosion.cs)
- `world_law_spread_density_high`: **"High Flora Density"**. **OFF**. Mundo densamente poblado de árboles, plantas y hongos; la wiki habla de ~50 % más vegetación — [Wiki (extracto)](https://the-official-worldbox-wiki.fandom.com/wiki/World_Laws); [TileZone.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/TileZone.cs)

**Trees**
- `world_law_spread_trees`: nombre EN sin confirmar. **ON**. Los árboles se propagan (intervalo de 50 s) — [WorldLawLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/WorldLawLibrary.cs)
- `world_law_spread_fast_trees`: nombre EN sin confirmar. **OFF**. Propagación rápida de árboles: el intervalo baja a 10 s — [WorldLawLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/WorldLawLibrary.cs)
- `world_law_entanglewood`: **"Entanglewood"**. **ON**. Ralentiza a las unidades cerca de los árboles; 0.51.0 bajó el efecto del 50 % al 20 % — [Changelog](https://www.superworldbox.com/changelog); [Actor.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/Actor.cs)
- `world_law_bark_bites_back`: **"Bark Bites Back"**. **OFF**. Al talar un árbol hay un 20 % de probabilidad de que cobre vida y ataque. Los árboles corrompidos pueden hacerlo aunque la ley esté desactivada — [Building.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/Building.cs); [Wiki (extracto)](https://the-official-worldbox-wiki.fandom.com/wiki/World_Laws)

**Plants**
- `world_law_spread_plants`: nombre EN sin confirmar; el changelog 0.51.0 la menciona como "grow plants world law". **ON**. Las plantas se propagan (intervalo de 40 s) — [Changelog](https://www.superworldbox.com/changelog); [WorldLawLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/WorldLawLibrary.cs)
- `world_law_spread_fast_plants`: nombre EN sin confirmar. **OFF**. Intervalo de 10 s — [WorldLawLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/WorldLawLibrary.cs)
- `world_law_plants_tickles`: nombre EN sin confirmar; NamuWiki lo cita como "Plant tickling". **OFF**. Al pasar junto a plantas hay un 30 % de probabilidad de que la unidad se lleve un susto (estado *surprised*) — [Actor.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/Actor.cs)
- `world_law_root_pranks`: **"Root Pranks"**. **OFF**. 20 % de probabilidad de que la unidad quede aturdida, porque las raíces la hacen tropezar — [Actor.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/Actor.cs); [Wiki (extracto)](https://the-official-worldbox-wiki.fandom.com/wiki/World_Laws)
- `world_law_nectar_nap`: **"Nectar Nap"**. **OFF**. Cerca de flores hay un 10 % de probabilidad de dormirse 10 s — [Actor.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/Actor.cs); [Wiki (extracto)](https://the-official-worldbox-wiki.fandom.com/wiki/World_Laws)

**Fungi**
- `world_law_spread_fungi`: **"Fungi Growth"** según la wiki. **ON**. Los hongos se propagan (intervalo de 30 s) — [Wiki (extracto)](https://the-official-worldbox-wiki.fandom.com/wiki/World_Laws); [WorldLawLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/WorldLawLibrary.cs)
- `world_law_spread_fast_fungi`: nombre EN sin confirmar. **OFF**. Intervalo de 10 s — [WorldLawLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/WorldLawLibrary.cs)
- `world_law_exploding_mushrooms`: **"Exploding Mushrooms"**. **OFF**. Los hongos explotan como una granada pequeña cuando una unidad se acerca. Está ligada al logro "Minefield": 1000 años con la ley activa — [Wiki (extracto)](https://the-official-worldbox-wiki.fandom.com/wiki/World_Laws); [Changelog](https://www.superworldbox.com/changelog)

**Biomes**
- `world_law_grow_grass`: "Grow Grass". **ON**. Los biomas crecen solos sobre tierra desnuda. No funciona durante las eras invernales (Ice y Despair) — [WorldBehaviourActionBiomes.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/WorldBehaviourActionBiomes.cs); [en.json antiguo](https://github.com/Jean-Antoine-de-Anglerais/UnitsLogger/blob/HEAD/UnitsLogger_BepInEx/Resources/en.json)
- `world_law_biome_overgrowth`: "Biomes Overgrowth". **ON**. Los biomas intentan invadirse entre sí. Añadida en 0.12.02 — [Changelog](https://www.superworldbox.com/changelog); [en.json antiguo](https://github.com/Jean-Antoine-de-Anglerais/UnitsLogger/blob/HEAD/UnitsLogger_BepInEx/Resources/en.json)

**Weather**
- `world_law_forever_lava`: **"Eternal Lava"**; en 0.9.0 se llamaba "forever lava". **OFF**. La lava no se enfría ni se convierte en roca, y además deja de fluir — [WorldBehaviourActionLava.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/WorldBehaviourActionLava.cs); [Changelog](https://www.superworldbox.com/changelog)
- `world_law_forever_cold`: nombre EN sin confirmar; un mod la llama "Forever Cold". **OFF**. Lo congelado nunca se descongela, en ninguna era — [WorldBehaviourTilesTemperatureUnFreeze.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/WorldBehaviourTilesTemperatureUnFreeze.cs); [Living World Mod (GameBanana)](https://gamebanana.com/mods/728834)

**Disasters**
- `world_law_disasters_nature`: "Natural Disasters". **ON**; los desastres vienen activados por defecto en mapas nuevos desde 0.14.0. Controla los desastres de tipo Nature (tornado, heatwave, meteorito y terremoto) y las nubes consideradas desastre (lightning, snow, ash, rage y magic) — [DisasterLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/DisasterLibrary.cs); [WorldBehaviourClouds.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/WorldBehaviourClouds.cs); [Changelog](https://www.superworldbox.com/changelog)
- `world_law_disasters_other`: "Other Disasters" ("Invasions and other fun stuff…"). **ON**. Controla los desastres de tipo Other (invasiones y monstruos) y los eventos especiales de era: demonios en Chaos, Cold Ones en Despair y fire elementals en Sun — [DisasterLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/DisasterLibrary.cs); [Actor.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/Actor.cs); [en.json antiguo](https://github.com/Jean-Antoine-de-Anglerais/UnitsLogger/blob/HEAD/UnitsLogger_BepInEx/Resources/en.json)
- `world_law_rat_plague`: **"Rat King"**; se renombró con ese nombre en 0.50.4. **OFF**. Hace contagiosas a las ratas: con más de 20 unidades contagiosas cerca hay probabilidad de iniciar una plaga. En 0.50.1 el requisito pasó de 10 a 20 ratas y la plaga de ratas dejó de iniciarse con los desastres naturales desactivados — [ActionLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/ActionLibrary.cs); [Changelog](https://www.superworldbox.com/changelog)

**Other**
- `world_law_evolution_events`: **"Evolution Events"**. **ON**. Los Monolitos evolucionan o mutan a criaturas cercanas, hasta 3 por acción. La wiki dice que actúan en el "mes del Monolito" (abril), en un radio de ~10 casillas, y que la evolución por Rite of Ascension sigue funcionando — [BuildingMonolith.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/BuildingMonolith.cs); [Wiki Monolith and Evolution (extracto)](https://the-official-worldbox-wiki.fandom.com/wiki/Monolith_and_Evolution)

**Sin grupo (oculta)**
- `world_law_cursed_world`: nombre EN de la ley sin confirmar; está asociada al logro "Cursed World". **OFF**. `requires_premium=true` y `can_turn_off=false`: una vez activada no se puede desactivar, y activa el estado "CursedSacrifice". Según 0.50.6, si ya se tiene el logro, una "void entity" espera al jugador — [WorldLawLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/WorldLawLibrary.cs); [Changelog](https://www.superworldbox.com/changelog)

#### Leyes eliminadas, renombradas o anunciadas
- **Eliminada**: "Grin Reaper" se añadió en 0.50.4 y se eliminó en 0.51.0; su mecánica pasó a rasgos del grupo "Fate" — [Changelog](https://www.superworldbox.com/changelog)
- **Renombradas**: la ley de diplomacia (0.51.0, nombre nuevo no publicado); la ley de plaga de ratas pasó a "Rat King" (0.50.4); "auto spawn trees" pasó a "Random Seeds" (0.14.0); "Forever peace" pasó a diplomacia (0.5.148) — [Changelog](https://www.superworldbox.com/changelog)
- **Antiguas que ya no están en el código 0.51**: "Seeds" (`world_law_vegetation_seeds`, 0.14.0, "Trees and plants will spread seeds…") y "Last of Us" (clave en el locale antiguo). La de 0.9.0 "random disasters" se convirtió después en las dos leyes Natural y Other — [en.json antiguo](https://github.com/Jean-Antoine-de-Anglerais/UnitsLogger/blob/HEAD/UnitsLogger_BepInEx/Resources/en.json); [WorldLawLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/WorldLawLibrary.cs); [Changelog](https://www.superworldbox.com/changelog)
- **Anunciada y no publicada a dic-2026**: "ChessBox Mode" como World Law — [Steam Dev Update 2026-06-07](https://store.steampowered.com/news/app/1206560/view/669491979075191189)

### Inferences
- El "new bad news world law" de 0.50.2 es probablemente la misma ley de plaga de ratas que en 0.50.4 se renombró "Rat King". El ID es `world_law_rat_plague` y el icono `iconRatKing`; en 0.50.1 la plaga de ratas todavía dependía de los desastres naturales. Es una inferencia, no está confirmado.
- El "new handsome world law" de 0.50.2 corresponde a `world_law_civ_migrants` (Handsome Migrants).
- Las leyes de flora de 0.50 (Trees, Plants, Fungi, Entanglewood, etc.) sustituyen a la antigua ley única "Seeds".
- Como 0.51.3 y 0.51.4 solo traen correcciones, seguridad y traducciones, la lista de 49 leyes del código 0.51.x debería ser idéntica en Steam (0.51.2) y en móvil (0.51.4).

### Gaps
- No se pudieron confirmar los títulos en inglés vigentes de: `world_law_rites`, `world_law_civ_migrants`, `world_law_spread_trees`, `world_law_spread_fast_*`, `world_law_spread_plants`, `world_law_plants_tickles`, `world_law_forever_cold` y `world_law_cursed_world`. Tampoco el nuevo nombre de la ley de diplomacia (0.51.0) ni los títulos actuales de los grupos Harmony, Diplomacy, Spawn, Trees, Plants, Fungi, Biomes, Weather, Disasters y Other. El motivo: el archivo de localización 0.50+ no aparece en GitHub y la wiki Fandom bloquea el acceso automatizado.
- **Nombres en español**: no se encontró ninguna fuente pública de la localización española (100 % solo en móvil desde 0.51.3). Todos los nombres ES quedan sin confirmar.
- Algunos nombres EN vienen de un locale ≈0.21–0.22 ("Stealing Borders", "Angry Villagers", "Armies", "100 people", "Minerals", "Forever Creep", "Civ Babies"). Pueden haber cambiado en 0.50.

## 2. Generación de mapas: tamaños, plantillas, ajustes del generador y opciones especiales

### Takeaway
La ventana "New World" ofrece **8 tamaños de mapa** (Tiny→Iceberg) y **16 plantillas**. Cada plantilla tiene una configuración avanzada de **18 ajustes**: 3 sliders de ruido, Random Shapes, Cubicle Sizes y 13 interruptores, más la opción especial premium "Forbidden Knowledge". Desde 0.14.0 el generador por defecto crea un gran continente y los biomas ocupan partes del mundo en lugar de islas enteras. La rueda de World Ages también se genera al crear el mundo.

### Cited Findings
- **Tamaños** (ID interno, valor de tamaño): `tiny` 2, `small` 3, `standard` 4, `large` 5, `huge` 6, `gigantic` 7, `titanic` 8, `iceberg` 9. Desde Large el juego muestra un aviso (`show_warning`) — [MapSizeLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/MapSizeLibrary.cs)
- Nombres EN de los tamaños: "Tiny", "Small", "Standard", "Large", "Huge", "Gigantic", "Titanic", "Iceberg" — [en.json antiguo](https://github.com/Jean-Antoine-de-Anglerais/UnitsLogger/blob/HEAD/UnitsLogger_BepInEx/Resources/en.json)
- Historia de los tamaños:
  - Titanic se añadió en 0.12.02 ("It could sink your mobile device");
  - Iceberg se añadió en 0.13.0 marcado como [PC] ("Bigger than Titanic!");
  - en 0.14.0 los tamaños muestran número e icono;
  - en 0.14.1 el clic derecho reduce el tamaño.

  Fuente: [Changelog](https://www.superworldbox.com/changelog)
- **Plantillas**: hay 16 en el código 0.51. Para cada una: nombre EN (locale antiguo), descripción in-game antigua y parámetros del código.
  - **Continent** ("One big landmass"): ruido en 3 etapas, bordes redondeados, tierra central, efecto anillo y 5 formas aleatorias.
  - **Islands** ("A few smaller islands"): igual pero sin tierra central.
  - **Donut** ("World with a lake in the center"): lago central y altura forzada a 125.
  - **Pancake** ("Round flat world"): bordes redondos, sin montañas.
  - **Toast** ("Square flat world"): bordes cuadrados, sin montañas.
  - **Dormant Volcano** ("Huge island created from a volcano ages ago"): altura forzada a 125, sin biomas aleatorios.
  - **Bad Apple** ("Civilizations can live in it"): montañas en el centro.
  - **Anthill** ("Ants of the Ancients"): generador especial de túneles.
  - **Chaos Pearl** ("Formed after 99 worlds collided together!"): redondo y de terreno bajo.
  - **Chaos Lasagna** (`lasagna`, "Formed after 100 worlds collided together!"): cuadrado y de terreno bajo.
  - **Cheese** ("Big landmass with many lakes"): altura forzada a 120 y reemplazos que crean lagos.
  - **Empty** ("Absolute void. A perfect start"): sin ajustes.
  - **Box World** (`box_world`, "World in da Box"): bordes de montaña.
  - **Boring Plains** ("They are very flat"): convierte el agua en tierra y elimina montañas.
  - **Checkerboard** ("Time to play a game!"): generador especial de damero con biomas aleatorios.
  - **Cubicles** ("Built for an evil overlord"): generador especial de habitaciones, tamaño de cubículo 2 por defecto.

  Fuentes: [MapGenTemplateLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/MapGenTemplateLibrary.cs); [en.json antiguo](https://github.com/Jean-Antoine-de-Anglerais/UnitsLogger/blob/HEAD/UnitsLogger_BepInEx/Resources/en.json)
- Continent, Box World e Islands tienen `freeze_mountains=true` — [MapGenTemplateLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/MapGenTemplateLibrary.cs)
- **Historia de las plantillas**:
  - 0.14.0 rehizo la ventana de mundo nuevo con plantillas: continent, islands, donut, muffin ("circled world"), pancake ("square world"), dormant volcano, bad apple, anthill, chaos pearl, chaos lasagna, cheese, world in a box, boring plains, checkerboard, cubicles y empty. El generador por defecto pasó a crear "huge continent instead of many small islands", y los biomas dejaron de generarse por isla;
  - 0.21.0 corrigió "donut … doesn't look like donut" y cambió el orden de las plantillas.

  Fuente: [Changelog](https://www.superworldbox.com/changelog)
- **Ajustes del generador** ("Template Configuration"). Son 18; se indica el ID, el nombre EN antiguo y el rango:
  - sliders: `gen_perlin_scale_stage_1` "Noise: Main Level", `_2` "Noise: Details" y `_3` "Noise: Bonus" (0–30, valor por defecto 5); `gen_random_shapes` "Random Shapes" (0–40); `gen_cubicles_sizes` "Cubicle Sizes" (2–15);
  - interruptores: "Random Biomes", "Mountain Edges", "Spawn Vegetation", "Spawn Resources", "Center Lake", "Center Land", "Round Edges", "Square Edges", "Tree Ring" (ring effect), "Low Ground", "High Ground", "Remove Mountains" y `gen_forbidden_knowledge`.

  Fuentes: [MapGenSettingsLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/MapGenSettingsLibrary.cs); [MapGenValues.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/MapGenValues.cs); [en.json antiguo](https://github.com/Jean-Antoine-de-Anglerais/UnitsLogger/blob/HEAD/UnitsLogger_BepInEx/Resources/en.json)
- Por defecto, "Spawn Vegetation", "Spawn Resources" y "Random Biomes" están activados — [MapGenValues.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/MapGenValues.cs)
- Descripción oficial de los ajustes de 0.21.0, cuando se añadió la ventana de parámetros avanzados:
  - "random shapes" (tierra aleatoria encima de la generación inicial);
  - "noise level" (cuanto más alto, masas de tierra más pequeñas);
  - "noise details" y "bonus" (segunda y tercera pasada que refinan bordes);
  - "mountain edges", "add vegetation", "add resources", "center lake", "center landmass", "round edges", "square edges";
  - "ring effect" (transición suave cerca de alturas y costas).

  En PC, Shift cambia el valor de 5 en 5. En 0.22.0 se ocultan las opciones que no afectan a cada plantilla — [Changelog](https://www.superworldbox.com/changelog)
- **Forbidden Knowledge**: solo está disponible con Premium y con el logro Cursed World desbloqueado. El "forbidden setting" se añadió en 0.50.2, y en 0.50.5 se corrigieron el "forbidden knowledge shortcut on world generation" y la ventana de conocimiento que mostraba todo desbloqueado — [MapGenSettingsLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/MapGenSettingsLibrary.cs); [Changelog](https://www.superworldbox.com/changelog)
- **Peso de cada bioma en la generación aleatoria** (`generator_pot_amount`):

  | Bioma | Peso | Tamaño máximo |
  |---|---|---|
  | Grass | 8 | — |
  | Jungle | 6 | — |
  | Savanna | 5 | — |
  | Maple | 5 | — |
  | Desert | 4 | — |
  | Birch | 4 | — |
  | Lemon | 3 | — |
  | Permafrost | 3 | — |
  | Swamp | 3 | 300 |
  | Enchanted | 3 | — |
  | Flower | 3 | — |
  | Crystal | 2 | — |
  | Rocklands | 2 | — |
  | Garlic | 2 | — |
  | Clover | 2 | — |
  | Corrupted | 1 | 20 |
  | Infernal | 1 | 20 |
  | Candy | 1 | 30 |
  | Mushroom | 1 | 300 |
  | Celestial | 1 | — |
  | Wasteland, Singularity Swamp, Paradox | 0 (no se generan) | — |

  Fuente: [BiomeLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/BiomeLibrary.cs)
- La generación produce también agua profunda, costera y somera, arena, tierra baja y alta, colinas, montañas y cumbres (`used_in_generator`) — [TileLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/TileLibrary.cs)
- Al crear un mundo se rellena la rueda de 8 eras. Hay un bug corregido en 0.22.8: "next age sometimes remained the same when generating new worlds" — [WorldAgeManager.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/WorldAgeManager.cs); [Changelog](https://www.superworldbox.com/changelog)
- Desde 0.51.0, al guardar un mapa se recuerdan el zoom y la posición. En iOS la carpeta WorldBox es accesible desde Files para compartir mapas — [Changelog](https://www.superworldbox.com/changelog)

### Inferences
- La plantilla "muffin" (mundo circular, 0.14.0) ya no existe con ese ID. Su papel lo cubre hoy Pancake, descrito como mundo plano redondo, mientras que Toast es el plano cuadrado. No hay nota de changelog del cambio.
- `freeze_mountains` hace probablemente que las cumbres empiecen nevadas en Continent, Box World e Islands; no se verificó in-game.
- Wasteland, Singularity Swamp y Paradox solo aparecen por semillas de bioma, eventos o ritos, nunca en un mapa recién generado.

### Gaps
- No se confirmó el efecto exacto de "Forbidden Knowledge" en el arranque. Por el changelog parece desbloquear todo el conocimiento, pero no está verificado.
- No se encontró la equivalencia de tamaños en casillas ni la disponibilidad actual de Iceberg en móvil: en 0.13.0 era solo PC.
- Faltan los nombres EN vigentes (0.50+) de plantillas y ajustes, porque los citados son de un locale de ≈2023, y sus nombres ES.
- No se determinó si existe un campo de semilla del mundo editable por el usuario. El guardado tiene `life_dna`, pero su función no se verificó ([HerzMapper map_data.json](https://github.com/IgnizGitHub/HerzMapper/blob/HEAD/assets/map_data.json)).

## 3. Biomas y tipos de terreno: contenido y efectos de cada uno

### Takeaway
En 0.51 hay **23 biomas "normales"** que se pueden sembrar y propagar:

- 7 que se conocen al menos desde 0.12.02: Grass, Savanna, Jungle, Swamp, Mushroom, Enchanted y Corrupted.
- Infernal y Wasteland, también de 0.12.02.
- Desert (antes "Arcane Desert"), Lemon, Candy y Crystal, de 0.14.0.
- Permafrost, de 0.21.0.
- 9 nuevos de 0.50.0: Birch, Maple, Rocklands, Garlic, Flower, Celestial, Clover, Singularity Swamp y Paradox.

A estos se suman **2 biomas especiales de terreno base** (Sand y Hills) y **4 biomas "creep"** (Biomass, Cybercore, Super Pumpkin y Tumor).

Cada bioma define árboles, plantas, arbustos, depósitos minerales, fauna, especies sapientes que pueden surgir, alimento de ciudad y rasgos para las criaturas que nacen en él. Algunos tienen efectos al pisarlos: ralentizar, maldecir, encantar, teletransportar, envejecer o restaurar maná o estamina.

### Cited Findings

#### Datos generales
- Las fuentes de este bloque son [BiomeLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/BiomeLibrary.cs) para la vegetación, los minerales, la fauna, las especies sapientes y los rasgos, y [TopTileLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/TopTileLibrary.cs) para el alimento, la inflamabilidad, la velocidad y los efectos al pisar. Los números entre paréntesis son pesos relativos de aparición. "Sapientes" es la lista que usan la aparición en el bioma y la ley Drop of Thoughts. Los rasgos son los que el bioma puede dar a unidades o subespecies nacidas allí.
- Desde 0.51.0 los tooltips de bioma muestran qué especies genera y qué rasgos puede dar — [Changelog](https://www.superworldbox.com/changelog)
- Los biomas también dan rasgos de cultura, idioma, clan y religión. 0.50.4 corrigió que no se añadieran los rasgos de idioma desde biomas — [Changelog](https://www.superworldbox.com/changelog)
- Cada bioma (salvo los especiales) tiene casilla baja y alta: `*_low` y `*_high`, colores en la [paleta de HerzMapper](https://github.com/IgnizGitHub/HerzMapper/blob/HEAD/assets/palettes/all.txt). Desde 0.14.0 las ciudades producen una pequeña cantidad del alimento propio del bioma donde está la hoguera — [Changelog](https://www.superworldbox.com/changelog)
- Cambios de recursos en 0.50.4:
  - Mythril ore puede aparecer en Celestial y Paradox;
  - Adamantine y Mythril ya no aparecen en desiertos;
  - Gems pueden aparecer en Clover y Rocklands;
  - las plantas y árboles de cristal sueltan gemas en lugar de Mythril;
  - la mutación de biomas es más rara.

  Fuente: [Changelog](https://www.superworldbox.com/changelog)

#### Biomas normales
- **Grass** (`biome_grass`, original)
  - Alimento: herbs. Inflamable (probabilidad de fuego 0,05). Se extiende con la lluvia; fuerza de crecimiento 5.
  - Árboles: tree_green_1/2/3.
  - Plantas: setas roja, verde, teal, blanca y amarilla; green_herb; flower. Arbusto: fruit_bush (bayas).
  - Minerales: stone (4), metals (3).
  - Fauna: wolf, fox, raccoon, sheep, chicken, rabbit, fly, beetle, grasshopper.
  - Sapientes: human, dwarf, orc, elf, wolf, fox, sheep, chicken y rabbit civilizados, bandit.
  - Rasgos: fast_builders (subespecie).
  - Fuentes: [BiomeLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/BiomeLibrary.cs); [TopTileLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/TopTileLibrary.cs)
- **Savanna** (`biome_savanna`, semillas desde 0.12.02)
  - Alimento: wheat; desde 0.14.0 sus plantas dan wheat y herbs. Algo más inflamable (0,06).
  - Árboles: savanna_tree 1/2 y dos árboles grandes. Planta: savanna_plant. Arbusto: fruit_bush.
  - Minerales: stone (5), metals (3).
  - Fauna: rhino, hyena, buffalo, cat, armadillo, ostrich, fly, beetle.
  - Sapientes: human, dwarf, orc, elf, y cat, rhino, hyena, buffalo y armadillo civilizados.
  - Rasgo de unidad: fast.
  - Fuentes: [BiomeLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/BiomeLibrary.cs); [Changelog](https://www.superworldbox.com/changelog)
- **Jungle** (`biome_jungle`, 0.12.02)
  - Alimento: bananas (los árboles de jungla dan plátanos desde 0.14.0).
  - Árbol: jungle_tree. Plantas: jungle_plant, jungle_flower. Arbusto: fruit_bush.
  - Minerales: silver (5), metals, gems.
  - Fauna: snake, cat, monkey, frog, scorpion.
  - Sapientes: human, dwarf, orc, elf, y snake, cat, monkey, frog y scorpion civilizados.
  - Rasgos: tiny, poison_immune.
  - Fuentes: [BiomeLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/BiomeLibrary.cs); [Changelog](https://www.superworldbox.com/changelog)
- **Desert** (`biome_desert`, añadido en 0.14.0 como "Arcane Desert")
  - Alimento: desert_berries; comerlas puede dar poison, slow o inmunidad al veneno (0.14.0).
  - No arde. Velocidad ×0,7, que se ignora con adaptación a arena o desierto (0.51.0). Al pisarlo restaura 1 % de maná. Solo construyen especies con el tag adecuado.
  - Árbol: desert_tree. Planta: desert_plant.
  - Minerales: stone (4), metals (3), gems, silver.
  - Fauna: cat, snake, scorpion.
  - Sapientes: human, dwarf, orc, elf, y cat y snake civilizados.
  - Rasgos: eagle_eyed; la subespecie recibe siempre adaptation_desert.
  - Fuentes: [TopTileLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/TopTileLibrary.cs); [BiomeLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/BiomeLibrary.cs); [Changelog](https://www.superworldbox.com/changelog)
- **Lemon** (`biome_lemon`, 0.14.0, "a very ACCEPTABLE biome")
  - Alimento: lemons; comerlos puede dar eagle eye y regeneration.
  - Al pisarlo restaura 1 % de estamina. Poco inflamable.
  - Árbol: lemon_tree. Plantas: setas, green_herb, flower. Arbusto: fruit_bush.
  - Minerales: stone (5), metals (3).
  - Fauna: lemon_snail. Sapientes: lemon man civilizado.
  - Rasgo: genius.
  - Fuentes: [BiomeLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/BiomeLibrary.cs); [TopTileLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/TopTileLibrary.cs); [Changelog](https://www.superworldbox.com/changelog)
- **Permafrost** (`biome_permafrost`, 0.21.0)
  - Bioma frío congelado para siempre: no arde ni se descongela.
  - Velocidad ×0,8; desde 0.51.0 la nieve y el permafrost ralentizan, salvo con adaptación.
  - Alimento: pine_cones solo en la casilla alta. En 0.21.0 se añadieron "snow cucumbers" y "pine cones", que pueden congelar o dar freeze proof, tough, strong y regeneration.
  - Árbol: pine_tree. Planta: snow_plant.
  - Minerales: stone (4), metals (3).
  - Fauna: penguin, bear, wolf, snowman.
  - Sapientes: human, cold_one, penguin, bear y wolf civilizados, snowman.
  - Rasgos: freeze_proof, cold_resistance; siempre adaptation_permafrost.
  - Fuentes: [TopTileLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/TopTileLibrary.cs); [BiomeLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/BiomeLibrary.cs); [Changelog](https://www.superworldbox.com/changelog)
- **Swamp** (`biome_swamp`, 0.12.02; rehecho en 0.14.0 "reswamp": ahora es suelo habitable y no líquido, y ralentiza)
  - Velocidad ×0,6, salvo con adaptation_swamp. No arde. Alimento: herbs.
  - Árbol: swamp_tree. Plantas: swamp_plant y su versión grande.
  - Minerales: stone (4), metals (3).
  - Fauna: crocodile, snake, frog, fly, turtle, capybara.
  - Sapientes: orc, elf, bandit, y crocodile, snake, frog, capybara y piranha civilizados.
  - Rasgo: regeneration. Mutación evolutiva: piel "tentacle horror".
  - Fuentes: [TopTileLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/TopTileLibrary.cs); [BiomeLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/BiomeLibrary.cs); [Changelog](https://www.superworldbox.com/changelog)
- **Crystal** (`biome_crystal`, 0.14.0, "very shiny"; casillas cambiadas en 0.14.1)
  - No arde. Se extiende solo, sin gotas.
  - Alimento: crystal_salt; puede dar caffeinated, madness o strong minded.
  - Árbol: crystal_tree. Planta: crystal_plant. Desde 0.50.4 su vegetación suelta gemas; en 0.14.0 se dijo que no arde y da muchos minerales.
  - Fauna: crystal_sword. Sapientes: dwarf, crystal golem civilizado.
  - Rasgos: strong; bioproduct_gems (subespecie).
  - Fuentes: [BiomeLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/BiomeLibrary.cs); [Changelog](https://www.superworldbox.com/changelog)
- **Enchanted** (`biome_enchanted`, 0.12.02)
  - Se extiende con gotas de bendición. Al pisarlo da el estado *enchanted* y quita *cursed*; desde 0.21.0 ya no da el rasgo blessed.
  - Alimento: herbs.
  - Árbol: enchanted_tree. Planta: flower. Arbusto: fruit_bush.
  - Minerales: silver (5), metals (2), gems.
  - Fauna: butterfly, fairy. Sapientes: elf, white_mage, fairy.
  - Rasgos: attractive; gaia_roots (subespecie). Mutación evolutiva: piel "energy".
  - Fuentes: [TopTileLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/TopTileLibrary.cs); [ActionLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/ActionLibrary.cs); [BiomeLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/BiomeLibrary.cs); [Changelog](https://www.superworldbox.com/changelog)
- **Corrupted** (`biome_corrupted`, 0.12.02)
  - Bioma oscuro. Se extiende con gotas de maldición.
  - Al pisarlo hay un 5 % de probabilidad de recibir *cursed* (y perder blessed) salvo con adaptation_corruption. Las unidades con alma que mueren en él se convierten en fantasma, el "ghost" de 0.12.02.
  - Alimento: evil_beets. Arde poco.
  - Árboles: corrupted_tree y su versión grande; pueden cobrar vida al talarlos. Planta: corrupted_plant.
  - Mineral: bones (7), el "bone mineral" de 0.14.0.
  - Fauna: jumpy_skull. Sapientes: necromancer, jumpy_skull, plague_doctor.
  - Rasgos: weak; death_grow_mythril; siempre adaptation_corruption.
  - Fuentes: [TopTileLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/TopTileLibrary.cs); [ActionLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/ActionLibrary.cs); [BiomeLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/BiomeLibrary.cs); [Changelog](https://www.superworldbox.com/changelog)
- **Infernal** (`biome_infernal`, 0.12.02)
  - Se extiende con gotas de fuego e ignora las casillas quemadas.
  - Sus casillas no arden como combustible, pero se prenden solas: con 10 o más casillas, cada 0,5–1,5 s hay un 10 % de probabilidad de que una prenda. Retiene lava y no se congela.
  - Alimento: peppers.
  - Árboles: infernal_tree en tamaños normal, grande y pequeño. Planta: flame_flower.
  - Minerales: metals (3), adamantine (3).
  - Fauna: fire_skull. Sapientes: evil_mage, demon, fire_skull.
  - Rasgos: fire_blood, fire_proof; heat_resistance e hydrophobia (subespecie); siempre adaptation_infernal.
  - Fuentes: [TopTileLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/TopTileLibrary.cs); [WorldBehaviourActionInferno.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/WorldBehaviourActionInferno.cs); [BiomeLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/BiomeLibrary.cs)
- **Candy** (`biome_candy`, 0.14.0, "The most evil biome")
  - Alimento: candy; restaura mucha vida y puede dar tiny, giant, bloodlust o fat.
  - Árbol: candy_tree. Planta: candy_plant.
  - Minerales: stone (4), metals (3).
  - Fauna: smore. Sapientes: candy man civilizado.
  - Rasgos: fat, gluttonous; annoying_fireworks y super_positivity (subespecie).
  - Fuentes: [BiomeLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/BiomeLibrary.cs); [Changelog](https://www.superworldbox.com/changelog)
- **Mushroom** (`biome_mushroom`, 0.12.02)
  - Se extiende con lluvia y con gotas de powerup.
  - Alimento: mushrooms; pueden dar madness, strong minded, paranoid, content o powerup.
  - Árbol: mushroom_tree; desde 0.50.5 las setas de partidas viejas se convierten en árboles seta. Plantas: flower y 5 setas. Arbusto: fruit_bush.
  - Minerales: silver (3), stone (5), metals (3), gems.
  - Fauna: frog, sheep. Sapientes: sheep y frog civilizados.
  - Rasgos: regeneration; bioproduct_mushrooms; super_positivity.
  - Fuentes: [BiomeLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/BiomeLibrary.cs); [Changelog](https://www.superworldbox.com/changelog)
- **Wasteland** (`biome_wasteland`, 0.12.02)
  - Bioma oscuro. Se extiende con gotas de ácido. No arde. No aparece en la generación.
  - Alimento: herbs.
  - Árbol: wasteland_tree. Planta: wasteland_flower.
  - Minerales: stone (4), metals (3).
  - Fauna: rat, acid_blob. Sapientes: acid gentleman y rat civilizados.
  - Rasgos: ugly; bad_genes y bioluminescence; siempre adaptation_wasteland. Mutación evolutiva: piel "abomination".
  - La wiki lo describe como el único bioma que no da recursos. Esa afirmación es antigua y choca con el código, que lista stone y metals.
  - Fuentes: [BiomeLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/BiomeLibrary.cs); [gameplay.tips](https://gameplay.tips/guides/worldbox-god-simulator-general-guide.html)
- **Birch** (`biome_birch`, 0.50.0)
  - Lluvia; alimento herbs.
  - Árbol: birch_tree. Plantas: birch_plant, setas, green_herb, flower. Arbusto: fruit_bush.
  - Minerales: stone (4), metals (3).
  - Fauna: wolf, sheep, rabbit, fox, con sus versiones civilizadas como sapientes.
  - Rasgo: enhanced_strength (subespecie).
  - Fuente: [BiomeLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/BiomeLibrary.cs)
- **Maple** (`biome_maple`, 0.50.0)
  - Lluvia; alimento herbs.
  - Árbol: maple_tree. Plantas: maple_plant, setas, green_herb, flower. Arbusto: fruit_bush.
  - Minerales: stone (4), metals (3).
  - Fauna: wolf, dog. Sapientes: wolf y dog civilizados.
  - Rasgo: death_grow_tree (al morir crece un árbol).
  - Fuente: [BiomeLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/BiomeLibrary.cs)
- **Rocklands** (`biome_rocklands`, adelantado en diciembre de 2023 y lanzado en 0.50)
  - Se extiende sin gotas. Alimento: herbs. Arde poco.
  - Árbol: rocklands_tree. Planta: rocklands_plant.
  - Minerales: stone (4), metals (3), gems (desde 0.50.4).
  - Fauna: goat, alpaca, armadillo. Sapientes: dwarf, y goat, alpaca y armadillo civilizados.
  - Rasgos: giant; bioproduct_stone; parental_care. Mutación evolutiva: piel "living rock".
  - Fuentes: [BiomeLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/BiomeLibrary.cs); [Steam, "Species, Subspecies, Biomes and you!" (2023-12-04)](https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/5395937983676220804); [Changelog](https://www.superworldbox.com/changelog)
- **Garlic** (`biome_garlic`, 0.50.0)
  - Lluvia; alimento herbs.
  - Árbol: garlic_tree. Planta: garlic_plant. Arbusto: fruit_bush.
  - Minerales: stone (4), metals (3).
  - Fauna: garl. Sapientes: garlic man civilizado; desde 0.50.5 la gente ajo y los no-muertos son enemigos jurados.
  - Rasgos: immune; accelerated_healing.
  - Fuentes: [BiomeLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/BiomeLibrary.cs); [Changelog](https://www.superworldbox.com/changelog)
- **Flower** (`biome_flower`, 0.50.0; arte pulido en 0.50.5)
  - Lluvia; alimento herbs.
  - Árboles: flower_tree 1/2/3. Plantas: flower_plant, setas, green_herb y flower (peso 20). Arbusto: fruit_bush.
  - Minerales: stone (4), metals (3).
  - Fauna: flower_bud (desde 0.51.0 suelta herbs), butterfly, beetle, bee, grasshopper, fly.
  - Sapientes: liliar civilizado, druid.
  - Rasgos: attractive; death_grow_plant.
  - Fuentes: [BiomeLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/BiomeLibrary.cs); [Changelog](https://www.superworldbox.com/changelog)
- **Celestial** (`biome_celestial`, 0.50.0)
  - Se extiende sin gotas. Alimento: herbs. Arde poco.
  - Árboles: celestial_tree (peso 10) y celestial_tree_small; 0.50.1 y 0.50.3 redujeron y espaciaron los pequeños, y 0.50.1 impidió construir ciudades sobre los árboles celestiales grandes.
  - Planta: celestial_plant.
  - Minerales: stone (4), metals (3), mythril.
  - Fauna: unicorn. Sapientes: unicorn civilizado.
  - Rasgos: giant, genius; hyper_intelligence. Mutación evolutiva: piel "light orb".
  - Fuentes: [BiomeLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/BiomeLibrary.cs); [Changelog](https://www.superworldbox.com/changelog)
- **Clover** (`biome_clover`, 0.50.0)
  - Lluvia; alimento herbs.
  - Árbol: clover_tree. Planta: clover_plant. Arbusto: fruit_bush.
  - Minerales: stone (4), metals (3), gems.
  - Fauna: rabbit, cow, butterfly, bee, fairy. Sapientes: rabbit y cow civilizados.
  - Rasgos: lucky; death_grow_plant.
  - Fuente: [BiomeLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/BiomeLibrary.cs)
- **Singularity Swamp** (`biome_singularity`; la wiki dice que se añadió en la beta de 0.50 y que la comunidad lo llamaba "Plasma Biome")
  - Bioma oscuro. Se extiende con gotas de café. No arde. No aparece en la generación.
  - Al pisarlo hay un 10 % de probabilidad de **teletransporte** a otra casilla Singularity, con aturdimiento.
  - Alimento: herbs.
  - Árbol: singularity_tree. Planta: singularity_plant.
  - Minerales: stone (4), metals (3).
  - Fauna y sapiente: angle.
  - Rasgos: tiny, long_liver; big_stomach. Mutación evolutiva: piel "void".
  - Fuentes: [TopTileLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/TopTileLibrary.cs); [ActionLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/ActionLibrary.cs); [BiomeLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/BiomeLibrary.cs); [Wiki Singularity Swamp (extracto)](https://the-official-worldbox-wiki.fandom.com/wiki/Singularity_Swamp_Biome)
- **Paradox** (`biome_paradox`, 0.50.0; anunciado como "Where two years fly by faster than you can blink!")
  - Se extiende sin gotas. No aparece en la generación.
  - Al pisarlo hay un 10 % de probabilidad de **envejecer** a la unidad.
  - Alimento: herbs.
  - Árbol: paradox_tree. Planta: paradox_plant.
  - Minerales: stone (4), metals (3), mythril.
  - Fauna: scorpion. Sapientes: alien, scorpion civilizado.
  - Rasgos: long_liver; rapid_aging, long_lifespan; clan blood_of_eons. Mutación evolutiva: piel "fractal".
  - Fuentes: [ActionLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/ActionLibrary.cs); [BiomeLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/BiomeLibrary.cs); [Steam, anuncio 0.50 (2025-03-12)](https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/1794014851391259)

#### Biomas especiales y creep
- **Sand** (`biome_sand`)
  - Es la arena de playa, un terreno base. Vegetación automática propia de arena; en 0.14.0 se añadieron cocos en la arena normal.
  - Velocidad ×0,5, salvo con adaptación a arena. En 0.50.1 se eliminó el rasgo sand adaptation.
  - Fauna: crab. Sapientes: crab civilizado. Rasgo: metamorphosis_crab.
  - Se congela como snow_sand.
  - Fuentes: [BiomeLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/BiomeLibrary.cs); [TileLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/TileLibrary.cs); [Changelog](https://www.superworldbox.com/changelog)
- **Hills** (`biome_hill`)
  - Colinas con minerales stone (4) y metals.
  - Retienen lava y se congelan como snow_hills.
  - Fuentes: [BiomeLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/BiomeLibrary.cs); [TileLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/TileLibrary.cs)
- **Biomas creep** (casillas "vivas", muy inflamables salvo cyber, sin ciudades):
  - **Tumor**: al pisarlo da el rasgo tumor.
  - **Biomass**: al pisarlo da slowness y madness; aparecen bioblobs.
  - **Super Pumpkin**: 20 % de probabilidad de slowness; aparecen lil pumpkins.
  - **Cybercore**: no arde, se elimina con demolish; su lema es "ASSIMILATE!".

  Cada uno tiene una mutación evolutiva de piel propia. Se degradan sin su núcleo salvo con la ley Forever Creep. Biomass, Cybercore y Super Pumpkin llegaron como poderes en 0.12.02, y 0.22.0 añadió animaciones de aparición — [TopTileLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/TopTileLibrary.cs); [BiomeLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/BiomeLibrary.cs); [Changelog](https://www.superworldbox.com/changelog)

#### Tipos de terreno (casillas)
- **Base**:
  - agua: deep_ocean, close_ocean, shallow_waters (se congela en *ice*) y sus "pits" (fosos);
  - arena y tierra: sand; soil_low y soil_high (fértiles, alimento worms; se congelan en frozen_low/high);
  - relieve: hills; mountains (bloque, ×0,5); summit;
  - lava: **lava0–lava3**, que daña 150, prende fuego al pisarla con 90 % de probabilidad y se enfría a hills;
  - **grey_goo**: daño 200; consume el terreno hasta convertirlo en foso.

  Fuente: [TileLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/TileLibrary.cs)
- **Superiores**:
  - casillas de bioma (low y high);
  - field (cultivo, muy inflamable);
  - road (velocidad ×1,5);
  - explosivos y pirotecnia: fuse, tnt, tnt_timed, landmine, water_bomb, fireworks;
  - frío: frozen_low/high (×0,8), snow_sand, ice (se daña al caminar), snow_hills, snow_block, snow_summit;
  - **muros** (añadidos en 0.50.0): wall_evil, wall_order, wall_ancient, wall_wild, wall_iron, wall_green y wall_light.

  Fuentes: [TopTileLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/TopTileLibrary.cs); [Changelog](https://www.superworldbox.com/changelog)

### Inferences
- Los biomas no tienen alimento único salvo Savanna (wheat), Jungle (bananas), Mushroom, Corrupted (evil beets), Infernal (peppers), Desert (desert berries), Crystal (crystal salt), Candy, Lemon y Permafrost (pine cones). Todos los biomas de 0.50 dan herbs genéricos.
- Las listas de fauna y sapientes del bioma alimentan tres sistemas: la aparición natural (ley Animal Spawn), la lluvia de Clouds of Life y la ley Drop of Thoughts. Por eso cambiar el bioma de una zona cambia qué especies pueden surgir allí.
- Los biomas "oscuros" (Corrupted, Wasteland y Singularity) y el frío (Permafrost) protegen de la "light damage" de las eras luminosas. El detalle está en la sección 4.

### Gaps
- No se verificó el detalle de frutos y plantas en 0.51: qué suelta cada planta, si siguen existiendo los snow cucumbers y los cocos, ni los efectos de consumo actuales. Lo citado viene de 0.14.0 y 0.21.0.
- No se confirmó qué significa exactamente `loot_generation`: Crystal +2, Enchanted +1, Clover +3, Singularity +3, Corrupted −1 y Wasteland −2. Probablemente afecta a la calidad de objetos o botín.
- No se encontraron los nombres ES de los biomas ni las descripciones in-game vigentes.
- La wiki lista "Arcane Desert" como bioma; el código 0.51 lo llama "Desert". No está confirmado si el nombre visible cambió.

## 4. World Ages: lista, cómo empiezan y cambian, duración y efectos

### Takeaway
Hay **10 eras** más un comodín aleatorio:

- Age of Hope
- Age of Sun
- Age of Dark
- Age of Tears
- Age of Moon
- Age of Chaos
- Age of Wonders
- Age of Ice
- Age of Ash
- Age of Despair
- `age_unknown`, que se resuelve en una era aleatoria

Se introdujeron en 0.21.0 (marzo de 2023). Desde 0.50 ("Ages upgrade") forman una **rueda de 8 ranuras** que se recorre en bucle "como estaciones". El jugador puede reordenarla arrastrando (0.50.5), pausarla o acelerarla. Cada era dura al azar **35–55 años**, o 30–40 en Ice y Despair.

Las eras sustituyen al día/noche y a las estaciones. Modifican la lealtad y la opinión, el crecimiento de biomas y cultivos, el tipo de nubes, la congelación, el fuego y qué desastres pueden ocurrir.

### Cited Findings
- El anuncio original explica que el tiempo pasa tan rápido que un ciclo día/noche o estaciones "wouldn't make sense". Las eras afectan al entorno, al humor de reyes y líderes (más guerras o paz), a la fertilidad y al crecimiento de comida, y se anunciaron 10 nombres — [Steam, "New mechanic: Ages!" (2023-03-02)](https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/5070528176563019006)
- 0.21.0 añadió el sistema de eras; Hope es "the default era". Algunas eras dan bonificaciones a la lealtad, la opinión y otras estadísticas, y otras las perjudican — [Changelog](https://www.superworldbox.com/changelog)
- En 0.21.0 también se añadió una barra de era animada, el acceso a la ventana de eras pulsando el elemento de tiempo y un ajuste de partículas de era. En 0.21.1 llegó el ajuste de intensidad de color de las eras — [Changelog](https://www.superworldbox.com/changelog)
- En 0.50 "World Ages can now be arranged like seasons, letting you control the flow of time and chaos in your world". 0.50.2 ajustó las eras por defecto y 0.50.5 añadió el arrastrar y soltar en la ventana de eras — [Steam, anuncio 0.50 (2025-03-12)](https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/1794014851391259); [Changelog](https://www.superworldbox.com/changelog)
- **Mecánica actual** — [WorldAgeManager.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/WorldAgeManager.cs); [WorldAgeAsset.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/WorldAgeAsset.cs):
  - Hay 8 ranuras. Al terminar una era se pasa a la ranura siguiente y de la 8 se vuelve a la 1.
  - El progreso avanza según la duración de la era dividida por un multiplicador de velocidad. Se puede pausar.
  - Una ranura `age_unknown` se convierte, al llegar, en una era normal al azar.
  - La duración se calcula al azar entre `years_min` y `years_max`: por defecto 35–55 años; Ice y Despair, 30–40.
  - Un mundo cargado sin era empieza en Hope.
- **Rueda por defecto** (setDefaultAges) — [WorldAgeLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/WorldAgeLibrary.cs); [WorldAgeManager.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/WorldAgeManager.cs):
  - ranuras 1, 3, 5 y 6: Hope;
  - ranuras 2 y 7: una al azar entre Dark, Tears, Moon y Wonders, evitando repetir la misma en ambas;
  - ranuras 4 y 8: Unknown.

  Sun, Chaos, Ice, Ash y Despair no están en la rueda por defecto: solo aparecen vía Unknown o si el jugador los coloca.
- Los campos antiguos `conditions`, `rate` y `force_next` (Despair → Hope) siguen definidos pero no tienen uso en el código 0.51. El paso de una era a otra lo decide la rueda — [WorldAgeLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/WorldAgeLibrary.cs)
- **Efectos por era** — [WorldAgeLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/WorldAgeLibrary.cs); [DisasterLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/DisasterLibrary.cs); [CloudLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/CloudLibrary.cs). "Light damage" se explica en la siguiente viñeta.
  - **Age of Hope** (`age_hope`, era base)
    - Descongela el mundo.
    - Lealtad +15, opinión +15.
    - Favorece el crecimiento de **Grass**.
    - Nubes normales cada 25 s.
    - Light damage.
    - **No permite ningún desastre espontáneo**: todos los desastres la excluyen o no la incluyen.
  - **Age of Sun** (`age_sun`)
    - Descongela también las montañas.
    - **Sequía** cada 7 s: árboles sensibles a la sequía se marchitan.
    - Sin aparición aleatoria de vegetación.
    - Propagación del fuego ×2.
    - Los fuegos pueden generar **fire elementals** (1 %, con la ley Other Disasters, máximo 100).
    - Lealtad +5, opinión +5; crecimiento de biomas +3.
    - Favorece **Desert** y **Savanna**.
    - Light damage.
    - Desastres posibles: Heatwave, Garden Surprise.
    - Los snowmen mueren en esta era (0.21.0).
  - **Age of Dark** (`age_dark`)
    - Oscuridad y noche.
    - **Los cultivos no crecen**.
    - Multiplicador de alcance a distancia 0,5.
    - Lealtad −5, opinión −5; crecimiento de biomas −2.
    - Favorece **Corrupted**.
    - Desastres: Dragon from Farlands, Underground Necromancer, Small Meteorite, Small Earthquake, Wild Mage, Mad Thoughts.
  - **Age of Tears** (`age_tears`)
    - Lluvia constante: cada 5 s apaga el 90 % de unidades y edificios en llamas, y **el fuego no se propaga**.
    - Truenos.
    - Daña a las subespecies que sufren daño por agua.
    - Nubes de lluvia ×5, de rayos ×1 y normales ×2.
    - Crecimiento de biomas +5.
    - Favorece **Swamp, Mushroom y Jungle**.
    - Desastres: Tornado, meteorito, terremoto, Wild Mage, Mad Thoughts.
  - **Age of Moon** (`age_moon`)
    - Oscuridad con luz lunar cian.
    - Nubes de lluvia ×5 y normales ×5.
    - Favorece **Crystal**.
    - Desastres: Tornado, **Alien Invasion** (solo en Moon desde 0.21.1), Tumor, meteorito, terremoto, Wild Mage, Mad Thoughts.
  - **Age of Chaos** (`age_chaos`)
    - Nubes de ira (rage).
    - Las unidades con estado *rage* tienen un 10 % de probabilidad de **convertirse en demonio** (ley Other Disasters; no afecta a unidades blessed ni favoritas). Desde 0.51.1 reciben el rasgo "metamorphed".
    - Lealtad −55, opinión −35.
    - Light damage.
    - Favorece **Infernal**.
    - Desastres: Tornado, **Hellspawn**, Dragon, meteorito, terremoto, Wild Mage, Mad Thoughts.
  - **Age of Wonders** (`age_wonders`)
    - Era luminosa mágica.
    - Nubes mágicas ×5 (pueden dar caffeinated, powerup o shield, según 0.21.0) y normales ×1.
    - Favorece **Enchanted y Candy**.
    - Desastres: Tornado, Garden Surprise, meteorito, terremoto, Wild Mage. Mad Thoughts está excluido.
  - **Age of Ice** (`age_ice`, 30–40 años)
    - **Congela el mundo** poco a poco.
    - Cultivos y biomas no crecen (invierno).
    - Escarcha: mata árboles y plantas sensibles al frío.
    - Daña a subespecies hidrofóbicas sin inmunidad al frío.
    - Nubes de nieve, que congelan.
    - Crecimiento de biomas −20.
    - Favorece **Permafrost**.
    - Desastres: Ice Ones Awoken, Sudden Snowman, meteorito, terremoto, Wild Mage, Mad Thoughts.
  - **Age of Ash** (`age_ash`)
    - Ceniza: nubes de ceniza cada 15 s, que causan cough y ash fever (0.21.0).
    - Lealtad −25, opinión −10; crecimiento de biomas −4.
    - Sin bioma favorecido ("life is fading slowly").
    - Desastres: Tornado, **Ash Bandits**, **Biomass**, meteorito, terremoto, Wild Mage, Mad Thoughts.
  - **Age of Despair** (`age_despair`, 30–40 años)
    - Oscuridad, noche e invierno: congela el mundo, no crecen los cultivos, escarcha y daño a hidrofóbicos.
    - **La nieve convierte a los bebés en Cold Ones** (ley Other Disasters).
    - Multiplicador de alcance 0,5.
    - Lealtad −10, opinión −10; crecimiento de biomas −2.
    - Favorece **Permafrost y Corrupted**.
    - Desastres: Ice Ones Awoken, Dragon, Underground Necromancer, Greg, meteorito, terremoto, Wild Mage, Mad Thoughts.
- **Light damage**: en las eras con `flag_light_damage` (Hope, Sun y Chaos) existe un efecto que quita ~10 % de vida máxima, salvo si la unidad está en un bioma frío u oscuro. Se aplica a criaturas con un efecto de "luz dañina"; esto se dedujo del código y no está confirmado — [ActionLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/ActionLibrary.cs)
- La lealtad y la opinión entre reinos reciben directamente `bonus_loyalty` y `bonus_opinion` de la era actual — [LoyaltyLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/LoyaltyLibrary.cs); [OpinionLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/OpinionLibrary.cs)
- Los cultivos de trigo no crecen (50 % por intento) y los ciudadanos no siembran en eras con `flag_crops_grow=false` (Dark, Ice y Despair). 0.21.0 ya decía "wheat won't grow at cold and dark ages" — [Wheat.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/Wheat.cs); [CityBehCheckCitizenTasks.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/ai/behaviours/CityBehCheckCitizenTasks.cs); [Changelog](https://www.superworldbox.com/changelog)
- La wiki describe Despair como "Freeze World, Force Next Age Hope, Snow Clouds turn children into Cold Ones, 50% Less Weapon Range, Damages hydrophobic units". También dice que Ice, Despair y Dark tienen un impacto muy negativo en los cultivos y que Hope solo hace "Unfreeze World" — [Wiki Ages (extracto)](https://the-official-worldbox-wiki.fandom.com/wiki/Ages)
- Correcciones posteriores:
  - 0.51.0: en Despair, los bebés de Cold Ones ya no se reconvierten indefinidamente, y los fire elementals de Sun nacen como huevos y no adultos;
  - 0.51.1: rasgo "metamorphed" para quien se convierte en demonio en Chaos.

  Fuente: [Changelog](https://www.superworldbox.com/changelog)

### Inferences
- El orden por defecto alterna Hope con una era "de evento" (Dark, Tears, Moon o Wonders) y dos comodines. Con la duración media de 45 años, un ciclo completo de la rueda dura del orden de 360 años de juego. Es un cálculo propio con valores por defecto.
- Varias descripciones de 0.21.0 están **desfasadas**:
  - "age of dark… could last 200-300 years": ahora dura 35–55 años;
  - Age of Tears ya no favorece Lemon;
  - "normal clouds won't spawn in age of sun": el código 0.51 sí incluye nubes normales en Sun;
  - los nombres beta "age of nightmares/age of cold" ya no existen;
  - "force next = Hope" tras Despair está anulado por la rueda.
- **Conflicto sobre el alcance en Dark y Despair.** La wiki dice "50% less weapon range". El código usa el multiplicador 0,5 frente a 1 por defecto en la fórmula range += range × mult. Eso daría ×1,5 frente a ×2 normal, es decir, unos −25 % relativos. No está verificado in-game.

### Gaps
- No se encontraron los nombres oficiales en español de las eras, ni el nombre visible de la ranura `age_unknown`.
- No se encontró documentación oficial reciente de los valores numéricos (lealtad, opinión, duración). Proceden del código descompilado.
- No se verificó qué criaturas tienen "light damage". Tampoco el efecto real del multiplicador de alcance.

## 5. Desastres y eventos espontáneos; clima, estaciones y día/noche

### Takeaway
Cada **80 segundos** de tiempo de mundo el juego sortea un desastre entre los permitidos por la **era actual**, ponderados por su frecuencia. Después comprueba la ley correspondiente (Natural Disasters u Other Disasters), un mínimo de ciudades y de población, y aplica la probabilidad del desastre. Hay **17 desastres** definidos.

Por separado ocurren otros eventos espontáneos:

- nubes según la era: lluvia, rayos, nieve, ceniza, ira y magia;
- eventos especiales de era: sequía, escarcha, demonios, Cold Ones y fire elementals;
- plaga de ratas (ley Rat King);
- evolución por Monolitos;
- migrantes, aparición de fauna y vegetación, minerales y erosión.

No hay ciclo día/noche ni estaciones reales: las eras cumplen esa función y algunas oscurecen el mapa.

### Cited Findings
- **Mecánica del sorteo** — [WorldBehaviourLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/WorldBehaviourLibrary.cs); [WorldBehaviourActions.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/WorldBehaviourActions.cs); [DisasterLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/DisasterLibrary.cs):
  - el comportamiento "disasters" se ejecuta cada 80 s;
  - el pool depende de `ages_allow` y `ages_forbid` de cada desastre;
  - los de tipo Nature requieren `world_law_disasters_nature` y los de tipo Other `world_law_disasters_other`;
  - deben cumplirse `min_world_cities` y `min_world_population`;
  - tras eso se tira `chance`.
- 0.21.0 estableció que los desastres "fully depends on a world age". 0.14.0 los activó por defecto en mapas nuevos. 0.9.0 introdujo los desastres aleatorios (small meteorite, small earthquake, hellspawn, rain cloud, tornado, wild mage, mad thoughts y underground necromancer) — [Changelog](https://www.superworldbox.com/changelog)
- **Lista de desastres** (ID: tipo; eras; mínimos; efecto; versión), según [DisasterLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/DisasterLibrary.cs) y el [Changelog](https://www.superworldbox.com/changelog):
  1. `tornado`: Nature.
     - Eras: Tears, Ash, Chaos, Wonders, Moon.
     - Mínimos: 3 ciudades y 100 de población; probabilidad 50 %.
     - Efecto: tornado en una casilla al azar.
     - Versión: 0.9.0; restringido a esas eras en 0.21.0.
  2. `heatwave`: Nature.
     - Eras: solo Sun.
     - Efecto: 1–3 focos donde arden todas las casillas vecinas.
     - Versión: 0.21.0.
  3. `small_meteorite`: Nature, marcado premium_only.
     - Eras: todas salvo Hope y Sun.
     - Mínimos: 3 ciudades y 400 de población.
     - Versión: 0.9.0.
  4. `small_earthquake`: Nature.
     - Eras: todas salvo Hope y Sun.
     - Mínimos: 5 ciudades y 400 de población; probabilidad 40 %.
     - Versión: 0.9.0.
  5. `hellspawn`: Other, premium_only.
     - Eras: solo Chaos.
     - Efecto: 2–5 demonios (máximo 5 existentes).
     - Mínimos: 5 ciudades y 300 de población.
  6. `ice_ones_awoken`: Other, premium_only. Changelog: "ice ones from dreams".
     - Eras: Ice y Despair.
     - Efecto: 10–20 Cold Ones.
     - Mínimos: 5 ciudades y 300 de población.
     - Versión: 0.21.0.
  7. `sudden_snowman`: Other. Changelog: "sudden tired snowman".
     - Eras: Ice.
     - Efecto: 20–40 snowmen.
     - Mínimos: 5 ciudades y 100 de población.
     - Versión: 0.21.0.
  8. `garden_surprise`: Other.
     - Eras: Sun y Wonders.
     - Efecto: Super Pumpkin junto a un molino y 50–100 lil pumpkins.
     - Mínimos: 5 ciudades y 800 de población.
     - Versión: 0.21.0; corregido en 0.22.0 porque no se activaba.
  9. `dragon_from_farlands`: Other.
     - Eras: Chaos, Dark, Despair.
     - Efecto: 1 dragón que entra por el borde del mapa.
     - Mínimos: 10 ciudades y 3000 de población.
     - Versión: 0.21.0.
  10. `ash_bandits`: Other.
      - Eras: Ash.
      - Efecto: 15–30 bandidos.
      - Mínimos: 10 ciudades y 700 de población.
      - Versión: 0.21.0.
  11. `alien_invasion`: Other.
      - Eras: Moon (desde 0.21.1).
      - Efecto: 5–10 UFO desde el borde. En 0.51.1 se les aumentó la vida.
      - Mínimos: 10 ciudades y 1500 de población.
      - Versión: 0.21.0.
  12. `biomass`: Other. Changelog: "biomass monstrosity".
      - Eras: Ash.
      - Efecto: nido de biomasa sobre un edificio de ciudad y 20–30 bioblobs.
      - Mínimos: 10 ciudades y 700 de población.
      - Versión: 0.21.0.
  13. `tumor`: Other.
      - Eras: Moon.
      - Efecto: tumor sobre un edificio de ciudad y 20–30 monstruos tumor.
      - Mínimos: 10 ciudades y 700 de población.
  14. `wild_mage`: Other, premium_only.
      - Eras: todas salvo Hope.
      - Efecto: 1 evil mage.
      - Mínimos: 5 ciudades y 400 de población.
      - Versión: 0.9.0.
  15. `underground_necromancer`: Other, premium_only.
      - Eras: Dark y Despair.
      - Efecto: nigromante en una mina de ciudad y 5–25 esqueletos.
      - Mínimos: 4 ciudades y 200 de población.
      - Versión: 0.9.0.
  16. `mad_thoughts`: Other.
      - Eras: todas salvo Hope y Wonders.
      - Efecto: el 20 % de los ciudadanos de una ciudad de al menos 50 habitantes recibe el rasgo madness.
      - Mínimos: 5 ciudades y 150 de población.
      - Versión: 0.9.0.
  17. `greg_abominations`: Other.
      - Eras: Despair.
      - Efecto: 30–55 "greg" en una mina.
      - Mínimos: 3 ciudades y 1000 de población.
      - El código exige además una opción de depuración "Greg".
- El changelog de 0.21.0 lista un desastre llamado "moon horrors" que no tiene un ID con ese nombre en el código 0.51. Probablemente es el `tumor` (era Moon), pero es una inferencia. En 0.50.5 se corrigió que los desastres no aparecieran en el registro de historia del mundo — [Changelog](https://www.superworldbox.com/changelog)
- **Nubes** — [CloudLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/CloudLibrary.cs); [WorldBehaviourClouds.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/WorldBehaviourClouds.cs); [Changelog](https://www.superworldbox.com/changelog):
  - aparecen periódicamente; el intervalo depende de la era y es de 15 s por defecto;
  - el tipo se elige de la lista de la era;
  - las nubes normales (Clouds of Life) requieren la ley Clouds of Life;
  - las nubes consideradas desastre (lightning, rage, acid, lava, fire, snow, ash, magic) requieren Natural Disasters;
  - la lluvia normal no es desastre desde 0.21.0;
  - las de rayos generan rayos pequeños y medianos (0.22.0);
  - las de nieve congelan unidades (0.21.0).
- **Eventos de era** — [WorldAgeLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/WorldAgeLibrary.cs); [Actor.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/Actor.cs); [DropsLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/DropsLibrary.cs); [WorldBehaviourActionFire.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/WorldBehaviourActionFire.cs):
  - sequía en Sun; escarcha en Ice y Despair;
  - lluvia global y truenos en Tears;
  - daño a hidrofóbicos en Tears, Ice y Despair;
  - demonios por *rage* en Chaos; Cold Ones por la nieve sobre bebés en Despair; fire elementals desde el fuego en Sun.

  Los tres últimos requieren Other Disasters.
- **Plaga de ratas** — [WorldBehaviourActions.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/WorldBehaviourActions.cs); [ActionLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/ActionLibrary.cs); [Changelog](https://www.superworldbox.com/changelog):
  - los edificios en ruinas generan 2–4 ratas cada ~30–33 s si Animal Spawn está activa;
  - con la ley Rat King, las aglomeraciones de más de 20 ratas contagiosas pueden iniciar una plaga;
  - en 0.50.1 la plaga de ratas pasó a no iniciarse con los desastres naturales desactivados.
- **Monolitos**: si Evolution Events está activa, los Monolitos evolucionan o mutan hasta 3 criaturas cercanas. La wiki dice que actúan en el "mes del Monolito" (abril), en un radio de ~10 casillas — [BuildingMonolith.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/BuildingMonolith.cs); [Wiki Monolith and Evolution (extracto)](https://the-official-worldbox-wiki.fandom.com/wiki/Monolith_and_Evolution)
- **Clima, estaciones y día/noche** — [Steam, "New mechanic: Ages!"](https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/5070528176563019006); [WorldAgeManager.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/WorldAgeManager.cs); [WorldBehaviourTilesTemperatureFreeze.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/WorldBehaviourTilesTemperatureFreeze.cs); [WorldBehaviourTilesTemperatureUnFreeze.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/WorldBehaviourTilesTemperatureUnFreeze.cs):
  - el estudio descartó el ciclo día/noche y las estaciones porque el tiempo pasa demasiado rápido;
  - en 0.51 la "noche" es una superposición de oscuridad en eras con `overlay_darkness` (Dark, Moon y Despair). Encienden luces, y su intensidad se ajusta con la opción `age_night_effect`;
  - la temperatura del terreno funciona así: las cumbres se recongelan al azar cada 10–60 s salvo en Sun; Ice y Despair congelan el mundo; el resto de eras descongelan;
  - la ley Forever Cold impide descongelar.
- En 2026 se anunció, sin publicarse a diciembre, niebla de guerra y que "Kingdoms need to meet each other first before they can start wars" — [Steam Dev Update 2026-06-07](https://store.steampowered.com/news/app/1206560/view/669491979075191189)

### Inferences
- Age of Hope es una era "segura": ningún desastre puede salir en ella. Como la rueda por defecto tiene 4 ranuras de Hope de 8, un mundo con ajustes por defecto pasa aproximadamente la mitad del tiempo sin desastres espontáneos.
- La marca `premium_only` sugiere que meteorito, Hellspawn, Ice Ones, Wild Mage y Underground Necromancer solo ocurren con Premium en móvil. Es una inferencia; no se verificó cómo se aplica.
- Greg Abominations está en la práctica desactivado en el juego normal porque requiere una opción de depuración. Es una inferencia a partir del código.

### Gaps
- No se encontraron los nombres EN visibles actuales de los desastres en los registros del mundo (claves `disaster_*`), ni sus nombres ES.
- No se verificó si `premium_only` se aplica en PC, donde el juego es de pago, ni cómo se aplica en móvil.
- No se confirmó si la plaga de ratas exige a la vez la ley Rat King y Natural Disasters en 0.51. El código revisado muestra solo la condición de Rat King.

## 6. Dinámica ambiental: fuego, lava, vegetación, biomas, minerales, comida, erosión y congelación

### Takeaway
El mundo se actualiza con "comportamientos" periódicos:

- el fuego se propaga según la inflamabilidad de cada casilla y la era;
- la lava fluye, prende fuego y se enfría por niveles hasta volverse roca;
- los biomas se expanden sobre tierra y compiten entre sí;
- árboles, plantas y hongos se reproducen a intervalos fijos;
- los minerales brotan según el bioma;
- la costa se erosiona en arena;
- la congelación depende de la era.

Casi todos estos procesos se pueden activar o desactivar con World Laws.

### Cited Findings
- **Fuego** — [WorldBehaviourActionFire.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/WorldBehaviourActionFire.cs); [TopTileLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/TopTileLibrary.cs); [Changelog](https://www.superworldbox.com/changelog):
  - cada casilla en llamas intenta prender a sus vecinas con probabilidad `fire_chance` × bonificación de la era (Sun ×2);
  - valores de `fire_chance`: hierba 0,05; sabana 0,06; jungla 0,04–0,05; cultivos 0,4; biomas mágicos 0,02–0,03;
  - **no se propaga** en eras con lluvia (Tears) ni con Gaia's Covenant;
  - se apaga por tiempo o al azar, y el océano lo extingue;
  - las casillas quemadas pasan por "burned stages" que se recuperan con el tiempo y bloquean la expansión de biomas, salvo Infernal;
  - la esponja apaga edificios y árboles en llamas (0.50.5);
  - las unidades combaten el fuego, mejorado en 0.51.0.
- **Lava** — [TileLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/TileLibrary.cs); [WorldBehaviourActionLava.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/WorldBehaviourActionLava.cs); [LavaHelper.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/LavaHelper.cs); [Changelog](https://www.superworldbox.com/changelog):
  - hay cuatro niveles (lava0–lava3) que cambian de estado cada 30 s;
  - fluye hacia casillas más bajas;
  - prende fuego, descongela lo helado y daña edificios (40 % de su vida máxima);
  - daña a las unidades (150) y las prende;
  - la lava0 sin lava más caliente al lado se convierte en colinas (roca);
  - Eternal Lava detiene el enfriamiento y el flujo;
  - colinas, montañas e Infernal retienen la lava;
  - 0.51.0 corrigió que la lava destruya el estiércol y que Fire Proof y Heat Resistance protejan de su daño.
- **Expansión de biomas** — [WorldBehaviourActionBiomes.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/WorldBehaviourActionBiomes.cs); [Changelog](https://www.superworldbox.com/changelog):
  - requiere Grow Grass y no ocurre en invierno (Ice y Despair);
  - cada tick se revisan casillas (número de chunks × (velocidad base + bonificación de crecimiento de la era));
  - un bioma siempre conquista tierra desnuda;
  - con Biomes Overgrowth también invade otros biomas: con la misma fuerza hay un 5 % de probabilidad; si no, se resuelve con una tirada aleatoria ponderada por `grow_strength`;
  - los biomas favorecidos por la era hacen una segunda pasada;
  - atraviesa caminos de 1 casilla (0.14.0);
  - la lluvia sobre un bioma lo extiende (0.21.0);
  - cada tipo de gota extiende biomas concretos: agua para los de hierba, bendición para Enchanted, maldición para Corrupted, fuego para Infernal, powerup para Mushroom, ácido para Wasteland y café para Singularity.
- Terramorphing hace que los edificios de ciertas especies extiendan su bioma cada 8–16 s — [BuildingSpreadBiome.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/BuildingSpreadBiome.cs)
- **Vegetación** — [WorldLawLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/WorldLawLibrary.cs); [WorldBehaviourActions.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/WorldBehaviourActions.cs); [WorldAgeLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/WorldAgeLibrary.cs); [Changelog](https://www.superworldbox.com/changelog):
  - intervalos de reproducción: árboles 50 s, plantas 40 s, hongos 30 s; con las leyes "fast", 10 s;
  - "Random Seeds" hace brotar vegetación del bioma cada 10–20 s, salvo en Age of Sun;
  - la sequía (Sun) y la escarcha (Ice y Despair) arruinan cada 7–10 s hasta 5 árboles o plantas sensibles;
  - los arbustos de bayas crecen y se recargan; 0.51.0 corrigió que cargaran con bayas ya maduras;
  - desde 0.50.4 la vegetación viva hereda la edad del objeto de origen.
- **Minerales** — [WorldBehaviourActions.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/WorldBehaviourActions.cs); [BiomeLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/BiomeLibrary.cs); [Changelog](https://www.superworldbox.com/changelog):
  - con la ley de minerales, cada 2–5 s y por cada isla de tierra de más de 20 casillas, se intenta hacer brotar un depósito;
  - solo ocurre si no hay minerales en esa zona ni en las adyacentes, con hasta 1–3 intentos según el tamaño de la isla;
  - el tipo de depósito sale de la lista del bioma: stone, metals, silver, gems, bones, adamantine o mythril;
  - desde 0.14.0 las minas hacen aparecer minerales del bioma alrededor en lugar de dar recursos directos;
  - 0.50.5 y 0.50.6 corrigieron que los Lithotroph no se alimentaran de minerales.
- **Comida del entorno** — [TopTileLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/TopTileLibrary.cs); [TileLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/TileLibrary.cs); [Changelog](https://www.superworldbox.com/changelog):
  - las casillas aportan `food_resource`: herbs (la mayoría de biomas), wheat (Savanna), bananas (Jungle), mushrooms (Mushroom), evil_beets (Corrupted), peppers (Infernal), desert_berries (Desert), crystal_salt (Crystal), candy (Candy), lemons (Lemon) y pine_cones (Permafrost alto);
  - la tierra desnuda da **worms**, "Something to bite at least" según 0.21.0;
  - también hay campos de trigo (field) y arbustos de bayas.
- **Erosión**: cada 3–4 s, hasta 5 casillas de hierba o bioma junto al océano se convierten en arena. Requiere la ley Erosion — [WorldBehaviourActionErosion.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/WorldBehaviourActionErosion.cs)
- **Congelación y velocidad** — [TopTileLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/TopTileLibrary.cs); [TileLibrary.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/TileLibrary.cs); [Changelog](https://www.superworldbox.com/changelog):
  - el agua somera se congela en hielo, que se daña al caminar encima;
  - la tierra pasa a frozen (×0,8), la arena a snow_sand (×0,6) y colinas y montañas a nieve;
  - desde 0.51.0 la nieve y el permafrost ralentizan "a bit", y las adaptaciones a desierto, pantano y permafrost dan inmunidad a la ralentización del bioma correspondiente;
  - los charcos de ácido descongelan (0.22.0).
- **Creep**: sin Forever Creep, las casillas de tumor, biomasa, calabaza o cyber desconectadas de su núcleo se destruyen, hasta 3 por paso — [WorldBehaviourActionCreepDecay.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/WorldBehaviourActionCreepDecay.cs)

### Inferences
- El balance ecológico de un mundo por defecto lo deciden sobre todo la era, por el crecimiento de biomas y cultivos, la congelación y el fuego, y siete leyes: Grow Grass, Biomes Overgrowth, Random Seeds, Minerals, Erosion, Clouds of Life y Animal Spawn. Activar Gaia's Covenant y desactivar esas leyes congela el mapa. HerzMapper incluye un preset "gaia.txt" con exactamente esa combinación ([HerzMapper gaia.txt](https://github.com/IgnizGitHub/HerzMapper/blob/HEAD/assets/worldlaws/gaia.txt)).
- En la competencia entre biomas, el valor por defecto de `grow_strength` es 6 ([BiomeAsset.cs](https://github.com/hesitatesaaa/WorldBoxGameDecompiled/blob/main/BiomeAsset.cs)). Grass y los biomas de 0.50 (Birch, Maple, Rocklands, Garlic, Flower, Celestial, Clover, Singularity Swamp y Paradox) tienen 5 explícito. Los biomas clásicos, de Savanna a Wasteland, usan 6. Así que los clásicos tienden a imponerse ligeramente al invadir con Biomes Overgrowth. Es una inferencia sobre la tirada aleatoria y no se ha medido in-game.

### Gaps
- No se leyeron las constantes globales (SimGlobals) `fire_spread_time`, `fire_time`, `fire_stop_time` y `biomes_growth_speed`. Las velocidades absolutas de fuego y biomas quedan sin cuantificar.
- No se verificó qué recurso concreto suelta cada planta o árbol en 0.51, más allá de los cambios del changelog (gemas en cristal, herbs en flower buds).
- Volcanes, géiseres, grey goo y "Conway's Game of Life" son poderes divinos y quedan fuera del alcance. Solo se describe su efecto sobre la lava y el terreno.
