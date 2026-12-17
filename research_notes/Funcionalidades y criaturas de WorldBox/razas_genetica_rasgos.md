# WorldBox: razas civilizadas, subespecies y genética, rasgos individuales, estados y ciclo de vida (situación a diciembre de 2026)

> Convenciones de estas notas: los nombres de especies, rasgos y estados van en su **nombre inglés exacto del juego**. No se encontró ninguna fuente pública con la localización oficial al español; ver "Gaps" de la pregunta 1. Las descripciones están en español. "Wiki" = la wiki comunitaria de Fandom titulada *The Official Worldbox Wiki*, que es la única que documenta 0.50–0.51.4. "Changelog" = el registro oficial en superworldbox.com.

## 1. ¿Qué especies/razas pueden formar civilizaciones en la versión actual y cómo son?

### Takeaway
Desde 0.50 ("Monolith Awakens", 2025) ya no hay "4 razas" cerradas. Cualquier subespecie con el rasgo **Prefrontal Cortex** es sapiente y puede fundar ciudades o unirse a ellas. Son sapientes por defecto 40 especies:
- los 4 clásicos (Human, Elf, Dwarf, Orc);
- los Alien;
- 35 formas "evolucionadas" de animales (Ribbit, Coolbeak, Meowmorph, etc.; Dunglord desde 0.50.5, Navy Seal y Punkcorn desde 0.51.0).

A eso se suman los esqueletos creados por civilizaciones y, desde 0.51.0, los fantasmas. Además, el Monolito y la edición genética pueden volver sapiente a casi cualquier criatura que tenga subespecie. La versión publicada más reciente es la 0.51.4 en móvil (25-05-2026); Steam sigue en la 0.51.2.

### Cited Findings

#### Contexto de versión y fuentes (para fechar todo lo demás)
- Última versión según el changelog oficial: **0.51.4 "SteadyBox" (25-05-2026)**, que solo incluye correcciones. La 0.51.3 "StableBox" (15-05-2026) trajo una actualización de seguridad y traducciones; el español pasó del 92 % al 100 %. — [Changelog oficial](https://www.superworldbox.com/changelog)
- La tabla de plataformas del changelog indica Android 0.51.4 e iOS 0.51.4, pero PC/Mac/Linux (Steam) en 0.51.2 (12-09-2025). Las 0.51.3–0.51.4 solo han salido en móvil. — [Changelog oficial](https://www.superworldbox.com/changelog)
- Cronología de las versiones relevantes:
  - 0.50.0 "Monolith Awakens": beta abierta en Steam el 01-04-2025, presentada como "más de 2 años de desarrollo". Añadió Subspecies, Genes, Languages, Religions, Families, posesión de unidades, etc.
  - 0.50.5 "Monoliths have awakened!" (12-06-2025): lanzamiento general.
  - 0.51.0 "ArmyBox" (11-09-2025).
  — [Changelog oficial](https://www.superworldbox.com/changelog); [Steam: beta 0.50](https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/1795283637985505); [Steam: 0.50.5](https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/1802354289564347)
- Última publicación en Steam (07-06-2026, "Dev Update: Meta Control and ChessBox"). Dice que la próxima actualización está "about 85% done" y anuncia:
  - control de metas (jugar como un reino, una ciudad o una manada) y modo ChessBox;
  - niebla de guerra, también en la diplomacia;
  - rework de granjas;
  - "corpses rotting away, which you can resurrect yourself".

  La API de noticias de Steam no tiene ninguna publicación posterior y el changelog no recoge ninguna versión posterior a 0.51.4. Por tanto, **todo eso NO está publicado** según las fuentes consultadas (15-12-2026). — [Steam: Dev Update 2026-06-07](https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/1834602721196557); [API de noticias de Steam](https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/?appid=1206560&count=100&maxlength=0&format=json)
- Estado de las wikis:
  - `worldbox-god-simulator.fandom.com` ya no existe ("This wiki does not exist", HTTP 404). — [Fandom 404](https://worldbox-god-simulator.fandom.com/wiki/Traits)
  - `worldbox.wiki.gg` devuelve 401 con el aviso "wiki in onboarding", así que no es pública. — [wiki.gg](https://worldbox.wiki.gg/wiki/Traits)
  - `worldbox.fandom.com/wiki/Traits` está desfasada, con categorías BODY/MIND/SPIRIT/ACQUIRED/FUN/SPECIAL anteriores a 0.50. — [Wiki antigua](https://worldbox.fandom.com/wiki/Traits)
  - La wiki al día es `the-official-worldbox-wiki.fandom.com`: cita 0.51 y 0.51.4 y cuenta 118 criaturas "as of version 0.51". — [Wiki: Category:Creatures](https://the-official-worldbox-wiki.fandom.com/wiki/Category:Creatures)

#### Regla general de civilización (0.50+)
- Una subespecie es sapiente si tiene **Prefrontal Cortex**. Los otros tres rasgos cerebrales añaden capacidades:
  - **Advanced Hippocampus**: "advanced memory", es decir, puede desarrollar culturas y religiones y leer.
  - **Amygdala**: emociones y felicidad.
  - **Wernicke's Area**: idiomas y socializar.

  — [Wiki: Subspecies](https://the-official-worldbox-wiki.fandom.com/wiki/Subspecies); [Wiki: Subspecies Traits](https://the-official-worldbox-wiki.fandom.com/wiki/Subspecies_Traits)
- Prefrontal Cortex "Allows species to use tools, plan, and start civilizations". Activa decisiones como Find city job, Build civ city here, Try to start new civilization, Check join city y Check join empty nearby city. — [Wiki: Subspecies Traits](https://the-official-worldbox-wiki.fandom.com/wiki/Subspecies_Traits)
- Para fundar una civilización (neurona `try_to_start_new_civilization`), el nómada tiene que ser un adulto sapiente sin ciudad, fuera de combate y que no sea rey. Debe estar en una zona sin ciudad o en una ciudad abandonada **en un bioma al que su subespecie esté adaptada**; la comprobación de bioma se omite en ciudades abandonadas. — [Wiki: Neurons](https://the-official-worldbox-wiki.fandom.com/wiki/Neurons)
- Cambios de versión relacionados con la adaptación al bioma:
  - 0.50.3: se corrigió que las unidades fundaran en biomas sin adaptación.
  - 0.50.1: al llover semillas de bioma sobre unidades, su subespecie recibe automáticamente el rasgo de adaptación a ese bioma.

  — [Changelog oficial](https://www.superworldbox.com/changelog)
- El anuncio de 0.50 resume así el modelo:
  - los Monolitos "can alter genes and species traits, sometimes granting consciousness where there was none, allowing new civilizations to emerge";
  - cada especie sapiente tiene sus propios rasgos por defecto de clan, cultura, idioma y religión;
  - "Some species don't mind sharing a city with others. Some, however, are fiercely territorial";
  - se presentan como nuevas civilizaciones los Ribbits, los Coolbeaks y los Druids.

  — [Steam: anuncio 0.50](https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/1794014851391259)
- Especies con **Prefrontal Cortex por defecto** según la wiki: Human, Orc, Elf, Dwarf, Lulliar, Crystal Golem, Lemon Man, Garlic Man, Candy Man, Acid Gentleman, Alien, Meowmorph, Barkfolk, Pecklord, Hopper, Monke, Slypaw, Baakin, Mootaur, Armaldar, Howleer, Grranth, Armoroc, Buffolon, Lulclaw, Nibling, Charmaca, Chillbara, Herdor, Coolbeak, Crablin, Scorp, Turtok, Reptiloid, Snok, Ribbit, Gnapkin, Dunglord, "Civ created skeletons", Punkcorn y Navy Seal. — [Wiki: Subspecies Traits](https://the-official-worldbox-wiki.fandom.com/wiki/Subspecies_Traits)
- Novedades de 0.51.0: "Seals can now evolve into Navy Seals!", "Ghosts can now form spooky civilizations!" y "Punkcorns are also here, and they're loud". — [Steam: 0.51.0](https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/1810503566418247)
- Novedades de 0.50.5: "bees? Bees" y "dunglords". Además se cambió que "make all animal civs be able to build full set of buildings". — [Changelog oficial](https://www.superworldbox.com/changelog)
- También hay civilizaciones de especies que no son sapientes por defecto:
  - 0.50.6: "civ bees has matriarchy by default" y "new buildings and boats for fairies".
  - 0.51.0: "piranhas civilization was missing fins".
  - 0.50.4: "Civ versions of mobs (like evil mages) were still attacking everything".
  - La tabla de reinos de criaturas distingue "Ghost (Civ)", "Necromancer (Civ)", "Druid (Civ)", "Miniciv Bandit" y "Miniciv Snake".

  — [Changelog oficial](https://www.superworldbox.com/changelog); [Wiki: Creature Kingdoms](https://the-official-worldbox-wiki.fandom.com/wiki/Creature_Kingdoms)
- El Monolito (función activa desde 0.50) actúa en el mes in-game "Monolith" (equivale a abril), en un radio de unas 10 casillas y sobre un máximo de 3 criaturas a la vez:
  - Si la especie tiene forma evolucionada, hay un 50 % de probabilidad de convertirla en ella; si no, la subespecie muta.
  - En ambos casos la subespecie recibe **Uplifted** y los 4 rasgos cerebrales, por lo que queda sapiente.
  - No afecta a criaturas sin subespecie, a subespecies con **Pure** (Elf y Angle por defecto) ni a unidades con el estado Confused.

  — [Wiki: Monolith and Evolution](https://the-official-worldbox-wiki.fandom.com/wiki/Monolith_and_Evolution)
- Cambios posteriores del Monolito:
  - 0.51.0: las especies animales sapientes con Uplifted aún pueden evolucionar más, y hay una pequeña probabilidad de volver a evolucionar a criaturas bípedas ya evolucionadas.
  - 0.50.6: se corrigió "(!) monolith is not affecting humanoid mobs".

  — [Changelog oficial](https://www.superworldbox.com/changelog)
- Pares animal → forma evolucionada civilizable:
  - Cat→Meowmorph, Dog→Barkfolk, Chicken→Pecklord, Rabbit→Hopper, Monkey→Monke, Fox→Slypaw, Sheep→Baakin, Cow→Mootaur, Armadillo→Armaldar.
  - Raccoon→Bandit (este último **no** es sapiente por defecto).
  - Wolf→Howleer, Bear→Grranth, Rhino→Armoroc, Buffalo→Buffolon, Hyena→Lulclaw, Rat→Nibling, Alpaca→Charmaca, Capybara→Chillbara, Goat→Herdor, Penguin→Coolbeak, Crab→Crablin, Scorpion→Scorp, Turtle→Turtok, Crocodile→Reptiloid, Snake→Snok, Frog→Ribbit, Piranha→Gnapkin, Seal→Navy Seal.
  - Flower Bud→Lulliar, Crystal Sword→Crystal Golem, Bitba→Lemon Man, Garl→Garlic Man, Smore→Candy Man, Acid Blob→Acid Gentleman, Unicorn→Punkcorn, Beetle→Dunglord.

  — [Wiki: Category:Creatures](https://the-official-worldbox-wiki.fandom.com/wiki/Category:Creatures); [Wiki: Creature Discovery](https://the-official-worldbox-wiki.fandom.com/wiki/Creature_Discovery)
- Todas las formas evolucionadas aparecen como Premium. De los 4 clásicos, el Human es gratuito y Orc/Elf/Dwarf son Premium; el Human es "the only free classic civilization (mobile)". — [Wiki: Creature Discovery](https://the-official-worldbox-wiki.fandom.com/wiki/Creature_Discovery); [Wiki: Human](https://the-official-worldbox-wiki.fandom.com/wiki/Human)
- Los esqueletos creados por unidades civilizadas son sapientes. Contexto de versión:
  - 0.50.4: "Skeletons now have subspecies"; además, un esqueleto invocado por una unidad sapiente se une a la ciudad y al reino del invocador.
  - 0.50.5: "new skeletons would be created from subspecies".
  - Usan la arquitectura de los nigromantes.

  — [Changelog oficial](https://www.superworldbox.com/changelog); [Wiki: Skeleton](https://the-official-worldbox-wiki.fandom.com/wiki/Skeleton)

#### Las 4 razas clásicas ("Classic Civs")
- Son las 4 especies inteligentes originales. Sus edificios tienen más niveles de mejora que los de cualquier otra civilización:
  - estilo orco "más primitivo" y humano "más tradicional";
  - 10 juegos de ropa por raza, y cada cultura elige uno al azar;
  - 11 combinaciones de pelo en humanos y 7 en las demás razas.

  — [Wiki: Classic Civs](https://the-official-worldbox-wiki.fandom.com/wiki/Classic_Civs)
- Comportamiento general: los Orc son los más agresivos; los Elf son amistosos con los mobs y la naturaleza; los Dwarf están a salvo de los monstruos de cristal; los Human tienen "the least quirks". — [Wiki: Classic Civs](https://the-official-worldbox-wiki.fandom.com/wiki/Classic_Civs)
- Historia: los clásicos recibieron géneros, bebés, edades máximas distintas y tiempos de crecimiento distintos en 0.5.148 "Diplomacy" (22-02-2020). En 0.10.0 se añadieron colores de piel. — [Changelog oficial](https://www.superworldbox.com/changelog)

**Human** — descripción in-game: "Masters of adaptation and bad decisions".
- Genoma base: salud 100, resistencia 100, daño 15, velocidad 15, vida 70 años, descendencia 5. Civiles (diplomacia/guerra/administración/inteligencia): 3/3/3/3.
- Masa 65 kg; ciudades base 5; produce Bread y Pie.
- Rasgos de subespecie: Prefrontal Cortex, Advanced Hippocampus, Amygdala, Wernicke Area, Stomach, **Bad Genes**, Omnivore, **Polyphasic Sleep**, **Nocturnal Dormancy** (hiberna en las edades oscuras), Viviparity, Sexual Reproduction, Long Gestation.
- Fenotipos: Skin Light, Skin Dark y Skin Mixed.
- Su primera subespecie siempre se llama "Homo Sapiens". Hasta 0.21.1 eran la única raza que no odiaba a otras.

— [Wiki: Human](https://the-official-worldbox-wiki.fandom.com/wiki/Human)
- Aparecen en los biomas Grass, Savanna, Jungle, Arcane Desert y Permafrost. — [Wiki: Creature Discovery](https://the-official-worldbox-wiki.fandom.com/wiki/Creature_Discovery)
- Rasgos meta por defecto:
  - clan: Divine Dozen;
  - cultura: Roads, Grand Arrangement, Stone Garden, Expansionists, Statue Lovers, Pep Talks, Youth Reverence;
  - idioma: Nicely Structured Grammar;
  - religión: Rite of Roaring Skies, Cast Shield, Bloodline Bond.

  — [Wiki: Creature Default Meta-Traits](https://the-official-worldbox-wiki.fandom.com/wiki/Creature_Default_Meta-Traits)

**Elf** — "Mystical beings with a superiority complex and great hair". Antes se describía como "They like trees and don't like orcs".
- Genoma: salud 70, resistencia 200, daño 10, velocidad 20, **vida 500**, descendencia 2. Civiles 5/2/2/6.
- Masa 25 kg; ciudades base 3; produce Bread, Jam, Sushi y Cider.
- Rasgos de criatura: Moonchild, Soft Skin y Weightless.
- Rasgos de reino: Low Tribute y Low Tax.
- Rasgos de subespecie:
  - **Pure**: inmunes al Monolito.
  - **Long Lifespan**.
  - Dieta exclusivamente vegetal: Florivore, Folivore, Frugivore y Granivore.
  - **Tree Growth**: al morir hacen crecer un árbol.
  - Very Long Gestation.
- Arquitectura "etérea"; son "peace loving" y amistosos con los animales.
- Su primera subespecie se llama "Elvus Elegance".

— [Wiki: Elf](https://the-official-worldbox-wiki.fandom.com/wiki/Elf); [Wiki: Classic Civs](https://the-official-worldbox-wiki.fandom.com/wiki/Classic_Civs)
- Desde 0.22.3 "elves won't spawn grass biomes on death. Instead tree could grow from their ashes". — [Changelog oficial](https://www.superworldbox.com/changelog)
- Aparecen en Grass, Savanna, Jungle, Arcane Desert, Swamp y Enchanted. — [Wiki: Creature Discovery](https://the-official-worldbox-wiki.fandom.com/wiki/Creature_Discovery)
- Rasgos meta por defecto:
  - clan: Blood Pact, Witch's Vein, Divine Dozen;
  - cultura: Solitude Seekers, Forest, Unbroken Chain, Attentive Readers, Reading Lovers, Bow Lovers, Spear Lovers, Youth Reverence, Animal Whisperers, Legacy Keepers, True Roots;
  - idioma: Magic Words, Melodic;
  - religión: Create Grass, Rite of Entanglement, Rite of Living Harvest;
  - fenotipos: Skin Light, Skin Mixed, Skin Purple (celestial), Mid Gray (corrupted).

  — [Wiki: Creature Default Meta-Traits](https://the-official-worldbox-wiki.fandom.com/wiki/Creature_Default_Meta-Traits)

**Dwarf** — "Master craftsmen who never forget a grudge". Descripciones antiguas: "They like mountains and don't like elves" y "They love ale".
- Genoma: salud 150, resistencia 40, daño 18, velocidad 12, vida 220, descendencia 3. Civiles 2/3/5/2.
- Masa 75 kg; ciudades base 3; produce Bread y Ale. Su "Item Making Skill" es 3, frente a 1 en el resto de especies.
- Rasgos de criatura: Fat, Block, Deflect Projectiles y **Miner**.
- Rasgos de subespecie: **Fast Builders**, Omnivore, **Monophasic Sleep**, Viviparity, Sexual Reproduction, Long Gestation.
- Construyen de forma ordenada: experimento de 0.8.0 que pasó a ser permanente.
- Los Crystal Golem y Crystal Sword atacan a todas las razas inteligentes excepto a los Dwarf.
- Su primera subespecie se llama "Dworfus Fortis".

— [Wiki: Dwarf](https://the-official-worldbox-wiki.fandom.com/wiki/Dwarf)
- Aparecen en Grass, Savanna, Jungle, Arcane Desert, Crystal y Rocklands. — [Wiki: Creature Discovery](https://the-official-worldbox-wiki.fandom.com/wiki/Creature_Discovery)
- Rasgos meta por defecto:
  - clan: Iron Will, Divine Dozen;
  - cultura: Roads, Grand Arrangement, Male Conscription, Tower Lovers, Armorsmith Mastery, Weaponsmith Mastery, Hammer Lovers, Elder Reverence, Gossip Lovers;
  - idioma: Ancient Runes, Powerful Words;
  - religión: Rite of Shattered Earth, Rite of Unbroken Shield.

  — [Wiki: Creature Default Meta-Traits](https://the-official-worldbox-wiki.fandom.com/wiki/Creature_Default_Meta-Traits)

**Orc** — "Warriors with a heart of gold and a head of stone". Antes: "Don't like humans".
- Genoma: salud 150, resistencia 130, daño 20, velocidad 14, **vida 50**, **descendencia 10, birth rate 5**. Civiles 2/5/3/2.
- Masa 85 kg; ciudades base 4; produce Bread, Burger y Tea.
- Rasgos de criatura: Bloodlust, Nightchild, Savage y Regeneration.
- Rasgos de subespecie: **Slow Builders**, **Bad Genes**, Omnivore, **Cannibalism**, **Aggressive**, Polyphasic Sleep, **Prolonged Rest**, Viviparity, Sexual Reproduction, Moderate Gestation.
- Atacan a la mayoría de los animales pacíficos y son amistosos con los agresivos.
- Su primera subespecie se llama "Orcus Bellicus".

— [Wiki: Orc](https://the-official-worldbox-wiki.fandom.com/wiki/Orc)
- Aparecen en Grass, Savanna, Jungle, Arcane Desert y Swamp. — [Wiki: Creature Discovery](https://the-official-worldbox-wiki.fandom.com/wiki/Creature_Discovery)
- Rasgos meta por defecto:
  - clan: Warlock's Vein, Combat Instincts;
  - cultura: Dense Dwellings, Spread out buildings, Tiny Legends, Warriors Ascension, Shattered Crown, Fast Learners, Training Potential, Happiness from War;
  - idioma: Foolish Glyphs, Scribble, Confusing Semantics, Raging Paragraphs;
  - religión: Zeal of Conquest, Cast Fire, Rite of Falling Stars;
  - fenotipos: Skin Green, Skin Pale (permafrost), Skin Red (infernal), Mid Gray (corrupted).

  — [Wiki: Creature Default Meta-Traits](https://the-official-worldbox-wiki.fandom.com/wiki/Creature_Default_Meta-Traits)
- Historia: 0.5.155 añadió Savage a los orcos y Miner a los enanos. 0.21.0 añadió Nightchild a los orcos y Moonchild a elfos y hadas, hizo a lobos y hienas "friends with orcs" y estableció que los orcos ya no atacan Golden Brains. — [Changelog oficial](https://www.superworldbox.com/changelog)

#### Relaciones típicas entre especies
- Tabla oculta de "Creature Kingdoms", que decide amistad u hostilidad entre especies:
  - **Human**: amistoso con Human y Neutral; enemigo de Bandit. Los perros son amistosos con los humanos.
  - **Elf**: amistoso con Elf, Nature Creature y Neutral; enemigo de Bandit. Las serpientes son amistosas con los elfos.
  - **Dwarf**: amistoso con Dwarf, Crystal Golem y Neutral; enemigo de Bandit. Las cabras son amistosas con los enanos.
  - **Orc**: amistoso con Orc, Golden Brain, Wolf, Hyena y Neutral; enemigo de Bandit.
  - Civilizaciones animales: tag "Civ", amistosas con Neutral y enemigas de Bandit. Chillbara es amistoso con todos; Crablin con los cangrejos; Snok con las serpientes; Crystal Golem con los Dwarf.
  - Ghost (Civ): Civ/Neutral, enemigo de Bandit.

  — [Wiki: Creature Kingdoms](https://the-official-worldbox-wiki.fandom.com/wiki/Creature_Kingdoms)
- Diplomacia entre especies en el changelog:
  - 0.21.1 (anterior a 0.50): opinión por especie distinta de −20 a −50; "humans don't like orcs now too"; bonificación por misma especie de 5 a 15.
  - 0.50.3: "only xenophobic cultures will kill other species and destroy cities; others will capture cities instead". Si las especies difieren hay un chequeo de lealtad, con −40 si el líder es xenófobo.
  - 0.50.5: "garlic people and undead are sworn enemies".

  — [Changelog oficial](https://www.superworldbox.com/changelog)
- Rasgos culturales por defecto que marcan la actitud hacia otras especies:
  - **Xenophobic**: Meowmorph, Howleer, Grranth, Lulclaw, Scorp, Reptiloid, Snok, Gnapkin, Candy Man, Necromancer, Cold One y Demon.
  - **Xenophiles**: Barkfolk, Charmaca, Chillbara, Coolbeak, Lulliar, Druid, Plague Doctor y Angle.

  — [Wiki: Creature Default Meta-Traits](https://the-official-worldbox-wiki.fandom.com/wiki/Creature_Default_Meta-Traits)

#### Ficha de las demás especies civilizadas por defecto
Fuente de la tabla: el genoma (salud/daño/velocidad/vida/descendencia) sale de [Wiki: Creature Genomes and Stats](https://the-official-worldbox-wiki.fandom.com/wiki/Creature_Genomes_and_Stats); los rasgos por defecto, de [Wiki: Creature Default Meta-Traits](https://the-official-worldbox-wiki.fandom.com/wiki/Creature_Default_Meta-Traits); los biomas, de [Wiki: Creature Discovery](https://the-official-worldbox-wiki.fandom.com/wiki/Creature_Discovery); las versiones, del [Changelog oficial](https://www.superworldbox.com/changelog). Todas las civilizaciones animales heredan +3 a cada atributo civil ([Wiki: Genomes](https://the-official-worldbox-wiki.fandom.com/wiki/Creature_Genomes_and_Stats)).

| Especie (origen) | Biomas | Genoma S/D/V/Vida/Desc. | Dieta y reproducción | Rasgos destacados y actitud |
|---|---|---|---|---|
| Alien | Paradox; también la invasión alienígena (Age of Moon) | 200/18/10/60/3 | Omnivore; ovíparo (huevo Alien), sexual | Strong Minded (por defecto desde 0.51.0), Fat, Regeneration, Acid Blood, Acid Proof; Hyper Intelligence, Accelerated Healing, Bioluminescence, Cold Resistance, Fins. Religión: Minds Awakening y Rite of Fractured Minds (0.51.1) |
| Meowmorph (Cat) | Arcane Desert, Jungle, Savanna | 80/20/17/100/5 | Omnivore; vivíparo, gestación moderada | Dodge, Battle Reflexes; Inquisitive Nature; Polyphasic Sleep; Xenophobic |
| Barkfolk (Dog) | Maple | 120/20/14/80/5 | Omnivore; vivíparo, moderada | Dash; Super Positivity; Join or Die, Xenophiles |
| Pecklord (Chicken) | Grass | 60/10/7/80/12 | Herbivore; ovíparo (Plain Shell) | Cautious Instincts; Chicken Metamorphosis; Monophasic Sleep |
| Hopper (Rabbit) | Grass, Clover | 60/10/12/90/12 | Herbivore; vivíparo, moderada | Cautious Instincts, High Fecundity; clan We Are Legion |
| Monke (Monkey) | Jungle | 90/20/14/80/8 | Omnivore; vivíparo, larga | Super Positivity, Good Throwers, Shiny Love (roba dinero) |
| Slypaw (Fox) | Grass | 80/20/12/120/4 | Omnivore; vivíparo, larga | Ambitious, Deceitful; Genetic Psychosis, Nimble (roba objetos) |
| Baakin (Sheep) | Grass, Mushroom | 90/10/12/100/2 | Omnivore; vivíparo, larga | Greedy; reino High Tribute/High Tax; Cautious Instincts |
| Mootaur (Cow) | Clover | 120/10/11/100/2 | Herbivore; vivíparo, larga | Tough, Dash; Monophasic Sleep, Prolonged Rest |
| Armaldar (Armadillo) | Savanna | 200/20/17/100/2 (armadura 20) | Herbivore; vivíparo, larga | Monophasic Sleep, Prolonged Rest; Armorsmith Mastery |
| Howleer (Wolf) | Birch, Grass, Maple, Permafrost | 130/18/20/80/4 | Omnivore o Folivore + Cannibalism; vivíparo, gestación corta | Genetic Psychosis, Wolf Metamorphosis; Happiness From War, Xenophobic |
| Grranth (Bear) | Permafrost | 180/30/14/80/2 | Omnivore; vivíparo, larga | Big Stomach, Cold Resistance, Aggressive, Energy Preserver, Winter Slumberers (hiberna en edades frías); Xenophobic |
| Armoroc (Rhino) | Savanna | 230/35/16/80/2 | Omnivore; vivíparo, muy larga | Hard Skin, Strong, Tough, Block, Dash; Stone Production, Aggressive |
| Buffolon (Buffalo) | Savanna | 160/18/16/80/2 | Omnivore; vivíparo, muy larga | Tough, Dash; Matriarchy |
| Lulclaw (Hyena) | Savanna | 130/18/20/80/6 | Omnivore; vivíparo, moderada | Super Positivity; Matriarchy, Xenophobic |
| Nibling (Rat) | Wasteland | 80/12/16/80/15 | Omnivore; vivíparo, corta | High Fecundity, Nimble; Hive Society, Expansionists |
| Charmaca (Alpaca) | Rocklands | 110/18/12/150/3 | Herbivore; vivíparo, moderada | Soft Skin; Diplomatic Ascension, Xenophiles |
| Chillbara (Capybara) | Swamp | 130/18/10/90/4 | Herbivore; vivíparo, moderada | Content, Peaceful, Arcane Reflexes; Slow Builders, **Telepathic Link**; Serenity Now, Xenophiles; amistoso con todas las especies |
| Herdor (Goat) | Rocklands | 110/15/16/80/3 | Herbivore; vivíparo, moderada | Ancestors Knowledge, Reading Lovers |
| Coolbeak (Penguin) | Permafrost | 110/12/10/80/2 | Omnivore + Fins; ovíparo (Plain Shell) | Frost/Freeze Proof; Permafrost Adaptation; Matriarchy, Xenophiles |
| Crablin (Crab) | Sand | 130/18/12/80/30 (armadura 25) | Omnivore + Algivore; ovíparo (Roe) | Hard Skin; Exoskeleton, Fins, Crab Metamorphosis |
| Scorp (Scorpion) | Jungle, Paradox | 130/30/11/150/25 (armadura 25) | Omnivore; vivíparo, muy larga | Venomous, Poison Immunity; Arcane Desert Adaptation; Xenophobic |
| Turtok (Turtle) | Solo por evolución | 180/12/8/500/20 (armadura 25) | Omnivore + Fins; ovíparo (Colored) | Cautious Instincts; Swamp Adaptation; Matriarchy |
| Reptiloid (Crocodile) | Swamp | 130/20/10/90/10 | Omnivore + Cannibalism; ovíparo | Fins; Swamp Adaptation; Masters of Propaganda; Xenophobic |
| Snok (Snake) | Arcane Desert, Jungle, Swamp | 80/18/10/150/10 | Omnivore; ovíparo | Venomous; Circadian Drift (duerme en edades de luz); Swamp Adaptation; Xenophobic |
| Ribbit (Frog) | Jungle, Mushroom, Swamp | 80/12/7/90/15 | Omnivore; ovíparo (Bubble) | **Dreamweavers** (convierte cultura, idioma o religión a través de los sueños), High Fecundity; Swamp Adaptation |
| Gnapkin (Piranha) | Swamp | 40/30/7/30/20 | Carnivore + Cannibalism + Hematophagy; ovíparo (Roe) | Battle Reflexes; Aggressive, High Fecundity; **sin Amygdala por defecto**; Xenophobic. Las aletas se corrigieron en 0.51.0 |
| Navy Seal (Seal; 0.51.0) | Solo por evolución | 100/10/12/50/10 en la wiki (idéntico al Dunglord, posible error) | Omnivore + Fins; vivíparo, moderada | Agile, Strong, Backstep, Block, Dash, Deflect Projectiles, Dodge; **las 6 adaptaciones de bioma**; cultura Shotgun, Armorsmith y Weaponsmith Mastery |
| Lulliar (Flower Bud) | Flower | 40/5/10/400/10 | Hematophagy + Photosynthetic Skin; reproducción vegetativa | Regeneration; Plant Growth, Gaia Roots, Genetic Mirror; Xenophiles |
| Crystal Golem (Crystal Sword) | Crystal | 250/30/12/1000/2 (armadura 30) | Lithotroph (come minerales); ovíparo, hermafrodita, gestación extremadamente larga | Strong Minded, Shiny; Slow Builders, Cold Resistance, Heat Resistance, Gem Production, Sword Metamorphosis; **sin Amygdala**; aliado de los Dwarf |
| Lemon Man (Bitba) | Lemon | 80/12/14/150/5 | Photosynthetic Skin; hermafrodita | Paranoid, Lucky, Regeneration, Attractive, Poison Immunity; Large Population (1000); Hive Society |
| Garlic Man (Garl) | Garlic | 80/12/20/250/9 | Photosynthetic Skin; vegetativa | Regeneration, Poison Immunity; Hive Society; enemigo jurado de los no-muertos (0.50.5) |
| Candy Man (Smore) | Candy | 85/12/10/150/4 | Carnivore + Cannibalism + Hematophagy; vegetativa (Oviparity "bugged") | Evil, Gluttonous, Strong Minded, Flesh Eater; Annoying Fireworks; **sin Amygdala**; Xenophobic |
| Acid Gentleman (Acid Blob) | Wasteland | 80/18/9/150/10 (gen mutagénico 10) | Omnivore + Cannibalism; fisión, ovíparo (Blob) | Paranoid, Acid Blood/Touch/Proof, Attractive; Bad Genes, Unstable Genome; **sin Amygdala** |
| Punkcorn (Unicorn; 0.51.0) | Celestial | 500/20/15/500/2 | Omnivore; ovíparo (Rainbow) | Healing Aura, Heart of Wizard; Gem Production; clan Magic Blood |
| Dunglord (Beetle; 0.50.5) | Solo por evolución | 100/10/12/50/10 | Omnivore + Xylophagy; ovíparo (Cocoon) | Hard Skin, Slow, Strong; Fast Builders, Exoskeleton (desde 0.50.6), High Fecundity |

- Prestan su arquitectura a otras especies:
  - Ostrich usa la arquitectura de piraña y los estandartes de druida.
  - Seal usa la arquitectura de piraña.
  - Plague Doctor usa la arquitectura de bandido.
  - Greg usa la arquitectura de lobo.
  - Grasshopper, Butterfly y Fly usan la de druida.
  - Skeleton y Rude Skull usan la de nigromante.
  - Fire Skull y Fire Elemental usan la demoníaca.
  - Las civilizaciones animales evolucionadas tienen 5 ciudades base.

  — [Wiki: Creature Genomes and Stats](https://the-official-worldbox-wiki.fandom.com/wiki/Creature_Genomes_and_Stats); [Wiki: Skeleton](https://the-official-worldbox-wiki.fandom.com/wiki/Skeleton)
- Especies con rasgos de cultura o clan pero **sin Prefrontal Cortex por defecto**, que solo forman civilización si ganan sapiencia:
  - Bandit: Thief y Bomberman; enemigo de todas las civilizaciones.
  - Mages (Evil Mage, White Mage, Necromancer, Druid, Plague Doctor).
  - Cold One, Demon, Angle y Snowman.

  — [Wiki: Creature Default Meta-Traits](https://the-official-worldbox-wiki.fandom.com/wiki/Creature_Default_Meta-Traits); [Wiki: Creature Kingdoms](https://the-official-worldbox-wiki.fandom.com/wiki/Creature_Kingdoms)

### Inferences
- "Raza" ya no es una categoría cerrada. La civilización depende de la subespecie (Prefrontal Cortex) y de que el bioma sea apto. Para documentar "qué especies se civilizan" conviene distinguir tres grupos:
  - las 40 especies sapientes por defecto;
  - las que pueden serlo vía Monolito, Rite of Ascension o el editor (casi cualquiera con subespecie, salvo las que tienen Pure);
  - casos especiales: esqueletos de civilización y fantasmas.
- Los "biomas preferidos" de cada raza en 0.50+ salen de dos cosas: los biomas de aparición y los rasgos de adaptación (por ejemplo, Coolbeak y Permafrost Adaptation, Ribbit/Snok/Reptiloid y Swamp Adaptation). La necesidad de adaptación para fundar ciudades sugiere que los biomas "normales" (grass, savanna…) no la requieren; esto no está confirmado explícitamente.
- Cuatro especies sapientes por defecto carecen de Amygdala: Gnapkin, Crystal Golem, Candy Man y Acid Gentleman. Por tanto no tendrán felicidad ni emociones: según la wiki, una unidad sin Amygdala cuenta como "feliz" a efectos de estadísticas ([Wiki: Happiness](https://the-official-worldbox-wiki.fandom.com/wiki/Happiness)).

### Gaps
- **Nombres oficiales en español**: no encontré ninguna fuente pública (archivos de localización, wiki en español o proyecto de traducción) con los nombres oficiales de la versión española, que está al 100 % en móvil desde 0.51.3. La búsqueda de código en GitHub solo encontró `en.json` y `ru.json` de un mod. Todos los nombres ES quedan **sin confirmar**.
- No está documentado cómo exactamente un fantasma obtiene una civilización desde 0.51.0. Sus rasgos de subespecie por defecto (Bioluminescence, Cold Resistance, Hovering, Soulborne Reproduction) no incluyen Prefrontal Cortex. Sin confirmar.
- No se aclara si los biomas de Creature Discovery para los 4 clásicos son de aparición natural o solo con la ley "Drop of Thoughts" (los iconos que lo distinguen no se leen en el texto).
- El genoma del Navy Seal en la wiki es idéntico al del Dunglord, lo que apunta a un posible error de copia. Sin confirmar.
- Se desconoce si los valores de opinión entre especies de 0.21.1 (−50 por especie distinta, etc.) siguen vigentes tras el rework de 0.50.
- Elf no tiene ningún rasgo de ciclo de sueño por defecto, y no está claro si eso significa que no duerme.

## 2. ¿Cómo funciona el sistema de subespecies y genética y qué rasgos de subespecie existen?

### Takeaway
Desde 0.50.0 (01-04-2025) cada criatura pertenece a una subespecie dentro de su especie. La subespecie fija:
- sus **rasgos de subespecie**: 204 contando los 52 fenotipos;
- sus **rasgos de nacimiento** (rasgos individuales garantizados);
- su **genoma**: cromosomas de casillas ("loci") con genes que suman estadísticas base y pueden sinergizar ("golden") o degradarse ("bad").

La subespecie muta al dividirse o evolucionar, según su tasa de mutación. La inteligencia aparece cuando la subespecie obtiene los 4 rasgos cerebrales, sobre todo Prefrontal Cortex, por Monolito, Rite of Ascension, mutación o edición del jugador (GMO).

### Cited Findings

#### Historia del sistema
- Diciembre de 2023: Steam anunció las "species and subspecies". Toda criatura nueva se asigna a una subespecie visible como meta-objeto. El plan era que las subespecies subieran de nivel con los nacimientos y ganaran rasgos corporales con mucha probabilidad de heredarse, con influencia de la comida del bioma. — [Steam: Species, Subspecies, Biomes and you!](https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/5395937983676220804)
- Agosto de 2024: avance del editor de rasgos de subespecie y del "Gene editor for subspecies. Kinda WIP". — [Steam: SneakBox subespecies/genes](https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/5963414363405876891)
- Febrero de 2025: las religiones requieren el rasgo Advanced Hippocampus. Se anunció que se podrían crear tortugas "GMO" con magia, reproducción rápida y miles de años de vida. — [Steam: SneakBox religiones/siestas](https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/1790848102598933)
- 0.50.0 añadió "Subspecies", "Genes" y "Families". — [Changelog oficial](https://www.superworldbox.com/changelog)

#### Subespecie: componentes y reglas
- Componentes de una subespecie: nombre (hasta 30 caracteres; brilla si lo edita el jugador), estandarte, reinos/aldeas/familias, rasgos, rasgos de nacimiento, genes y estadísticas (taxonomía, población, dinero, fecha de creación, desgloses). La pantalla incluye unidades interesantes, pirámide de población y gráficos. — [Wiki: Subspecies](https://the-official-worldbox-wiki.fandom.com/wiki/Subspecies)
- Una especie puede tener infinitas subespecies; una subespecie pertenece a una sola especie. Las subespecies de una misma especie se reproducen entre sí; especies distintas no (por ejemplo, Human × Elf no puede). 0.50.4 corrigió que unidades de la misma especie pero distinta subespecie no pudieran enamorarse. — [Wiki: Subspecies](https://the-official-worldbox-wiki.fandom.com/wiki/Subspecies); [Changelog oficial](https://www.superworldbox.com/changelog)
- Creación: la subespecie nace cuando se genera la especie por primera vez. Una criatura generada cerca de otra de su especie hereda su subespecie; en PC se ve una hebra de ADN desde el cursor. Para crear otra subespecie hay que generar la criatura lejos. — [Wiki: Subspecies](https://the-official-worldbox-wiki.fandom.com/wiki/Subspecies)
- Cambios relacionados con la generación:
  - 0.50.4: al generar cerca de una subespecie existente ya no se añaden los rasgos por defecto de la especie, solo los de nacimiento de la subespecie.
  - 0.51.0: la nueva unidad también recibe la cultura, el idioma y la religión.

  — [Changelog oficial](https://www.superworldbox.com/changelog)
- Condiciones derivadas de la subespecie: es "sapient" si tiene Prefrontal Cortex, "advanced memory" si tiene Advanced Hippocampus, "emotions" si tiene Amygdala y "magic" si tiene algún rasgo de la categoría Talent. — [Wiki: Subspecies](https://the-official-worldbox-wiki.fandom.com/wiki/Subspecies)
- Cambios recientes:
  - 0.51.0: "taxonomy in subspecies is now a separate element", y la lista de familias se separa entre sapientes y no sapientes.
  - 0.51.1: corrección del rango taxonómico de los Punkcorns.
  - 0.50.5: pestañas sapient/non-sapient en la lista de subespecies.

  — [Changelog oficial](https://www.superworldbox.com/changelog)

#### Genes y cromosomas (editor de genes)
- Los genes fijan las estadísticas base de la subespecie, con un efecto que "rivaliza" con el de los rasgos. — [Wiki: Gene Editor](https://the-official-worldbox-wiki.fandom.com/wiki/Gene_Editor)
- Cada casilla ("locus") puede estar en tres estados:
  - **Golden** ("synergized"): duplica el bono. Exige que los colores de los nodos coincidan con los genes adyacentes (los bordes y las casillas vacías no cuentan, pero debe sinergizar al menos por un lado).
  - **Normal**.
  - **Bad** (morado): la mitad de bono, causado por un gen o amplificador dañino adyacente. "Bad" tiene prioridad sobre "golden".

  — [Wiki: Gene Editor](https://the-official-worldbox-wiki.fandom.com/wiki/Gene_Editor)
- Casillas especiales:
  - Los **amplificadores dorados** aparecen al generarse y sinergizan con cualquier gen.
  - Los genes **mutagénicos** son dorados por defecto.
  - Los genes **Male Bonus/Female Bonus** copian los bonos de los genes adyacentes solo para machos o solo para hembras.
  - 0.50.5: un cromosoma totalmente sinergizado se muestra dorado.

  — [Wiki: Gene Editor](https://the-official-worldbox-wiki.fandom.com/wiki/Gene_Editor); [Changelog oficial](https://www.superworldbox.com/changelog)
- Cromosomas: siempre de 6 casillas de ancho. Su número, tamaño y casillas se fijan al crear la subespecie y el jugador no puede editarlos. Tamaños (casillas abiertas / amplificadores / vacías):
  - Big (30): 18–25 / 1–4 / 4–8.
  - Medium (24): 16–20 / 1–3 / 3–5.
  - Small (18): 11–15 / 1–3 / 2–4.
  - Tiny (12): 7–11 / 0–2 / 1–3.

  El primer cromosoma es Big o Medium en civilizaciones clásicas y animales, Tiny en insectos y aleatorio en el resto. — [Wiki: Gene Editor](https://the-official-worldbox-wiki.fandom.com/wiki/Gene_Editor)
- Genes disponibles (niveles y bonos):
  - Health I–V: +1/10/50/100/300.
  - Stamina I–III: +10/50/100.
  - Damage I–III y Armor I–III: +1/6/10.
  - Speed I–III: +1/2/5.
  - Diplomacy, Warfare, Stewardship e Intelligence I–III: +1/2/3.
  - Lifespan I–IV: +5/20/50/100.
  - Offspring I–IV: +1/3/5/10.
  - Birth Rate I: +1.
  - Attack Speed I: +1; se desbloquea con el logro "Genes Explorer".
  - Bigger Size: +30 % tamaño; logro "Simply Stupid Genetics".
  - Smaller Size: −10 %; logro "Ant World".
  - Mutagenic: +1 a la tasa de mutación.
  - Harmful, Male Bonus y Female Bonus.

  — [Wiki: Gene Editor](https://the-official-worldbox-wiki.fandom.com/wiki/Gene_Editor)
- Genoma por defecto: la mayoría de las especies tiene tasa de mutación 1–2, pero algunas tienen 10 (Acid Gentleman). El juego rellena los genes por defecto eligiendo el de mayor nivel el 80 % de las veces y rellena el resto con genes básicos. — [Wiki: Gene Editor](https://the-official-worldbox-wiki.fandom.com/wiki/Gene_Editor)
- Leyes de mundo y cambios de 0.51.0:
  - La ley "Gene Spaghetti" (0.50.4) aleatoriza cada gen con un 77,7 % de probabilidad.
  - 0.51.0 aumentó los genes de velocidad por defecto en "most civilization species".

  — [Wiki: Gene Editor](https://the-official-worldbox-wiki.fandom.com/wiki/Gene_Editor); [Changelog oficial](https://www.superworldbox.com/changelog)
- ADN: las bases T, G, A y C se asocian a los colores rojo, amarillo, verde y azul de los nodos. La secuencia de cada gen deriva de una semilla "life DNA" con la fecha y hora UTC de creación del mundo. El primer, último, 7.º y 9.º caracteres fijan los colores izquierdo, derecho, superior e inferior. — [Wiki: Gene Editor](https://the-official-worldbox-wiki.fandom.com/wiki/Gene_Editor)
- Límites teóricos: hasta 43 cromosomas y 324 casillas por subespecie, con un límite de 300 casillas para genes por defecto. — [Wiki: Gene Editor](https://the-official-worldbox-wiki.fandom.com/wiki/Gene_Editor)

#### Mutación y evolución
- Tasa de mutación individual: al crecer, la unidad recibe 0–2 rasgos aleatorios de crecimiento. Al nacer, recibe entre 1 y (Mutation+1)+1 rasgos de nacimiento aleatorios, ponderados por su "birth rate". — [Wiki: Gene Editor](https://the-official-worldbox-wiki.fandom.com/wiki/Gene_Editor)
- Cuando una subespecie se divide en una nueva:
  - clona los rasgos (salvo en subespecies zombi) y los cromosomas;
  - hace Y+1 mutaciones de genes, con Y = aleatorio(0..Mutation+1)+1;
  - añade y quita Y rasgos del "mutation pool".

  La rareza pondera el pool: Normal +10, Rare +6, Epic +3, Legendary +1. — [Wiki: Gene Editor](https://the-official-worldbox-wiki.fandom.com/wiki/Gene_Editor); [Wiki: Subspecies Traits](https://the-official-worldbox-wiki.fandom.com/wiki/Subspecies_Traits)
- Cambios de versión en la mutación:
  - 0.50.5: los límites de población de la subespecie ya no se añaden ni quitan durante las mutaciones.
  - 0.50.6: se redujo la tasa de mutación de rasgos y se corrigió que una ascensión o mutación dejara genes vacíos.

  — [Changelog oficial](https://www.superworldbox.com/changelog)
- Monolito: ver la pregunta 1. Además, el fenotipo cambia según el bioma y hay un 10 % de "biome mutation":
  - Celestial → The Light Orb; Enchanted → Energy Being; Paradox → Fractal; Rocklands → Living Rock;
  - Singularity → Void Form; Swamp → Tentacle Horror; Wasteland o Biomass → Abomination;
  - Tumor → Blood Vortex; Cyber → The Orb.

  El Monolito existe como edificio desde 0.22.0 (05-06-2023), pero solo funciona desde la beta 0.50 (01-04-2025). — [Wiki: Monolith and Evolution](https://the-official-worldbox-wiki.fandom.com/wiki/Monolith_and_Evolution)
- **Rite of Ascension** (plot): permite evolucionar sin Monolito. Requisitos según la wiki:
  - ser jefe de clan, con el rasgo Evil y la religión con Rite of Change;
  - que el clan no tenga Mark of Becoming;
  - inteligencia ≥5 y ≥2 en guerra, administración y diplomacia;
  - nivel ≥7, 100 de dinero y reino ≥500 habitantes.

  Afecta a todo el clan, ignora el estado Confused y añade "Ascentus" al nombre de la subespecie. — [Wiki: Monolith and Evolution](https://the-official-worldbox-wiki.fandom.com/wiki/Monolith_and_Evolution)
- Persistencia tras la evolución:
  - 0.50.1: al evolucionar o transformarse, las unidades conservan genealogía, padres, amantes, mejores amigos, botín, dinero y nivel, además de las metas; el rey no pierde la corona.
  - 0.50.5: la evolución deja de contar como tipo de muerte.

  — [Changelog oficial](https://www.superworldbox.com/changelog)
- Editar los rasgos de una subespecie le da el rasgo **GMO**. Evolucionar con el Monolito o la Rite of Ascension da **Uplifted**. — [Wiki: Subspecies Traits](https://the-official-worldbox-wiki.fandom.com/wiki/Subspecies_Traits)
- Ley "Mutant Box" (0.50.4): añade 1–4 rasgos aleatorios a la subespecie o a sus rasgos de nacimiento y elimina los de nacimiento por defecto. Algunos rasgos nunca salen al azar: Grin Mark, Antimatter Essence, Geophagy, Unmoving, GMO, Uplifted y los fenotipos. — [Wiki: Subspecies Traits](https://the-official-worldbox-wiki.fandom.com/wiki/Subspecies_Traits); [Changelog oficial](https://www.superworldbox.com/changelog)

#### Fenotipos
- Hay 52 fenotipos: rangos de color de piel o pelaje que dependen de la especie y del bioma (por ejemplo, Skin Purple para los elfos en Celestial). Lista completa: Aqua, Black Blue, Bright Blue, Bright Green, Bright Orange, Bright Pink, Bright Purple, Bright Red, Bright Salmon, Bright Teal, Bright Violet, Bright Yellow, Candy, Corrupted, Crystal, Dark Blue, Dark Green, Dark Orange, Dark Pink, Dark Purple, Dark Red, Dark Salmon, Dark Teal, Dark Violet, Dark Yellow, Desert, Gray Black, Infernal, Jungle, Lemon, Magical, Mid Gray, Pink Yellow Mushroom, Polar, Savanna, Skin Black, Skin Blue, Skin Dark, Skin Green, Skin Light, Skin Medium, Skin Mixed, Skin Pale, Skin Pink, Skin Purple, Skin Red, Skin Yellow, Soil, Swamp, Toxic Green, White Gray y Wood. Desde 0.50.5 una subespecie admite varios fenotipos. 0.51.0 corrigió que un bebé heredara el fenotipo de otra subespecie si la suya no lo permitía. — [Wiki: Phenotypes](https://the-official-worldbox-wiki.fandom.com/wiki/Phenotypes); [Changelog oficial](https://www.superworldbox.com/changelog)

#### Lista completa de rasgos de subespecie
Fuente de toda la lista: [Wiki: Subspecies Traits](https://the-official-worldbox-wiki.fandom.com/wiki/Subspecies_Traits). Son 204 en total, incluidos los 52 fenotipos. Las correcciones de versión se citan del [Changelog oficial](https://www.superworldbox.com/changelog).

- **Harmony** (límite de población; son excluyentes entre sí): Minimal Population (50), Small Population (100), Moderate Population (500), Large Population (1000) y Expansive Population (3000). Sin uno de ellos, la población no tiene límite.
- **Advanced Brain**: Prefrontal Cortex (sapiencia y civilización), Advanced Hippocampus (cultura, religión, lectura), Amygdala (emociones y felicidad; huye de carnívoros, reflexiona) y Wernicke's Area (idiomas, socializar). Pueden aparecer por mutación y se pierden al volverse zombi.
- **Mind**:
  - Cautious Instincts: el doble de probable que huya al sorprenderse (30→60 %).
  - Dreamweavers: altera los sueños ajenos. Tiene un 50 % de convertir de forma independiente la cultura, el idioma y la religión; aturde 5 s y da "Voices in my head", con un 10 % de Confused.
  - Fast Builders (construcción +2) y Slow Builders (−1).
  - Genetic Psychosis: 1 % de contraer Madness al envejecer si la unidad supera el 70 % de su vida.
  - Hyper Intelligence: inteligencia +30.
  - Inquisitive Nature: investiga más (60→90 %).
  - Pure: inmune al Monolito y a la Rite of Ascension.
  - Super Positivity: no puede entristecerse.
  - Telepathic Link: socializa a distancia.
- **Body**:
  - Stomach: necesita comida. Quitarlo elimina las dietas; añadirlo pone Omnivore.
  - Big Stomach (nutrición máx. +100) y Voracious (metabolismo +10).
  - Accelerated Healing: al envejecer se cura de Infected, Mush Spores, Tumor Infection, Plague, Crippled, Eyepatch y Skin Burns.
  - Aquatic: vive en el agua y sufre daño fuera de ella.
  - Bad Genes: 1 % al envejecer de recibir Fragile Health, Weak, Slow, Fat o Ugly.
  - Bioluminescence: emite luz.
  - Cold Resistance (inmune a Frozen; puede construir en permafrost) y Heat Resistance (inmune a Burning; puede construir en el bioma infernal).
  - Enhanced Strength (daño +50) y Exoskeleton (armadura +10 %).
  - Fins (nada más rápido) y Good Throwers (+6 casillas de lanzamiento).
  - High Fecundity (birth rate +5) y Hovering (flota y evita minas).
  - Hydrophobia: daño en agua o lluvia y en las edades Tears/Ice/Despair a la intemperie.
  - Long Lifespan: vida +100.
  - Pollinator: poliniza; 10 de polen = 1 de miel para la aldea.
  - Unmoving: no se mueve.
- **Diet**:
  - Omnivore y Herbivore.
  - Carnivore: caza presas de su tamaño o menores; daño del 15 % de la vida máx. +1.
  - Cannibalism: come a su especie si su nutrición baja del 10 % y está hambriento.
  - Algivore (algas), Florivore (flores, +15), Folivore (vegetación, +10), Frugivore (bayas, +30).
  - Geophagy (come casillas de bioma: +30 y 30 % de obtener un rasgo del bioma), Graminivore (hierba), Granivore (cultivos).
  - Hematophagy (sangre), Insectivore (según la wiki, "bugged": funciona como carnívoro), Lithotroph (minerales; corregido en 0.50.5), Nectarivore, Piscivore, Xylophagy (madera, +40).
  - Photosynthetic Skin: gana 2–9 de nutrición, salvo en edades oscuras.

  En 0.51.4 la wiki señala un bug de Cannibalism: los caníbales no pueden dañarse entre sí.
- **Rebirth**: solo se activa si la unidad vivió más del 70 % de su vida. Fenix Born renace como su misma especie; Butterfly, Chicken, Crab, Sword (crystal sword) y Wolf Metamorphosis renacen como esa criatura.
- **Growth**:
  - Mythril Form (mitril al morir; corregido en 0.51.0), Plant Growth y Tree Growth (planta o árbol al morir).
  - Gaia Roots: 30 % de una nube de vida al morir.
  - Parental Care: los recién nacidos son Invincible 90 s.
  - Rapid Aging: 50 % de envejecer 1 año extra, dos tiradas.
- **Bioproducts**: al defecar produce gemas, oro, piedra o setas en lugar de fertilizante: Gem Production, Gold Production, Stone Production y Mushroom Production.
- **Chaos**:
  - Aggressive: más rabietas si la felicidad es baja.
  - Annoying Fireworks: fuegos artificiales al morir.
  - Antimatter Essence: bomba de antimateria al morir.
  - Fire Elemental Form: se vuelve elemental de fuego al morir.
  - Genetic Mirror: los hijos heredan todos los rasgos biológicos.
  - Nimble: 50 % de robar el objeto del rival en cuerpo a cuerpo y aturdirlo 1 s.
  - Shiny Love: roba dinero.
  - Spicy Kids: 0–5 partículas de fuego al nacer.
  - Unstable Genome: baraja los genes de la subespecie periódicamente; corregido en 0.50.3.
- **Talents** (hechizos innatos): Gift of Air (tornado), Gift of Blood (lluvia de sangre), Gift of Death (esqueleto y maldición), Gift of Fire (fuego), Gift of Harmony (lluvia de sangre y curar), Gift of Life (semillas y vegetación), Gift of Thunder (rayo), Gift of the Void (teletransporte) y Gift of Water (escudo).
- **Sleep Cycles**:
  - Energy Preserver: el hambre no baja (posiblemente "bugged" según la wiki; ver Gaps).
  - Polyphasic Sleep: siestas de 20–60 s con enfriamiento de 90 s; 100 s si no hiberna.
  - Monophasic Sleep: sueños de 40–90 s con enfriamiento de 200 s.
  - Prolonged Rest: duplica la duración del sueño.
- **Hibernation** (episodios de 100 s con enfriamiento de 30 s):
  - Nocturnal Dormancy: edades Dark y Despair.
  - Circadian Drift: edades Hope y Wonders.
  - Winter Slumberers: Ice y Despair.
  - Chaos Driven: todas salvo Chaos.
- **Reproduction Strategy**: Oviparity (huevos; maduración +1) y Viviparity (parto; +1).
- **Reproduction Methods** (enfriamiento):
  - Sexual (20 s; macho + hembra; birth rate +3).
  - Spore (60 s; 3–9 esporas; requiere el estado Just Ate).
  - Budding (50 s; requiere ≥90 % de salud).
  - Fission (20 s; ≥90 % de salud; divide salud, nutrición y felicidad).
  - Hermaphroditic (20 s; cualquier par).
  - Parthenogenesis (40 s; hembras solas).
  - Vegetative (30 s; estados Taking Roots y Uprooting; maduración +12).
  - Divine (60 s; una vez en la vida; da gemelos macho y hembra con Miracle Born).
  - Soulborne (se reproduce atacando a un ser con alma).
  - Metamorph (convierte niños de otra subespecie con alma en su especie).
- **Gestation** (maduración en meses): Short +2, Moderate +4, Long +9, Very Long +20 y Extremely Long +50. 0.50.6 dio gestación extremadamente larga a la "crystal people"; 0.51.0 acortó la de los conejos.
- **Egg Types** (excluyentes; maduración extra): Alien +7, Blob +2, Bubble +1, Candy +3, Cocoon +6, Colored +3, Crystal +10, Eyeball +4, Face +5, Flames +6 (fuego al eclosionar), Ice +8 (nieve), Metal Box +15, Orb +6, Pumpkin +5, Rainbow +3, Roe +3, Plain Shell +3 y Spotted Shell +3.
- **Mutations** (solo visuales): The Light Orb, Abomination, Blood Vortex, Burger Being, Energy Being, Fractal, Living Rock, The Orb, Tentacle Horror y Void Form. 0.51.0 añadió "skins for zombie versions of subspecies mutations".
- **Adaptations** (permiten construir y anulan la lentitud del bioma): Corruption (además inmune a Cursed en Corrupted), Arcane Desert, Infernal, Permafrost, Swamp y Wasteland. Se obtienen al generar la subespecie en ese bioma o al llover semillas de bioma (0.50.1). 0.51.0 añadió la inmunidad a la ralentización en desierto/arena, pantano y permafrost/hielo, y que la nieve y el permafrost ralenticen un poco. La Sand Adaptation se eliminó en 0.50.1.
- **Fate**: Grin Mark (0.50.4). La wiki dice que mata periódicamente a miembros "while the grin reaper world law is enabled". El changelog de 0.51.0 indica "removed grin reaper world law", "grin reaper traits for more meta objects" y "grin reaper trait moved into Fate trait group": **la descripción de la wiki está desfasada**.
- **Special**: GMO (subespecie editada) y Uplifted (evolucionada).

### Inferences
- La "evolución" de WorldBox es dirigida por eventos (Monolito, ritos, mutaciones al dividirse) y no por selección natural continua. El genoma fija estadísticas base y los rasgos de subespecie fijan comportamientos: dieta, sueño, reproducción y capacidades cerebrales.
- Como la sapiencia es un rasgo de subespecie, una especie puede tener a la vez subespecies civilizadas y salvajes. 0.51.0 corrigió los bebés mixtos, sapiente × no sapiente, que se unían a ciudades.

### Gaps
- No se documenta qué dispara de forma natural la división de una subespecie aparte del Monolito, la Rite of Ascension y la edición. Tampoco si el plan de 2023 de "niveles de subespecie por nacimientos" llegó a implementarse. Sin confirmar.
- La descripción de Energy Preserver ("el hambre no baja") puede estar desfasada: 0.51.0 corrigió "energy preserver trait prevents spending nutrition fully".
- La lista de Herbivore de la wiki incluye Scorpion, pero 0.51.0 corrigió "scorpions being herbivores". La wiki está parcialmente desfasada en ese punto.
- El changelog llama "desert adaptation" a lo que la wiki llama "Arcane Desert Adaptation". El nombre exacto in-game no está confirmado.
- Nombres oficiales en español: sin confirmar.

## 3. Lista completa de rasgos individuales (unit traits): efectos y cómo se obtienen, heredan o eliminan

### Takeaway
En 0.51.x hay **116 rasgos de criatura** en 15 grupos: Cognitive, Mind, Spirit, Physique, Health, Body, Appearance, Protection, Skills, Merits, Acquired, Fun, Fate, Miscellaneous y Special. Se obtienen de varias formas:
- al nacer: rasgos de nacimiento de la subespecie, herencia ponderada y mutación;
- al crecer;
- por libros, comidas, biomas, combate, edad, enfermedades y eventos;
- por el editor del jugador, lo que deja la marca Scar of Divinity.

Se eliminan con la luz divina, Accelerated Healing, Regeneration o una metamorfosis. En 0.50 Cursed y Voices in My Head pasaron de rasgo a estado.

### Cited Findings

#### Mecánica general
- La wiki cuenta 116 rasgos y 4 rarezas: Normal, Rare, Epic y Legendary; esta última se desbloquea con logros. Se desbloquean en el editor al inspeccionar criaturas que los tienen. Los poderes Gamma, Omega y Delta Rain dan rasgos en masa y añaden Scar of Divinity. — [Wiki: Creature Traits](https://the-official-worldbox-wiki.fandom.com/wiki/Creature_Traits)
- Historia del sistema:
  - Los rasgos existen desde la versión 0.4.141.
  - 0.14.0 "everythingbox" (26-05-2022) añadió el editor de rasgos con desbloqueos y rasgos ligados a logros.
  - 0.14.1 añadió las lluvias de rasgos (gamma, delta, omega).
  - 0.21.0 separó el editor por categorías.

  — [Wiki: Creature Traits](https://the-official-worldbox-wiki.fandom.com/wiki/Creature_Traits); [Changelog oficial](https://www.superworldbox.com/changelog)
- Herencia (fórmula de la wiki, que avisa de que "puede ser incorrecta"):
  - Cada rasgo de los padres entra en una lista tantas veces como su Birth Rate + Inheritance Rate.
  - El hijo intenta heredar floor(0,25 × total) rasgos, con mínimo 1.
  - Si un rasgo es opuesto a uno ya recibido, se omite.
  - El orden de aplicación es: rasgos de nacimiento de la subespecie → herencia → rasgos de nacimiento aleatorios según la tasa de mutación.

  0.50.5: "adjusted traits inheritance formula, so babies won't receive almost all parent's traits". — [Wiki: Reproduction](https://the-official-worldbox-wiki.fandom.com/wiki/Reproduction); [Changelog oficial](https://www.superworldbox.com/changelog)
- Rasgos al crecer: al hacerse adulto, la unidad prueba 0–2 rasgos de una lista ponderada por "grow up rate":
  - Ambitious, Content, Deceitful, Greedy, Honest, Lustful, Paranoid y Miner: 5.
  - Bloodlust: 4.
  - Pacifist: 3.
  - Savage y Pyromaniac: 2.

  Pyromaniac solo se da a subespecies con Prefrontal Cortex desde 0.50.6. — [Wiki: Reproduction](https://the-official-worldbox-wiki.fandom.com/wiki/Reproduction); [Changelog oficial](https://www.superworldbox.com/changelog)
- Los rasgos del grupo Mind tienen un 50 % de transmitirse al leer un libro que los contenga. — [Wiki: Creature Traits](https://the-official-worldbox-wiki.fandom.com/wiki/Creature_Traits)
- Diciembre de 2024: "certain traits can now be shared through books and small talks". — [Steam: SneakBox idiomas](https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/1784506359118256)
- Comidas que dan rasgos (introducidas en 0.14.0):
  - té y sal de cristal: Caffeinated;
  - pimientos: Fire Proof;
  - setas: Madness, Strong Minded, Paranoid o Content;
  - remolacha maligna: Pyromaniac o Evil;
  - pastel o hamburguesa: Fat;
  - caramelos: Tiny, Giant, Bloodlust o Fat;
  - limones: Eagle Eye o Regeneration;
  - plátano: Unlucky;
  - carne o pescado: Tough o Strong;
  - mermelada: Regeneration;
  - sushi: Fast.

  — [Changelog oficial](https://www.superworldbox.com/changelog)
- La wiki actual (0.50+) atribuye a las comidas, entre otros: Pine Cone (Strong, Tough, Regeneration, Frost Proof), Snow Cucumber (Frost Proof), Desert Berry y Ale (Poison Immunity) y Celestial Avocado (Sunblessed). — [Wiki: Creature Traits](https://the-official-worldbox-wiki.fandom.com/wiki/Creature_Traits)
- Entrenar con muñecos da un 15 % de obtener un rasgo de Skills. 0.50.4 aumentó esa probabilidad, y 0.51.0 hizo que Bomberman y Pyromaniac ya no se obtengan así. — [Wiki: Creature Traits](https://the-official-worldbox-wiki.fandom.com/wiki/Creature_Traits); [Changelog oficial](https://www.superworldbox.com/changelog)
- Rayos: 0.51.0 indica que "immortal/energized won't be given to units from lightning caused by rites or spells". Por tanto, los rayos del jugador siguen pudiendo darlos. — [Changelog oficial](https://www.superworldbox.com/changelog)
- Cambios de 0.51.0 al añadir o quitar rasgos:
  - Añadir o quitar un rasgo ya no restaura salud, maná ni resistencia, salvo que el rasgo las afecte.
  - Se corrigió que Infertile no funcionara.
  - Fire Proof y Heat Resistance protegen ya de la lava.

  — [Changelog oficial](https://www.superworldbox.com/changelog)

#### Lista por grupo
Fuente de toda la lista: [Wiki: Creature Traits](https://the-official-worldbox-wiki.fandom.com/wiki/Creature_Traits), salvo donde se indica el [Changelog oficial](https://www.superworldbox.com/changelog) para versiones. Abreviaturas: "admin." = Stewardship; B/I/G = tasas de nacimiento, herencia y crecimiento.

**Cognitive**
- **Eagle Eyed** (+): precisión +5, crítico +15 %. Bioma Arcane Desert, limón. B3/I5. Opuesto: Short Sighted.
- **Genius** (+): inteligencia +10, diplomacia +5, administración +7, guerra +5, ciudades +3, lealtad −10. Puede leer cualquier libro. Biomas Lemon y Celestial; logro Great Traits Explorer; Fox, Monkey, Turtle. Se pierde al volverse zombi.
- **Short Sighted** (−): precisión −5, crítico −5 %. B5/I5.
- **Stupid** (−): daño +5, ciudades −3, inteligencia −5, diplomacia y guerra −2, administración −5, lealtad −15. Opuesto: Genius y Wise.
- **Thief** (−): roba objetos y dinero. Logro Not On My Watch; Bandit.
- **Wise** (+): +1 a diplomacia, administración, guerra e inteligencia; cabeza canosa. 30 % anual a partir de los 40 años; White Mage.

**Mind** (50 % al leer un libro con el rasgo)
- **Ambitious**: ciudades +5, guerra +4, diplomacia +2, administración +1, lealtad −15. Logro Middle Earth; Human, Slypaw. G5.
- **Arcane Reflexes**: lanzamiento de hechizos +50 %. Chillbara.
- **Battle Reflexes**: habilidad de combate +50 %. Meowmorph, Gnapkin. Este y Arcane Reflexes eran inobtenibles hasta la corrección de 0.50.6 ("arcane and battle reflexes not obtainable").
- **Content** (+): lealtad +10, diplomacia y administración +2, guerra −2. Setas; Chicken, Capybara, Chillbara.
- **Deceitful** (−): administración +4, diplomacia +1, lealtad −20. Slypaw.
- **Evil**: guerra +10, ciudades −2; requisito de la Rite of Ascension; no puede ser maldecido ni bendecido.
  - Fuentes: remolacha maligna, o 50 % anual a partir de los 300 años si es inmortal.
  - Por defecto en Smore, Necromancer, Evil Mage, Fire Skull, Demon, Candy Man y Greater Crab.
- **Gluttonous** (−): come dos raciones. Bioma Candy.
- **Greedy** (−): guerra +4, ciudades +2, diplomacia −2, administración −3, lealtad −5. Baakin.
- **Honest** (+): lealtad +5, administración +3, diplomacia +2, guerra −2.
- **Hotheaded** (−): más maldiciones y llanto. Evil Mage, Rude Skull. 0.50.4 hizo que se active con menos frecuencia.
- **Lustful**: descendencia +20 %, diplomacia −2. Añadido en 0.21.0.
- **Paranoid** (−): guerra +4, ciudades −1, diplomacia −2, lealtad −15.
- **Peaceful** (+): nunca ataca primero; recibe Festive Spirit cuando acaban las guerras. Se pierde al volverse zombi, demonio, tumor, mush o metamorfoseado, y al contraer Madness.
- **Psychopath** (−): inmune a efectos negativos de felicidad, como la muerte de familiares. Angle por defecto.
- **Pyromaniac**: lanza una antorcha antes de atacar (resistencia 30, enfriamiento 8 s, 20 %). Logro World War. 0.51.0 redujo su tasa.
- **Strong Minded** (+): no llora por infelicidad; inmune a Madness, los Desires, Tantrum, Confused, Rage y "Join or Die". Desde 0.50.6 **ya no bloquea la posesión**.

**Spirit**
- **Bloodlust** (−): guerra +5, ciudades +3, lealtad −20, +10 de felicidad al matar. Caramelos; logro The Demon; Orc, Lil Pumpkin.
- **Burning Feet**: quema el suelo si tiene un objetivo o está de mal humor (cambio de 0.51.0). Logro The Hell; Demon; los elementales de fuego lo tienen desde 0.51.0.
- **Cold Aura**: congela el suelo alrededor. Cold One, Snowman.
- **Flesh Eater**: recupera un 5 % de salud al golpear. Añadido en 0.14.0.
- **Healing Aura**: 20 % de curar 10 PV y quitar Plague a aliados en 4 casillas. Unicorn, Druid, Fairy.
- **Heart of Wizard**: maná +1000 %. Unicorn.
- **Lucky** (+): vida +7, birth rate +5, precisión +4, crítico +30 %. Bioma Clover.
- **Moonchild**: inteligencia +3, daño +50 %, velocidad +10 % solo en la Age of Moon. Elf, Fairy; añadido en 0.21.0.
- **Nightchild**: guerra +3, crítico +3 %, daño +50 %, velocidad +10 % en las edades Dark, Moon y Despair. Orc, Wolf; añadido en 0.21.0.
- **Pacifist** (+): lealtad +50, diplomacia +10, guerra −4; no conspira guerras ni rebeliones.
- **Savage**: toma recursos de cadáveres de su propia especie. Orc; desde 0.5.155. Desde 0.50.2, sin Savage las unidades no recogen recursos de su propia especie.
- **Unlucky** (−): vida −13, precisión −4, crítico −30 %, 20 % de tropezar con aturdimiento de 5 s. Plátano. Desde 0.51.0 hace tropezar en vez de atraer meteoritos.

**Physique**
- **Agile** (+): resistencia +20, vida +3, combate +20 %, tamaño −10 %.
- **Clumsy**: vida −50 %.
- **Fast** (+): velocidad de ataque +5, velocidad ×1,3. Bioma Savanna.
- **Fat** (−): tamaño +20 %, daño +10 %, resistencia −50 %, masa +30 %. Candy; Bad Genes. Mejorado en 0.50.2.
- **Giant** (+): tamaño y salud +50 %, velocidad −25 %. Biomas Rocklands y Celestial; logro TORNADO.
- **Hard Skin** (+): armadura +5 %.
- **Slow** (−): velocidad −50 %, velocidad de ataque −5; no puede usar acciones de combate avanzadas.
- **Soft Skin** (−): armadura −5 %. Lo tienen los Elf y los migrantes de la ley Handsome Migrants.
- **Strong** (+): daño +50 %, vida +3, guerra +2. Bioma Crystal.
- **Tiny** (−): velocidad +25 %, tamaño −20 %, salud −25 %. Biomas Jungle y Singularity; logro Baby Tornado.
- **Tough** (+): armadura +10 %, vida +4, guerra +1. Logro Destroy Worldbox.
- **Weak** (−): daño −50 % y −2, guerra −2, vida −6. Bioma Corrupted.
- **Weightless**: salta más alto y no activa minas. Elf y la mayoría de criaturas pequeñas.

**Health**
- **Boosted Vitality**: salud +50 %. Se pierde al clonar.
- **Fertile** (+): birth rate +4, descendencia +40 %.
- **Fragile Health**: salud −50 %. Clones; Bad Genes.
- **Immortal** (+): no muere de vejez; lealtad −20. Logro The King of Kings.
- **Immune** (+): inmune a enfermedades (Plague, Infected, Mush Spores, Tumor Infection) y a los estados Coughing y Ash Fever. Bioma Garlic; I10.
- **Infertile** (−): sin descendencia.
- **Long Liver**: vida +50 %. Biomas Paradox y Singularity. En 0.21.0 daba +30 años.
- **Regeneration** (+): 20 % de recuperar un 2 % de salud si tiene la barriga llena; 5 % de quitar Crippled, Skin Burns o One Eyed. No funciona si está infectado.
- **Super Health**: vida +100, salud +10 000 %. Logro Super Traits Explorer.

**Body**
- **Acid Blood**: inmune al ácido; suelta ácido al morir.
- **Acid Touch**: 30 % de convertir el suelo en ácido.
- **Fire Blood**: suelta fuego al morir. Infernal; pimientos.
- **Heliophobia**: pierde un 10 % de salud +1 bajo la luz en las edades Hope, Sun y Chaos. Snowman.
- **Mute**: no habla, no maldice, no usa hechizos de religión. 0.50.4 dice que "can still socialize".
- **Poisonous**: envenena a quien se lo come. La wiki duda de que funcione; 0.50.5 corrigió "poisonous trait didn't work".
- **Sunblessed**: 50 % de recuperar un 5–10 % de salud de día. Celestial Avocado.
- **Titan's Lungs**: resistencia +1000 %. Logro Ninja Turtle.
- **Venomous**: 30 % de envenenar al golpear.

**Appearance**
- **Attractive** (+): diplomacia +2, administración +1, descendencia +60 %, crítico +10 %. Biomas Enchanted y Flower.
- **One Eyed** (−): precisión −5, crítico −15 %. 2 % por golpe de arma; curable.
- **Golden Tooth** (+): diplomacia +2. Los reyes tienen un 5 % anual a partir de los 45 años. Añadido en 0.10.0.
- **Skin Burns** (−): velocidad −25 %, vida −5. 50 % por cada daño de quemadura. En 0.7.0 se llamaba "Burned Skin".
- **Ugly** (−): descendencia −30 %. Bioma Wasteland; Bad Genes.

**Protection**
- **Acid Proof**: inmune al ácido.
- **Bubble Defense**: 10 % de obtener el estado Shield durante 5 s al ser golpeado. Añadido en 0.21.0.
- **Fire Proof**: inmune al calor.
- **Frost Proof**: inmune al frío. Se añadió en 0.7.0 como "Freeze proof"; ver Gaps.
- **Poison Immunity**: inmune al veneno.
- **Thorns**: 50 % de devolver el 20 % del daño en cuerpo a cuerpo. Añadido en 0.21.0.

**Skills** (acciones de combate)
- **Backstep** (resistencia 10): retrocede antes de un ataque a distancia.
- **Block** (5): bloquea golpes.
- **Dash** (10): carga antes del cuerpo a cuerpo.
- **Deflect Projectiles** (5): devuelve proyectiles.
- **Dodge** (5): esquiva.

**Merits** (no aparecen con la ley Mutant Box)
- **Dragonslayer**: por matar un dragón.
- **Kingslayer**: por matar un rey; lealtad −25. Añadido en 0.8.0.
- **Mageslayer**: por matar a magos, al Chosen One o a usuarios de ritos. Añadido en 0.8.0.
- **Veteran**: combate, daño y salud +10 %. Se obtiene con 11 bajas.

**Acquired**
- **Blessed**: vida +5, daño, salud y velocidad +50 %, diplomacia +20 %. Impide convertirse en demonio por Rage; se pierde al volverse fantasma.
- **Crippled** (−): velocidad −50 %, descendencia −50 %. 2 % por golpe de arma o el rasgo de clan Bonebreakers.
- **Infected**: se vuelve zombi al morir; pierde un 10 % de salud periódicamente; I20.
- **MUSH Spores**: se vuelve mush al morir; velocidad +30 %.
- **Plague**: daño −50 %, velocidad −30 %, vida −30; contagio por proximidad o por densidad de unidades Contagious. Logro Great Plague.
- **Tumor Infection**: se vuelve tumor al morir. 5 % al pisar creep de tumor; añadido en 0.9.0.

**Fun**
- **Bomberman**: lanza una bomba antes de atacar. Bandit. 0.51.0 lo pasó al grupo "chaos".
- **Death Bomb** y **Death Nuke**: explotan al morir. Añadidos en 0.14.0.
- **Energized**: vida +7, velocidad +20 %, rayo pequeño al morir. Añadido en 0.5.161; desde 0.22.0 solo lanza rayos pequeños.
- **Mega Heartbeat**: pulso que aturde unos 4,5 s.
- **Whirlwind**: torbellino constante.

**Fate**
- **The Chosen One**: resistencia y maná +1000; las 5 acciones de combate y 9 hechizos. Logro Lava Strike. 0.51.0 le quitó el teletransporte y ya no aparece con Mutant Box.
- **Mark of Death**: 20 % de recibir 10 millones de daño. En 0.14.0 se llamaba "death mark".

**Miscellaneous**
- **Contagious**: favorece brotes de peste. Rat.
- **Flower Prints**: hace crecer flores al caminar. Druid; añadido en 0.9.0.
- **Light Lamp**: emite luz. Añadido en 0.21.0.
- **Miner** (+): recursos extra al minar. Dwarf.
- **Shiny**: diplomacia +5; brilla.

**Special** (no se dan ni se quitan desde el editor)
- **It's a Boat**: los barcos.
- **Clone**: copias.
- 4 deseos, todos agresivos con forasteros y removibles con luz divina:
  - **Alien Mold Desire**: daño crítico +30 %, armadura +10 %.
  - **Evil Computer Desire**: salud +30 %, vida +50 %.
  - **Golden Egg Desire**: daño +50 %.
  - **Ethereal Harp Desire**: velocidad y velocidad de ataque +30 %.
- **Madness**: ataca a todos; recupera un 5 % de salud al matar.
  - Fuentes: libros, el desastre Mad Thoughts, el rito Fractured Minds, el Corrupted Brain, un 5 % en biomasa, sal de cristal y setas.
- **Metamorphed**: marca a quien sufrió una metamorfosis. 0.51.0 lo añadió para las metamorfosis en general; 0.51.1, al convertirse en demonio en la Age of Chaos.
- **Miracle Bearer**: dio a luz por reproducción divina.
- **Miracle Born**: vida +20, birth rate +2, descendencia +200 %. Unidades generadas por el jugador, clones y nacimientos divinos; añadido en 0.21.0.
- **Scar of Divinity**: unidad editada por el jugador; bloquea logros. En 0.14.0 se llamaba "divine scar".
- **Zombie**: 50 % de infectar al atacar.

#### Eliminación de rasgos
- La luz divina elimina Crippled, One Eyed, Skin Burns, Infected, MUSH Spores, Plague, Tumor Infection, Madness y los Desires.
- Accelerated Healing cura enfermedades y heridas al envejecer, y Regeneration tiene un 5 % de quitar heridas.
- Al volverse zombi se pierden, entre otros, Fast, Agile, Genius y Peaceful, además de las enfermedades.

— [Wiki: Creature Traits](https://the-official-worldbox-wiki.fandom.com/wiki/Creature_Traits); [Wiki: Metamorphosis](https://the-official-worldbox-wiki.fandom.com/wiki/Metamorphosis)
- La ley Mutant Box nunca da al azar: Veteran, Wise, enfermedades, Blessed, los "slayers", heridas, Golden Tooth, Death Nuke, Mark of Death, Mega Heartbeat, Whirlwind, Chosen One, Clone, Boat, Scar of Divinity, Miracle Born/Bearer, Contagious, Zombie, Madness, Metamorphed ni los Desires. — [Wiki: Creature Traits](https://the-official-worldbox-wiki.fandom.com/wiki/Creature_Traits)

#### Rasgos eliminados o reconvertidos respecto a la wiki antigua (anterior a 0.50)
- La wiki antigua clasificaba en BODY/MIND/SPIRIT/ACQUIRED/FUN/SPECIAL e incluía:
  - "Cursed" como rasgo adquirido;
  - "Voices in my head" como rasgo (añadido en 0.21.0);
  - los rasgos especiales "Rat" y "Rat king";
  - "Veteran" a las 10 bajas;
  - "Immortal" obtenible con rayos.

  — [Wiki antigua: Traits](https://worldbox.fandom.com/wiki/Traits); [Changelog oficial](https://www.superworldbox.com/changelog)
- En la versión actual, Cursed y Voices in My Head son **estados**. El Rat King, como criatura, se eliminó en 0.50.0. Veteran se obtiene con 11 bajas. — [Wiki: Status Effects](https://the-official-worldbox-wiki.fandom.com/wiki/Status_Effects); [Wiki: Category:Creatures](https://the-official-worldbox-wiki.fandom.com/wiki/Category:Creatures); [Wiki: Creature Traits](https://the-official-worldbox-wiki.fandom.com/wiki/Creature_Traits)

### Inferences
- El rework de 0.50 movió el peso de los rasgos fijos de raza a una combinación de factores:
  - rasgos de nacimiento definidos por la subespecie;
  - herencia más selectiva (0,25 de la lista);
  - adquisición social (libros y conversaciones).

  Así, los rasgos "de personalidad" del grupo Mind se propagan culturalmente.
- Los rasgos "Special" hacen de marcadores de estado biológico o sobrenatural (Zombie, Clone, Metamorphed…), más que de personalidad.

### Gaps
- Nombre exacto actual de Frost Proof frente a Freeze Proof: la wiki usa ambos y el changelog antiguo dice "Freeze proof". Sin confirmar.
- Grupo de Bomberman y Pyromaniac: 0.51.0 dice que pasaron del grupo "skill" a "chaos", pero la wiki los lista en "Fun" y "Mind". Su categoría visible in-game no está confirmada.
- Las tasas B/I/G de Pyromaniac son inconsistentes dentro de la propia wiki.
- La fuente "libro con Genetic Psychosis" para Madness parece un error de la wiki (Genetic Psychosis es un rasgo de subespecie). Sin confirmar.
- Que Rat y Rat King hayan desaparecido como rasgos es una inferencia: no aparecen en la lista actual y la criatura se eliminó, pero no hay una línea explícita en el changelog.
- Nombres oficiales en español: sin confirmar.

## 4. ¿Qué estados (status effects) existen y qué hacen?

### Takeaway
En 0.51.x hay **57 estados** temporales, con duraciones en segundos de juego. Van desde los clásicos de combate y entorno (Burning, Frozen, Poisoned, Slowness, Shield, Stunned, Invincible) hasta estados emocionales y vitales añadidos con el "Brain AI" de 0.50 (Laughing, Crying, Tantrum, Sleeping, sueños, Pregnant, Egg, Fell in Love…). 0.51.0 añadió Drowning y Handsome Migrant. Se dividen en niveles Basic y Advanced según qué criaturas pueden recibirlos.

### Cited Findings
- La wiki cuenta 57 estados; una unidad puede tener hasta 9 a la vez. La duración está en segundos de juego: según la wiki, 5 s equivalen a un mes y 60 s a un año.
- El sistema de estados se añadió en 0.7.0 "Crabs and Sorcery" con Burning, Frozen y bubble shield; el número aumentó mucho en 0.50.0.
- Niveles:
  - Sin estados: Crabzilla.
  - Solo Basic: UFO, dragones, barcos, elementales de fuego y God Finger.
  - Advanced: el resto.

— [Wiki: Status Effects](https://the-official-worldbox-wiki.fandom.com/wiki/Status_Effects); [Changelog oficial](https://www.superworldbox.com/changelog)
- Historia por versión:
  - 0.9.0: Caffeinated y Slowness.
  - 0.12.02: Powerup y Poisoned.
  - 0.21.0: Rage, Ash Fever, Cough (hoy "Coughing"), Enchanted e Invincible. Burning pasa de 60 a 30 s, Frozen de 7 a 15 s, Poisoned hace el 1 % de la salud actual (o 1) y reaplicar un estado reinicia su temporizador.
  - 0.50.2: Motivated.
  - 0.50.6: Shield (Bubble Defense) corregido de 5 % a 90 % de reducción de daño.
  - 0.51.0: Drowning (con efecto visual) y Handsome Migrant. Taking Roots y Uprooting dejan de poder curarse con magia, se corrige que Starving no se quitara al comer y "statuses from dead creatures could be reincarnated" se arregla.

  — [Changelog oficial](https://www.superworldbox.com/changelog)

Lista completa (efecto, origen principal y duración por defecto). Fuente de toda la lista: [Wiki: Status Effects](https://the-official-worldbox-wiki.fandom.com/wiki/Status_Effects).

**Recuperación y combate**
- **Plot Recovery** (60 s): no puede conspirar; tras terminar un plot.
- **Spell Recovery** (5 s): no lanza hechizos.
- **Social Recovery** (60 s): no conversa.
- **Combat Action Recovery** (1 s): no usa acciones avanzadas.
- **Dodge** (1 s).
- **Dash** (2 s): velocidad +155 %.

**Emocionales y sociales**
- **Laughing** (60 s), **Singing** (60 s), **Crying** (60 s) y **Swearing** (60 s): atraen a otras unidades y terminan si la unidad recibe daño. Con Madness o un Desire y Amygdala hay un 16,7 % de que surjan por alucinación. Swearing también salta si el jugador intenta controlar a un Strong Minded.
- **Inspired** (60 s): velocidad, crítico y velocidad de ataque +30 %; +25 de felicidad al terminar. Lo da la cultura con Pep Talks.
- **Confused** (10 s): se mueve al azar; puede olvidar cultura, idioma, religión, reino o ciudad; no evoluciona con el Monolito.
  - Origen: conversiones fallidas, polvo, lluvias, terremotos y al salir de una posesión.
  - Strong Minded e Iron Will son inmunes.
- **Angry** (60 s): agresivo. Lo causan un robo (40 %), los insultos o una rabieta; termina con aturdimiento, lluvia o luz divina. Opuesto: Peaceful.
- **Tantrum** (120 s): ataca al más cercano; +25 de felicidad al terminar.
  - Origen: felicidad <0 con Hotheaded o Aggressive, felicidad <−70 (15 %), perder la casa o la corona.
- **Festive Spirit** (100 s): lanza fuegos artificiales (cuestan 10 de dinero); al ganar o terminar una guerra si es pacífico.
- **Being Suspicious** (20 s): huye tras robar.
- **Fell in Love** (180 s): +40 de felicidad; corazones; termina si muere la pareja.
- **Afterglow** (90 s; 15 s tras reproducirse): no puede reproducirse.
- **Surprised** (2 s): −10 de felicidad; salta o huye; si tiene Just Ate, defeca. Requiere Amygdala.
- **On Guard** (60 s): no vuelve a saltar por sorpresa.
- **Motivated** (120 s): velocidad +10, velocidad de ataque +2; al pulsar el icono de la unidad.
- **Voices in My Head** (180 s): diplomacia −5, opinión −5. Por poderes del jugador sobre reyes y por conversiones mediante charla o sueños.

**Vitales**
- **Just Ate** (200 s): necesario para la reproducción por esporas; termina al defecar.
- **Starving** (60 s): −40 de felicidad; pierde un 5 % de salud periódicamente; con hambre 0.
- **Sleeping** (60 s): inconsciente; puede soñar; +5 de felicidad al terminar.
- **Had Good Dream** (+15), **Had Bad Dream** (−15) y **Had Nightmare** (−30): 90 s cada uno; 1/23 de probabilidad cada uno al despertar.
- **Egg** (5 s base o el tiempo de maduración): inmóvil; armadura +10 %; al eclosionar se aturde 5 s.
- **Pregnant** (45 s base o la maduración): velocidad −20 %; no puede criar.
- **Budding** (60 s): duplica los atributos civiles; produce una cría.
- **Taking Roots** (120 s) y **Uprooting** (120 s): inmóvil, salud −30 %; reproducción vegetativa.
- **Soul Harvested** (666 s): tras la reproducción Soulborne.
- **Drowning** (1 s, se repite): 1 de daño cada 0,5 s; no ataca. Se produce con resistencia 0 en el agua, o fuera de ella si es Aquatic.

**Magia y entorno**
- **Silenced** (60 s): sin hechizos.
- **Spell Boost** (180 s): maná +100, hechizos +20 %.
- **Enchanted** (120 s): vida +10, daño +77 %, velocidad +10 %, diplomacia y crítico +10 %; +30 de felicidad.
  - Origen: bioma Enchanted (4 %/3 % por paso) o libros. Sustituyó en 0.21.0 al rasgo Blessed que daba ese bioma.
- **Cursed** (300 s): vida −10, lealtad −100, velocidad −20 %, daño y salud −50 %, diplomacia −90 %, descendencia −200 %; −20 de felicidad. Quita Blessed.
  - **Al morir maldito, una unidad civilizada se convierte en esqueleto.**
  - Origen: 5 % por paso en Corrupted, el poder Curse, el hechizo y libros.
- **Coughing** (200 s): vida −15, velocidad y salud −10 %. Por lluvia de ceniza.
- **Ash Fever** (500 s): vida −45, salud −60 %; pierde un 1 % de salud periódicamente; ceniza.
- **Rage** (300 s): daño +100 %. En la Age of Chaos hay un 10 % de convertirse en demonio al matar a un soldado enemigo.
- **Powerup** (300 s): daño +50 % y +5, crítico +50 %, tamaño +10 %. Por el poder, la nube mágica, setas o libros.
- **Caffeinated** (60 s): inteligencia +222, velocidad +200. Por café, té o sal de cristal.
- **Shield** (60 s): masa +100, armadura +90 %. Por rito, cocos o Bubble Defense.
- **Slowness** (30 s): velocidad −100. Por bastón de druida, biomasa o comida.
- **Frozen** (15 s): bloque de hielo, inmóvil. Por frío, pepino de nieve o piña. Opuestos: Shield y Frost Proof.
- **Burning** (30 s): pierde un 10 % de salud periódicamente; 50 % de Skin Burns. Se apaga con lluvia. Opuestos: Shield y Fire Proof.
- **Poisoned** (90 s): pierde un 1 % de salud máx. periódicamente. Por Venomous o bayas del desierto. Opuesto: Poison Immunity.
- **Invincible** (5 s; 90 s para recién nacidos con Parental Care): inmune al daño.
- **Stunned** (4 s, 5–5,5 s habitual; 10–11 s al nacer): no se mueve ni decide.
  - Origen: golpes del jugador, robos, cambios de cultura, Force, Monolito, etc.
  - Opuesto: Tough.

**Control del jugador**
- **Possessed** (10 s): −20 de felicidad; unidad controlada por el jugador. **La wiki dice que Strong Minded e Iron Will son inmunes, pero 0.50.6 indica que ya no bloquean la posesión.**
- **Possessed Follower** (200 s): sigue al poseído.
- **Strange Urge** (100 s): −5 de felicidad (30 %); unidad movida por orden del jugador.
- **Magnetized** (4 s): −10 de felicidad; un barco magnetizado explota si se suelta en tierra.
- **Flicked** (3 s): por el poder Flick.
- **Handsome Migrant** (360 s): marca a los migrantes de esa ley de mundo (0.51.0).

— [Changelog oficial](https://www.superworldbox.com/changelog) (para la contradicción de Possessed)

### Inferences
- Los estados se han convertido en la capa de "vida emocional" del Brain AI. Rabietas, llanto, risas y sueños retroalimentan la felicidad y son la vía por la que el jugador "ve" el ánimo de cada unidad.
- Varios estados de la wiki tienen datos que el changelog corrige: Possessed frente a Strong Minded (0.50.6), y Taking Roots y Uprooting ya no curables (0.51.0). Conviene priorizar el changelog en caso de contradicción.

### Gaps
- Escala temporal: la wiki dice 5 s por mes y 60 s por año, mientras que 0.21.0 dice "one game month now takes 7 seconds". No sé si cambió en 0.50; sin confirmar.
- La wiki marca algunos datos como dudosos (Egg "curable", el bug de Tantrum entre "amigos"). Sin confirmar.
- Nombres oficiales en español: sin confirmar.

## 5. Ciclo de vida y necesidades: reproducción, edades, esperanza de vida, hambre, felicidad y emociones, sueño, muerte, más allá, nombres y personalidades

### Takeaway
En 0.50+ cada unidad tiene un "cerebro" de neuronas ponderadas que gestiona sus necesidades: hambre o nutrición, resistencia, felicidad (−100..100, solo con Amygdala), sueño e hibernación, pareja e hijos. El ciclo es:
1. nacimiento por embarazo, huevo u otros métodos que define la subespecie;
2. infancia (juego; daño y salud a la mitad);
3. adultez (16 años, cría a los 18 en especies sapientes longevas);
4. vejez (canas, Wise, fertilidad decreciente);
5. muerte por vejez según una curva logística, o por hambre, enfermedad, combate, ahogamiento, etc.

La muerte puede llevar a fantasma, esqueleto, zombi, mush, tumor, demonio o renacimiento. Los cadáveres que se pudren y se pueden resucitar están anunciados (junio de 2026) pero no publicados.

### Cited Findings

#### Brain AI y necesidades
- 0.50 introdujo neuronas y Brain Screen. Rasgos, estados, subespecie, clan, cultura, idioma y religión añaden neuronas a las decisiones de la unidad, y el jugador puede silenciarlas (el ejemplo oficial es impedir que un rey coma). Se integra con la felicidad: las unidades se entristecen, se enfadan, tienen rabietas y lloran cuando muere su familia. — [Steam: anuncio 0.50](https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/1794014851391259)
- Las neuronas tienen 5 capas de prioridad (idle, growth, cognitive, survival, immediate). Al decidir hay un 80 % de elegir entre las de mayor prioridad, con un peso efectivo e^peso. No se ejecutan mientras la unidad duerme, está aturdida o poseída. — [Wiki: Neurons](https://the-official-worldbox-wiki.fandom.com/wiki/Neurons)
- Hambre:
  - nutrición 0–100, o 200 con Big Stomach;
  - con 0 recibe Starving y pierde un 5 % de su salud máx. periódicamente;
  - necesita ≥50 para concebir;
  - comer da +10 de felicidad ("Had a meal") y el estado Just Ate, que lleva a defecar (fertilizante o bioproductos).

  Desde 0.22.0, desactivar el hambre con una ley de mundo quita el límite de ejército por comida. — [Wiki: Unit Stats](https://the-official-worldbox-wiki.fandom.com/wiki/Unit_Stats); [Wiki: Happiness](https://the-official-worldbox-wiki.fandom.com/wiki/Happiness); [Changelog oficial](https://www.superworldbox.com/changelog)
- La salud perdida solo se recupera comiendo, descansando en casa o con rasgos (Regeneration, Flesh Weavers, Sunblessed, Healing Aura, Flesh Eater, Madness). La resistencia se gasta atacando y nadando, no caminando; con 0 en el agua la unidad empieza a ahogarse. Las unidades recargan resistencia y maná en los pozos. — [Wiki: Unit Stats](https://the-official-worldbox-wiki.fandom.com/wiki/Unit_Stats)
- Felicidad:
  - Va de −100 a 100 y se muestra como (valor+100)/200.
  - Con ≤50 % la unidad se queda más en casa. Felicidades parecidas facilitan tener un mejor amigo; solo puede haber uno, distinto de la pareja.
  - Sin Amygdala, o siendo huevo, no cambia.
  - Los Psychopath ignoran los efectos "oscuros".

  — [Wiki: Happiness](https://the-official-worldbox-wiki.fandom.com/wiki/Happiness)
- Eventos de felicidad (selección):
  - Positivos:
    - nacer +50; convertirse en rey +50, en líder +40;
    - enamorarse +40; hacer un amigo +40; encontrar casa +35;
    - hacerse adulto +30; tener un hijo +30; rebelarse +30; conquistar una ciudad +30;
    - escribir un libro +20; regalar +20; ganar una guerra +20; eclosionar +20; ser el "alpha" de la familia +20;
    - jugar +15; buen sueño +15;
    - comer +10; leer +10; conversar +10; besar +10;
    - siesta +5.
  - Negativos:
    - perder un hijo −60; perder la corona −60; perder la pareja −50; pasar hambre −40;
    - perder la capital −30; dormir a la intemperie −30; pesadilla −30; perder la casa −30;
    - muerte de un mejor amigo −25; muerte de un familiar −20; ser conquistado −20; perder una guerra −20;
    - herida (Crippled) −20; maldición −20; posesión −20; robo −20;
    - impuestos −5 (−10 con High Tax).

  0.51.0 añadió penas por perder o arrasar ciudades o la capital y un evento para xenófobos. — [Wiki: Happiness](https://the-official-worldbox-wiki.fandom.com/wiki/Happiness); [Changelog oficial](https://www.superworldbox.com/changelog)
- El antiguo sistema de **Mood** (0.8.0: Happy, Normal, Sad, Angry según la comida favorita) quedó **reemplazado** por la felicidad en 0.50. — [Wiki: Mood](https://the-official-worldbox-wiki.fandom.com/wiki/Mood); [Changelog oficial](https://www.superworldbox.com/changelog)
- Sueño:
  - Neuronas "Drowsing": bored_sleep, polyphasic_sleep (enfriamiento 90 s), monophasic_sleep (200 s) y variantes de hibernación por edad del mundo. No se duerme en combate ni con invasores en la aldea.
  - El estado Sleeping dura 60 s por defecto, con sueños buenos, malos o pesadillas.
  - 0.51.0 redujo la espera antes de dormir; 0.50.0 incluyó las siestas ("Naps").

  — [Wiki: Neurons](https://the-official-worldbox-wiki.fandom.com/wiki/Neurons); [Wiki: Status Effects](https://the-official-worldbox-wiki.fandom.com/wiki/Status_Effects); [Changelog oficial](https://www.superworldbox.com/changelog); [Steam: SneakBox religiones/siestas](https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/1790848102598933)

#### Reproducción
- Pareja: se busca cerca y luego dentro de la aldea. Ambos deben estar sin pareja, ser adultos en edad de criar y de la misma especie.
- Requisitos para reproducirse:
  - nutrición ≥50;
  - sin los estados Pregnant ni Afterglow;
  - no haber alcanzado el límite de hijos ni el de población de la subespecie;
  - vivienda libre, salvo para el primer hijo o si alguno es rey, líder, capitán o favorito (desde 0.50.2 "civ couples can make their first baby even without a house").
- Ambos reciben Afterglow y +10 de felicidad. El bebé aparece junto a la madre y pertenece a su aldea. — [Wiki: Reproduction](https://the-official-worldbox-wiki.fandom.com/wiki/Reproduction); [Changelog oficial](https://www.superworldbox.com/changelog)
- Maduración (duración del embarazo o del huevo) en segundos = 5 × (maduración base de la especie + la de la subespecie). Birth Rate son los intentos extra de gemelos: 50 %, y cada intento siguiente al 85 % del anterior, parando al primer fallo. — [Wiki: Reproduction](https://the-official-worldbox-wiki.fandom.com/wiki/Reproduction)
- Poderes de reproducción:
  - "Smooth Jazz": parto asexual.
  - "Clone Rain": clon, considerado hijo del original.
  - Las crías nacidas así reciben Miracle Born.

  — [Wiki: Reproduction](https://the-official-worldbox-wiki.fandom.com/wiki/Reproduction)
- Herencia de metas:
  - 0.50.4: "All newborn babies now receive metas from their parents by default".
  - 0.51.0: los hijos de un progenitor sapiente y otro no sapiente ya no se unen a ciudades ni heredan cultura, idioma o religión.
  - 0.51.0: los hijos por Metamorph Reproduction heredan las metas del progenitor.

  — [Changelog oficial](https://www.superworldbox.com/changelog)
- Fertilidad según la edad: <18 años, 0; <30 % de la vida, 100 %; >30 %, 80 %; >50 %, 50 %; >70 %, 20 %; >90 %, 10 %. Ser rey suma +2 al máximo de hijos. Los inmortales no pierden fertilidad (regla introducida en 0.21.0). — [Wiki: Unit Stats](https://the-official-worldbox-wiki.fandom.com/wiki/Unit_Stats); [Changelog oficial](https://www.superworldbox.com/changelog)
- Familias (0.50.0): genealogía, generaciones, apellidos y árbol, con "Interesting Units". El miembro más viejo es el "alpha" (+20 de felicidad). Los animales no sapientes se mueven en manadas con su alpha. — [Steam: Familias](https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/5410576585148467304); [Wiki: Neurons](https://the-official-worldbox-wiki.fandom.com/wiki/Neurons); [Wiki: Happiness](https://the-official-worldbox-wiki.fandom.com/wiki/Happiness)

#### Edades y esperanza de vida
- La edad se compone de la edad real más un "Age Overgrowth", que acelera el bioma Paradox, Rapid Aging o el hecho de ser generado o clonado. — [Wiki: Unit Stats](https://the-official-worldbox-wiki.fandom.com/wiki/Unit_Stats)
- Adultez:
  - En especies sapientes con vida >30 años, la unidad es adulta a los 16 y cría a los 18.
  - Si no, la wiki da dos fórmulas distintas: vida^0,55 × 1,1 con tope de 16, o vida × 0,12.
  - Hasta la adultez tiene daño y salud máxima a la mitad, y de niño su masa es el 40 %.
  - 0.50.5 ajustó la edad adulta por especie; 0.51.0 hizo que los bebés pesen menos.

  — [Wiki: Unit Stats](https://the-official-worldbox-wiki.fandom.com/wiki/Unit_Stats); [Wiki: Creature Genomes and Stats](https://the-official-worldbox-wiki.fandom.com/wiki/Creature_Genomes_and_Stats); [Changelog oficial](https://www.superworldbox.com/changelog)
- Infancia:
  - Al nacer: +50 de felicidad y aturdimiento de 10–11 s; al eclosionar, 5 s.
  - Los niños juegan (neuronas child_*), siguen a sus padres y trabajan a partir de los 8 años, salvo con las culturas Youth Reverence o Tiny Legends.
  - "baby king/leaders can be given weapons and armor" se corrigió en 0.21.0, y desde 0.50.2 los reyes niños pueden reclamar tierras.

  — [Wiki: Status Effects](https://the-official-worldbox-wiki.fandom.com/wiki/Status_Effects); [Wiki: Neurons](https://the-official-worldbox-wiki.fandom.com/wiki/Neurons); [Changelog oficial](https://www.superworldbox.com/changelog)
- Vejez:
  - Al envejecer hay un 30 % de que suba un atributo civil.
  - Wise: 30 % anual a partir de los 40, con canas. Los reyes tienen un 5 % anual de Golden Tooth a partir de los 45.
  - Por encima del 70 % de la vida se activan los rasgos de renacimiento y Genetic Psychosis.
  - Las unidades civilizadas viejas tienen la cabeza canosa (0.5.161: "old civ units will have heads with gray hair skin").

  — [Wiki: Unit Stats](https://the-official-worldbox-wiki.fandom.com/wiki/Unit_Stats); [Wiki: Creature Traits](https://the-official-worldbox-wiki.fandom.com/wiki/Creature_Traits); [Changelog oficial](https://www.superworldbox.com/changelog)
- Muerte por vejez: al superar la esperanza de vida, la probabilidad es 1/(1+e^(−5×(exceso/vida − 0,5))), con tope del 90 %. No ocurre con Immortal ni con la ley Old Age desactivada.
  - 0.50.1 la repartió a lo largo del año.
  - 0.50.4 mejoró la fórmula de muerte natural.
  - Antes, 0.21.0 usaba un 13,13 % fijo tras la edad máxima.

  — [Wiki: Unit Stats](https://the-official-worldbox-wiki.fandom.com/wiki/Unit_Stats); [Changelog oficial](https://www.superworldbox.com/changelog)
- Esperanzas de vida base: Human 70, Elf 500, Dwarf 220, Orc 50, Alien 60, Turtok 500, Crystal Golem 1000, Lulliar 400, Garlic Man 250, Punkcorn 500, Navy Seal y Dunglord 50, Gnapkin 30; la mayoría de los animales evolucionados, 80–150. — [Wiki: Creature Genomes and Stats](https://the-official-worldbox-wiki.fandom.com/wiki/Creature_Genomes_and_Stats)

#### Causas de muerte y "más allá"
- Causas documentadas:
  - vejez y hambre;
  - enfermedades: Plague, Infected, Tumor Infection, Ash Fever;
  - Burning, Poisoned y Drowning (desde 0.51.0);
  - combate y caza (carnívoros, caníbales, hematófagos);
  - Heliophobia e Hydrophobia;
  - Mark of Death;
  - Grin Mark (reaper);
  - desastres y poderes.

  — [Wiki: Status Effects](https://the-official-worldbox-wiki.fandom.com/wiki/Status_Effects); [Wiki: Creature Traits](https://the-official-worldbox-wiki.fandom.com/wiki/Creature_Traits); [Wiki: Subspecies Traits](https://the-official-worldbox-wiki.fandom.com/wiki/Subspecies_Traits)
- **Fantasmas**:
  - Una criatura "con alma" que muere en el bioma Corrupted se convierte en fantasma. Tienen alma las especies civilizadas, Alien, Bandit, Cold One, Druid, Evil Mage, Fairy, Greg, Necromancer, Plague Doctor y White Mage.
  - El fantasma conserva el nombre, es hostil salvo con no-muertos e invocadores, recibe daño de la luz divina y tiene salud 200 y vida 1000.
  - También aparecen con un 20 % de probabilidad al leer libros de idioma Spooky Language.
  - Existen como mob desde 0.12.02 y forman civilizaciones desde 0.51.0.
  - Al morir en Corrupted, una unidad puede "dividirse" en dos metamorfosis, por ejemplo fantasma y esqueleto.

  — [Wiki: Ghost](https://the-official-worldbox-wiki.fandom.com/wiki/Ghost); [Wiki: Metamorphosis](https://the-official-worldbox-wiki.fandom.com/wiki/Metamorphosis); [Changelog oficial](https://www.superworldbox.com/changelog); [Steam: 0.51.0](https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/1810503566418247)
- **Esqueletos**: una unidad civilizada que muere con el estado Cursed se convierte en esqueleto. Lleva el prefijo "Un" en el nombre (Reux pasa a "Unreux"). Los esqueletos existen desde 0.5.167. — [Wiki: Skeleton](https://the-official-worldbox-wiki.fandom.com/wiki/Skeleton)
- **Zombis**: el estado Infected lleva a convertirse en zombi al morir; un zombi tiene un 50 % de infectar al golpear. El zombi conserva la armadura y las armas cuerpo a cuerpo y su nombre recibe el prefijo "un". Desde 0.50 casi todas las especies tienen forma zombi, que antes era humana para muchas. — [Wiki: Zombies](https://the-official-worldbox-wiki.fandom.com/wiki/Zombies)
- **Otras metamorfosis**:
  - MUSH Spores → mush; Tumor Infection → tumor monster;
  - Rage en la Age of Chaos → demonio;
  - nube de nieve en la Age of Despair sobre niños con alma → Cold One;
  - rasgos de renacimiento → otra criatura o la misma, si vivió >70 %;
  - Metamorph Reproduction.

  Desde 0.50.1, al transformarse se conservan genealogía, pareja, amigos, botín, dinero y nivel. — [Wiki: Metamorphosis](https://the-official-worldbox-wiki.fandom.com/wiki/Metamorphosis); [Changelog oficial](https://www.superworldbox.com/changelog)
- Efectos al morir según rasgos:
  - árbol, planta o mitril (Tree Growth, Plant Growth, Mythril Form);
  - nube de vida (Gaia Roots, 30 %);
  - fuegos artificiales, antimateria, bomba o nuke;
  - rayo (Energized);
  - ácido o fuego (Acid Blood, Fire Blood).

  Si una unidad muere de vejez, sus objetos vuelven al inventario de la aldea (0.8.0). 0.50.6 corrigió que no se añadieran al almacén cuando la unidad muere dentro de los límites de la ciudad. — [Wiki: Subspecies Traits](https://the-official-worldbox-wiki.fandom.com/wiki/Subspecies_Traits); [Wiki: Creature Traits](https://the-official-worldbox-wiki.fandom.com/wiki/Creature_Traits); [Changelog oficial](https://www.superworldbox.com/changelog)
- **Anunciado, no publicado**: "corpses rotting away, which you can resurrect yourself, like a necroweirdo", en el Dev Update del 07-06-2026. — [Steam: Dev Update 2026-06-07](https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/1834602721196557)

#### Nombres y personalidades
- Nombres:
  - Desde 0.50 los genera la "Onomastics" de cada cultura: plantillas con "glifos" que el jugador puede editar para unidades, familias (apellidos), clanes, aldeas y reinos, con plantillas por defecto distintas por especie.
  - 0.51.0 añadió más entropía para evitar nombres repetidos.
  - Cuando el jugador cambia un nombre, este brilla y se guarda el historial de nombres (0.51.0).

  — [Wiki: Onomastics](https://the-official-worldbox-wiki.fandom.com/wiki/Onomastics_and_Name_Generation); [Steam: anuncio 0.50](https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/1794014851391259); [Changelog oficial](https://www.superworldbox.com/changelog)
- Personalidad:
  - Los atributos civiles fijan la etiqueta de reyes y líderes: Diplomat (diplomacia alta), Militarist (guerra alta), Administrator (administración alta) o Balanced; existe además una oculta, "wildcard".
  - Las estadísticas ocultas de personalidad (Aggression, Administration, Diplomatic, Rationality) "no tienen efecto".
  - En la práctica, la personalidad individual se expresa con los rasgos Mind.

  — [Wiki: Unit Stats](https://the-official-worldbox-wiki.fandom.com/wiki/Unit_Stats); [Wiki: Creature Traits](https://the-official-worldbox-wiki.fandom.com/wiki/Creature_Traits)
- Atributos y niveles:
  - Los atributos civiles suben al envejecer (30 %) y conversando (30 % de copiar el valor mayor del interlocutor).
  - Leer libros da experiencia; el tope de nivel se subió un poco en 0.50.
  - Cada nivel da +5 % de salud y +2 % de maná y resistencia; a partir del nivel 5, +10 % de combate y hechizos.

  — [Wiki: Unit Stats](https://the-official-worldbox-wiki.fandom.com/wiki/Unit_Stats); [Steam: SneakBox idiomas](https://steamstore-a.akamaihd.net/news/externalpost/steam_community_announcements/1784506359118256)

### Inferences
- La vida individual en 0.50+ es una simulación de necesidades (comer, dormir, vivienda, pareja e hijos, relaciones) que se traduce en felicidad. Los rasgos de subespecie (dieta, ciclo de sueño, reproducción) hacen que esas necesidades varíen mucho entre especies civilizadas: un orco come carne y canibaliza, duerme a ratos y largo, y vive unos 50 años; un elfo come plantas, vive 500 años y tarda mucho en gestar.
- La "muerte" tiene muchas salidas no definitivas: el diseño favorece cadenas de transformaciones (vivo → fantasma o esqueleto → civilización no-muerta). La próxima actualización anunciada (cadáveres resucitables) apunta en la misma dirección.

### Gaps
- No está confirmado que la mecánica de cadáveres, el control de metas o ChessBox se hayan publicado antes del 15-12-2026. No aparecen ni en la API de Steam ni en el changelog.
- Hay discrepancias en la fórmula de edad adulta dentro de la propia wiki, y entre la escala temporal de la wiki (5 s/mes) y la de 0.21.0 (7 s/mes).
- No hay documentación detallada de cómo se forma un reino fantasma ni de si los fantasmas se reproducen dentro de una civilización. Por defecto tienen Soulborne Reproduction; el resto queda sin confirmar.
- La línea de 0.50.5 "species with extremely short lifespans can no longer receive the 'pretty old' trait to avoid reincarnation loops" sugiere un rasgo o marcador oculto "pretty old" que la wiki no documenta. Sin confirmar.
- Nombres oficiales en español de estados, eventos de felicidad y etapas: sin confirmar.
