//! World laws: switches that allow or forbid whole families of behaviour.
//! They restrain the world, never the player: god powers always work.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Law {
    Founding,
    Colonies,
    Wars,
    Rebellions,
    Births,
    Aging,
    Hunger,
    AnimalBreeding,
    PredatorsHuntPeople,
    PlantGrowth,
    ForestSpread,
    FireSpread,
    Disasters,
    Storms,
    Meteors,
    Quakes,
    Wildfires,
    Eruptions,
    Eras,
    Mutations,
    Evolution,
    Seafaring,
    Faith,
    Diseases,
    Locusts,
    Monsters,
    Alliances,
    Plots,
    Seasons,
    DayNight,
    Trade,
    Knowledge,
    /// Towns open and pave roads to one another.
    Roads,
    /// People have moods, friends and families that sway what they do.
    Feelings,
    /// People who hate each other fight, and the bereaved seek revenge.
    Feuds,
    /// Those roads go on over the water.
    Bridges,
    /// Languages drift apart, spread and set people at odds.
    Tongues,
    /// Towns write, copy and read books.
    Books,
    /// Waves and rain reshape coasts and slopes.
    Erosion,
    /// New lodes come to light over the years.
    Minerals,
    /// Some people have a gift for magic, and use it.
    Magic,
    /// Realms at war call armies, with a general and siege engines.
    Armies,
    /// Fallen towns leave ruins, and their neighbours dig them up.
    Ruins,
    /// Legendary weapons, crowns, holy relics and trophies pass from hand to hand.
    Relics,
    /// Creatures tire, and sleep to rest.
    Needs,
    /// Passing states: stunned, ablaze, poisoned, frightened, enraged...
    States,
    /// Each lineage has a nature of its own, handed down and changing.
    Natures,
    /// Beasts' lineages grow in wits and wake up as peoples.
    Awakening,
    /// Arms made by hand, of a material and a quality, that wear out.
    Smithing,
    /// Blights that change those they take into something else.
    Blights,
    /// Great beasts with a name: worms, hives, storm spirits and lords.
    Legends,
    /// Lakes and cold shallows freeze over in winter, and can be walked on.
    Frost,
    /// Biomes win ground from each other where the weather suits them better.
    Spread,
}

pub const LAW_COUNT: usize = 53;

pub struct LawInfo {
    pub law: Law,
    pub group: &'static str,
    pub name: &'static str,
    pub desc: &'static str,
    pub default: bool,
}

const fn law(law: Law, group: &'static str, name: &'static str, desc: &'static str, default: bool) -> LawInfo {
    LawInfo { law, group, name, desc, default }
}

/// In the same order as [`Law`].
pub const LAWS: [LawInfo; LAW_COUNT] = [
    law(Law::Founding, "Civilización", "Nuevos asentamientos", "Los nómadas pueden fundar aldeas y reinos nuevos.", true),
    law(Law::Colonies, "Civilización", "Colonización", "Las ciudades prósperas envían colonos a fundar ciudades nuevas.", true),
    law(
        Law::Wars,
        "Civilización",
        "Guerras",
        "Los reinos pueden declararse la guerra por su cuenta. Tu poder de Discordia sigue funcionando.",
        true,
    ),
    law(Law::Rebellions, "Civilización", "Rebeliones", "Las provincias de los reinos grandes pueden independizarse.", true),
    law(Law::Births, "Civilización", "Natalidad", "Nacen nuevos habitantes en las ciudades.", true),
    law(Law::Aging, "Criaturas", "Envejecimiento", "Las criaturas mueren de viejas. Desactivada, nadie muere por la edad.", true),
    law(Law::Hunger, "Criaturas", "Hambre", "Las criaturas necesitan comer. Desactivada, nadie pasa hambre ni caza para comer.", true),
    law(Law::AnimalBreeding, "Criaturas", "Cría animal", "Los animales tienen crías.", true),
    law(
        Law::PredatorsHuntPeople,
        "Criaturas",
        "Depredadores audaces",
        "Los depredadores hambrientos se atreven con las crías de los pueblos.",
        true,
    ),
    law(Law::PlantGrowth, "Naturaleza", "Crecimiento vegetal", "La hierba, los arbustos y los árboles crecen.", true),
    law(Law::ForestSpread, "Naturaleza", "Bosques que avanzan", "Los árboles siembran brotes a su alrededor.", true),
    law(Law::FireSpread, "Naturaleza", "Propagación del fuego", "El fuego salta a la vegetación y a los edificios cercanos.", true),
    law(Law::Disasters, "Desastres", "Desastres naturales", "El mundo sufre catástrofes por sí solo de vez en cuando.", true),
    law(Law::Storms, "Desastres", "Tormentas y tornados", "Rayos que caen sobre una región un rato, y torbellinos que vagan por los llanos.", true),
    law(Law::Meteors, "Desastres", "Lluvias de meteoritos", "Rocas del cielo que abren cráteres.", true),
    law(Law::Quakes, "Desastres", "Terremotos", "Sacudidas que deforman el relieve y dañan edificios.", true),
    law(Law::Wildfires, "Desastres", "Incendios forestales", "Bosques que arden solos, sobre todo en épocas secas.", true),
    law(Law::Eruptions, "Desastres", "Erupciones", "Las montañas expulsan lava que fluye ladera abajo.", true),
    law(
        Law::Eras,
        "Mundo",
        "Ciclo de eras",
        "Las eras se suceden cada pocas décadas y cambian el clima y el ánimo del mundo. Desactivado, la era actual no termina.",
        true,
    ),
    law(Law::Mutations, "Criaturas", "Mutaciones", "Algunas crías nacen con un gen cambiado, que pueden heredar sus descendientes.", true),
    law(
        Law::Evolution,
        "Criaturas",
        "Nuevos linajes",
        "Las poblaciones que se diferencian de su linaje forman uno nuevo. Desactivada, el árbol de linajes no crece.",
        true,
    ),
    law(
        Law::Seafaring,
        "Civilización",
        "Navegación",
        "Las ciudades costeras construyen puertos y barcos para pescar, colonizar otras islas e invadir por mar.",
        true,
    ),
    law(
        Law::Faith,
        "Civilización",
        "Religiones",
        "Surgen profetas que fundan religiones, y las religiones se extienden de ciudad en ciudad.",
        true,
    ),
    law(
        Law::Diseases,
        "Criaturas",
        "Enfermedades",
        "En las ciudades abarrotadas brotan epidemias que se contagian por cercanía. Tus poderes siempre funcionan.",
        true,
    ),
    law(Law::Locusts, "Desastres", "Plagas de langosta", "Enjambres que devoran cosechas y pastos a su paso.", true),
    law(Law::Monsters, "Desastres", "Monstruos", "Gólems que despiertan en las montañas y sierpes que acechan en los mares.", true),
    law(
        Law::Alliances,
        "Civilización",
        "Alianzas y vasallaje",
        "Los reinos afines se alían y acuden en ayuda del aliado; los vencidos pueden quedar como vasallos que pagan tributo.",
        true,
    ),
    law(Law::Plots, "Civilización", "Complots", "Nobles ambiciosos conspiran para hacerse con el trono.", true),
    law(
        Law::Seasons,
        "Naturaleza",
        "Estaciones",
        "El año pasa por primavera, verano, otoño e invierno, que cambian cosechas, nacimientos, hambre y fuego. Desactivada, es siempre verano.",
        true,
    ),
    law(Law::DayNight, "Naturaleza", "Día y noche", "El cielo se oscurece de noche y se encienden las luces. Solo cambia el aspecto del mundo.", true),
    law(
        Law::Trade,
        "Civilización",
        "Comercio",
        "Las ciudades con mercado abren rutas con sus vecinos y envían caravanas y barcos mercantes.",
        true,
    ),
    law(
        Law::Knowledge,
        "Civilización",
        "Saberes",
        "Los reinos acumulan saber y descubren técnicas que los hacen avanzar de edad.",
        true,
    ),
    law(Law::Roads, "Civilización", "Caminos", "Las ciudades abren caminos hacia las amigas y, con cantería, los empiedran.", true),
    law(
        Law::Feelings,
        "Criaturas",
        "Vida emocional",
        "La gente tiene ánimo, parejas y amistades, y celebra fiestas. Desactivada, nada de eso influye en lo que hace.",
        true,
    ),
    law(
        Law::Feuds,
        "Criaturas",
        "Riñas y venganzas",
        "Quienes se odian llegan a las manos, y hay quien jura vengar a sus muertos.",
        true,
    ),
    law(
        Law::Bridges,
        "Civilización",
        "Puentes",
        "Los caminos cruzan ríos y estrechos por puentes, que unen orillas para amigos, enemigos y fieras.",
        true,
    ),
    law(
        Law::Tongues,
        "Civilización",
        "Idiomas",
        "Las lenguas se separan, se contagian y mueren, y quienes hablan la misma se entienden mejor. Desactivada, todos se entienden.",
        true,
    ),
    law(
        Law::Books,
        "Civilización",
        "Libros",
        "Los pueblos que saben escribir componen libros, los copian y levantan bibliotecas. Desactivada, nadie los escribe ni los lee.",
        true,
    ),
    law(
        Law::Erosion,
        "Naturaleza",
        "Erosión",
        "El mar gasta los cabos y rellena las calas, y las laderas sin árboles se desmoronan poco a poco.",
        true,
    ),
    law(
        Law::Minerals,
        "Naturaleza",
        "Vetas nuevas",
        "Con los años afloran vetas de hierro, oro, sal y gemas. Desactivada, las que se agotan no vuelven.",
        true,
    ),
    law(
        Law::Magic,
        "Mundo",
        "Magia",
        "Hay quien nace con el don de la magia, y los reinos lo buscan o lo temen. Desactivada, nadie lanza hechizos.",
        true,
    ),
    law(
        Law::Armies,
        "Civilización",
        "Ejércitos",
        "Los reinos en guerra reúnen ejércitos con general, estandarte y máquinas de asedio. Desactivada, cada soldado marcha por su cuenta.",
        true,
    ),
    law(
        Law::Ruins,
        "Civilización",
        "Ruinas y expediciones",
        "Las ciudades caídas dejan ruinas con oro y libros enterrados, y sus vecinos mandan expediciones a excavarlas. Desactivada, no queda nada de ellas.",
        true,
    ),
    law(
        Law::Relics,
        "Civilización",
        "Reliquias",
        "Se forjan armas legendarias, los reinos labran coronas, los profetas dejan reliquias y los cazadores de monstruos trofeos. Pasan de mano en mano y cada una guarda su historia. Desactivada, no se hacen ni hacen nada.",
        true,
    ),
    law(
        Law::Needs,
        "Criaturas",
        "Sueño y cansancio",
        "El trabajo, la marcha y la lucha cansan, y las criaturas duermen para reponerse: la gente junto a su ayuntamiento, los soldados en campaña y las bestias donde estén. Quien no descansa acaba agotado.",
        true,
    ),
    law(
        Law::States,
        "Criaturas",
        "Estados pasajeros",
        "Un golpe fuerte aturde, el fuego prende, el veneno debilita, los monstruos asustan, la muerte de un amigo enfurece, una arenga inspira, el invierno hiela y las fiestas achispan.",
        true,
    ),
    law(
        Law::Natures,
        "Criaturas",
        "Naturaleza de los linajes",
        "Cada linaje tiene su naturaleza (lanudo, venenoso, manada, dormilón...) que comparten todos sus miembros y que cambia al formarse linajes nuevos. Desactivada, no tiene efecto.",
        true,
    ),
    law(
        Law::Awakening,
        "Criaturas",
        "Despertar",
        "Los linajes de lobos, osos, conejos y zorros ganan ingenio con las generaciones y algún día despiertan como pueblos con nombres, casas, lengua y ciudades.",
        true,
    ),
    law(
        Law::Smithing,
        "Civilización",
        "Herrería",
        "Los herreros fabrican armas y armaduras de madera, piedra, hierro, acero o hierro estelar, de calidad tosca a magistral, que se gastan con el uso. Las obras maestras pueden volverse legendarias. Desactivada, cada ciudad reparte armas de siempre.",
        true,
    ),
    law(
        Law::Blights,
        "Desastres",
        "Males que transforman",
        "El mal de luna convierte a quien lo sufre en lobizón cada luna llena, y su mordida lo contagia. La brasa viva consume por dentro a sus víctimas y de sus cenizas se alzan ascuas.",
        true,
    ),
    law(
        Law::Legends,
        "Desastres",
        "Bestias legendarias",
        "Los terremotos despiertan tragatierras que abren simas, en los bosques cuelgan avisperos gigantes, las tormentas engendran tronadores y algunos monstruos nacen con nombre propio y fama.",
        true,
    ),
    law(
        Law::Frost,
        "Naturaleza",
        "Hielos",
        "En invierno los lagos y las aguas someras de los mares fríos se hielan desde la orilla, y sobre el hielo se puede andar. Los barcos esperan al deshielo, y quien siga sobre el hielo al llegar la primavera tendrá que nadar.",
        true,
    ),
    law(
        Law::Spread,
        "Naturaleza",
        "Biomas que compiten",
        "Cada bioma gana terreno donde el clima le va mejor que al de al lado: los desiertos avanzan con la sequía, los pinares con una era de hielo y los pantanos con las tormentas. Un bioma pintado donde no le toca se va perdiendo.",
        true,
    ),
];

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Laws {
    flags: Vec<bool>,
}

impl Default for Laws {
    fn default() -> Self {
        Laws { flags: LAWS.iter().map(|l| l.default).collect() }
    }
}

impl Laws {
    #[inline]
    pub fn get(&self, law: Law) -> bool {
        self.flags.get(law as usize).copied().unwrap_or(LAWS[law as usize].default)
    }

    pub fn set(&mut self, law: Law, on: bool) {
        self.normalize();
        self.flags[law as usize] = on;
    }

    pub fn toggle(&mut self, law: Law) {
        let on = self.get(law);
        self.set(law, !on);
    }

    /// Saves from older versions may know fewer laws: fill the gaps with defaults.
    pub fn normalize(&mut self) {
        while self.flags.len() < LAW_COUNT {
            let next = LAWS[self.flags.len()].default;
            self.flags.push(next);
        }
        self.flags.truncate(LAW_COUNT);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_matches_enum_order() {
        for (i, info) in LAWS.iter().enumerate() {
            assert_eq!(info.law as usize, i, "{}", info.name);
        }
    }

    #[test]
    fn aging_law_decides_old_age_deaths() {
        use crate::world::World;
        use crate::worldgen::GenParams;
        let mut w = World::new(&GenParams::wild(64, 48, 8));
        w.laws.set(Law::Aging, false);
        for u in w.units.iter_mut() {
            u.age = u.lifespan + 5;
        }
        let elders = w.units.len();
        w.step();
        assert_eq!(w.units.iter().filter(|u| u.age > u.lifespan).count(), elders);
        w.laws.set(Law::Aging, true);
        w.step();
        assert_eq!(w.units.iter().filter(|u| u.age > u.lifespan).count(), 0);
    }

    #[test]
    fn founding_law_keeps_nomads_wandering() {
        use crate::world::World;
        use crate::worldgen::GenParams;
        let mut w = World::new(&GenParams { width: 128, height: 96, seed: 5, ..Default::default() });
        w.laws.set(Law::Founding, false);
        for _ in 0..300 {
            w.step();
        }
        assert_eq!(w.living_cities().count(), 0);
    }

    #[test]
    fn old_saves_get_defaults() {
        let mut laws = Laws { flags: vec![false; 3] };
        assert!(!laws.get(Law::Founding));
        assert!(laws.get(Law::Eras), "unknown laws read as their default");
        laws.toggle(Law::Eras);
        assert!(!laws.get(Law::Eras));
        assert_eq!(laws.flags.len(), LAW_COUNT);
    }
}
