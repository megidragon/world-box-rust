//! Achievements: milestones of the player's worlds, kept across games in the
//! user's data folder.

use std::fs;
use std::path::PathBuf;

use orbis_sim::World;
use orbis_sim::powers::Power;
use orbis_sim::species;

use crate::tools::Action;

pub struct Achievement {
    pub id: &'static str,
    pub name: &'static str,
    pub desc: &'static str,
}

const fn a(id: &'static str, name: &'static str, desc: &'static str) -> Achievement {
    Achievement { id, name, desc }
}

pub const ALL: [Achievement; 67] = [
    a("ciudad", "Primeros pasos", "Ve nacer la primera ciudad de un mundo."),
    a("cien", "Reino de cien almas", "Que un reino llegue a los cien habitantes."),
    a("imperio", "Imperio", "Que un reino gobierne ocho ciudades a la vez."),
    a("siglo", "Un siglo de historia", "Llega al año 100 de un mundo."),
    a("milenio", "Milenio", "Llega al año 1000 de un mundo."),
    a("diverso", "Mundo diverso", "Que todos los pueblos tengan reino a la vez pasado el año 100."),
    a("rama", "Nueva rama", "Que surja un linaje nuevo."),
    a("frondoso", "Árbol frondoso", "Que una especie tenga cinco linajes vivos a la vez."),
    a("extincion", "Extinción", "Que una especie desaparezca del mundo."),
    a("profeta", "La palabra", "Que un profeta funde una religión."),
    a("cisma", "Cisma", "Que una religión se parta en dos."),
    a("dinastia", "Dinastía", "Que una misma casa reine cincuenta años seguidos."),
    a("complot", "Golpe de Estado", "Que un complot derroque a un soberano."),
    a("vasallo", "Vasallaje", "Que un reino se someta a otro."),
    a("aliados", "Hermanos de armas", "Que un aliado acuda a la guerra."),
    a("colonos", "Mar adentro", "Que una nave lleve colonos a otras tierras."),
    a("desembarco", "Desembarco", "Que un ejército desembarque en costa enemiga."),
    a("muralla", "Ciudad amurallada", "Que una ciudad se rodee de una muralla de piedra."),
    a("hierro", "Edad del hierro", "Que un guerrero empuñe una espada de hierro."),
    a("heroe", "Matamonstruos", "Que alguien abata a un monstruo."),
    a("naufragio", "Naufragio", "Que una sierpe marina hunda un barco."),
    a("epidemia", "Peste", "Que una epidemia haga enfermar a cincuenta personas."),
    a("mano", "Mano divina", "Usa poderes de todas las categorías."),
    a("genes", "Jardinero de genes", "Muta diez criaturas con tu poder."),
    a("ira", "Ira de los dioses", "Lanza veinte meteoritos."),
    a("sanador", "Sanador", "Cura a cincuenta criaturas con tu poder."),
    a("mercader", "Mundo de mercaderes", "Que haya diez rutas comerciales abiertas a la vez."),
    a("arcas", "Arcas llenas", "Que una ciudad reúna 250 monedas de oro."),
    a("salteadores", "Salteadores", "Que unos soldados saqueen una caravana o un barco mercante."),
    a("difuntos", "Noche de difuntos", "Que los muertos se alcen de un campo de batalla."),
    a("fauna", "Arca llena", "Que vivan a la vez todas las especies de animales."),
    a("despensa", "Despensa a rebosar", "Que una ciudad guarde 600 de comida."),
    a("gremios", "Tierra de gremios", "Que haya diez talleres en el mundo a la vez."),
    a("pesca", "Pesca milagrosa", "Que una barca vuelva a puerto con 18 de pesca."),
    a("letras", "Primeras letras", "Que un reino descubra la escritura."),
    a("oro", "Edad de Oro", "Que un reino entre en la Edad de Oro."),
    a("maravilla", "Maravilla", "Que se alce la primera maravilla del mundo."),
    a("maravillas", "Las seis maravillas", "Que estén en pie a la vez las seis maravillas."),
    a("bosque", "El bosque despierta", "Que una tala excesiva despierte a un guardián del bosque."),
    a("ogro", "Matagigantes", "Que alguien abata a un ogro."),
    a("caminos", "Red de caminos", "Que haya 200 casillas de camino en el mundo."),
    a("puentes", "De orilla a orilla", "Que un pueblo tienda un puente entre dos tierras."),
    a("boda", "Boda real", "Que dos casas reinantes se unan en matrimonio."),
    a("venganza", "Ojo por ojo", "Que alguien vengue la muerte de los suyos."),
    a("babel", "Babel", "Que se hablen ocho lenguas a la vez."),
    a("biblioteca", "Ratón de biblioteca", "Que una ciudad reúna 20 libros."),
    a("descifrar", "Letra muerta", "Que unos sabios descifren una lengua que ya nadie habla."),
    a("filon", "Fiebre del oro", "Que los mineros de un mundo saquen 400 cargas de oro de las vetas."),
    a("mareas", "Obra de las mareas", "Que el mar se lleve 500 casillas de costa."),
    a("don", "El don", "Que alguien descubra que tiene el don de la magia."),
    a("cima", "La cima del arte", "Que alguien llegue a lo más alto de su magia."),
    a("refugio", "Tierra de refugio", "Que una ciudad acoja a alguien perseguido por su magia."),
    a("arcana", "Corona y magia", "Que un reino tenga un soberano con magia."),
    a("batalla", "La gran batalla", "Que veinte soldados o más se enfrenten en una batalla."),
    a("estratega", "Genio militar", "Que alguien gane cinco batallas al mando de su ejército."),
    a("estandarte", "El honor recobrado", "Que un reino recupere el estandarte que perdió."),
    a("brecha", "Brecha", "Que una máquina de asedio abra una brecha en una muralla."),
    a("rescate", "Rescate", "Que una expedición rescate de unas ruinas un libro que se daba por perdido."),
    a("tesoros", "Cazatesoros", "Que las expediciones traigan de las ruinas 500 monedas de oro."),
    a("leyenda", "Leyenda", "Que una reliquia pase por diez manos."),
    a("usurpada", "Corona usurpada", "Que un reino conquiste la capital de otro y se quede con su corona."),
    a("despertar", "El despertar", "Que un linaje de bestias despierte como pueblo."),
    a("lobizon", "Noche de lobizón", "Que alguien se vuelva lobizón bajo la luna llena."),
    a("ascua", "De sus cenizas", "Que se alce un ascua de las cenizas de alguien."),
    a("matabestias", "Cazador de leyendas", "Que alguien abata a una bestia de leyenda."),
    a("forjada", "Forjada en sangre", "Que una obra maestra de las forjas se vuelva arma de leyenda."),
    a("posesion", "La mano del dios", "Abate a cinco criaturas con una que lleves tú."),
];

/// Chronicle phrases that unlock an achievement.
const PHRASES: [(&str, &str); 26] = [
    ("recupera su estandarte", "estandarte"),
    ("perdido desde el año", "rescate"),
    ("pasa a coronar a los soberanos", "usurpada"),
    ("abre brecha", "brecha"),
    ("descubre que tiene el don", "don"),
    ("la cima de la magia", "cima"),
    ("halla refugio en", "refugio"),
    ("Despierta un guardián del bosque", "bosque"),
    ("abate a un ogro", "ogro"),
    ("maravilla de", "maravilla"),
    ("domina la escritura", "letras"),
    ("entra en la Edad de Oro", "oro"),
    ("Los muertos se alzan", "difuntos"),
    ("saquea un", "salteadores"),
    ("predica en", "profeta"),
    ("Cisma en", "cisma"),
    ("derroca a", "complot"),
    ("rinde vasallaje", "vasallo"),
    ("acude en ayuda", "aliados"),
    ("Boda real", "boda"),
    ("Venganza:", "venganza"),
    (" descifran el ", "descifrar"),
    ("Colonos de", "colonos"),
    ("desembarca", "desembarco"),
    ("abate a", "heroe"),
    ("sierpe marina hunde", "naufragio"),
];

pub struct Achievements {
    unlocked: Vec<bool>,
    /// Newly unlocked, waiting to be announced.
    pub fresh: Vec<usize>,
    /// Written to disk? (not while taking test screenshots)
    persist: bool,
    categories: u32,
    mutated: u32,
    meteors: u32,
    healed: u32,
}

fn file() -> PathBuf {
    crate::saves::dir().parent().map_or_else(|| PathBuf::from("logros.txt"), |d| d.join("logros.txt"))
}

impl Achievements {
    pub fn load(persist: bool) -> Self {
        let mut unlocked = vec![false; ALL.len()];
        if persist {
            if let Ok(text) = fs::read_to_string(file()) {
                for line in text.lines() {
                    if let Some(i) = ALL.iter().position(|a| a.id == line.trim()) {
                        unlocked[i] = true;
                    }
                }
            }
        }
        Achievements { unlocked, fresh: Vec::new(), persist, categories: 0, mutated: 0, meteors: 0, healed: 0 }
    }

    pub fn is_unlocked(&self, i: usize) -> bool {
        self.unlocked[i]
    }

    pub fn count(&self) -> usize {
        self.unlocked.iter().filter(|&&u| u).count()
    }

    fn unlock(&mut self, id: &str) {
        let Some(i) = ALL.iter().position(|a| a.id == id) else { return };
        if self.unlocked[i] {
            return;
        }
        self.unlocked[i] = true;
        self.fresh.push(i);
        if self.persist {
            let ids: Vec<&str> = ALL.iter().zip(&self.unlocked).filter(|(_, u)| **u).map(|(a, _)| a.id).collect();
            if let Some(dir) = file().parent() {
                let _ = fs::create_dir_all(dir);
            }
            let _ = fs::write(file(), ids.join("\n") + "\n");
        }
    }

    /// A new line in the chronicle.
    pub fn on_log(&mut self, text: &str) {
        for (phrase, id) in PHRASES {
            if text.contains(phrase) {
                self.unlock(id);
            }
        }
    }

    /// The player used a tool of category `cat` (out of `cats`).
    pub fn on_power(&mut self, cat: usize, cats: usize, action: Action, touched: usize) {
        self.categories |= 1 << cat;
        if self.categories.count_ones() as usize >= cats {
            self.unlock("mano");
        }
        match action {
            Action::Power(Power::Mutate) => {
                self.mutated += touched as u32;
                if self.mutated >= 10 {
                    self.unlock("genes");
                }
            }
            Action::Power(Power::Meteor) => {
                self.meteors += 1;
                if self.meteors >= 20 {
                    self.unlock("ira");
                }
            }
            Action::Power(Power::Heal) => {
                self.healed += touched as u32;
                if self.healed >= 50 {
                    self.unlock("sanador");
                }
            }
            _ => {}
        }
    }

    /// Milestones read from the state of the world (checked now and then).
    pub fn on_world(&mut self, w: &World) {
        if w.living_cities().next().is_some() {
            self.unlock("ciudad");
        }
        if w.living_kingdoms().any(|k| k.king.is_some_and(|id| w.magic.mage(id).is_some())) {
            self.unlock("arcana");
        }
        if w.living_kingdoms().any(|k| k.pop >= 100) {
            self.unlock("cien");
        }
        if w.living_kingdoms().any(|k| k.cities >= 8) {
            self.unlock("imperio");
        }
        if w.grid.surface.iter().filter(|s| s.is_road()).count() >= 200 {
            self.unlock("caminos");
        }
        if w.chronicle.iter().any(|e| e.text.starts_with("Un puente une")) {
            self.unlock("puentes");
        }
        if w.year() >= 100 {
            self.unlock("siglo");
        }
        if w.year() >= 1000 {
            self.unlock("milenio");
        }
        if w.year() >= 100 && species::SAPIENTS.iter().all(|&s| w.living_kingdoms().any(|k| k.species == s)) {
            self.unlock("diverso");
        }
        if w.lineages.len() > species::COUNT {
            self.unlock("rama");
        }
        if (0..species::COUNT).any(|s| w.lineages.iter().filter(|l| l.species as usize == s && l.extinct.is_none() && l.alive > 0).count() >= 5) {
            self.unlock("frondoso");
        }
        if w.chronicle.iter().any(|e| e.text.ends_with("se han extinguido")) {
            self.unlock("extincion");
        }
        if w.living_kingdoms().any(|k| k.dynasty.is_some() && w.day().saturating_sub(k.dynasty_since) >= 50 * orbis_sim::DAYS_PER_YEAR) {
            self.unlock("dinastia");
        }
        if w.living_cities().any(|c| c.walls >= 2) {
            self.unlock("muralla");
        }
        if w.units.iter().any(|u| u.weapon >= 3) {
            self.unlock("hierro");
        }
        if w.diseases.iter().any(|d| d.cases >= 50) {
            self.unlock("epidemia");
        }
        if orbis_sim::wonders::ALL.iter().all(|&wd| orbis_sim::wonders::holder(w, wd).is_some()) {
            self.unlock("maravillas");
        }
        if w.boats.iter().flatten().any(|b| b.catch >= 18) {
            self.unlock("pesca");
        }
        if w.living_cities().any(|c| c.food >= 600) {
            self.unlock("despensa");
        }
        if w.living_cities().filter(|c| c.workshop).count() >= 10 {
            self.unlock("gremios");
        }
        if species::ANIMALS.iter().all(|&s| w.census.species[s as usize] > 0) {
            self.unlock("fauna");
        }
        if orbis_sim::trade::open_routes(w).count() >= 10 {
            self.unlock("mercader");
        }
        if w.tongues.list.iter().filter(|t| t.cities > 0).count() >= 8 {
            self.unlock("babel");
        }
        if w.living_cities().any(|c| orbis_sim::books::shelf(w, c.id).len() >= 20) {
            self.unlock("biblioteca");
        }
        if w.earth.mined[orbis_sim::geology::Mineral::Gold as usize] >= 400 {
            self.unlock("filon");
        }
        if w.earth.lost >= 500 {
            self.unlock("mareas");
        }
        if w.warfare.battles.iter().any(|b| b.force[0] + b.force[1] >= 20) {
            self.unlock("batalla");
        }
        if w.warfare.records.iter().any(|r| r.won >= 5) {
            self.unlock("estratega");
        }
        if w.living_cities().any(|c| c.gold >= 250) {
            self.unlock("arcas");
        }
        if w.natures.awakened > 0 {
            self.unlock("despertar");
        }
        if w.blights.turned > 0 {
            self.unlock("lobizon");
        }
        if w.census.species[species::CINDER as usize] > 0 {
            self.unlock("ascua");
        }
        if w.bestiary.lords.iter().any(|l| l.slayer.is_some()) {
            self.unlock("matabestias");
        }
        if w.armoury.legends > 0 {
            self.unlock("forjada");
        }
        if w.possession.kills >= 5 {
            self.unlock("posesion");
        }
        if w.ruins.gold >= 500 {
            self.unlock("tesoros");
        }
        if w.relics.list.iter().any(|r| r.hands >= 10) {
            self.unlock("leyenda");
        }
    }
}
