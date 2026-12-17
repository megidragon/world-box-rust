# Mecánicas de civilización de WorldBox – God Simulator (estado a diciembre de 2026, versión 0.51.x)

Nota de método (no es una sección): la versión publicada más reciente es la 0.51.2 en PC/Mac/Linux y la 0.51.4 en Android/iOS. Las fuentes oficiales son el changelog de superworldbox.com y los posts de Steam (obtenidos con la Steam News API). Los changelogs oficiales casi no traen listas de contenido, así que las listas completas (rasgos, complots, edificios, recursos, objetos) y sus valores salen de dos fuentes de la comunidad, que no son oficiales: (a) el volcado de IDs `names-0.51.2.json`, que declara `game_version: 0.51.2`, y (b) un repositorio con el código C# descompilado del juego, subido en octubre de 2026 y coherente con 0.51.x. Convenciones: `id_interno` en código; «Nombre EN» solo cuando el nombre en inglés aparece literalmente en notas oficiales, y en el resto «EN sin confirmar». No encontré ningún nombre oficial en español (ver Gaps).

## Reinos: formación, reyes y sucesión, capitales, rasgos/políticas, estandartes, estadísticas, rebeliones/independencia y muerte

### Takeaway
En 0.50 («Monolith Awakens», beta del 1-abr-2025) los reinos pasaron a ser «meta-objetos». Los gobierna un rey salido del clan real, con reglas de sucesión que dependen de los rasgos de cultura (ya no hay solo primogenitura). Las únicas «políticas» de reino (kingdom traits) son de impuestos, más el rasgo «Grin Mark». Los reinos se fracturan o estallan al morir el rey sin heredero, pierden ciudades por rebeliones (complot `rebellion`) y por conquista, y la 0.51.0 «ArmyBox» (11-sep-2025) añadió la huida de reyes, el registro de fundadores y gobernantes pasados, y más estadísticas.

### Cited Findings
- **Versión vigente:** Android e iOS 0.51.4 «SteadyBox» (25-may-2026, solo estabilidad). Antes, 0.51.3 «StableBox» (15-may-2026): parche de seguridad y traducciones (el español pasó del 92% al 100%). PC, macOS y Linux siguen en 0.51.2 «ArmyBoxing» (12-sep-2025) — [Changelog oficial](https://www.superworldbox.com/changelog)
- **0.50.0 «Monolith Awakens» (1-abr-2025, beta abierta en Steam):** tardó «más de 2 años» y añadió subespecies, genes, idiomas, religiones, familias, rasgos de clan, murallas («Walls»), «Ages upgrade», UI nueva, gráficas y posesión de unidades — [Changelog oficial](https://www.superworldbox.com/changelog). El post de lanzamiento general es «Monoliths have awakened! Update 0.50.5 is live!» (12-jun-2025) — [Steam 0.50.5](https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/1802354289564347)
- **Próxima actualización, no publicada:** el «Dev Update: Meta Control and ChessBox» (7-jun-2026) dice que está «85%» hecha. Anuncia Meta Control (controlar un reino, ciudad, cultura, religión, idioma, clan, subespecie, ejército, alianza o familia, con niebla de guerra y órdenes de construir o talar), el modo «ChessBox» como world law, que «los reinos tendrán que conocerse antes de poder empezar guerras», un rework de granjas y cadáveres que se pudren. Nada de esto figura en el changelog oficial hasta la 0.51.4 — [Steam Dev Update 2026-06-07](https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/1834602721196557); [Changelog oficial](https://www.superworldbox.com/changelog)
- **Qué es un reino:** toda unidad pertenece a un reino, incluidas las salvajes (manada de lobos, bandidos, neutrales). `KingdomAsset` define el tipo de facción; el tipo `civ` «funda ciudades, hace guerras, tiene líder» — [Docs modding: Kingdoms](https://github.com/MarkamiBox/worldbox-modding-box/blob/main/src/content/en/nml/28-kingdoms.md)
- **Constantes de formación** (código descompilado): `min_people_for_civilization = 2`, `new_civilization_range = 20`, `nomad_check_far_city_range = 20` — [SimGlobalAsset.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/SimGlobalAsset.cs)
- **Expansión:** el rey tiene la decisión `king_check_new_city_foundation`. Exige capital, que ninguna ciudad del reino esté sin población y una zona libre; entonces funda la ciudad y traslada parte de la población de la ciudad de origen — [BehKingCheckNewCityFoundation.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/BehKingCheckNewCityFoundation.cs); [ProfessionLibrary.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/ProfessionLibrary.cs). Desde 0.50, «Kings and Leaders now participate in claiming new lands» — [Steam SneakBox Cultures](https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/5963414363405876891). En 0.50.2, los reyes y líderes niños también reclaman tierras — [Changelog oficial](https://www.superworldbox.com/changelog)
- **Al coronar un rey** (`setKing`): pasa a la profesión King, se suma al contador de reyes y a la lista de gobernantes, recibe el evento de felicidad `become_king` y el reino intenta fijar su clan real — [Kingdom.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/Kingdom.cs). Un rey sin clan funda uno nuevo, y uno de más de 45 años tiene un 5% de probabilidad por chequeo de ganar el rasgo `golden_tooth` — [KingdomBehCheckKing.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/KingdomBehCheckKing.cs). En 0.51.0 se corrigió que el rey dejara de ser guerrero al coronarse o fundar reino — [Changelog oficial](https://www.superworldbox.com/changelog)
- **Sucesión, historia:** en 0.21.0, al morir el rey heredaba el miembro más anciano de su clan en el reino — [Changelog oficial](https://www.superworldbox.com/changelog). En 0.50, los rasgos de cultura sustituyen el sistema «only-primogeniture» y las leyes de sucesión «pueden variar e incluso combinarse» — [Steam SneakBox Royal Clans](https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/6211118320241768761)
- **Sucesión, regla actual:** el heredero sale del clan real, entre miembros aptos para gobernar del mismo reino que no sean ya rey (`fitToRule`) — [SuccessionTool.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/SuccessionTool.cs); [Clan.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/Clan.cs). Por defecto se ordenan por edad, el mayor primero. Los rasgos de cultura cambian el orden — [ListSorters.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/ListSorters.cs):
  - `ultimogeniture`: el más joven primero.
  - `diplomatic_ascension`: mayor diplomacia.
  - `warriors_ascension`: mayor *warfare*.
  - `fames_crown`: mayor renombre.
  - `golden_rule`: más monedas de oro.
  - `patriarchy` / `matriarchy`: priorizan varones o mujeres y se combinan con los anteriores.
- **Sin heredero en el clan real** — [KingdomBehCheckKing.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/KingdomBehCheckKing.cs):
  - Si el reino tiene una sola ciudad, el líder de la capital pasa a rey.
  - Si tiene más, entra en «caos»: cada ciudad no capital con líder se hace reino propio (log «kingdom fractured») y el reino abandona su alianza.
  - Si no hay clan real, el rey se elige entre los líderes de ciudad por «tirada» de atributos (`getKingFromLeaders`).
  - Con el rasgo de cultura `unbroken_chain`, o con la world law de rebeliones desactivada, el reino recurre a los líderes antes de fracturarse — [EntireGameCode.txt](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Documents/EntireGameCode.txt)
- **«Shattered Crown» (EN confirmado):** con el rasgo de cultura `shattered_crown` y rebeliones activas, al suceder un rey los demás miembros del clan real se reparten ciudades no capitales como reinos nuevos (log «kingdom shattered») — [KingdomBehCheckKing.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/KingdomBehCheckKing.cs). En 0.51.0 estos eventos priorizan a miembros del clan que ya viven en esas ciudades. En 0.50.5, en una fractura por muerte del clan gobernante, el reino también deja su alianza — [Changelog oficial](https://www.superworldbox.com/changelog)
- **Rey niño:** −50 de opinión de otros reinos hacia un reino con rey bebé, y −50 de lealtad en sus ciudades si el rey tiene menos de 18 años — [OpinionLibrary.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/OpinionLibrary.cs); [LoyaltyLibrary.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/LoyaltyLibrary.cs)
- **Capital:** recibe +1000 de lealtad, así que en la práctica no se rebela — [LoyaltyLibrary.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/LoyaltyLibrary.cs). Desde 0.50.3 no hay escisiones de cultura, religión o idioma en capitales. Desde 0.51.0 los reyes intentan huir de una ciudad antes de que caiga — [Changelog oficial](https://www.superworldbox.com/changelog). La huida tiene entradas de log `king_fled_capital` y `king_fled_city` — [names-0.51.2.json](https://github.com/mcittkmims/worldbox-mcp/blob/main/docs/coverage/names-0.51.2.json)
- **Máximo de ciudades:** `civ_base_cities` de la especie + la estadística `cities` del rey, con mínimo 1 — [Kingdom.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/Kingdom.cs). Valor por defecto 4; elfos 3, enanos 3 y orcos 4 explícitos en el código — [EntireGameCode.txt](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Documents/EntireGameCode.txt). El changelog 0.14.1 daba humanos 3→5, orcos 2→4, elfos 1→3 y enanos 1→3; el dato de humanos contradice el código actual — [Changelog oficial](https://www.superworldbox.com/changelog)
- **Exceso de ciudades:** cada ciudad no capital pierde 25 de lealtad por cada ciudad que supere el máximo — [LoyaltyLibrary.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/LoyaltyLibrary.cs)
- **Kingdom traits (políticas):** en 0.51.2 son solo cinco — [KingdomTraitLibrary.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/KingdomTraitLibrary.cs); [names-0.51.2.json](https://github.com/mcittkmims/worldbox-mcp/blob/main/docs/coverage/names-0.51.2.json):
  - `tax_rate_local_high` (impuesto local 0,7) y `tax_rate_local_low` (0,2), grupo `local_tax`, opuestos entre sí.
  - `tax_rate_tribute_high` (tributo 0,7) y `tax_rate_tribute_low` (0,2), grupo `tribute`, opuestos entre sí.
  - `grin_mark`, grupo `fate`, se desbloquea con un logro. «Grin Mark» aparece en el changelog como rasgo — [Changelog oficial](https://www.superworldbox.com/changelog)
  - Los grupos son `fate`, `local_tax`, `miscellaneous` y `tribute`. La documentación de modding confirma que el vanilla solo los usa para tasas de impuestos — [Docs modding: Kingdom traits](https://github.com/MarkamiBox/worldbox-modding-box/blob/main/src/content/en/nml/39-kingdom-traits.md)
  - Tasas base: `base_tax_rate_local = 0.5` y `base_tax_rate_tribute = 0.5` — [SimGlobalAsset.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/SimGlobalAsset.cs). Los elfos traen por defecto las dos tasas bajas — [EntireGameCode.txt](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Documents/EntireGameCode.txt)
- **Estandartes y colores:**
  - Desde 0.21.0 los nombres de reino en el mapa muestran su estandarte — [Changelog oficial](https://www.superworldbox.com/changelog)
  - Desde 0.22.0 hay 88 juegos de colores (antes 83), compartidos con las culturas — [Changelog oficial](https://www.superworldbox.com/changelog); en 0.51.2 hay 88 entradas en `kingdom_colors_library` — [names-0.51.2.json](https://github.com/mcittkmims/worldbox-mcp/blob/main/docs/coverage/names-0.51.2.json)
  - Desde 0.50.5 los estandartes muestran ganadores y perdedores de guerras. Desde 0.51.0 cada especie tiene colores preferidos para sus meta-objetos — [Changelog oficial](https://www.superworldbox.com/changelog). La 0.51.0 también trajo el modo de estandarte completo o mínimo — [Steam 0.51.0 ArmyBox](https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/1810503566418247)
- **Estadísticas e historia** — [Changelog oficial](https://www.superworldbox.com/changelog):
  - 0.50.5: lista de reyes pasados y estadísticas joined/left/moved/migrated.
  - 0.50.4: desglose por subespecie.
  - 0.51.0: desglose por religión, cultura e idioma, kill count en todas las ventanas de meta-objetos, registro de muertes de líderes, y renombrar un reino actualiza sus entradas históricas.
  - Desde 0.50 hay gráficas para todos los meta-objetos — [Steam Families, Genealogy, Graphs](https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/5410576585148467304)
  - Logs de mundo relacionados: `kingdom_new`, `kingdom_destroyed`, `kingdom_fractured`, `kingdom_shattered`, `kingdom_royal_clan_new/changed/dead`, `king_new/dead/killed/left`, `log_city_revolted` y `total_war_started` — [names-0.51.2.json](https://github.com/mcittkmims/worldbox-mcp/blob/main/docs/coverage/names-0.51.2.json)
- **Poder y supremacía:** cada 2 s se calcula `power = guerreros×2 + ciudades×5 + 1`. El más alto es el reino «supremo» y el siguiente, el «segundo» — [EntireGameCode.txt](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Documents/EntireGameCode.txt) (DiplomacyManager). El supremo da +100 de lealtad a sus ciudades y el segundo +50. Con 3 o más reinos, los demás tienen −100 de opinión hacia el supremo — [LoyaltyLibrary.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/LoyaltyLibrary.cs); [OpinionLibrary.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/OpinionLibrary.cs)
- **Renombre (renown):** desde 0.50.4 las guerras acumulan renombre según lo que pasa en ellas. Desde 0.50.5 hace falta 50 de renombre para iniciar guerras y 60 para crear alianzas. Desde 0.51.0 las alianzas ganan renombre de las guerras — [Changelog oficial](https://www.superworldbox.com/changelog)
- **Rebelión (complot `rebellion`, categoría diplomacia):**
  - Lo inicia un líder de ciudad que no sea rey. Requisitos: nivel ≥2, 15 de oro, stewardship ≥6 y warfare ≥5.
  - Condiciones: reino con más de una ciudad y con capital; reino con más de 15 años (`rebellions_min_age`); líder no pacifista; ciudad no capital e infeliz (lealtad < 0); al menos 10 guerreros en la ciudad, y no menos que los de la capital × (1 − 0,1 × nº de ciudades infelices); que no haya otra rebelión en curso contra ese reino; y, si el reino tiene ≤6 ciudades, que tenga más ciudades que su máximo — [PlotsLibrary.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/PlotsLibrary.cs); [SimGlobalAsset.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/SimGlobalAsset.cs)
  - Efecto: la ciudad se convierte en reino nuevo y empieza una guerra de tipo `rebellion`. Los aliados del reino viejo con buena opinión se unen como atacantes. Se suman las ciudades de los demás conspiradores y, al azar, ciudades vecinas infelices hasta un tope de min(máx. ciudades del nuevo reino, ciudades del viejo / 3) — [DiplomacyHelpersRebellion.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/DiplomacyHelpersRebellion.cs)
- **Otras vías de independencia:** existen los tipos de guerra `rebellion` e `inspire` (ambos marcados como rebelión y terminables con complot de paz) — [WarTypeLibrary.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/WarTypeLibrary.cs). También el rito religioso `rite_of_dissent` → complot `cause_rebellion`; ver la sección de guerra — [ReligionTraitLibrary.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/ReligionTraitLibrary.cs)
- **Fallos de rebelión corregidos:** 0.50.3 arregló que los reyes «could start a rebellion… against themselves», y 0.51.0 que el «rite of rebellion» hiciera rebelarse una capital enemiga — [Changelog oficial](https://www.superworldbox.com/changelog)
- **Personalidades de rey y líder:** `administrator`, `balanced`, `diplomat`, `militarist` y `wildcard` — [names-0.51.2.json](https://github.com/mcittkmims/worldbox-mcp/blob/main/docs/coverage/names-0.51.2.json). Ajustan con estadísticas `personality_*` cuán agresivo o diplomático juega el reino — [Docs modding: Kingdoms](https://github.com/MarkamiBox/worldbox-modding-box/blob/main/src/content/en/nml/28-kingdoms.md)
- **Decisiones del rey (lista parcial):** `king_check_new_city_foundation`, `king_change_kingdom_language`, `king_change_kingdom_culture` y otras truncadas en el extracto — [ProfessionLibrary.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/ProfessionLibrary.cs)
- **Estado de los wikis:**
  - worldbox.fandom.com tiene 26 artículos, con la última edición de contenido en 2024 — [API worldbox.fandom](https://worldbox.fandom.com/api.php?action=query&meta=siteinfo&siprop=statistics&format=json)
  - super-worldbox.fandom.com tiene 36 artículos — [API super-worldbox.fandom](https://super-worldbox.fandom.com/api.php?action=query&meta=siteinfo&siprop=statistics&format=json)
  - worldbox.wiki.gg responde «401 Not authorized» — [worldbox.wiki.gg](https://worldbox.wiki.gg/)

### Inferences
- Un reino «muere» cuando se queda sin ciudades (destruidas, capturadas o absorbidas en fracturas). Eso explica el log `kingdom_destroyed` y la lógica de `destroyCity`/`removeFromCurrentKingdom`, pero no encontré la función exacta que lo elimina.
- La 0.50 cambió el eje del poder del «rey más viejo» a clanes + cultura: quien tiene el clan real y qué rasgos de sucesión tiene la cultura determina la estabilidad (fractura/shatter frente a `unbroken_chain`).
- No hay «niveles de reino». El tamaño viable lo marca el máximo de ciudades (especie + estadística `cities` del rey); superarlo hunde la lealtad y habilita rebeliones.

### Gaps
- No se pudo confirmar el nombre en inglés de la mayoría de IDs: el changelog solo cita algunos y los wikis están inaccesibles o desactualizados. Tampoco el nombre oficial en español: no hay acceso a los ficheros de localización del juego.
- Sin confirmar: cómo se elige una nueva capital cuando se pierde la anterior, y el valor `civ_base_cities` actual de los humanos.
- Las funciones de este repositorio descompilado no están fechadas por versión. Por los cambios de 0.51.0 que refleja (`grin_mark` en metas, libros por biblioteca 10→5) se infiere que corresponde a 0.51.x.

## Ciudades: fundación, crecimiento y niveles, zonas y fronteras, lealtad/felicidad, límites de población, migración, captura y destrucción

### Takeaway
Una ciudad crece por zonas (TileZones) y por la mejora de casas y ayuntamiento (no existen «niveles de ciudad»). Su población máxima es la suma de plazas de vivienda, su lealtad es la suma de 29 calculadores y su captura se decide por puntos de presencia de unidades enemigas frente a las torres. Desde 0.50.3 solo las culturas xenófobas arrasan ciudades de otras especies; las demás las capturan.

### Cited Findings
- **Fundación:**
  - Los reyes fundan colonias (ver la sección Reinos). En 0.5.148 «kingdoms will try to make new colonies far from existing borders on farmable soil» — [Changelog oficial](https://www.superworldbox.com/changelog)
  - Hacen falta al menos 2 personas para una civilización — [SimGlobalAsset.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/SimGlobalAsset.cs)
  - En 0.50.3 se corrigió que unidades se asentaran en biomas sin adaptación — [Changelog oficial](https://www.superworldbox.com/changelog)
  - En 0.51.0 se empezó a registrar los fundadores de ciudad — [Changelog oficial](https://www.superworldbox.com/changelog)
- **Plantillas de construcción** (`city_build_orders`): `build_order_basic`, `build_order_basic_2` y `build_order_advanced` — [names-0.51.2.json](https://github.com/mcittkmims/worldbox-mcp/blob/main/docs/coverage/names-0.51.2.json). Humanos, elfos, orcos y enanos usan la avanzada — [EntireGameCode.txt](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Documents/EntireGameCode.txt). En 0.50.5 todas las civilizaciones animales pasaron a poder construir el set completo — [Changelog oficial](https://www.superworldbox.com/changelog)
- **Zonas y fronteras:**
  - Los líderes tienen la decisión `claim_land` — [ProfessionLibrary.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/ProfessionLibrary.cs)
  - El rasgo de cultura `expansionists` (EN «Expansionist» aparece en el changelog) altera la anexión de zonas — [EntireGameCode.txt](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Documents/EntireGameCode.txt). En 0.51.0 se corrigió que reclamara zonas de océano y montaña — [Changelog oficial](https://www.superworldbox.com/changelog)
  - Reclamar una zona da 5 monedas (`coins_for_zone`), y las fronteras de una ciudad vacía se encogen (`empty_city_borders_shrink_time = 3`) — [SimGlobalAsset.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/SimGlobalAsset.cs)
  - La ciudad tiene una tarea `border_shrink` — [names-0.51.2.json](https://github.com/mcittkmims/worldbox-mcp/blob/main/docs/coverage/names-0.51.2.json)
  - En 0.22.0 se ajustó cómo crecen las zonas. En 0.51.0 el «border bucket» ya no invade otras ciudades y se corrigió el «border stealing» con la world law desactivada — [Changelog oficial](https://www.superworldbox.com/changelog)
- **Máximo de casas:** nº de zonas (×2 con `dense_dwellings`, ÷3 con `solitude_seekers`, ×3 con `hive_society`) + el `max_houses` de los edificios: hoguera, pozo, estatua y muñeco de entrenamiento +3; templo y ayuntamiento +2; muelle pesquero +1 — [EntireGameCode.txt](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Documents/EntireGameCode.txt) (`recalculateMaxHouses`); [BuildingLibrary.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/BuildingLibrary.cs)
- **Población máxima:** igual a la suma de plazas de vivienda (`housing_total`); con la world law `civ_limit_population_100` se topa en 100 — [City.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/City.cs). En 0.50.2 las parejas pueden tener el primer hijo sin casa y se ajustaron los límites de vivienda para bebés — [Changelog oficial](https://www.superworldbox.com/changelog)
- **Crecimiento sin «niveles de ciudad»:** la progresión es física — tienda → casa 0…5 y ayuntamiento 0…2, con requisitos de población y nº de edificios (ver la sección Edificios) — [BuildOrderLibrary.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/BuildOrderLibrary.cs)
- **Lealtad:** una ciudad es «feliz» si su lealtad es ≥0 (`isHappy`) — [City.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/City.cs). Desde 0.51.0 se recalcula por intervalo — [Changelog oficial](https://www.superworldbox.com/changelog). Los 29 calculadores de `LoyaltyLibrary` — [LoyaltyLibrary.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/LoyaltyLibrary.cs):
  - **Rey y líder:**
    - `king_diplomacy`: + diplomacia del rey + 2 × stewardship.
    - `leader_diplomacy`: − (diplomacia + 2 × stewardship) del líder; un líder fuerte es menos leal.
    - `leader_loyalty`: estadística `loyalty_traits` del líder + modificador de rasgos líder↔rey.
    - `mood`: estadística `loyalty_mood` del líder.
    - `king_rule`: + años de reinado (entre 5 y 40).
    - `loyalty_baby_king`: −50 si el rey tiene menos de 18 años.
  - **Tamaño y posición frente a la capital:**
    - `population`: ±min(|diferencia con la capital|/3, 30); negativo si la ciudad es más grande que la capital.
    - `zones`: ±min(|diferencia|/20, 5).
    - `distance`: −distancia a la capital / 10.
    - `capital`: +1000 para la capital.
    - `close_to_capital`: +20 si limita con la capital.
    - `connected_to_capital`: +20 si está conectada, −35 si no.
    - `cities`: −25 por cada ciudad sobre el máximo.
  - **Tiempo y contexto:**
    - `new_city`: (15 − edad) × 5.
    - `new_kingdom`: (5 − edad del reino) × 5.
    - `superior_enemies`: hasta +50 si los enemigos son más poderosos.
    - `new_conquest`: (10 − años desde la última conquista) × 30, para todas las ciudades del conquistador.
    - `part_of_kingdom`: (10 − años en el reino) × 10.
    - `supreme_kingdom`: +100; `second_best_kingdom`: +50.
    - `loyalty_world_era`: bonificación de la era.
  - **Identidad frente a la capital:**
    - `culture`: +15 / −25. `language`: +15 / −20. `religion`: +15 / −30.
    - `species`: −25 si la especie difiere de la capital (−5 con líder xenófilo).
    - `subspecies`: ±15.
    - `clan`: +30 si el líder es del clan del rey, −20 si no.
    - `opinion_patriarchy` / `opinion_matriarchy`: −50 si el sexo del rey contradice la cultura.
  - **Historia de estos calculadores:** se introdujeron en 0.21.0: bonus por conquista reciente, por reino supremo, por años de reinado y chequeo de clan — [Changelog oficial](https://www.superworldbox.com/changelog). En 0.50.3 se añadió −40 si las especies difieren y el líder es xenófobo — [Changelog oficial](https://www.superworldbox.com/changelog)
- **Felicidad** (eventos relevantes para civilización):
  - `become_king`, `become_leader`, `conquered_city`, `was_conquered`, `lost_city`, `lost_capital`, `razed_city`, `razed_capital`, `destroyed_city`, `kingdom_fell_apart`, `just_rebelled`, `just_started_war`, `just_won_war`, `just_lost_war`, `just_made_peace`, `paid_tax`, `just_read_book`, `wrote_book`, `just_finished_plot`, `lost_crown`, `just_found_house` / `just_lost_house`, `slept_outside`, `starving` — [names-0.51.2.json](https://github.com/mcittkmims/worldbox-mcp/blob/main/docs/coverage/names-0.51.2.json)
  - Desde 0.50, las unidades reaccionan a lo que les pasa (tristeza, ira, berrinches) — [Steam anuncio 0.50](https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/1794014851391259)
  - La 0.51.0 añadió eventos de tristeza por perder o arrasar una ciudad o capital, y otro para xenófobos cuando se destruye una ciudad — [Changelog oficial](https://www.superworldbox.com/changelog)
- **Migración** — [Changelog oficial](https://www.superworldbox.com/changelog):
  - Los «Handsome migrants» (la 0.51.0 los convirtió en estado `handsome migrant`) se unen de inmediato a ciudades (0.50.5).
  - Llegan con la cultura, religión e idioma de la ciudad (0.50.3) y no migran a ciudades sin adaptación (0.50.3).
  - No llegan si se alcanzó el límite poblacional de la subespecie (0.50.4) ni a aldeas sin comida suficiente (0.51.0).
  - En 0.51.0 se corrigió la mudanza a la ciudad de una pareja muerta.
- **Captura** — [City.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/City.cs); [ProfessionLibrary.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/ProfessionLibrary.cs):
  - Cada unidad civilizada de un reino enemigo dentro de la ciudad suma puntos de captura. Pueden capturar los guerreros, los reyes y los líderes (`can_capture`).
  - Cada torre de vigilancia terminada suma 10 puntos por tick al dueño.
  - El reino dominante acumula `capture_ticks` hasta 100 y ejecuta `finishCapture`: el rey huye, la ciudad se une al captor (en guerras con aliados, al bando principal), se retiran sus soldados y se disparan los eventos de felicidad.
  - La regla «al bando principal» viene de 0.21.0 — [Changelog oficial](https://www.superworldbox.com/changelog)
- **Arrasamiento y destrucción** — [Changelog oficial](https://www.superworldbox.com/changelog):
  - 0.50.3: «only xenophobic cultures will kill other species and destroy cities; others will capture cities instead».
  - 0.50.4: una ciudad se destruye si al ser atacada no tiene unidades dentro y no puede ser capturada.
  - 0.51.0: la destrucción se evalúa por intervalo.
  - `destroyCity` quita al líder, disuelve el ejército, libera zonas y vacía el almacén de objetos — [City.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/City.cs)
  - Las aldeas abandonadas encogen hasta desaparecer; la 0.51.0 corrigió casos en que no lo hacían — [Changelog oficial](https://www.superworldbox.com/changelog)
- **Líder de ciudad:**
  - Se elige primero entre miembros del clan real (ordenados por las reglas de sucesión de la cultura), luego entre miembros de otros clanes y, si no hay, entre ciudadanos por tirada de atributos (los favoritos tiran 2 dados extra).
  - Un líder sin clan funda uno — [CityBehCheckLeader.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/CityBehCheckLeader.cs)
  - Decisiones del líder: `leader_change_city_language`, `leader_change_city_culture`, `leader_change_city_religion` y `claim_land` — [ProfessionLibrary.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/ProfessionLibrary.cs)
  - La lista de líderes pasados llegó en 0.50.5 — [Changelog oficial](https://www.superworldbox.com/changelog)
- **Abastecimiento interno:** una ciudad con cultura y más de una ciudad en el reino envía excedentes (por encima de `supply_bound_give`) a otra ciudad del reino que esté por debajo de `supply_bound_take`. Lo hace cada 30 s × el multiplicador del líder, con un mínimo de 10 s — [CityBehSupplyKingdomCities.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/CityBehSupplyKingdomCities.cs)
- **Informes de estado de ciudad:** `food_none`, `food_running_out`, `food_plenty`, `gold_none`, `wood_none`, `stone_none`, `metal_none`, `many_homeless`, `many_children`, `happy` y `unhappy` — [names-0.51.2.json](https://github.com/mcittkmims/worldbox-mcp/blob/main/docs/coverage/names-0.51.2.json)

### Inferences
- Para que una ciudad periférica no se rebele conviene: misma cultura, religión e idioma que la capital; conexión territorial con la capital; un líder del clan del rey; un rey longevo y diplomático; y no superar el máximo de ciudades.
- La rotación de líderes de ciudad depende de los clanes; las ciudades cuyos líderes no son del clan real arrastran −20 de lealtad.

### Gaps
- Sin confirmar: el umbral de opinión «buena» y la fórmula exacta de reparto de nuevas zonas (radio de claim, coste en tiempo).
- No hay un «nivel» de ciudad visible en la UI que pudiera confirmar; si existe, no aparece en el código consultado.

## Edificios: lista completa, función y mejoras

### Takeaway
En 0.51.2 los edificios de ciudad son:
- **Comunes:** hoguera, almacén (stockpile), pozo, muñeco de entrenamiento, estatua, mina y molino en 2 niveles.
- **Por raza** (estilo propio de humanos, elfos, orcos y enanos): tienda, casa (6 niveles), ayuntamiento (3 niveles), muelle pesquero → muelle, torre de vigilancia, cuartel, templo, biblioteca y mercado.

Otras 49 arquitecturas (civilizaciones animales y otras) generan versiones estilizadas de esos edificios, en general sin mejoras. Las murallas de 0.50 no son un edificio que construyan las ciudades. Los costes son (madera, piedra, metales comunes, oro).

### Cited Findings
- **Inventario de tipos** (618 IDs en total): `bonfire`, `stockpile` (+ variantes `_fireproof`/`_acidproof`), `well`, `training_dummy`, `statue`, `mine`, `windmill_<raza>_0/1`, `tent_<raza>`, `house_<raza>_0…5`, `hall_<raza>_0…2`, `fishing_docks_<raza>`, `docks_<raza>`, `watch_tower_<raza>`, `barracks_<raza>`, `temple_<raza>`, `library_<raza>`, `market_<raza>` (solo human/elf/orc/dwarf), además de variantes `_civ_<especie>` para 49 arquitecturas — [names-0.51.2.json](https://github.com/mcittkmims/worldbox-mcp/blob/main/docs/coverage/names-0.51.2.json)
- **`ConstructionCost(madera, piedra, metales comunes, oro)`:** el orden de los parámetros está confirmado en el código — [ConstructionCost.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/ConstructionCost.cs)
- **Edificios comunes** (todas las civilizaciones) — [BuildingLibrary.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/BuildingLibrary.cs):
  - `bonfire`: corazón de la ciudad. Coste 0, no arde, +3 casas, produce comida del bioma (`produce_biome_food`). En 0.10.0 pasó a ser donde «nacen» las culturas — [Changelog oficial](https://www.superworldbox.com/changelog)
  - `stockpile`: almacén de recursos (`storage`). Coste 0; las variantes ignífuga y antiácido existen como IDs aparte. Versión de introducción sin confirmar.
  - `well`: coste (0, 20, 1, 5), +3 casas. Las unidades van a reponer energía (tarea `replenish_energy`) — [EntireGameCode.txt](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Documents/EntireGameCode.txt). Introducido en 0.5.155; en 0.51.0 se corrigió que casi no bebieran de los pozos — [Changelog oficial](https://www.superworldbox.com/changelog)
  - `training_dummy`: coste (5, 0, 0, 5), +3 casas, hasta 3 por ciudad, colocados junto al cuartel. Los guerreros entrenan con ellos y ganan experiencia — [EntireGameCode.txt](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Documents/EntireGameCode.txt)
  - `statue`: coste (0, 5, 0, 25), +3 casas. Su límite sube con el rasgo de cultura `statue_lovers` (valor 4) — [EntireGameCode.txt](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Documents/EntireGameCode.txt). Las estatuas llegaron en 0.5.155, con 6 nuevas en 0.10.0 — [Changelog oficial](https://www.superworldbox.com/changelog)
  - `mine`: coste (0, 0, 0, 15). Habilita hasta 5 mineros (`miner`). Introducida en 0.2.90, con gráficos nuevos en 0.21 — [Changelog oficial](https://www.superworldbox.com/changelog)
  - Molino `windmill_0`, coste (5, 0, 0, 5), mejorable a `windmill_1`, coste (0, 5, 5, 30). Almacén solo de comida; requiere suelo cultivable y habilita a los granjeros — [EntireGameCode.txt](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Documents/EntireGameCode.txt). Fue visual en 0.12, se escaló en niveles en 0.14 y desde 0.14 su destrucción hace perder el trigo — [Changelog oficial](https://www.superworldbox.com/changelog)
- **Edificios por raza** (valores de humanos; orcos, elfos y enanos clonan la estructura con su arte) — [BuildingLibrary.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/BuildingLibrary.cs):
  - **Viviendas:**
    - `tent_human`: coste (1, 0, 0, 0), 3 plazas, felicidad de vivienda 5. Mejora a `house_human_0`.
    - `house_human_0`: 3 plazas, coste madera 5. `house_human_1`: 4 plazas, coste madera 4.
    - `house_human_2`: 4 plazas, coste piedra 5; desde aquí ya no arde.
    - `house_human_3`: 5 plazas, piedra 10. `house_human_4`: 6 plazas, piedra 15. `house_human_5`: 7 plazas, coste (0, 20, 2, 10).
    - `loot_generation` sube de 1 a 6 y `housing_happiness` de 6 a 11 según el nivel.
  - **Ayuntamiento** (`hall_human_0/1/2`, «hall»): almacén, 5 / 8 / 12 plazas, felicidad 10 / 15 / 20, produce comida de bioma, 3 espacios de libros y +2 casas. Costes: (10, 5, 0, 0), (0, 10, 1, 20) y (0, 15, 1, 100).
  - **Muelles:** `fishing_docks_human` cuesta (10, 0, 0, 0), solo barcos de pesca, y mejora a `docks_human`, que cuesta (10, 6, 0, 0) y produce barcos de pesca, de comercio y de transporte.
  - `watch_tower_human`: daño 50, 1 objetivo, área 1, coste (0, 20, 1, 5). Se coloca en la frontera y también ataca edificios.
  - `barracks_human`: coste (0, 5, 2, 15).
  - `temple_human`: coste (0, 10, 2, 30), +2 casas.
  - `library_human`: coste (0, 10, 2, 30), 5 espacios de libros.
  - `market_human`: coste (10, 5, 2, 100), inflamable.
- **Cronología de los edificios por raza** — [Changelog oficial](https://www.superworldbox.com/changelog):
  - Docks y barcos de comercio y pesca: 0.6.187. Fishing docks: 0.14.0.
  - Torres de vigilancia: 0.10.0 («They Protec but They Also Attac»).
  - Pozo, templo, estatuas y cuartel: 0.5.155. Tiendas: 0.5.155 («units will build tents first when they settle»).
  - Límite de libros: bajado en 0.51.0 de 10 a 5 en biblioteca (para el ayuntamiento la línea está truncada: «5->»; el código dice 3).
- **Funciones descubiertas en el código** — [EntireGameCode.txt](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Documents/EntireGameCode.txt):
  - El cuartel divide a la mitad el temporizador de aparición de guerreros (que además se reduce con el *warfare* del líder).
  - Las unidades van al cuartel a reparar equipo (`repair_equipment`).
  - Las torres suman 10 puntos de captura defensivos por tick, y su límite sube con el rasgo de cultura `tower_lovers` (+4) y la estadística `bonus_towers` del líder.
- **Requisitos de la plantilla avanzada** (límite, población, nº de edificios, zonas mínimas) — [BuildOrderLibrary.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/BuildOrderLibrary.cs); firma de parámetros en [CityBuildOrderAsset.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/CityBuildOrderAsset.cs):
  - Base: hoguera, almacén y `hall_0` (este exige hoguera); casas y tiendas sin límite fijo, con control de límite de casas.
  - Molino: población 6 y 5 edificios; mejora con población 40 y 10 edificios.
  - Muelle: hasta 5, desde 2 edificios.
  - Pozo: población 20 y 10 edificios, requiere ayuntamiento. Mina: 20 y 10, requiere `hall_0`.
  - Torre: 30 y 10. Biblioteca: 50 y 15. Mercado: 60 y 15.
  - Estatua: 70 y 15, requiere `hall_1`.
  - Cuartel: 50 / 16 / 20 zonas, requiere `hall_1`.
  - Muñecos: hasta 3, con 50 / 16 / 20, requieren cuartel.
  - Templo: 90 / 20 / 20 zonas, requiere `hall_1` y estatua.
- **Mejoras escalonadas** — [BuildOrderLibrary.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/BuildOrderLibrary.cs):
  - Ayuntamiento 0→1: exige `house_1`, población 30 y 8 edificios.
  - Ayuntamiento 1→2: exige estatua, mina y cuartel, población 100 y 20 edificios.
  - Casas: 0→1 con `hall_0`; 1→2 y 2→3 con `hall_1`; 3→4 y 4→5 con `hall_2`.
- **Plantillas básicas:** la `basic` no tiene mejoras de casa o ayuntamiento ni mercado. La `basic_2` tampoco tiene estatua ni pozo — [BuildOrderLibrary.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/BuildOrderLibrary.cs)
- **Otras 49 arquitecturas:** sus edificios se generan clonando los de una arquitectura «objetivo», con material propio (p. ej. «jelly»), inflamabilidad y resistencia al ácido propias, y no son mejorables (salvo muelle pesquero → muelle). Las torres pueden disparar proyectiles propios — [BuildingLibrary.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/BuildingLibrary.cs). En 0.51.1 se corrigió que las torres alienígenas dispararan flechas en vez de bolas de plasma, y en 0.51.0 los edificios de los acid blobs pasaron a ser a prueba de ácido — [Changelog oficial](https://www.superworldbox.com/changelog)
- **Caminos:**
  - Los hacen constructores de carreteras (`road_builder`) y cada tramo paga 1 moneda — [SimGlobalAsset.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/SimGlobalAsset.cs)
  - Usar caminos depende del rasgo de cultura `roads`, que humanos y enanos tienen por defecto — [EntireGameCode.txt](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Documents/EntireGameCode.txt)
  - Los caminos se deterioran fuera de las zonas de aldea (0.5.148) y hay puentes desde 0.8.2 — [Changelog oficial](https://www.superworldbox.com/changelog)
- **Granjas:** los granjeros convierten casillas en campo (`field`; +1 moneda por campo, por siembra y por abono) y siembran y cosechan trigo — [EntireGameCode.txt](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Documents/EntireGameCode.txt); [SimGlobalAsset.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/SimGlobalAsset.cs). Hay un «farm rework» anunciado y aún no publicado — [Steam Dev Update 2026-06-07](https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/1834602721196557)
- **Murallas («Walls», 0.50.0):** en 0.51.0 «walls can sustain more damage now» y se arregló que las unidades atravesaran muros y escaparan de «wall prisons»; se citan los tipos «wall of evil» y «ancient walls» — [Changelog oficial](https://www.superworldbox.com/changelog). No hay ningún edificio de muralla en la lista de 618 edificios — [names-0.51.2.json](https://github.com/mcittkmims/worldbox-mcp/blob/main/docs/coverage/names-0.51.2.json)

### Inferences
- Las murallas son, con toda probabilidad, un tipo de casilla o elemento colocado con poderes divinos, no algo que construyan las ciudades (por su ausencia en el catálogo de edificios).
- El mercado y el templo parecen sobre todo hitos de progreso (requisitos y casas extra); no encontré lógica específica de «mercado» (sin uso de `type_market` en el código) ni de «templo» más allá de vivienda.

### Gaps
- Sin confirmar: la función real del mercado y del templo; los costes y plazas exactos de las variantes orca, élfica y enana; la versión en que apareció el almacén (stockpile) y el mercado.
- No hay nombres oficiales en inglés o español confirmados para «stockpile», «market» o «training dummy» en notas oficiales (cero menciones en el changelog).

## Profesiones/trabajos, recursos y economía (comercio, barcos, impuestos, uso del oro)

### Takeaway
En 0.51.2 hay 5 «profesiones» (nothing, unit/civil, warrior, king, leader) y 13 trabajos ciudadanos asignados por cupos según las necesidades de la ciudad. Desapareció el herrero (blacksmith/metalsmith) como oficio: fabricar equipo es una decisión de cualquier adulto con casa. Hay 39 recursos (estratégicos, comida, ingredientes, recetas y oro). El dinero circula como «loot» ganado al trabajar, impuesto local al líder y tributo al rey.

### Cited Findings
- **Profesiones** (`professions`): `nothing`, `unit` (civil), `warrior`, `king` y `leader` — [names-0.51.2.json](https://github.com/mcittkmims/worldbox-mcp/blob/main/docs/coverage/names-0.51.2.json). Los guerreros, reyes y líderes pueden capturar ciudades. Decisiones del guerrero: `warrior_try_join_army_group`, `check_warrior_limit`, `city_walking_to_danger_zone`, decisiones de capitán (`warrior_army_captain_waiting`, …), `warrior_army_follow_leader`, `check_warrior_transport` y `warrior_train_with_dummy` — [ProfessionLibrary.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/ProfessionLibrary.cs)
- **Los 13 trabajos ciudadanos** (`citizen_job_library`) — [CitizenJobLibrary.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/CitizenJobLibrary.cs); [names-0.51.2.json](https://github.com/mcittkmims/worldbox-mcp/blob/main/docs/coverage/names-0.51.2.json):
  - `builder`: constructor.
  - Recolectores: `gatherer_bushes` (bayas), `gatherer_herbs` (hierbas) y `gatherer_honey` (miel).
  - `farmer`: granjero; no apto para rey ni líder.
  - `hunter`: cazador.
  - `woodcutter`: leñador.
  - `miner`: minero en edificio mina. `miner_deposit`: minero de vetas en superficie.
  - `road_builder`: constructor de caminos.
  - `cleaner`: limpia ruinas. `manure_cleaner`: limpia excrementos.
  - `attacker`: plazas de guerrero.
- **Reparto de cupos** — [EntireGameCode.txt](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Documents/EntireGameCode.txt):
  - Constructores si hay obras (hasta 3).
  - Recolectores según la escasez de comida (1 si hay >100 de comida, hasta 10 si hay ≤20).
  - Granjeros solo si hay molino. Mineros (≤5) si hay mina. Más leñadores si la madera es ≤15. 1 cazador.
  - Guerreros solo con la world law `civ_army` activa, más de 15 adultos y comida suficiente. El máximo es adultos × (`civ_base_army_multiplier`, 0,35 por defecto + estadística `army` del líder + *warfare* del líder × 2/100) — [City.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/City.cs)
  - Los niños trabajan desde los 8 años (`child_work_age`) — [SimGlobalAsset.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/SimGlobalAsset.cs)
- **Oficios retirados:** el metalsmith («convert ore into metals») y el blacksmith («make items») se añadieron en 0.5.155 — [Changelog oficial](https://www.superworldbox.com/changelog). No existen en la lista de trabajos 0.51.2 — [names-0.51.2.json](https://github.com/mcittkmims/worldbox-mcp/blob/main/docs/coverage/names-0.51.2.json). Ahora la fabricación es la decisión `make_items`: adulto, con casa, dentro de su ciudad y con recursos en el almacén; enfriamiento de 90; el icono sigue siendo «iconCitizenJobBlacksmith» — [EntireGameCode.txt](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Documents/EntireGameCode.txt)
- **Pesca y comercio** no son oficios: los hacen barcos.
  - Barcos de pesca, de comercio y de transporte salen del muelle — [BuildingLibrary.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/BuildingLibrary.cs). La ciudad produce un barco cada 10 s si tiene muelle — [CityBehProduceBoat.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/CityBehProduceBoat.cs)
  - Cada acción de comercio añade 5 de oro al inventario del barco — [BehBoatMakeTrade.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/BehBoatMakeTrade.cs)
  - Historia: 0.6.187: «trading boats will move between docks and generate gold», «fishing boats will generate food». 0.22.9: solo unidades del mismo reino usan sus barcos y mejoró el transporte. 0.50.4: los barcos aparcados embarcan a las unidades con más ganas. 0.51.0: se destruyen si se les empuja sobre montañas — [Changelog oficial](https://www.superworldbox.com/changelog)
- **Los 39 recursos** — [names-0.51.2.json](https://github.com/mcittkmims/worldbox-mcp/blob/main/docs/coverage/names-0.51.2.json); [ResourceLibrary.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/ResourceLibrary.cs):
  - **Estratégicos:** `wood`, `stone`, `common_metals`, `silver`, `mythril`, `adamantine`, `gems`, `bones`, `leather`, `dragon_scales` y `fertilizer`.
  - **Moneda:** `gold` (máx. 999).
  - **Ingrediente:** `wheat`.
  - **Comida natural:** `berries`, `bananas`, `coconut`, `crystal_salt`, `desert_berries`, `evil_beets`, `mushrooms`, `peppers`, `herbs`, `fish`, `candy`, `worms`, `snow_cucumbers`, `celestial_avocado`, `pine_cones`, `lemons`, `meat` y `honey`.
  - **Recetas de cocina urbana:**
    - `bread` = trigo. `ale` = trigo ×3. `pie` = carne + trigo.
    - `sushi` = pescado + hierbas. `burger` = carne + pan + hierbas.
    - `jam` = bayas + hierbas (×2). `cider` = bayas ×3. `tea` = hierbas.
  - **Nombres confirmados en el changelog:** muchos aparecen tal cual, p. ej. «common metals», «crystal salt», «pine cones», «snow cucumbers», «desert berries» y «evil beets» — [Changelog oficial](https://www.superworldbox.com/changelog)
- **Producción por raza** (`production`): humanos pan y pastel; elfos pan, mermelada, sushi y sidra; orcos pan, hamburguesa y té; enanos pan y cerveza — [EntireGameCode.txt](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Documents/EntireGameCode.txt). Cada ciclo produce población/10 + 1 unidades, o un mínimo si hay poco stock, consumiendo ingredientes del almacén — [CityBehProduceResources.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/CityBehProduceResources.cs)
- **Efectos de la comida:** nutrición, salud, maná, estamina, felicidad y experiencia; algunos alimentos dan rasgos o estados (detalle fuera de alcance) — [ResourceLibrary.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/ResourceLibrary.cs)
- **Comida de bioma:** la hoguera y el ayuntamiento producen comida específica del bioma (0.14.0) — [Changelog oficial](https://www.superworldbox.com/changelog)
- **Minería:** depósitos `mineral_stone`, `mineral_metals`, `mineral_gold`, `mineral_silver`, `mineral_mythril`, `mineral_adamantine`, `mineral_gems` y `mineral_bones` — [names-0.51.2.json](https://github.com/mcittkmims/worldbox-mcp/blob/main/docs/coverage/names-0.51.2.json)
- **Monedas («loot») por trabajo:** camino 1, zona 5, campo 1, siembra 1, abono 1, mina 1, limpieza 1 y construcción 6. Además, `min_coins_before_city_food = 5` e `item_repair_cost_multiplier = 0.5` — [SimGlobalAsset.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/SimGlobalAsset.cs)
- **Impuestos** (decisión `give_tax`) — [BehActorGiveTax.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/BehActorGiveTax.cs):
  - El ciudadano entrega «loot × tasa local» al líder y se queda el resto como dinero propio.
  - El líder paga «loot × tasa de tributo» al rey; de lo que le queda, el 50% va al almacén de la ciudad como oro y el otro 50% es su dinero.
  - El rey se queda todo. Sin líder, el ciudadano se lo queda todo.
  - Se dispara el evento `paid_tax`.
- **Usos del oro y del dinero:**
  - Costes de construcción en oro (ver la sección Edificios).
  - Coste de complots: 15–1000 — [PlotsLibrary.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/PlotsLibrary.cs). En 0.50.4 los ritos mágicos pasaron a costar «significativamente más oro» — [Changelog oficial](https://www.superworldbox.com/changelog)
  - Fabricar objetos (la unidad paga el coste de su bolsillo) — [ItemCrafting.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/ItemCrafting.cs)
  - Sucesión por riqueza con `golden_rule` — [ListSorters.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/ListSorters.cs)
  - Fuegos artificiales festivos: 10 — [SimGlobalAsset.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/SimGlobalAsset.cs)
- **Saqueo y botín** — [Changelog oficial](https://www.superworldbox.com/changelog):
  - 0.50.2: los recursos que se obtienen de animales y muertes son proporcionales al peso.
  - 0.50.3: quien mata a otra unidad se queda todos sus recursos, y los guerreros fuera de las fronteras no vuelven a depositar.
  - 0.51.0: rebalanceo de drops; el dragón suelta huesos, carne y escamas; se arregló el cuero.

### Inferences
- La economía es «de bolsillos»: el oro se acumula en manos de los ciudadanos, el líder y el rey, y en el almacén de la ciudad. Las tasas de los kingdom traits deciden cuánto sube hacia arriba, y la riqueza del rey importa para la sucesión con `golden_rule` y para pagar complots.
- No hay comercio entre ciudades por tierra más allá del abastecimiento interno del reino; el «comercio» con oro lo generan los barcos de comercio.

### Gaps
- Sin confirmar: cómo se descarga el oro del barco de comercio en la ciudad, y la fórmula de `loot_generation` de las casas (tarea `BehGenerateLootFromHouse`).
- No hay nombres oficiales EN/ES para los trabajos en notas oficiales (salvo «miner», «farmers» y «warriors», mencionados de pasada).

## Objetos y equipamiento: armas, armaduras, accesorios, fabricación, materiales, modificadores y legendarios

### Takeaway
Hay 12 grupos de objetos y 111 IDs de objeto (incluidas armas naturales y proyectiles de barco). Los ciudadanos fabrican equipo en casa pagando oro de su bolsillo más recursos de la ciudad, y prefieren el tipo de arma de su cultura. La calidad la marcan el material (madera → adamantio) y los modificadores con 5 rangos (rango 4 = épico, rango 5 = legendario), además de modificadores especiales (fuego, hielo, veneno, eterno, maldito, runa divina).

### Cited Findings
- **Grupos de objetos:** `amulet`, `armor`, `axe`, `boots`, `bow`, `firearm`, `hammer`, `helmet`, `ring`, `spear`, `staff` y `sword` — [names-0.51.2.json](https://github.com/mcittkmims/worldbox-mcp/blob/main/docs/coverage/names-0.51.2.json)
- **Escala de materiales** (`equipment_value`) — [ItemLibrary.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/ItemLibrary.cs):
  - Madera 1, piedra 10, cobre 10, bronce 15, plata 20, hierro 30, acero 40, mitril 50 y adamantio 70; cuero y hueso valen 5.
  - Cobre, bronce, hierro y acero consumen `common_metals` (1–4). Plata, mitril y adamantio consumen su propio recurso. Los accesorios (anillo, amuleto) piden además 1 gema.
  - Las piezas de cuero cuestan 1 cuero; el anillo y el amuleto de hueso, 1 hueso + 1 gema.
  - Ejemplos de espada: madera +1 daño, hierro +6 daño, adamantio +10 daño, +15% crítico y +35 maná.
- **Armas especiales** (y su coste) — [ItemLibrary.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/ItemLibrary.cs):
  - `flame_sword`: 2 escamas de dragón.
  - `flame_hammer`: 3 escamas de dragón; se desbloquea con logro.
  - `ice_hammer`: 10 mitril + 2 gemas; logro.
  - `necromancer_staff`: 2 mitril + 3 gemas.
  - `shotgun`: 10 adamantio + 5 mitril; logro.
  - `alien_blaster`: 10 adamantio + 20 gemas; logro.
  - Además: `evil_staff`, `white_staff`, `druid_staff` y `plague_doctor_staff`. En 0.51.0 el bastón de médico de la peste ganó el hechizo cure — [Changelog oficial](https://www.superworldbox.com/changelog)
- **Fabricación** — [ItemCrafting.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/ItemCrafting.cs); [EntireGameCode.txt](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Documents/EntireGameCode.txt):
  - La decisión `make_items` lleva al ciudadano a su casa, donde intenta 1 arma y hasta 5 piezas de equipo.
  - El subtipo de arma viene de la preferencia cultural (50% de probabilidad si la cultura tiene armas especiales) o del pool por defecto.
  - Solo fabrica objetos con `equipment_value` mayor que el que ya lleva y si la ciudad tiene el recurso (mínimo de 10–15 en almacén para muchos metales).
  - El objeto viejo va al almacén de la ciudad. La unidad paga el coste en monedas y la ciudad descuenta los recursos.
  - Los intentos (calidad) se basan en `item_making_skill` de la especie, más `weaponsmith_mastery` / `armorsmith_mastery` (+5) de la cultura.
- **Reparación:** la decisión `repair_equipment` lleva al cuartel — [EntireGameCode.txt](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Documents/EntireGameCode.txt). En 0.51.0 se corrigió que las unidades «rarely repair equipment» — [Changelog oficial](https://www.superworldbox.com/changelog)
- **Almacén de equipo de la ciudad:** existe desde 0.14.0 («city now has item equipment inventory»), con capacidad ampliada entonces por «culture tech» — [Changelog oficial](https://www.superworldbox.com/changelog). Hoy `maximum_items = 15` — [EntireGameCode.txt](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Documents/EntireGameCode.txt). Los ciudadanos pueden tomar objetos de la ciudad (`try_to_take_city_item`) — [EntireGameCode.txt](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Documents/EntireGameCode.txt)
- **Modificadores:** cada familia tiene 5 rangos. Los rangos 2–3 son «Rare», el 4 «Epic» y el 5 «Legendary»; las rarezas son `r0_normal`, `r1_rare`, `r2_epic` y `r3_legendary` — [ItemModifierLibrary.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/ItemModifierLibrary.cs); [names-0.51.2.json](https://github.com/mcittkmims/worldbox-mcp/blob/main/docs/coverage/names-0.51.2.json):
  - **Con rangos:**
    - `power`: daño +2…+5.
    - `truth`: diplomacia +2…+5.
    - `protection`: armadura +4…+7.
    - `speed`: velocidad +3…+6.
    - `balance`: crítico +15%…+30%.
    - `health`: salud +100…+250.
    - `finesse`: velocidad de ataque y de movimiento; «finesse» está confirmado en el changelog.
    - `mastery`: *warfare* +2…+5.
    - `knowledge`: inteligencia +2…+7.
    - `sharpness`: daño +2…+10 y multiplicador de crítico; «sharpness» está confirmado en el changelog.
  - **Especiales:**
    - `flame`: quema e inmuniza contra el fuego.
    - `ice`: congela e inmuniza contra el frío.
    - `stun`, `slowness` y `poison`.
    - `eternal`: rango 5.
    - `cursed`: un objeto maldito no se cambia al fabricar.
    - `divine_rune`: rango 5.
  - **Cambios de versión:** 0.51.0 corrigió que «finesse item modifier not giving stats» y que «sharpness modifier will not stack its critical chance» — [Changelog oficial](https://www.superworldbox.com/changelog)
- **Cambios en 0.50:** «Items got an upgrade! You can favorite them and track who's holding onto them» y llegó la «Loot rain» — [Steam anuncio 0.50](https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/1794014851391259)
- **Cómo se obtienen y conservan los objetos** — [Changelog oficial](https://www.superworldbox.com/changelog):
  - Los objetos de enemigos caídos van al que los mató (0.22.3).
  - Al morir una unidad dentro de las fronteras, sus objetos van al almacén de la ciudad (0.50.6).
  - Se cambia de equipo tras matar (0.50.1).
  - Los ladrones ya no roban objetos malditos (0.50.2).
  - La lluvia corrosiva elimina objetos malditos y destruye también los eternos y favoritos (0.51.0).
  - Al robar con una unidad poseída, siempre intenta llevarse equipo (0.51.0).
- **Preferencias culturales** (más en la sección social): `axe_lovers`, `sword_lovers`, `bow_lovers`, `hammer_lovers` y `spear_lovers`, y `craft_flame_weapon`, `craft_ice_weapon`, `craft_evil_staff`, `craft_white_staff`, `craft_necro_staff`, `craft_druid_staff`, `craft_doctor_staff`, `craft_shotgun` y `craft_blaster` — [CultureTraitLibrary.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/CultureTraitLibrary.cs)

### Inferences
- Un objeto «legendario» es, en la práctica, uno que recibe modificadores de rango 5 (o los especiales `eternal` / `divine_rune`). Las armas únicas dependen de que la cultura tenga el rasgo `craft_*` y de recursos raros (escamas de dragón, mitril, adamantio).
- La calidad media del equipo de un reino depende de tener mina, del acceso a metales y gemas, del oro de los ciudadanos (impuestos bajos ayudan) y de los rasgos de herrería de la cultura.

### Gaps
- Sin confirmar: el significado exacto del primer parámetro de `setCost` (probablemente monedas), las probabilidades de cada rango de modificador y los nombres oficiales EN/ES de los objetos y modificadores (los nombres de objeto se generan con plantillas que incluyen el nombre de ciudad, reino, cultura o rey enemigo).

## Ejércitos y guerra, diplomacia, alianzas, opiniones y complots (plots)

### Takeaway
Las guerras nacen sobre todo de complots (`new_war`) de reyes con renombre ≥50 y ejércitos mayores que el del objetivo, o de poderes divinos (spite, whisper of war). Se acaban con un complot de paz del atacante tras 10 años y dejan 5 años de tregua. En 0.51.0 los ejércitos son meta-objetos con capitán. Las alianzas se crean, amplían y disuelven por complots. La diplomacia es la suma de 24 modificadores de opinión. Hay 28 complots en 9 categorías, incluidos 15 ritos religiosos.

### Cited Findings
- **Ejércitos:**
  - 0.51.0: «Armies are now a meta object: favorite, select, and overview them! Captains now rally troops more effectively» — [Steam 0.51.0 ArmyBox](https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/1810503566418247)
  - Cada ciudad con guerreros crea un ejército con un guerrero al azar como capitán — [CityBehCheckArmy.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/CityBehCheckArmy.cs)
  - Se guarda el historial de capitanes (hasta 30) — [Army.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/Army.cs)
  - 0.51.0: los capitanes esperan a sus unidades antes de salir; la salida ya no se cancela por deseo de reproducción o socialización; los guerreros con orden de ataque no hacen acciones aleatorias; el comandante «olvidaba» guiar al ejército (corregido) — [Changelog oficial](https://www.superworldbox.com/changelog)
  - 0.50.3: los guerreros siguen más de cerca al líder del ejército — [Changelog oficial](https://www.superworldbox.com/changelog)
  - El rasgo de cultura `conscription_male_only` / `conscription_female_only` limita el reclutamiento por sexo — [EntireGameCode.txt](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Documents/EntireGameCode.txt)
- **Tamaño del ejército:** ver la fórmula de guerreros en la sección de trabajos. Desde 0.22.0, si se desactiva el hambre en las world laws desaparece el límite de ejército por comida — [Changelog oficial](https://www.superworldbox.com/changelog)
- **Tipos de guerra** (5) — [WarTypeLibrary.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/WarTypeLibrary.cs); [names-0.51.2.json](https://github.com/mcittkmims/worldbox-mcp/blob/main/docs/coverage/names-0.51.2.json):
  - `normal` («conquest»): arrastra a las alianzas y se termina con complot.
  - `spite`: guerra total del atacante contra todos; sin alianzas.
  - `rebellion`: rebelión; terminable con complot.
  - `inspire`: rebelión; terminable con complot.
  - `whisper_of_war`: arrastra alianzas; viene del poder «whisper of war».
  - Desde 0.21.0 el poder spite provoca una «hateful total war» y una gota de friendship saca a un reino de una guerra al azar — [Changelog oficial](https://www.superworldbox.com/changelog)
  - 0.51.0 añadió un log de mundo para guerras iniciadas con spite — [Changelog oficial](https://www.superworldbox.com/changelog)
- **Por qué empieza una guerra** (complot `new_war`; rey, nivel ≥3, *warfare* ≥6, 20 de oro, renombre del reino ≥50) — [PlotsLibrary.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/PlotsLibrary.cs); [DiplomacyHelpers.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/DiplomacyHelpers.cs):
  - La guerra tiene que ser «necesaria»: el reino tiene ciudades y capital, han pasado más de 5 años desde la última guerra, no está en guerra, tiene más de 10 guerreros, y tiene 4 o más ciudades o una población ≥60% del máximo.
  - Bloqueos: la cultura `serenity_now` o un rey `pacifist`, y que otro rey aliado ya esté tramando una guerra.
  - Objetivo: el reino neutral más cercano con ciudades y capital, con 5 años o más de edad, con un ejército (o el de su alianza) no mayor que el propio, con capital alcanzable, sin guerra mutua en los últimos 5 años y hacia el que no se tenga buena opinión.
  - Contexto: 0.51.0 hizo que los complots de guerra ocurran más a menudo, y 0.21.0 trajo el «new war mechanic. More detailed wars» con bandos, duración y muertos — [Changelog oficial](https://www.superworldbox.com/changelog)
- **Paz:** el complot `attacker_stop_war` (rey, nivel ≥4, diplomacia ≥8, 20 de oro) permite al atacante terminar una guerra de más de 10 años si el tipo lo permite. Tras la guerra hay +100 de opinión mutua («truce») durante 5 años — [PlotsLibrary.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/PlotsLibrary.cs); [OpinionLibrary.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/OpinionLibrary.cs); [SimGlobalAsset.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/SimGlobalAsset.cs)
- **Batallas y asedios:** no hay un sistema de asedio aparte. La toma de ciudades se hace por puntos de captura (ver Ciudades). Los informes de guerra incluyen `war_fresh`, `war_quiet`, `war_long`, `war_full_on_battle`, `war_high_casualties` y `war_attackers/defenders_getting_captured` — [names-0.51.2.json](https://github.com/mcittkmims/worldbox-mcp/blob/main/docs/coverage/names-0.51.2.json)
- **Estadísticas de guerra** — [Changelog oficial](https://www.superworldbox.com/changelog):
  - 0.22.0: la ventana de guerra colorea los números según qué bando lleva ventaja.
  - 0.50.4: las guerras acumulan renombre, se ordenan por renombre y se cuentan los atacantes y defensores que abandonaron.
  - 0.50.5: los ganadores y perdedores aparecen en los estandartes.
  - El código reparte fracciones del renombre de la guerra (100%, 20% y 5%) entre los participantes, incluidos los ejércitos (`army.addRenown(..., 0.05f)`); qué objeto recibe cada fracción está sin confirmar — [EntireGameCode.txt](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Documents/EntireGameCode.txt)
- **Alianzas** — [PlotsLibrary.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/PlotsLibrary.cs); [DiplomacyHelpers.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/DiplomacyHelpers.cs):
  - Se introdujeron en 0.21.0 con niveles (nivel 1: +5 guerreros máximos; nivel 2: +1 al límite de torres; nivel 3: +10% de armadura; nivel 4: +10% de daño; nivel 5: +1 al nivel máximo de unidad) — [Changelog oficial](https://www.superworldbox.com/changelog)
  - `alliance_create` (rey, nivel ≥5, 20 de oro, renombre ≥60): reino sin alianza ni enemigos, no supremo y con 3 años o más desde su última alianza; busca un reino con buena opinión que limite con él o, si ambos son pequeños (≤2 ciudades) y aislados, aunque no limiten.
  - `alliance_join` (nivel ≥2, 5 de oro, diplomacia ≥5, renombre ≥50): se une a una alianza sin guerras que comparta frontera, o cualquiera si el reino es pequeño y aislado.
  - `alliance_destroy` (nivel ≥5, 15 de oro): solo el reino supremo o el segundo, en una alianza con 10 años o más, sin nuevos miembros en 10 años y con un poder ≥2× el del resto del mundo.
  - En 0.21.1 los reinos pequeños pasaron a unirse a alianzas aunque no tuvieran frontera, y en 0.51.0 las alianzas ganan renombre con las guerras — [Changelog oficial](https://www.superworldbox.com/changelog)
- **Opiniones entre reinos** (24 calculadores) — [OpinionLibrary.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/OpinionLibrary.cs):
  - **Reyes:**
    - `opinion_king`: + diplomacia del rey del otro reino.
    - `opinion_kings_mood`: + estadística `opinion` del rey propio.
    - `opinion_loyalty_traits`: modificador de rasgos entre reyes.
    - `opinion_baby_king`: −50 si el rey del otro reino es bebé.
  - **Poder y territorio:**
    - `opinion_is_supreme`: −100 hacia el reino supremo, con 3 o más reinos.
    - `opinion_borders`: −25 si las fronteras están cerca, +25 si no.
    - `opinion_far_lands`: +60 si las capitales están en islas distintas; 0.51.0 corrigió que funcionara al revés.
    - `opinion_zones`: hasta −20 si el otro tiene más zonas.
    - `opinion_power`: + (poder del otro − propio)/10 si el otro es más fuerte.
  - **Guerra y paz:**
    - `opinion_in_war`: −500 entre enemigos.
    - `opinion_same_wars`: +50 si luchan en el mismo bando.
    - `opinion_peace_time`: crece con los años de paz.
    - `opinion_truce`: +100 durante la tregua.
    - `opinion_in_alliance`: +30.
  - **Identidad:**
    - `opinion_species`: +15 entre la misma especie, −10 entre distintas.
    - `opinion_subspecies`: ±10.
    - `opinion_culture`, `opinion_religion` y `opinion_language`: ±15 cada uno.
    - `opinion_clan`: +40 si los reyes comparten clan, −40 si no.
    - `opinion_ethnocentric_guard`: −50.
    - `opinion_xenophobic`: −50 hacia otra subespecie principal.
    - `opinion_xenophiles`: +20.
    - `opinion_world_era`: bonificación de la era.
  - Comparativa histórica: en 0.21.1 el clan daba 40, especie distinta −50, misma especie +15 y fronteras cercanas −25 — [Changelog oficial](https://www.superworldbox.com/changelog)
- **Complots** (28; categorías `diplomacy`, `culture`, `language`, `religion`, `plots_others`, `rites_wrathful`, `rites_summoning`, `rites_merciful` y `rites_various`) — [names-0.51.2.json](https://github.com/mcittkmims/worldbox-mcp/blob/main/docs/coverage/names-0.51.2.json); [PlotCategoryLibrary.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/PlotCategoryLibrary.cs):
  - Se introdujeron en 0.21.0: «Clan members could have plans to start wars, poison their kings, create alliances, etc.» — [Changelog oficial](https://www.superworldbox.com/changelog)
  - Cada complot define quién puede iniciarlo (rey, líder, miembro de clan), mínimos de atributos y de nivel, renombre, coste en oro, progreso necesario, condiciones de inicio y de continuidad, y si el jugador puede forzarlo — [Docs modding: Religion traits](https://github.com/MarkamiBox/worldbox-modding-box/blob/main/src/content/en/nml/34-religion-traits.md)
  - Cambios recientes: 0.50.1 sombrea los complots imposibles y pide más progreso para terminarlos; 0.50.3 rebaja requisitos y alarga los complots de libros; 0.50.6 hace más raras las escisiones de meta-objetos; 0.51.0 ajusta nombres de complots — [Changelog oficial](https://www.superworldbox.com/changelog)
- **Lista de complots con requisitos** (nivel / oro / otros) — [PlotsLibrary.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/PlotsLibrary.cs):
  - **Diplomacia:**
    - `rebellion`: 2 / 15; líder.
    - `new_war`: 3 / 20; rey, renombre 50.
    - `alliance_create`: 5 / 20; rey, renombre 60.
    - `alliance_join`: 2 / 5; renombre 50.
    - `alliance_destroy`: 5 / 15.
    - `attacker_stop_war`: 4 / 20; diplomacia 8.
  - **Otros:** `new_book`: 10 / 200, inteligencia 3, progreso 200. Lo inicia un rey, un líder o un miembro de clan; exige ciudad con cultura, idioma y espacio de libros libre.
  - **Cultura:**
    - `new_culture`: 1 / 0, inteligencia 2; unidad sin cultura con memoria avanzada.
    - `culture_divide`: 5 / 20, inteligencia 6; líder; cultura con 1000 personas o más y 500 años o más, sin `legacy_keepers`.
  - **Idioma:**
    - `new_language`: 1 / 0, inteligencia 3; unidad sin idioma con comunicación avanzada.
    - `language_divergence`: 5 / 15, inteligencia 8; el idioma nuevo copia los rasgos.
  - **Religión:**
    - `new_religion`: 5 / 25, inteligencia 8; con cultura e idioma, memoria avanzada y cultura con 5 o más miembros.
    - `religion_schism`: 5 / 15, inteligencia 6.
  - **Ritos coléricos:**
    - `summon_meteor_rain`: 13 / 1000. `summon_earthquake`: 13 / 600. `summon_thunderstorm`: 13 / 500.
    - `summon_stormfront`: 13 / 200. `summon_hellstorm`: 13 / 300.
    - `big_cast_madness`: 11 / 600. `big_cast_slowness`: 11 / 150. `cause_rebellion`: 12 / 400.
  - **Ritos de invocación:** `summon_demons` 13 / 300, `summon_angles` 12 / 200, `summon_skeletons` 13 / 150 y `summon_living_plants` 13 / 400 (con ≤100 plantas vivas).
  - **Ritos misericordiosos:** `big_cast_coffee` 9 / 100 y `big_cast_bubble_shield` 11 / 200.
  - **Ritos varios:** `clan_ascension` 7 / 100, inteligencia 5. Solo un rey que sea jefe de su clan, con religión, rasgo `evil`, un reino de 500 o más personas y subespecie no «pure». Hace evolucionar la unidad, todo su clan pasa a la nueva subespecie y el clan recibe `mark_of_becoming`.
  - Los ritos coléricos y de invocación exigen tener enemigos y se dirigen contra una ciudad enemiga. Tras el rito puede ejecutarse una transformación del mundo (`afterRiteWorldTransform`).
- **Umbrales de escisión** (constantes): `people_before_meta_divide = 1000` y `years_before_meta_divide = 500` — [SimGlobalAsset.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/SimGlobalAsset.cs). En 0.50.5 solo las unidades «ambitious» e «inspired» quieren escindir y las escisiones exigen metas antiguas y populosas — [Changelog oficial](https://www.superworldbox.com/changelog)

### Inferences
- El ciclo típico es: crecimiento hasta ≥4 ciudades o ≥60% de capacidad; renombre ≥50; complot de guerra contra el vecino más débil con mala opinión; conquista por presencia de tropas; paz (complot del atacante tras más de 10 años, o agotamiento); 5 años de tregua.
- La opinión −500 entre enemigos y +100 en tregua hace que las relaciones dependan mucho del historial reciente. Compartir clan real (+40), cultura, religión e idioma (+15 cada uno) es la base de las alianzas.
- Las alianzas son «estado de facto» (+30 de opinión, se unen a las guerras normales), pero los «niveles de alianza» de 0.21 no aparecen en el código actual.

### Gaps
- Sin confirmar oficialmente: la eliminación de los niveles de alianza y de clan de 0.21. El código 0.51.x no contiene ninguna referencia a `AllianceLevel` o `ClanLevel`, pero ninguna nota oficial lo anuncia.
- Sin confirmar: el umbral exacto de «opinión buena» y los nombres EN/ES visibles de los complots. El changelog usa «ascension plot» (`clan_ascension`), «rite of rebellion» (probablemente `cause_rebellion` o `rite_of_dissent`, sin confirmar) y «book plots».

## Sistemas sociales: clanes, familias, culturas, religiones, idiomas, libros y otros meta-objetos

### Takeaway
En 0.51.2 hay 15 tipos de meta-objeto (alliance, army, city, clan, culture, family, item, kingdom, language, plot, religion, subspecies, unit, war, world). Clanes (29 rasgos), culturas (78 rasgos en 15 grupos), religiones (40 rasgos: ritos, hechizos, transformaciones), idiomas (26 rasgos) y libros (12 tipos) se propagan por conversación, libros y nacimiento, y cada especie inteligente trae su set de rasgos por defecto. La «tecnología cultural» de 0.10–0.22 y los «niveles de clan» de 0.21 ya no existen en el código 0.51.x: el código solo tiene rasgos editables. Ninguna nota oficial anuncia explícitamente la retirada de los niveles de clan.

### Cited Findings
- **Meta-objetos:** `alliance`, `army`, `city`, `clan`, `culture`, `family`, `item`, `kingdom`, `language`, `plot`, `religion`, `subspecies`, `unit`, `war` y `world` — [names-0.51.2.json](https://github.com/mcittkmims/worldbox-mcp/blob/main/docs/coverage/names-0.51.2.json). En 0.50, rasgos de unidad, estados, subespecies, clanes, culturas, idiomas y religiones «add neurons to a unit's decision-making process» (Brain Screen) — [Steam anuncio 0.50](https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/1794014851391259)
- **Qué estadísticas llegan a cada unidad:** se fusionan las de subespecie, clan, idioma y cultura, pero **no** las de religión — [EntireGameCode.txt](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Documents/EntireGameCode.txt); [Docs modding: Religion traits](https://github.com/MarkamiBox/worldbox-modding-box/blob/main/src/content/en/nml/34-religion-traits.md)
- **Clanes, historia:**
  - 0.21.0: «new bloodline Clans system. Kings and leaders can start new bloodlines» con niveles y lema — [Changelog oficial](https://www.superworldbox.com/changelog)
  - 0.50: UI de clanes reales, editor de rasgos de clan y rasgos que dependen de la especie y del bioma — [Steam SneakBox Royal Clans](https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/6211118320241768761)
  - 0.51.0: seguimiento de jefes de clan y corrección de un mismo jefe en varios clanes — [Changelog oficial](https://www.superworldbox.com/changelog)
  - El tamaño del clan lo limita `limit_clan_members` — [Docs modding: Clan traits](https://github.com/MarkamiBox/worldbox-modding-box/blob/main/src/content/en/nml/36-clan-traits.md)
- **Rasgos de clan** (29; grupos `body`, `mind`, `spirit`, `chaos`, `harmony`, `fate`, `special`) — [ClanTraitLibrary.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/ClanTraitLibrary.cs); [names-0.51.2.json](https://github.com/mcittkmims/worldbox-mcp/blob/main/docs/coverage/names-0.51.2.json):
  - **Lealtad interna** (los nombres «Blood Pact» y «Deathbound» están confirmados en el changelog):
    - `blood_pact`: *warfare* +1; destierra a los miembros díscolos.
    - `deathbound`: *warfare* +5; mata a los traidores. Es opuesto de `blood_pact`.
  - **Cuerpo:**
    - `bonebreakers`: daño +5 y rompe huesos; se desbloquea con logro.
    - `stonefists`: daño +30.
    - `blood_of_sea`: estamina +20 y nado rápido.
    - `gaia_shield`: armadura +10, salud +10% e inmunidad al fuego y al frío.
    - `flesh_weavers`: salud +20% y regeneración.
    - `endurance_of_titans`: estamina ×3.
    - `blood_of_giants`: tamaño +0,05.
    - `blood_of_eons` («Blood of Eons», confirmado): esperanza de vida +1e9; opuesto de `cursed_blood`.
  - **Mente:**
    - `iron_will` («Iron Will», confirmado): inteligencia +5 y mente fuerte.
    - `combat_instincts`: *warfare* +10 y acciones de combate dash, block, dodge, backstep y deflect; logro.
    - `silver_tongues`: opinión +20 y diplomacia +5.
    - `masters_of_propaganda`: `loyalty_traits` +20.
  - **Espíritu:**
    - `warlocks_vein`: maná ×2 en varones.
    - `witchs_vein`: maná ×2 en mujeres.
    - `magic_blood`: maná ×3; logro.
    - `gods_chosen`: stewardship +10, diplomacia +5 y armadura +20.
  - **Caos:**
    - `void_ban`: maná −1000%.
    - `cursed_blood`: esperanza de vida −666; logro.
    - `nitroglycerin_blood`: efecto al morir.
    - `antimatter_blood` y `gaia_blood`: efectos sin confirmar.
  - **Armonía, con límite de miembros:** `divine_dozen` 12, `best_five` 5 y `we_are_legion` 1000 (logro).
  - **Especiales y destino:** `mark_of_becoming` («Mark of Becoming», confirmado; lo deja la ascensión), `geb` y `grin_mark`.
- **Familias:** se anunciaron en diciembre de 2023 y llegaron en 0.50 — [Changelog oficial](https://www.superworldbox.com/changelog):
  - Los lazos familiares afectan las relaciones. Hay estandartes en forma de marco de cuadro, genealogía, historia de ancestros y una pestaña «Interesting Units» — [Steam Families, Genealogy, Graphs](https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/5410576585148467304)
  - Los apellidos los genera la Onomastics de la cultura — [Steam anuncio 0.50](https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/1794014851391259)
  - 0.51.0: muestra el segundo fundador de la familia y separa la lista en inteligentes y no inteligentes — [Changelog oficial](https://www.superworldbox.com/changelog)
  - Los bebés reciben los metas de sus padres por defecto desde 0.50.4 — [Changelog oficial](https://www.superworldbox.com/changelog)
- **Culturas, historia:**
  - 0.10.0: «cultures are founded in villages and spread across the borders, starting from village heart - bonfire».
  - 0.12–0.22: «culture tech/knowledges» (molino, almacenamiento de equipo 1/2/3, rango de zonas) — [Changelog oficial](https://www.superworldbox.com/changelog)
  - 0.50: editor de rasgos de cultura y alfombras de colores — [Steam SneakBox Cultures](https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/5963414363405876891)
  - 0.50: pestaña «Onomastics» para los nombres de unidades, familias, clanes y ciudades — [Steam anuncio 0.50](https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/1794014851391259)
  - Hoy `knowledge_library` solo contiene categorías de descubrimiento del jugador (clan_traits, culture_traits, genes, items, kingdom_traits, …), no tecnologías — [names-0.51.2.json](https://github.com/mcittkmims/worldbox-mcp/blob/main/docs/coverage/names-0.51.2.json)
- **Rasgos de cultura** (78; grupos `harmony`, `architecture`, `town_plan`, `kingdom`, `buildings`, `succession`, `knowledge`, `warfare`, `weapons`, `craft`, `happiness`, `worldview`, `miscellaneous`, `fate` y `special`) — [CultureTraitLibrary.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/CultureTraitLibrary.cs); efectos en [EntireGameCode.txt](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Documents/EntireGameCode.txt):
  - **Sucesión:** `patriarchy`, `matriarchy` (EN «Matriarchy» confirmado), `ultimogeniture`, `diplomatic_ascension`, `fames_crown`, `golden_rule`, `warriors_ascension`, `shattered_crown` y `unbroken_chain` (logro). Funcionamiento descrito en la sección Reinos.
  - **Reino y ejército:**
    - `expansionists`: reclama zonas más deprisa.
    - `tiny_legends`: los niños cuentan como aptos (para trabajar o combatir; sin confirmar).
    - `conscription_male_only` / `conscription_female_only`.
    - `join_or_die` («Join or Die», confirmado): gancho de ataque; efecto exacto sin confirmar.
  - **Felicidad:**
    - `elder_reverence` / `youth_reverence`: regalos hacia mayores o hacia jóvenes.
    - `pep_talks`: 50% de probabilidad de inspirar al conversar.
    - `gossip_lovers`: felicidad por cotilleo.
    - `happiness_from_war`: felicidad al empezar una guerra.
  - **Conocimiento:**
    - `fast_learners`: experiencia ×2.
    - `training_potential`: +1 nivel extra al subir de nivel.
    - `expertise_exchange`: +10 de experiencia al hablar.
    - `reading_lovers`: leer siempre alegra.
    - `attentive_readers`: más experiencia al leer.
    - `ancestors_knowledge` (EN «Ancestral Knowledge», confirmado en 0.50.4): el recién nacido hereda la mitad del mejor atributo de cada progenitor; logro.
  - **Armonía:** `dense_dwellings` (casas ×2 por zona), `solitude_seekers` (÷3) y `hive_society` (×3; logro).
  - **Visión del mundo:**
    - `serenity_now`: bloquea las guerras.
    - `xenophobic` («Xenophobic», confirmado): mata a otras especies y arrasa ciudades.
    - `xenophiles`.
    - `ethnocentric_guard`: −50 de opinión hacia la misma subespecie con otra cultura.
  - **Misceláneos:**
    - `animal_whisperers`: afecta la búsqueda de pareja e interacción con animales; sin confirmar.
    - `true_roots`: impide la conversión a otros metas.
    - `legacy_keepers`: impide las escisiones.
    - `roads`: usa caminos.
  - **Edificios:** `statue_lovers` y `tower_lovers` (+4 al límite).
  - **Guerra:** `weaponsmith_mastery` y `armorsmith_mastery` (+5 de calidad al fabricar).
  - **Armas:** `*_lovers` (hacha, espada, arco, martillo, lanza).
  - **Artesanía:** `craft_*` (9 armas especiales).
  - **Plano urbano:** 18 trazados `city_layout_*` — architects_eye, madman_labyrinth, honeycomb, bricks, raindrops, cross, claws, pebbles, stone_garden, titan_footprints, silk_web, iron_weave, monolith_mesh, royal_checkers, diamond, parallels, pillars y rings. Más `buildings_spread`, `city_layout_tile_wobbly_pattern`, `city_layout_the_grand_arrangement` y `city_layout_tile_moonsteps`.
  - **Especiales:** `ethno_sculpted` (marca de edición) y `grin_mark`.
- **Rasgos de cultura por defecto de cada raza** — [EntireGameCode.txt](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Documents/EntireGameCode.txt):
  - **Humanos:** the_grand_arrangement, stone_garden, roads, statue_lovers, pep_talks, youth_reverence y expansionists.
  - **Elfos:** bow_lovers, spear_lovers, solitude_seekers, youth_reverence, reading_lovers, attentive_readers, animal_whisperers, true_roots, legacy_keepers, unbroken_chain y pillars.
  - **Orcos:** buildings_spread, training_potential, fast_learners, happiness_from_war, dense_dwellings, tiny_legends, warriors_ascension y shattered_crown.
  - **Enanos:** roads, the_grand_arrangement, hammer_lovers, tower_lovers, conscription_male_only, elder_reverence, gossip_lovers, weaponsmith_mastery y armorsmith_mastery.
- **Propagación de cultura:** en las conversaciones sobre cultura, ambos interlocutores intentan convertirse a la cultura del tema (`pActor.tryToConvertToCulture(culture); pTarget.tryToConvertToCulture(culture)`); de qué interlocutor sale esa cultura está sin confirmar — [EntireGameCode.txt](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Documents/EntireGameCode.txt). El rey y los líderes pueden cambiar la cultura del reino o la ciudad (decisiones) — [ProfessionLibrary.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/ProfessionLibrary.cs)
- **Religiones:**
  - Son de 0.50. Se propagan por conversaciones, libros y «other unusual means». La mayoría de especies puede desarrollar una si tiene el rasgo de subespecie «Advanced Hippocampus». Dan rasgos pasivos, hechizos y ritos (como complots); normalmente solo los gobernantes y unos pocos elegidos usan la magia, y Dios puede retirarla — [Steam SneakBox Religions](https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/1790848102598933)
  - En 0.50.4 los ritos mágicos pasaron a costar mucho más oro — [Changelog oficial](https://www.superworldbox.com/changelog)
- **Rasgos de religión** (40; grupos `harmony`, `creation`, `destruction`, `restoration`, `necromancy`, `protection`, `the_void`, `transformation`, `fate` y `special`) — [ReligionTraitLibrary.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/ReligionTraitLibrary.cs); [names-0.51.2.json](https://github.com/mcittkmims/worldbox-mcp/blob/main/docs/coverage/names-0.51.2.json):
  - **Ritos** (rasgo → complot): `rite_of_change`→`clan_ascension`; `rite_of_shattered_earth`→`summon_earthquake`; `rite_of_falling_stars`→`summon_meteor_rain`; `rite_of_roaring_skies`→`summon_thunderstorm`; `rite_of_tempest_call`→`summon_stormfront`; `rite_of_infernal_wrath`→`summon_hellstorm`; `rite_of_the_abyss`→`summon_demons`; `rite_of_infinite_edges`→`summon_angles`; `rite_of_restless_dead`→`summon_skeletons`; `rite_of_fractured_minds`→`big_cast_madness`; `rite_of_dissent`→`cause_rebellion`; `rite_of_unbroken_shield`→`big_cast_bubble_shield`; `rite_of_eternal_brew`→`big_cast_coffee`; `rite_of_entanglement`→`big_cast_slowness`; `rite_of_living_harvest`→`summon_living_plants`. Varios se desbloquean con logros.
  - **Hechizos:** `teleport`, `cast_fire`, `cast_shield`, `cast_cure`, `cast_curse`, `cast_blood_rain`, `cast_silence`, `cast_grass_seeds`, `spawn_skeleton`, `spawn_vegetation`, `summon_lightning` y `summon_tornado`.
  - **Transformaciones** (extienden un bioma): `sands_of_ruin` (desierto), `shadowroot` (corrupto), `echo_of_the_void` (singularidad), `infernal_rot` (infernal) y `cosmic_radiation` (yermo).
  - **Armonía** (+10 a un atributo): `minds_awakening` (inteligencia), `zeal_of_conquest` (*warfare*), `path_of_unity` (diplomacia) y `hand_of_order` (stewardship).
  - **Otros:** `bloodline_bond`, `blessed_by_ashes` (edificios inmunes al fuego; logro), `divine_insight` (especial) y `grin_mark`.
  - **Nombres confirmados en el changelog:** «rite of infernal wrath», «infernal rot», «rite of fractured minds» y «minds awakening» — [Changelog oficial](https://www.superworldbox.com/changelog)
- **Idiomas:**
  - Son de 0.50 e influyen en opinión, lealtad y aprendizaje. Los clanes escriben libros y otros los leen si conocen el idioma o tienen un rasgo concreto. Los libros dan experiencia (se puede subir de nivel sin combatir; el tope de nivel subió algo) y comparten rasgos. Idiomas y culturas cruzan especies y sobreviven en libros aunque la civilización muera — [Steam SneakBox Languages/Books](https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/1784506359118256)
  - En 0.22.0 algunos nombres de idioma pasaron a sus escrituras nativas — [Changelog oficial](https://www.superworldbox.com/changelog)
- **Rasgos de idioma** (26) — [LanguageTraitLibrary.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/LanguageTraitLibrary.cs):
  - **Calidad:** `melodic` y `stylish_writing` (valor 3), `beautiful_calligraphy` y `nicely_structured_grammar` (valor 2), y `scribble` (opuesto de este último).
  - **Estadísticas:**
    - `enlightening_script`: inteligencia +10. `foolish_glyphs`: inteligencia −5.
    - `strict_spelling`: *warfare* +10.
    - `elegant_words`: descendencia +4.
    - `eternal_text`: esperanza de vida +500; logro.
  - **Efectos al terminar de leer un libro en ese idioma:**
    - `words_of_madness`: 10% de locura.
    - `cursed_font`: 20% de maldición.
    - `font_of_gods`: 20% de «enchanted».
    - `chilly_font`: 40% de congelación.
    - `ancient_runes`: 40% de spell_boost.
    - `repeated_sentences` («Repeated Sentences», confirmado): 10% de clonar al lector si hay vivienda libre.
    - `spooky_language`: 20% de invocar un fantasma.
    - `powerful_words`: 20% de powerup.
    - `confusing_semantics`: 20% de aturdimiento y olvidar el idioma.
    - `raging_paragraphs`: 20% de furia.
    - `mortal_tongue`: 20% de golpe divino.
    - `scorching_words`: 50% de quemadura.
    - `doomed_glyphs`: 10% de meteorito.
  - **Otros:** `magic_words`, `divine_encryption` (especial) y `grin_mark`.
  - **Por defecto:** humanos `nicely_structured_grammar`; elfos `melodic` y `magic_words`; orcos `scribble`, `raging_paragraphs`, `confusing_semantics` y `foolish_glyphs`; enanos `powerful_words` y `ancient_runes` — [EntireGameCode.txt](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Documents/EntireGameCode.txt)
- **Libros, los 12 tipos** — [BookTypeLibrary.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/BookTypeLibrary.cs):
  - **Historias** (requieren que el autor tenga familia): `family_story` (maná +10, felicidad +5, exp +5), `love_story` (maná +10, felicidad +10, exp +5) y `friendship_story` (maná +10, felicidad +5, exp +5).
  - `bad_story_about_king`: felicidad −10, exp +10. Requiere un autor que no sea el rey y un rey con familia y clan.
  - `fable`: maná +20, felicidad +10, exp +30. Requiere un autor armado, un rey con clan y una ciudad con líder.
  - **Manuales** (el autor suele elegirlos según su estadística):
    - `warfare_manual`: *warfare* +1, inteligencia +1, exp +5; requiere guerreros en la ciudad.
    - `economy_manual`: felicidad −10, stewardship +1, inteligencia +1, exp +10.
    - `stewardship_manual`: felicidad −5, stewardship +1, inteligencia +1, exp +10.
    - `diplomacy_manual`: felicidad −10, diplomacia +1, exp +10.
  - **Libros de saber:**
    - `mathbook`: felicidad −20, inteligencia +1, exp +30; requiere cultura.
    - `biology_book`: felicidad +10, inteligencia +1, exp +30.
    - `history_book`: felicidad +5, *warfare*, diplomacia e inteligencia +1, exp +30.
- **Escritura y lectura:**
  - Se escriben con el complot `new_book` y se guardan en bibliotecas (5) y ayuntamientos (3) — [PlotsLibrary.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/PlotsLibrary.cs); [BuildingLibrary.cs](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Worldbox_code/Assembly-CSharp/BuildingLibrary.cs)
  - Leer da felicidad, experiencia y maná, y las unidades con la etiqueta `can_read_any_book` leen cualquier libro — [EntireGameCode.txt](https://github.com/KhromeHearts/MainModdingWorkspacee/blob/master/Documents/EntireGameCode.txt)
  - Cronología: 0.50.3 alargó los complots de libros, 0.51.0 corrigió nombres de libros de historia y bajó el límite por edificio, y 0.50.1 arregló un crash de bebés que intentaban escribir sin idioma — [Changelog oficial](https://www.superworldbox.com/changelog)
- **Otros sistemas sociales** — [Changelog oficial](https://www.superworldbox.com/changelog):
  - 0.50.5: las alianzas registran renombre; los idiomas registran «joined» y «speakers converted»; reyes, líderes y favoritos tienen prioridad para ignorar los límites de metas por defecto.
  - 0.51.0: «Multi Switches» para ver los metas como personas o como fronteras, selección de metas desde el mapa, nameplates con favoritos, historial de nombres, y los hijos por «Metamorph Reproduction» heredan los metas de sus padres. Al generar una unidad junto a otra de su especie hereda su cultura, idioma y religión, lo que reduce la creación aleatoria de metas.

### Inferences
- La identidad de una ciudad (cultura, idioma, religión) es la principal palanca de lealtad y diplomacia; los libros y las conversaciones son los vectores de conversión.
- La religión actúa sobre todo vía ritos (complots caros, de nivel 7–13) y hechizos, no vía estadísticas. Los rasgos de «armonía» religiosa definen +10 en su bloque de estadísticas, pero el código no fusiona las estadísticas de religión en las unidades, así que su efecto real está sin confirmar (conflicto entre la definición y la documentación de modding).
- Los rasgos por defecto dibujan las «personalidades» de las razas principales: humanos expansionistas y viarios; elfos aislados, lectores y estables; orcos guerreros e inestables (shattered crown); enanos ingenieros y herreros.

### Gaps
- Sin confirmar: el nombre del rasgo de subespecie que da «comunicación avanzada» (necesario para crear idiomas), y si «Advanced Hippocampus» corresponde a `has_advanced_memory`.
- Sin confirmar: los efectos exactos de `join_or_die`, `animal_whisperers`, `tiny_legends`, `nitroglycerin_blood`, `antimatter_blood`, `gaia_blood`, `geb`, `bloodline_bond` y `divine_insight`.
- **Nombres oficiales en español:** el changelog confirma que la traducción al español llegó al 100% en 0.51.3 (15-may-2026) — [Changelog oficial](https://www.superworldbox.com/changelog). Aun así no encontré los ficheros de localización ni ninguna fuente pública con los nombres ES de rasgos, complots, edificios o libros. Todos los nombres en español quedan **sin confirmar**.
- **Wikis:** el wiki de Fandom no cubre las mecánicas 0.50+ (26 y 36 artículos) y worldbox.wiki.gg devuelve 401, así que no se pudieron contrastar con un wiki actualizado.
