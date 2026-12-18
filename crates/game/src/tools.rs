//! The god-power catalogue shown in the toolbar.

use orbis_sim::disasters::Disaster;
use orbis_sim::geology::Mineral;
use orbis_sim::powers::Power;
use orbis_sim::shaping::Eraser;
use orbis_sim::species::{self, SpeciesId};
use orbis_sim::terrain::{Biome, Terrain};

use crate::art::{Art, Spr};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action {
    Power(Power),
    War,
    Peace,
    Ally,
    Plot,
    /// Picks creatures up and drops them elsewhere.
    Hand,
    /// Opens the trait editor on a creature.
    Traits,
    /// Opens the editor of peoples on a town or a lineage.
    Edit,
    /// Copies a square of land, and lays it down wherever it is clicked next.
    Stamp,
}

#[derive(Clone, Copy)]
pub enum Icon {
    Sprite(Spr),
    /// A sprite from the map, at twice its size.
    Big(Spr),
    Terrain(Terrain),
    Species(SpeciesId),
    Biome(Biome),
}

pub struct Tool {
    pub name: &'static str,
    pub desc: &'static str,
    pub action: Action,
    pub icon: Icon,
}

impl Tool {
    pub fn is_brush(&self) -> bool {
        matches!(self.action, Action::Power(p) if p.is_brush())
    }

    /// Seconds between applications while the button is held (0 = once per click).
    pub fn repeat(&self) -> f32 {
        match self.action {
            Action::Power(p) if p.is_brush() => 0.05,
            Action::Power(Power::Spawn(_)) => 0.15,
            Action::Power(Power::Lightning | Power::Rain) => 0.3,
            Action::Power(Power::Bless | Power::Curse | Power::Mutate | Power::Heal | Power::Joy) => 0.25,
            Action::Power(Power::Plague) => 0.6,
            // dragged along, it lays a trail of barrels
            Action::Power(Power::Powder) => 0.03,
            _ => 0.0,
        }
    }
}

pub struct Category {
    pub name: &'static str,
    /// What stands for it on its tab.
    pub icon: Icon,
    pub tools: Vec<Tool>,
}

fn tool(name: &'static str, desc: &'static str, action: Action, icon: Icon) -> Tool {
    Tool { name, desc, action, icon }
}

fn creature(s: SpeciesId) -> Tool {
    let d = species::def(s);
    tool(d.plural, d.description, Action::Power(Power::Spawn(s)), Icon::Species(s))
}

pub fn catalog(art: &Art) -> Vec<Category> {
    let i = &art.icons;
    let unleash = |d: Disaster, name, desc, icon| tool(name, desc, Action::Power(Power::Unleash(d)), Icon::Sprite(icon));
    let lode = |m: Mineral, name, desc| tool(name, desc, Action::Power(Power::Lode(m)), Icon::Big(art.lodes[m as usize][1]));
    let paint = |t: Terrain, name, desc| tool(name, desc, Action::Power(Power::Paint(t)), Icon::Terrain(t));
    vec![
        Category {
            name: "Terreno",
            icon: Icon::Sprite(i.raise),
            tools: vec![
                tool(
                    "Elevar",
                    "Levanta el terreno poco a poco: del mar surgen islas y de las llanuras, montañas.",
                    Action::Power(Power::Raise),
                    Icon::Sprite(i.raise),
                ),
                tool("Hundir", "Rebaja el terreno hasta formar lagos y mares.", Action::Power(Power::Lower), Icon::Sprite(i.lower)),
                paint(Terrain::Deep, "Océano", "Aguas profundas que ahogan cuanto cubren."),
                paint(Terrain::Shallow, "Aguas someras", "Costas y lagunas donde se puede pescar."),
                paint(Terrain::Sand, "Arena", "Playas y dunas."),
                paint(Terrain::Land, "Tierra", "Suelo fértil donde crecen la hierba y los bosques."),
                paint(Terrain::Hills, "Colinas", "Tierras altas, ricas en piedra."),
                paint(Terrain::Mountain, "Montaña", "Roca escarpada, lenta de cruzar."),
                paint(Terrain::Peak, "Cumbre", "Picos nevados e infranqueables."),
                tool(
                    "Camino",
                    "Dibuja una senda por la que todos andan más deprisa; sobre el agua, un puente de madera. Si nadie la pisa, se pierde.",
                    Action::Power(Power::Road),
                    Icon::Sprite(i.road),
                ),
                tool(
                    "Puente",
                    "Haz clic en el agua: un puente de piedra une las dos orillas por el lado más corto. Los barcos pasan por debajo.",
                    Action::Power(Power::Bridge),
                    Icon::Sprite(i.bridge),
                ),
                tool(
                    "Erosión",
                    "Siglos de viento y lluvia de una vez: redondea cumbres, laderas y costas.",
                    Action::Power(Power::Weather),
                    Icon::Sprite(i.weather),
                ),
                tool("Lava", "Roca fundida que fluye ladera abajo y lo quema todo.", Action::Power(Power::Lava), Icon::Sprite(i.lava)),
            ],
        },
        Category {
            name: "Mapa",
            icon: Icon::Sprite(i.wall),
            tools: vec![
                tool(
                    "Muro de piedra",
                    "Levanta un muro que nadie puede cruzar, ni gente ni bestias. Aguanta el fuego y para la lava; un terremoto puede tirarlo.",
                    Action::Power(Power::Wall),
                    Icon::Sprite(i.wall),
                ),
                tool(
                    "Empalizada",
                    "Un muro de estacas igual de alto que el de piedra, pero de madera: arde.",
                    Action::Power(Power::Palisade),
                    Icon::Sprite(i.palisade),
                ),
                tool(
                    "Foso",
                    "Cava una zanja que nadie cruza. Si llega al mar o a un lago, el agua la llena día a día y se vuelve un canal.",
                    Action::Power(Power::Ditch),
                    Icon::Sprite(i.ditch),
                ),
                tool(
                    "Copiar terreno",
                    "Un clic copia el trozo de tierra bajo el pincel (alturas, biomas, plantas, muros y fosos); los siguientes lo ponen donde hagas clic. Mayúsculas y clic copia otro trozo.",
                    Action::Stamp,
                    Icon::Sprite(i.stamp),
                ),
                tool("Hoz", "Quita solo la hierba, las bayas y las cosechas.", Action::Power(Power::Erase(Eraser::Sickle)), Icon::Sprite(i.sickle)),
                tool("Hacha", "Quita solo los árboles, los brotes y las empalizadas.", Action::Power(Power::Erase(Eraser::Axe)), Icon::Sprite(i.axe)),
                tool("Pico", "Quita solo las vetas y los muros de piedra.", Action::Power(Power::Erase(Eraser::Pick)), Icon::Sprite(i.pick)),
                tool("Esponja", "Apaga el fuego y se lleva la ceniza, la lava, el hielo y los fosos secos.", Action::Power(Power::Erase(Eraser::Sponge)), Icon::Sprite(i.sponge)),
                tool(
                    "Pala",
                    "Devuelve la tierra al bioma que le toca por su clima, y no toca nada más.",
                    Action::Power(Power::Erase(Eraser::Spade)),
                    Icon::Sprite(i.spade),
                ),
                tool(
                    "Derribo",
                    "Quita solo lo construido: edificios, caminos, puentes, campos, muros y fosos.",
                    Action::Power(Power::Erase(Eraser::Demolish)),
                    Icon::Sprite(i.demolish),
                ),
                tool(
                    "Mover fronteras",
                    "Empieza a pintar dentro de una ciudad y arrastra: su frontera se extiende por donde pasa el pincel, aunque sea tierra de otra. Las casas ajenas siguen siendo de su dueño.",
                    Action::Power(Power::Border),
                    Icon::Sprite(i.border),
                ),
                tool("Quitar tierras", "Deja la tierra bajo el pincel sin dueño, salvo la de los edificios.", Action::Power(Power::Cede), Icon::Sprite(i.cede)),
            ],
        },
        Category {
            name: "Biomas",
            icon: Icon::Sprite(i.fertilize),
            tools: Biome::ALL
                .iter()
                .map(|&b| {
                    let desc = match b {
                        Biome::Temperate => "Praderas y bosques de hoja ancha, dorados en otoño y nevados en invierno.",
                        Biome::Arid => "Tierra seca donde poco crece y todo arde. El hogar de los dromedarios.",
                        Biome::Cold => "Pinares y tundra de largos inviernos, con los mares helados.",
                        Biome::Lush => "Selva espesa y fértil, que apenas nota el invierno.",
                        Biome::Marsh => "Tierra encharcada que frena a quien la cruza, salvo a los saurios, y casi no arde.",
                        Biome::Savanna => "Pasto dorado con pocos árboles: se cruza deprisa, pero prende con una chispa.",
                        Biome::Blossom => "Bosques siempre en flor, con el triple de bayas.",
                        Biome::Radiant => "Un bosque que brilla de noche, no conoce el invierno y sana a quien lo pisa.",
                    };
                    tool(b.name(), desc, Action::Power(Power::Biome(b)), Icon::Biome(b))
                })
                .collect(),
        },
        Category {
            name: "Naturaleza",
            icon: Icon::Sprite(i.forest),
            tools: vec![
                tool("Bosque", "Planta árboles adultos.", Action::Power(Power::Forest), Icon::Sprite(i.forest)),
                tool("Fertilizar", "Hace brotar hierba, bayas y cosechas.", Action::Power(Power::Fertilize), Icon::Sprite(i.fertilize)),
                tool("Lluvia", "Apaga incendios, enfría la lava y riega la tierra. Arrastra el suelo de las laderas peladas.", Action::Power(Power::Rain), Icon::Sprite(i.rain)),
                tool("Arrasar", "Elimina plantas y edificios de la zona.", Action::Power(Power::Clear), Icon::Sprite(i.clear)),
                tool(
                    "Helar",
                    "Hiela el agua bajo el pincel con un hielo grueso por el que se puede andar, y deja ateridos a quienes estén allí. Con el calor se acaba derritiendo.",
                    Action::Power(Power::Freeze),
                    Icon::Sprite(i.freeze),
                ),
                tool("Deshelar", "Derrite el hielo bajo el pincel. Quien esté encima tendrá que nadar.", Action::Power(Power::Thaw), Icon::Sprite(i.thaw)),
                lode(Mineral::Iron, "Veta de hierro", "Mineral para espadas y cotas. Los mineros de las ciudades cercanas la explotan hasta agotarla."),
                lode(Mineral::Gold, "Veta de oro", "Va derecho a las arcas de la ciudad que la explote."),
                lode(Mineral::Salt, "Veta de sal", "Conserva la comida, y la que sobra se vende."),
                lode(Mineral::Gems, "Veta de gemas", "Pocas y muy valiosas. La mejor acaba de regalo para alguien querido."),
            ],
        },
        Category {
            name: "Pueblos",
            icon: Icon::Species(species::HUMAN),
            tools: species::all_peoples().map(creature).collect(),
        },
        Category {
            name: "Criaturas",
            icon: Icon::Species(species::DEER),
            tools: species::ANIMALS.iter().chain(species::MONSTERS.iter()).map(|&s| creature(s)).collect(),
        },
        Category {
            name: "Vida",
            icon: Icon::Sprite(i.love),
            tools: vec![
                tool(
                    "Bendición",
                    "Las criaturas tocadas sanan y quedan bendecidas: más salud, fuerza, fertilidad y años de vida. No se hereda.",
                    Action::Power(Power::Bless),
                    Icon::Sprite(i.bless),
                ),
                tool(
                    "Maldición",
                    "Las criaturas tocadas quedan malditas: enfermizas, poco fértiles y de vida corta. No se hereda.",
                    Action::Power(Power::Curse),
                    Icon::Sprite(i.curse),
                ),
                tool(
                    "Mutación",
                    "Reescribe un gen de cada criatura tocada: muestra un rasgo hereditario nuevo y sus crías lo heredarán.",
                    Action::Power(Power::Mutate),
                    Icon::Sprite(i.mutate),
                ),
                tool(
                    "Peste",
                    "Desata una enfermedad nueva entre la gente tocada; se contagia por cercanía y puede matar.",
                    Action::Power(Power::Plague),
                    Icon::Sprite(i.plague),
                ),
                tool("Sanación", "Cura y sana a las criaturas tocadas, que quedan inmunes a su mal.", Action::Power(Power::Heal), Icon::Sprite(i.heal)),
                tool(
                    "Clonar",
                    "Crea un doble de cada criatura tocada, con sus mismos genes, rasgos, edad y hogar. Las coronas no se copian.",
                    Action::Power(Power::Clone),
                    Icon::Sprite(i.clone),
                ),
                tool(
                    "Alegría",
                    "Levanta el ánimo de la gente tocada y borra sus penas. Quien es feliz trabaja más deprisa.",
                    Action::Power(Power::Joy),
                    Icon::Sprite(i.joy),
                ),
                tool(
                    "Amor",
                    "La gente tocada que esté libre se enamora de dos en dos, y los demás traban amistad.",
                    Action::Power(Power::Love),
                    Icon::Sprite(i.love),
                ),
                tool(
                    "Rencor",
                    "Enemista a la gente tocada: habrá riñas, y puede que algo peor.",
                    Action::Power(Power::Spite),
                    Icon::Sprite(i.spite),
                ),
                tool(
                    "Musa",
                    "Inspira a la persona más cercana de una ciudad: escribe una obra maestra que otras ciudades querrán copiar.",
                    Action::Power(Power::Muse),
                    Icon::Sprite(i.muse),
                ),
                tool(
                    "Don de la magia",
                    "Da el don de la magia a la persona más cercana, o cambia de arte a quien ya lo tiene. Hay seis artes, cada una con sus hechizos.",
                    Action::Power(Power::Gift),
                    Icon::Sprite(i.gift),
                ),
                tool(
                    "Apagar la magia",
                    "Quita el don de la magia a toda la gente tocada.",
                    Action::Power(Power::Silence),
                    Icon::Sprite(i.silence),
                ),
                tool(
                    "Mano",
                    "Mantén pulsado para levantar a las criaturas bajo el pincel y suéltalas donde quieras. Ojo con el mar.",
                    Action::Hand,
                    Icon::Sprite(i.hand),
                ),
                tool("Rasgos", "Haz clic en una criatura para darle o quitarle rasgos. Los hereditarios pasan a sus crías.", Action::Traits, Icon::Sprite(i.traits)),
                tool(
                    "Poseer",
                    "Haz clic en una criatura para llevarla tú: WASD la mueve, un clic la manda ir o atacar, X ataca al más cercano y Esc la suelta.",
                    Action::Power(Power::Possess),
                    Icon::Sprite(i.possess),
                ),
                tool(
                    "Despertar",
                    "Haz clic en lobos, osos, conejos o zorros: su linaje gana ingenio, y si son bastantes despiertan como un pueblo que funda ciudades.",
                    Action::Power(Power::Awaken),
                    Icon::Sprite(i.awaken),
                ),
                tool(
                    "Editar pueblos",
                    "Haz clic en una ciudad para cambiar su cultura, su fe, su lengua, su casa reinante o sus nombres; o en una criatura para cambiar la naturaleza de su linaje.",
                    Action::Edit,
                    Icon::Sprite(i.edit),
                ),
            ],
        },
        Category {
            name: "Catástrofes",
            icon: Icon::Sprite(i.meteor),
            tools: vec![
                tool("Fuego", "Prende fuego a la vegetación y a los edificios.", Action::Power(Power::Fire), Icon::Sprite(i.fire)),
                tool("Rayo", "Un relámpago que fulmina y provoca incendios.", Action::Power(Power::Lightning), Icon::Sprite(i.lightning)),
                tool("Meteorito", "Abre un cráter y arrasa todo a su alrededor.", Action::Power(Power::Meteor), Icon::Sprite(i.meteor)),
                tool("Terremoto", "Sacude la tierra, deforma el relieve y daña edificios.", Action::Power(Power::Earthquake), Icon::Sprite(i.quake)),
                unleash(Disaster::Storm, "Tormenta", "Rayos durante un rato sobre una zona amplia, con algo de lluvia.", i.storm),
                unleash(Disaster::Tornado, "Tornado", "Un torbellino que vaga a su antojo: lanza criaturas por los aires, arranca árboles y rompe casas.", i.tornado),
                unleash(Disaster::Locusts, "Langostas", "Una plaga que devora hierba, bayas y cosechas, atraída por los campos.", i.locust),
                unleash(Disaster::Eruption, "Volcán", "La tierra se abre y escupe lava. En el mar, levanta una isla.", i.volcano),
                unleash(Disaster::Meteors, "Lluvia de meteoritos", "Varios meteoritos caen repartidos por una zona amplia.", i.meteors),
                tool(
                    "Pólvora",
                    "Barriles que esperan una chispa. Arrastra para dejar un reguero: si uno arde o estalla, los demás van detrás.",
                    Action::Power(Power::Powder),
                    Icon::Sprite(i.powder),
                ),
                tool("Cataclismo", "Una explosión que arrasa una región entera y abre un mar en su lugar.", Action::Power(Power::Cataclysm), Icon::Sprite(i.cataclysm)),
                tool(
                    "Mal de luna",
                    "Maldice a quien toques: cada luna llena se volverá lobizón y atacará a quien encuentre. Su mordisco contagia.",
                    Action::Power(Power::Moon),
                    Icon::Sprite(i.moon),
                ),
                tool(
                    "Brasa viva",
                    "Prende una brasa dentro de quien toques: en unos días arderá por dentro y de sus cenizas saldrá un ascua. El agua puede apagarla a tiempo.",
                    Action::Power(Power::Ember),
                    Icon::Sprite(i.ember),
                ),
                tool(
                    "Bestia de leyenda",
                    "Haz clic en un monstruo: recibe un nombre, más del doble de vida y más fuerza, y su leyenda crece con cada víctima.",
                    Action::Power(Power::Legend),
                    Icon::Sprite(i.legend),
                ),
            ],
        },
        Category {
            name: "Reinos",
            icon: Icon::Sprite(i.promote),
            tools: vec![
                tool(
                    "Discordia",
                    "Haz clic en una ciudad: su reino declara la guerra al vecino más cercano.",
                    Action::War,
                    Icon::Sprite(i.war),
                ),
                tool("Tratado de paz", "Haz clic en una ciudad: su reino firma la paz con todos sus enemigos.", Action::Peace, Icon::Sprite(i.peace)),
                tool(
                    "Alianza",
                    "Haz clic en una ciudad: su reino sella una alianza con el vecino más cercano con el que no esté en guerra.",
                    Action::Ally,
                    Icon::Sprite(i.ally),
                ),
                tool(
                    "Complot",
                    "Haz clic en una ciudad y elige qué tramará su gente: usurpar el trono, separarse, la guerra, la paz, un magnicidio, un cisma o un rito prohibido. Puede salir bien o mal.",
                    Action::Plot,
                    Icon::Sprite(i.plot),
                ),
                tool(
                    "Nombrar general",
                    "Haz clic en alguien cuyo reino tenga un ejército en pie: los dioses le dan el mando.",
                    Action::Power(Power::Promote),
                    Icon::Sprite(i.promote),
                ),
                tool(
                    "Arenga",
                    "Cura a los soldados bajo el pincel y enardece a sus ejércitos durante un mes: golpean más fuerte y olvidan la retirada.",
                    Action::Power(Power::Rouse),
                    Icon::Sprite(i.rouse),
                ),
                tool(
                    "Llamada de las ruinas",
                    "Haz clic en unas ruinas: la ciudad más cercana que pueda llegar a pie manda una expedición a excavarlas.",
                    Action::Power(Power::Delve),
                    Icon::Sprite(i.delve),
                ),
                tool(
                    "Arma de leyenda",
                    "Haz clic junto a alguien: los dioses le entregan un arma con nombre propio que golpea más fuerte y que, a su muerte, heredará su familia o se llevará quien lo mate.",
                    Action::Power(Power::Bestow),
                    Icon::Sprite(i.bestow),
                ),
                tool(
                    "Babel",
                    "Haz clic en las tierras de una ciudad: despierta hablando una lengua nueva que nadie más entiende.",
                    Action::Power(Power::Babel),
                    Icon::Sprite(i.babel),
                ),
            ],
        },
    ]
}
