//! Game state and the per-frame loop: input, simulation, rendering.

use std::time::Instant;

use macroquad::prelude::*;
use orbis_sim::geology::Mineral;
use orbis_sim::civ;
use orbis_sim::events::LogKind;
use orbis_sim::politics;
use orbis_sim::powers::{self, Power};
use orbis_sim::roads;
use orbis_sim::shaping::{self, Eraser, Patch};
use orbis_sim::species;
use orbis_sim::terrain::{Biome, Terrain};
use orbis_sim::unit::{Job, Unit, UnitId};
use orbis_sim::laws::Law;
use orbis_sim::disasters::{self, Disaster};
use orbis_sim::era::{self, Era};
use orbis_sim::save::SaveMeta;
use orbis_sim::{GenParams, MapShape, World};

use crate::ui::Draft;
use crate::achievements::{self, Achievements};
use crate::audio::Audio;
use crate::sky::Sky;
use crate::sounds::Sfx;
use crate::art::Art;
use crate::camera::Camera;
use crate::fx::Fx;
use crate::palette::{col, col_a, ui};
use crate::scene::{Scene, SceneCtx};
use crate::autosave::Autosave;
use crate::saves::{self, Slot};
use crate::terrain_view::{MapLayer, TerrainView};
use orbis_sim::edit::Named;
use orbis_sim::possess::{self, Order};
use crate::tools::{self, Action, Category, Tool};

/// Simulation speeds: label and ticks (days) per second.
/// Game speeds, in days per second: at x1 a day goes by in a second and a
/// year in six minutes.
pub const SPEEDS: [(&str, f32); 7] = [("x1", 1.0), ("x2", 2.0), ("x4", 4.0), ("x8", 8.0), ("x16", 16.0), ("x32", 32.0), ("x64", 64.0)];
/// Most time the simulation may take in one frame, by speed: the top speeds
/// get a larger share, so that they keep their pace on busy worlds.
fn sim_budget(speed: usize) -> std::time::Duration {
    std::time::Duration::from_millis(match speed {
        0..=4 => 7,
        5 => 10,
        _ => 13,
    })
}
/// Creatures the hand can hold at once.
const MAX_HELD: usize = 80;
/// Frames per second while paused with nobody touching anything.
const IDLE_FPS: u32 = 15;

pub const SIZES: [(&str, i32, i32); 5] =
    [("Diminuto", 96, 72), ("Pequeño", 160, 120), ("Mediano", 256, 192), ("Grande", 384, 256), ("Enorme", 512, 352)];
pub const USUAL_SIZE: usize = 2;

#[derive(Clone, Debug)]
pub struct Options {
    pub seed: Option<u64>,
    /// The map to make (its seed aside) and who lives in it.
    pub world: GenParams,
    pub years: u32,
    pub screenshot: Option<String>,
    pub frames: u64,
    pub zoom: Option<usize>,
    pub at: Option<(f32, f32)>,
    pub select_city: bool,
    pub kingdoms: bool,
    pub tool: Option<String>,
    /// The tab of the sheet to open with.
    pub tab: Option<usize>,
    pub ui_scale: Option<f32>,
    pub speed: usize,
    /// Powers applied at start-up, for testing: (power, x, y, radius).
    pub apply: Vec<(String, i32, i32, i32)>,
    pub era: Option<Era>,
    pub disaster: Option<Disaster>,
    pub new_world_dialog: bool,
    pub laws_dialog: bool,
    pub saves_dialog: bool,
    pub lineages_dialog: bool,
    pub stats_dialog: bool,
    pub sound_dialog: bool,
    pub routes: bool,
    pub select_caravan: bool,
    pub select_wonder: bool,
    pub select_ruin: bool,
    pub select_relic: bool,
    /// Sound in test screenshots too.
    pub audio: bool,
    /// Master volume for this session, 0-100.
    pub volume: Option<f32>,
    /// Season to advance to before starting.
    pub season: Option<orbis_sim::season::Season>,
    /// Hour of the day to start at.
    pub hour: Option<f32>,
    pub paused: bool,
    pub select_ruler: bool,
    pub select_mage: bool,
    /// Open the trait editor on the selected creature.
    pub traits_dialog: bool,
    pub lore_dialog: bool,
    /// Open on the books (0) or the languages (1).
    pub letters_tab: Option<usize>,
    pub wars_tab: Option<usize>,
    pub select_army: bool,
    pub select_boat: bool,
    pub quicksave: bool,
    pub load: Option<usize>,
    /// Go on with the world last played.
    pub resume: bool,
    /// Frame cap for this session (0 = none).
    pub fps: Option<u32>,
    /// A left click at this screen point on the third frame (for tests).
    pub click: Option<(f32, f32)>,
    /// The map painted by cultures, faiths... instead of realms.
    pub layer: Option<MapLayer>,
    /// The chronicles dialog open on this tab.
    pub tales_tab: Option<usize>,
    /// The editor open on the largest town.
    pub edit_dialog: bool,
    /// A god's hand on the fiercest creature around.
    pub possess: bool,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            seed: None,
            world: GenParams::default(),
            years: 0,
            screenshot: None,
            frames: 4,
            zoom: None,
            at: None,
            select_city: false,
            kingdoms: false,
            tool: None,
            tab: None,
            ui_scale: None,
            speed: 0,
            apply: Vec::new(),
            era: None,
            disaster: None,
            new_world_dialog: false,
            laws_dialog: false,
            saves_dialog: false,
            lineages_dialog: false,
            stats_dialog: false,
            sound_dialog: false,
            routes: false,
            select_caravan: false,
            select_wonder: false,
            select_ruin: false,
            select_relic: false,
            audio: false,
            volume: None,
            season: None,
            hour: None,
            paused: false,
            select_ruler: false,
            select_mage: false,
            traits_dialog: false,
            lore_dialog: false,
            letters_tab: None,
            wars_tab: None,
            layer: None,
            tales_tab: None,
            edit_dialog: false,
            possess: false,
            select_army: false,
            select_boat: false,
            quicksave: false,
            load: None,
            resume: false,
            fps: None,
            click: None,
        }
    }
}

impl Options {
    pub fn parse() -> Result<Options, String> {
        let mut o = Options::default();
        let mut args = std::env::args().skip(1);
        while let Some(a) = args.next() {
            let mut val = |name: &str| args.next().ok_or_else(|| format!("{name} necesita un valor"));
            match a.as_str() {
                "--seed" => o.seed = Some(val("--seed")?.parse().map_err(|_| "semilla inválida")?),
                "--size" => {
                    let k = match val("--size")?.as_str() {
                        "tiny" | "diminuto" => 0,
                        "small" | "pequeño" => 1,
                        "medium" | "mediano" => 2,
                        "large" | "grande" => 3,
                        "huge" | "enorme" => 4,
                        s => return Err(format!("tamaño desconocido: {s}")),
                    };
                    (_, o.world.width, o.world.height) = SIZES[k];
                }
                "--shape" => {
                    let s = val("--shape")?;
                    o.world.shape = MapShape::by_name(&s).ok_or_else(|| format!("forma desconocida: {s}"))?;
                }
                "--map" => o.world.adjust(&val("--map")?)?,
                "--empty" => o.world.peoples = 0,
                "--new-world" => o.new_world_dialog = true,
                "--years" => o.years = val("--years")?.parse().map_err(|_| "años inválidos")?,
                "--screenshot" => o.screenshot = Some(val("--screenshot")?),
                "--frames" => o.frames = val("--frames")?.parse().map_err(|_| "frames inválidos")?,
                "--zoom" => o.zoom = Some(val("--zoom")?.parse().map_err(|_| "zoom inválido")?),
                "--at" => {
                    let v = val("--at")?;
                    let (x, y) = v.split_once(',').ok_or("usa --at X,Y")?;
                    o.at = Some((x.parse().map_err(|_| "X inválida")?, y.parse().map_err(|_| "Y inválida")?));
                }
                "--select-city" => o.select_city = true,
                "--kingdoms" => o.kingdoms = true,
                "--tool" => o.tool = Some(val("--tool")?),
                "--tab" => o.tab = Some(val("--tab")?.parse().map_err(|_| "pestaña inválida")?),
                "--ui-scale" => o.ui_scale = Some(val("--ui-scale")?.parse().map_err(|_| "escala inválida")?),
                "--speed" => o.speed = val("--speed")?.parse::<usize>().map_err(|_| "velocidad inválida")?.min(SPEEDS.len() - 1),
                "--era" => {
                    let v = val("--era")?;
                    o.era = Some(era_by_name(&v).ok_or_else(|| format!("era desconocida: {v}"))?);
                }
                "--disaster" => {
                    let v = val("--disaster")?;
                    o.disaster = Some(disaster_by_name(&v).ok_or_else(|| format!("desastre desconocido: {v}"))?);
                }
                "--laws" => o.laws_dialog = true,
                "--saves" => o.saves_dialog = true,
                "--lineages" => o.lineages_dialog = true,
                "--stats" => o.stats_dialog = true,
                "--sound" => o.sound_dialog = true,
                "--routes" => o.routes = true,
                "--select-caravan" => o.select_caravan = true,
                "--select-wonder" => o.select_wonder = true,
                "--select-ruin" => o.select_ruin = true,
                "--select-relic" => o.select_relic = true,
                "--audio" => o.audio = true,
                "--paused" => o.paused = true,
                "--continue" => o.resume = true,
                "--fps" => o.fps = Some(val("--fps")?.parse().map_err(|_| "fotogramas inválidos")?),
                "--click" => {
                    let v = val("--click")?;
                    let (x, y) = v.split_once(',').ok_or("--click necesita X,Y")?;
                    o.click = Some((x.parse().map_err(|_| "X inválida")?, y.parse().map_err(|_| "Y inválida")?));
                }
                "--hour" => o.hour = Some(val("--hour")?.parse::<f32>().map_err(|_| "hora inválida")?),
                "--season" => {
                    use orbis_sim::season::Season;
                    o.season = Some(match val("--season")?.as_str() {
                        "primavera" | "spring" => Season::Spring,
                        "verano" | "summer" => Season::Summer,
                        "otono" | "otoño" | "autumn" => Season::Autumn,
                        "invierno" | "winter" => Season::Winter,
                        s => return Err(format!("estación desconocida: {s}")),
                    });
                }
                "--volume" => o.volume = Some(val("--volume")?.parse::<f32>().map_err(|_| "volumen inválido")?.clamp(0.0, 100.0)),
                "--select-ruler" => o.select_ruler = true,
                "--select-mage" => o.select_mage = true,
                "--traits" => o.traits_dialog = true,
                "--lore" => o.lore_dialog = true,
                "--books" => o.letters_tab = Some(0),
                "--languages" => o.letters_tab = Some(1),
                "--wars" => o.wars_tab = Some(0),
                "--battles" => o.wars_tab = Some(1),
                "--honours" => o.wars_tab = Some(2),
                "--relics" => o.wars_tab = Some(3),
                "--layer" => {
                    let v = val("--layer")?;
                    let found = MapLayer::ALL.into_iter().find(|l| l.name().eq_ignore_ascii_case(&v));
                    o.layer = Some(found.ok_or_else(|| format!("capa desconocida: {v}"))?);
                }
                "--plots" => o.tales_tab = Some(0),
                "--bestiary" => o.tales_tab = Some(1),
                "--forges" => o.tales_tab = Some(2),
                "--blights" => o.tales_tab = Some(3),
                "--edit" => o.edit_dialog = true,
                "--possess" => o.possess = true,
                "--select-army" => o.select_army = true,
                "--select-boat" => o.select_boat = true,
                "--quicksave" => o.quicksave = true,
                "--load" => {
                    let n: usize = val("--load")?.parse().map_err(|_| "ranura inválida")?;
                    if !(1..=saves::SLOTS).contains(&n) {
                        return Err(format!("la ranura debe estar entre 1 y {}", saves::SLOTS));
                    }
                    o.load = Some(n - 1);
                }
                "--apply" => {
                    let v = val("--apply")?;
                    let mut parts = v.split(':');
                    let name = parts.next().unwrap_or_default().to_string();
                    let (x, y) = parts.next().and_then(|p| p.split_once(',')).ok_or("usa --apply poder:X,Y[:radio]")?;
                    let r = parts.next().map_or(Ok(3), |r| r.parse()).map_err(|_| "radio inválido")?;
                    let (x, y) = (x.parse().map_err(|_| "X inválida")?, y.parse().map_err(|_| "Y inválida")?);
                    if action_by_name(&name).is_none() {
                        return Err(format!("poder desconocido: {name}"));
                    }
                    o.apply.push((name, x, y, r));
                }
                "-h" | "--help" => return Err(String::new()),
                s => return Err(format!("opción desconocida: {s}")),
            }
        }
        Ok(o)
    }
}

fn era_by_name(n: &str) -> Option<Era> {
    Some(match n {
        "calma" => Era::Calm,
        "bonanza" => Era::Bounty,
        "sequia" => Era::Drought,
        "tormentas" => Era::Storms,
        "escarcha" => Era::Frost,
        "ignea" => Era::Fire,
        "discordia" => Era::Strife,
        _ => return None,
    })
}

fn disaster_by_name(n: &str) -> Option<Disaster> {
    Some(match n {
        "storm" => Disaster::Storm,
        "meteors" => Disaster::Meteors,
        "quake" => Disaster::Quake,
        "wildfire" => Disaster::Wildfire,
        "eruption" => Disaster::Eruption,
        "locusts" => Disaster::Locusts,
        "golem" => Disaster::Golem,
        "serpent" => Disaster::Serpent,
        "undead" => Disaster::Undead,
        "embers" => Disaster::Embers,
        "ogre" => Disaster::Ogre,
        "tornado" => Disaster::Tornado,
        _ => return None,
    })
}

/// Short label for an era (its name without the leading "Era").
pub fn era_label(e: Era) -> &'static str {
    let name = era::def(e).name;
    name.strip_prefix("Era de ").or_else(|| name.strip_prefix("Era ")).unwrap_or(name)
}

/// Command-line names for the god powers.
fn action_by_name(n: &str) -> Option<Action> {
    let p = match n {
        "war" => return Some(Action::War),
        "peace" => return Some(Action::Peace),
        "ally" => return Some(Action::Ally),
        "plot" => return Some(Action::Plot),
        "raise" => Power::Raise,
        "lower" => Power::Lower,
        "ocean" => Power::Paint(Terrain::Deep),
        "shallow" => Power::Paint(Terrain::Shallow),
        "sand" => Power::Paint(Terrain::Sand),
        "land" => Power::Paint(Terrain::Land),
        "hills" => Power::Paint(Terrain::Hills),
        "mountain" => Power::Paint(Terrain::Mountain),
        "peak" => Power::Paint(Terrain::Peak),
        "temperate" => Power::Biome(Biome::Temperate),
        "arid" => Power::Biome(Biome::Arid),
        "cold" => Power::Biome(Biome::Cold),
        "lush" => Power::Biome(Biome::Lush),
        "marsh" => Power::Biome(Biome::Marsh),
        "savanna" => Power::Biome(Biome::Savanna),
        "blossom" => Power::Biome(Biome::Blossom),
        "radiant" => Power::Biome(Biome::Radiant),
        "road" => Power::Road,
        "bridge" => Power::Bridge,
        "lava" => Power::Lava,
        "weather" => Power::Weather,
        "iron" => Power::Lode(Mineral::Iron),
        "gold" => Power::Lode(Mineral::Gold),
        "salt" => Power::Lode(Mineral::Salt),
        "gems" => Power::Lode(Mineral::Gems),
        "forest" => Power::Forest,
        "fertilize" => Power::Fertilize,
        "clear" => Power::Clear,
        "rain" => Power::Rain,
        "fire" => Power::Fire,
        "lightning" => Power::Lightning,
        "meteor" => Power::Meteor,
        "quake" => Power::Earthquake,
        "human" => Power::Spawn(species::HUMAN),
        "sylvan" => Power::Spawn(species::SYLVAN),
        "stoneborn" => Power::Spawn(species::STONEBORN),
        "saurian" => Power::Spawn(species::SAURIAN),
        "nival" => Power::Spawn(species::NIVAL),
        "tidefolk" => Power::Spawn(species::TIDEFOLK),
        "sheep" => Power::Spawn(species::SHEEP),
        "rabbit" => Power::Spawn(species::RABBIT),
        "wolf" => Power::Spawn(species::WOLF),
        "bear" => Power::Spawn(species::BEAR),
        "deer" => Power::Spawn(species::DEER),
        "goat" => Power::Spawn(species::GOAT),
        "camel" => Power::Spawn(species::CAMEL),
        "fox" => Power::Spawn(species::FOX),
        "eagle" => Power::Spawn(species::EAGLE),
        "skeleton" => Power::Spawn(species::SKELETON),
        "fish" => Power::Spawn(species::FISH),
        "whale" => Power::Spawn(species::WHALE),
        "shark" => Power::Spawn(species::SHARK),
        "crab" => Power::Spawn(species::CRAB),
        "guardian" => Power::Spawn(species::GUARDIAN),
        "emberbird" => Power::Spawn(species::EMBERBIRD),
        "ogre-spawn" => Power::Spawn(species::OGRE),
        "golem-spawn" => Power::Spawn(species::GOLEM),
        "serpent-spawn" => Power::Spawn(species::SERPENT),
        "howler" => Power::Spawn(species::HOWLER),
        "shaggy" => Power::Spawn(species::SHAGGY),
        "burrower" => Power::Spawn(species::BURROWER),
        "vixen" => Power::Spawn(species::VIXEN),
        "cinder" => Power::Spawn(species::CINDER),
        "worm" => Power::Spawn(species::WORM),
        "hive" => Power::Spawn(species::HIVE),
        "hornet" => Power::Spawn(species::HORNET),
        "thunderer" => Power::Spawn(species::THUNDERER),
        "bless" => Power::Bless,
        "curse" => Power::Curse,
        "mutate" => Power::Mutate,
        "plague" => Power::Plague,
        "heal" => Power::Heal,
        "storm" => Power::Unleash(Disaster::Storm),
        "tornado" => Power::Unleash(Disaster::Tornado),
        "locusts" => Power::Unleash(Disaster::Locusts),
        "volcano" => Power::Unleash(Disaster::Eruption),
        "meteors" => Power::Unleash(Disaster::Meteors),
        "powder" => Power::Powder,
        "cataclysm" => Power::Cataclysm,
        "clone" => Power::Clone,
        "joy" => Power::Joy,
        "love" => Power::Love,
        "spite" => Power::Spite,
        "babel" => Power::Babel,
        "muse" => Power::Muse,
        "gift" => Power::Gift,
        "silence" => Power::Silence,
        "promote" => Power::Promote,
        "rouse" => Power::Rouse,
        "delve" => Power::Delve,
        "bestow" => Power::Bestow,
        "awaken" => Power::Awaken,
        "moon" => Power::Moon,
        "ember" => Power::Ember,
        "legend" => Power::Legend,
        "possess" => Power::Possess,
        "wall" => Power::Wall,
        "palisade" => Power::Palisade,
        "ditch" => Power::Ditch,
        "sickle" => Power::Erase(Eraser::Sickle),
        "axe" => Power::Erase(Eraser::Axe),
        "pick" => Power::Erase(Eraser::Pick),
        "sponge" => Power::Erase(Eraser::Sponge),
        "spade" => Power::Erase(Eraser::Spade),
        "demolish" => Power::Erase(Eraser::Demolish),
        "border" => Power::Border,
        "cede" => Power::Cede,
        "freeze" => Power::Freeze,
        "thaw" => Power::Thaw,
        "stamp" => return Some(Action::Stamp),
        "edit" => return Some(Action::Edit),
        _ => return None,
    };
    Some(Action::Power(p))
}

#[derive(Clone, Copy, PartialEq)]
pub enum Selection {
    None,
    Unit(UnitId),
    City(u32),
    Boat(u32),
    Caravan(u32),
    Ruin(u32),
}

pub struct Toast {
    pub text: String,
    pub kind: LogKind,
    pub x: i32,
    pub y: i32,
    pub born: f64,
}

pub struct Game {
    pub world: World,
    pub params: GenParams,
    pub art: Art,
    pub terrain: TerrainView,
    pub scene: Scene,
    pub fx: Fx,
    pub cam: Camera,
    pub cats: Vec<Category>,
    pub cat: usize,
    /// Selected tool in the current category; None = inspect.
    pub tool: Option<(usize, usize)>,
    pub brush: i32,
    pub speed: usize,
    pub paused: bool,
    acc: f32,
    alpha: f32,
    pub time: f64,
    pub selection: Selection,
    pub follow: bool,
    pub show_territory: bool,
    pub show_kingdoms: bool,
    pub show_help: bool,
    pub show_new_world: bool,
    pub show_laws: bool,
    pub show_saves: bool,
    pub show_lineages: bool,
    /// Species shown in the lineages dialog.
    pub lineage_species: usize,
    pub show_stats: bool,
    /// Chart shown in the history dialog.
    pub stats_tab: usize,
    pub show_minimap: bool,
    pub show_achievements: bool,
    pub achievements: Achievements,
    pub audio: Audio,
    pub sky: Sky,
    /// When the player last touched anything, and where the mouse was.
    last_input: f64,
    last_mouse: (f32, f32),
    pub show_sound: bool,
    /// The trait editor, on the selected creature.
    pub show_traits: bool,
    /// The tree of knowledge, and the realm whose it is.
    pub show_lore: bool,
    pub lore_realm: Option<u32>,
    /// Books and languages: which of the two, the town whose shelves are
    /// shown (or every book there is), the page and the language read about.
    pub show_letters: bool,
    pub letters_tab: usize,
    pub letters_city: Option<u32>,
    pub letters_page: usize,
    pub show_wars: bool,
    /// What the map paints the land by, the menu to choose it and where
    /// its button is.
    pub map_layer: MapLayer,
    pub show_layers: bool,
    /// The menu that hangs from the top bar.
    pub show_menu: bool,
    /// The open tab of the sheet, and what it was opened for.
    pub inspect_tab: usize,
    pub inspect_for: Selection,
    pub layers_anchor: f32,
    /// Plots, beasts, forges and blights: the dialog and its tab.
    pub show_tales: bool,
    pub tales_tab: usize,
    /// The realm the plot tool touched, to choose what to hatch there.
    pub plot_realm: Option<u32>,
    /// The editor of peoples: on a town, or on the selected creature's lineage.
    pub show_edit: bool,
    pub edit_city: Option<u32>,
    /// A name being typed: what it names and the text so far.
    pub naming: Option<(Named, String)>,
    /// Walking orders follow the keys held.
    walking: bool,
    /// Wars, battles or honours, and the page shown.
    pub wars_tab: usize,
    pub wars_page: usize,
    pub letters_tongue: Option<u32>,
    /// Creatures in the hand: where each hangs from the mouse, and its health
    /// (nothing harms them up there).
    held: Vec<(UnitId, f32, f32, i32)>,
    /// Land copied with the stamp, waiting to be laid down.
    stamp: Option<Patch>,
    /// The town a stroke of the border brush began on.
    border_from: Option<u32>,
    /// Trade routes drawn over the map.
    pub show_routes: bool,
    /// Volume slider being dragged in the sound dialog.
    pub sound_drag: Option<usize>,
    /// Save slot summaries, refreshed when the saves dialog opens.
    pub slots: Vec<saves::Info>,
    pub autosaves: Vec<saves::Info>,
    autosave: Autosave,
    /// The world being prepared in the dialog.
    pub draft: Draft,
    pub toasts: Vec<Toast>,
    log_seen: u64,
    last_apply: f64,
    last_tile: Option<(i32, i32)>,
    drag: Option<(f32, f32)>,
    pub mouse_over_ui: bool,
    pub ui_scale: f32,
    pub sim_ms: f32,
    /// Steps run and seconds gone by in the current second, and the days
    /// per second really kept when that falls short of the chosen speed.
    pace: (u64, f32),
    pub lagging: Option<f32>,
    pub frames: u64,
    pub opts: Options,
}

pub fn random_seed() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(1) & 0xFFFF_FFFF
}

impl Game {
    pub fn new(opts: Options) -> Game {
        let params = GenParams { seed: opts.seed.unwrap_or_else(random_seed), ..opts.world.clone() };
        let mut world = World::new(&params);
        for _ in 0..opts.years as u64 * orbis_sim::TICKS_PER_YEAR {
            world.step();
            world.events.clear();
        }
        if let Some(s) = opts.season {
            // on to the middle of that season
            while orbis_sim::season::at(world.tick) != s || world.tick % orbis_sim::season::LENGTH < orbis_sim::season::LENGTH / 2 {
                world.step();
                world.events.clear();
            }
        }
        let art = Art::load();
        let terrain = TerrainView::new(&mut world);
        let autosave = Autosave::new(&world, false);
        let cats = tools::catalog(&art);
        let (cx, cy) = opts.at.unwrap_or((params.width as f32 / 2.0, params.height as f32 / 2.0));
        let mut game = Game {
            cam: Camera::new(cx, cy, opts.zoom.unwrap_or(4)),
            log_seen: world.log_seq,
            world,
            draft: Draft::new(&params, params.seed),
            params,
            art,
            terrain,
            scene: Scene::default(),
            fx: Fx::new(),
            cats,
            cat: 0,
            tool: None,
            brush: 3,
            speed: opts.speed,
            paused: opts.paused,
            acc: 0.0,
            alpha: 1.0,
            time: 0.0,
            selection: Selection::None,
            follow: false,
            show_territory: true,
            show_kingdoms: opts.kingdoms,
            show_help: false,
            show_new_world: opts.new_world_dialog,
            show_laws: opts.laws_dialog,
            show_saves: false,
            show_lineages: false,
            lineage_species: 0,
            show_stats: opts.stats_dialog,
            stats_tab: 0,
            show_minimap: true,
            show_achievements: false,
            // test screenshots never touch the player's achievements
            achievements: Achievements::load(opts.screenshot.is_none()),
            audio: Audio::new(opts.screenshot.is_none() || opts.audio, opts.screenshot.is_none(), opts.volume),
            sky: Sky::new(opts.hour.unwrap_or(9.0), random_seed() as u32),
            last_input: 0.0,
            last_mouse: (0.0, 0.0),
            show_sound: opts.sound_dialog,
            show_traits: false,
            show_lore: false,
            lore_realm: None,
            show_letters: false,
            letters_tab: opts.letters_tab.unwrap_or(0),
            letters_city: None,
            letters_page: 0,
            show_wars: false,
            wars_tab: opts.wars_tab.unwrap_or(0),
            wars_page: 0,
            map_layer: opts.layer.unwrap_or_default(),
            show_layers: false,
            show_menu: false,
            inspect_tab: 0,
            inspect_for: Selection::None,
            layers_anchor: 0.0,
            show_tales: opts.tales_tab.is_some(),
            tales_tab: opts.tales_tab.unwrap_or(0),
            plot_realm: None,
            show_edit: false,
            edit_city: None,
            naming: None,
            walking: false,
            letters_tongue: None,
            held: Vec::new(),
            stamp: None,
            border_from: None,
            show_routes: opts.routes,
            sound_drag: None,
            slots: Vec::new(),
            autosaves: Vec::new(),
            autosave,
            toasts: Vec::new(),
            last_apply: 0.0,
            last_tile: None,
            drag: None,
            mouse_over_ui: false,
            ui_scale: 2.0,
            sim_ms: 0.0,
            pace: (0, 0.0),
            lagging: None,
            frames: 0,
            opts,
        };
        if let Some(slot) = game.opts.load {
            game.load_slot(Slot::Own(slot));
        } else if game.opts.resume {
            game.resume();
        } else if game.interactive() {
            game.recall_last_world();
        }
        // a loaded world brings its own view, unless told otherwise
        if let Some((x, y)) = game.opts.at {
            game.cam.center_on(x, y);
        }
        if let Some(z) = game.opts.zoom {
            game.cam = Camera::new(game.cam.x, game.cam.y, z);
        }
        if game.opts.select_city {
            if let Some(c) = game.world.living_cities().max_by_key(|c| c.pop) {
                game.selection = Selection::City(c.id);
                if game.opts.at.is_none() {
                    game.cam.center_on(c.cx as f32 + 0.5, c.cy as f32 + 0.5);
                }
            }
        }
        if game.opts.select_ruler || game.opts.select_mage {
            let someone = if game.opts.select_mage {
                game.world.magic.mages.iter().filter(|m| game.world.units.get(m.who).is_some_and(|u| !u.aboard())).max_by_key(|m| m.skill).map(|m| m.who)
            } else {
                game.world.living_kingdoms().max_by_key(|k| k.pop).and_then(|k| k.king)
            };
            if let Some((id, x, y)) = someone.and_then(|id| game.world.units.get(id)).map(|u| (u.id, u.x, u.y)) {
                game.selection = Selection::Unit(id);
                if game.opts.at.is_none() {
                    game.cam.center_on(x, y);
                }
            }
        }
        if game.opts.select_army {
            // the largest army, before a wall if there is one
            let w = &game.world;
            let pick = w.warfare.armies.iter().filter(|a| a.general.is_some()).max_by_key(|a| (a.engine.is_some(), a.men));
            if let Some(u) = pick.and_then(|a| a.general).and_then(|g| w.units.get(g)) {
                game.selection = Selection::Unit(u.id);
                if game.opts.at.is_none() {
                    game.cam.center_on(u.x, u.y);
                }
            }
        }
        if game.opts.select_boat {
            let boats = || game.world.boats.iter().flatten();
            let pick = boats().find(|b| b.kind == orbis_sim::sea::BoatKind::Transport).or_else(|| boats().find(|b| b.moving)).or_else(|| boats().next());
            if let Some((id, x, y)) = pick.map(|b| (b.id, b.x, b.y)) {
                game.selection = Selection::Boat(id);
                if game.opts.at.is_none() {
                    game.cam.center_on(x, y);
                }
            }
        }
        if game.opts.select_wonder {
            // the town of a standing wonder (or one being built)
            let w = &game.world;
            let sites = || w.wonders.iter().filter_map(|s| s.building).filter_map(|b| w.building(b));
            let pick = sites().find(|b| b.done()).or_else(|| sites().next()).map(|b| (b.city, b.center()));
            if let Some((city, (x, y))) = pick {
                game.selection = Selection::City(city);
                if game.opts.at.is_none() {
                    game.cam.center_on(x as f32 + 0.5, y as f32 + 0.5);
                }
            }
        }
        if game.opts.select_ruin {
            // ruins being dug if there are any, else the richest
            let w = &game.world;
            let worth = |r: &&orbis_sim::ruins::Ruin| (w.ruins.digging(r.id).is_some(), r.gold + 25 * r.books.len() as i32);
            if let Some((id, x, y)) = w.ruins.iter().max_by_key(worth).map(|r| (r.id, r.x, r.y)) {
                game.selection = Selection::Ruin(id);
                if game.opts.at.is_none() {
                    game.cam.center_on(x as f32 + 0.5, y as f32 + 0.5);
                }
            }
        }
        if game.opts.select_relic {
            // whoever carries the weapon with the longest story
            use orbis_sim::relics::{Kind, Place};
            let w = &game.world;
            let held = w.relics.list.iter().filter_map(|r| match r.place {
                Place::Held(u) => w.units.get(u).map(|u| (r.kind == Kind::Blade, r.story.len(), u.id, u.x, u.y)),
                _ => None,
            });
            if let Some((_, _, id, x, y)) = held.max_by_key(|h| (h.0, h.1)) {
                game.selection = Selection::Unit(id);
                if game.opts.at.is_none() {
                    game.cam.center_on(x, y);
                }
            }
        }
        if game.opts.select_caravan {
            let all = || game.world.caravans.iter().flatten();
            // a caravan on the road if there is one, else a ship
            let pick = all().find(|c| !c.sea && c.moving).or_else(|| all().find(|c| c.moving)).or_else(|| all().next());
            if let Some((id, x, y)) = pick.map(|c| (c.id, c.x, c.y)) {
                game.selection = Selection::Caravan(id);
                if game.opts.at.is_none() {
                    game.cam.center_on(x, y);
                }
            }
        }
        if let Some(name) = game.opts.tool.clone() {
            game.select_tool_by_name(&name);
        }
        if game.opts.saves_dialog {
            game.open_saves();
        }
        game.show_traits = game.opts.traits_dialog;
        if game.opts.lore_dialog {
            game.toggle_lore();
        }
        if game.opts.letters_tab.is_some() {
            game.toggle_letters();
        }
        if game.opts.wars_tab.is_some() {
            game.toggle_wars();
        }
        if game.opts.lineages_dialog {
            game.toggle_lineages();
        }
        if game.opts.edit_dialog
            && let Some(c) = game.world.living_cities().max_by_key(|c| c.pop).map(|c| c.id)
        {
            game.open_editor(Some(c));
        }
        if game.opts.possess {
            // the beast with the most kills, else any beast of prey
            let w = &game.world;
            let pick = w
                .units
                .iter()
                .filter(|u| !u.aboard() && matches!(species::def(u.species).kind, species::Kind::Predator | species::Kind::Monster))
                .max_by_key(|u| (u.kills, u.max_hp))
                .map(|u| u.id);
            if let Some(id) = pick {
                game.take_hold(id);
            }
        }
        game
    }

    /// Opens the editor of peoples on a town, or on the selected creature's
    /// lineage when there is no town.
    pub fn open_editor(&mut self, city: Option<u32>) {
        self.close_dialogs();
        self.edit_city = city;
        if let Some(c) = city {
            self.selection = Selection::City(c);
        }
        self.show_edit = true;
    }

    /// Opens the chronicles of plots, beasts, forges and blights, or closes them.
    pub fn toggle_tales(&mut self, tab: usize) {
        let was = self.show_tales && self.tales_tab == tab;
        self.close_dialogs();
        self.show_tales = !was;
        self.tales_tab = tab;
    }

    /// A god takes hold of a creature: the camera follows it and the keys
    /// and clicks drive it.
    pub fn take_hold(&mut self, id: UnitId) {
        if possess::seize(&mut self.world, id) {
            self.tool = None;
            self.selection = Selection::Unit(id);
            self.follow = true;
            if let Some(u) = self.world.units.get(id) {
                self.cam.center_on(u.x, u.y);
            }
            self.toast("Ahora la llevas tú".into());
        }
    }

    /// Opens the lineages dialog on the species with the most living
    /// branches, or closes it.
    pub fn toggle_lineages(&mut self) {
        self.show_lineages = !self.show_lineages;
        if self.show_lineages {
            let w = &self.world;
            let branches = |sp: usize| w.lineages.iter().filter(|l| l.species as usize == sp && l.extinct.is_none() && l.alive > 0).count();
            let listed = species::all_peoples().chain(species::ANIMALS).map(|sp| sp as usize);
            self.lineage_species = listed.max_by_key(|&sp| (branches(sp), w.census.species[sp])).unwrap_or(0);
        }
    }

    /// Closes every dialog (not the realm list or the borders).
    pub fn close_dialogs(&mut self) {
        if self.show_sound {
            self.audio.save();
        }
        self.show_help = false;
        self.show_new_world = false;
        self.draft.typing = false;
        self.show_saves = false;
        self.show_laws = false;
        self.show_lineages = false;
        self.show_stats = false;
        self.show_achievements = false;
        self.show_sound = false;
        self.show_traits = false;
        self.show_lore = false;
        self.show_letters = false;
        self.show_wars = false;
        self.show_layers = false;
        self.show_menu = false;
        self.show_tales = false;
        self.show_edit = false;
        self.naming = None;
    }

    /// Opens the wars of the world and its battles, or closes them.
    pub fn toggle_wars(&mut self) {
        let was = self.show_wars;
        self.close_dialogs();
        self.show_wars = !was;
        self.wars_page = 0;
    }

    /// Opens the world's books and languages, starting with those of the
    /// town selected, or closes them.
    pub fn toggle_letters(&mut self) {
        let was = self.show_letters;
        self.close_dialogs();
        self.show_letters = !was;
        self.letters_page = 0;
        let w = &self.world;
        let city = match self.selection {
            Selection::City(c) => Some(c),
            Selection::Unit(u) => w.units.get(u).and_then(|u| u.city),
            _ => None,
        };
        self.letters_city = city.filter(|&c| !orbis_sim::books::shelf(w, c).is_empty());
        self.letters_tongue = city.and_then(|c| orbis_sim::tongue::of_city(w, c)).map(|t| t.id);
    }

    /// Opens the tree of knowledge on the realm selected (or the greatest),
    /// or closes it.
    pub fn toggle_lore(&mut self) {
        let was = self.show_lore;
        self.close_dialogs();
        self.show_lore = !was;
        let w = &self.world;
        let chosen = match self.selection {
            Selection::City(c) => w.city(c).map(|c| c.kingdom),
            Selection::Unit(u) => w.units.get(u).and_then(|u| u.kingdom),
            _ => None,
        };
        self.lore_realm = chosen.or_else(|| w.living_kingdoms().max_by_key(|k| k.pop).map(|k| k.id));
    }

    pub fn open_saves(&mut self) {
        self.slots = (0..saves::SLOTS).map(|n| saves::read_meta(Slot::Own(n))).collect();
        self.autosaves = saves::read_autosaves();
        self.show_saves = true;
    }

    fn describe(&self) -> SaveMeta {
        let view = (self.cam.x, self.cam.y, self.cam.level as u8);
        SaveMeta::describe(&self.world, &self.params, view, saves::now())
    }

    /// The player changed the world by other means than a power.
    pub fn touch_world(&mut self) {
        self.autosave.touched();
    }

    /// Keeps the world in its automatic slot if it has anything new.
    /// `wait` until it is on disk, when the game closes.
    fn keep_world(&mut self, wait: bool) {
        if !self.interactive() || self.audio.settings.autosave == 0 || !self.autosave.pending(&self.world) {
            return;
        }
        let meta = self.describe();
        if let Err(e) = self.autosave.save(&self.world, &meta, wait) {
            eprintln!("No se pudo autoguardar: {e}");
            self.toast(format!("No se pudo autoguardar: {e}"));
        }
    }

    /// Automatic saves due, and word of those that failed.
    fn autosave_clock(&mut self, dt: f32) {
        if let Some(Err(e)) = self.autosave.outcome() {
            self.toast(format!("No se pudo autoguardar: {e}"));
        }
        if self.interactive() && self.autosave.due(dt, self.audio.settings.autosave, &self.world) {
            self.keep_world(false);
        }
    }

    /// The automatic save written last, if any.
    fn last_autosave() -> Option<(Slot, SaveMeta)> {
        let held = saves::read_autosaves().into_iter().enumerate();
        held.filter_map(|(k, i)| Some((Slot::Auto(k), i?.ok()?))).max_by_key(|(_, m)| m.saved_at)
    }

    /// Goes back to the world last played.
    fn resume(&mut self) {
        match Self::last_autosave() {
            Some((slot, _)) => self.load_slot(slot),
            None => self.toast("No hay ningún mundo autoguardado con el que continuar".into()),
        }
    }

    /// Reminds the player of the world they left behind.
    fn recall_last_world(&mut self) {
        if let Some((_, m)) = Self::last_autosave() {
            self.toast(format!("Tu último mundo (año {}) te espera en Partidas", m.year));
        }
    }

    pub fn save_slot(&mut self, slot: usize) {
        let meta = self.describe();
        match orbis_sim::save::encode(&self.world, &meta).and_then(|b| saves::write(Slot::Own(slot), &b)) {
            Ok(_) => {
                self.audio.play(Sfx::Chime);
                self.toast(format!("Mundo guardado en la ranura {}", slot + 1));
            }
            Err(e) => self.toast(format!("No se pudo guardar: {e}")),
        }
        if self.show_saves {
            self.open_saves();
        }
    }

    pub fn load_slot(&mut self, slot: Slot) {
        match saves::load(slot) {
            Ok((meta, world)) => {
                // going back on the same world leaves its automatic save be
                if meta.params.seed != self.params.seed {
                    self.keep_world(true);
                }
                self.autosave = Autosave::new(&world, true);
                self.world = world;
                self.params = meta.params;
                self.terrain = TerrainView::new(&mut self.world);
                self.cam = Camera::new(meta.view.0, meta.view.1, meta.view.2 as usize);
                self.fx.clear();
                self.selection = Selection::None;
                self.follow = false;
                self.toasts.clear();
                self.log_seen = self.world.log_seq;
                self.show_saves = false;
                self.audio.play(Sfx::Chime);
                self.toast(format!("Cargado desde {}: año {}", slot.called(), self.world.year()));
            }
            Err(e) => self.toast(format!("No se pudo cargar {}: {e}", slot.called())),
        }
    }

    pub fn regenerate(&mut self) {
        self.keep_world(true);
        self.params = self.draft.params.clone();
        let (w, h) = (self.params.width, self.params.height);
        self.world = World::new(&self.params);
        self.autosave = Autosave::new(&self.world, false);
        self.terrain = TerrainView::new(&mut self.world);
        self.cam = Camera::new(w as f32 / 2.0, h as f32 / 2.0, self.cam.level.min(4));
        self.fx.clear();
        self.selection = Selection::None;
        self.follow = false;
        self.toasts.clear();
        self.log_seen = self.world.log_seq;
        self.audio.play(Sfx::Chime);
    }

    fn select_tool_by_name(&mut self, name: &str) {
        for (ci, c) in self.cats.iter().enumerate() {
            if let Some(ti) = c.tools.iter().position(|t| t.name.eq_ignore_ascii_case(name)) {
                self.cat = ci;
                self.tool = Some((ci, ti));
            }
        }
    }

    /// Notes input, to know when the player is just watching a paused world.
    fn watch_input(&mut self) {
        let m = mouse_position();
        let busy = m != self.last_mouse
            || mouse_wheel().1 != 0.0
            || is_mouse_button_down(MouseButton::Left)
            || is_mouse_button_down(MouseButton::Right)
            || is_mouse_button_down(MouseButton::Middle)
            || !get_keys_down().is_empty();
        self.last_mouse = m;
        if busy {
            self.last_input = self.time;
        }
    }

    /// Shortest time a frame should take: the player's cap, or far fewer
    /// frames while the world is paused and nobody is touching anything.
    /// None draws as fast as the screen allows (and in test screenshots).
    pub fn frame_budget(&self) -> Option<std::time::Duration> {
        if !self.interactive() {
            return None;
        }
        let idle = self.paused && self.time - self.last_input > 1.0 && self.toasts.is_empty();
        let fps = if idle { IDLE_FPS } else { self.opts.fps.unwrap_or(self.audio.settings.fps) };
        (fps > 0).then(|| std::time::Duration::from_secs_f64(1.0 / fps as f64))
    }

    /// Screenshot runs ignore the keyboard and mouse entirely.
    pub fn interactive(&self) -> bool {
        self.opts.screenshot.is_none()
    }

    pub fn current_tool(&self) -> Option<&Tool> {
        self.tool.map(|(c, t)| &self.cats[c].tools[t])
    }

    /// One frame. Returns false when the game should exit.
    pub fn frame(&mut self) -> bool {
        if is_quit_requested() {
            self.keep_world(true);
            return false;
        }
        let dt = get_frame_time().min(0.1);
        self.time += dt as f64;
        self.autosave_clock(get_frame_time());
        self.ui_scale = self.opts.ui_scale.unwrap_or_else(|| (screen_height() / 380.0).floor().clamp(1.0, 4.0));
        if self.frames == 2 {
            if let Some(e) = self.opts.era.take() {
                era::start(&mut self.world, e);
            }
            if let Some(d) = self.opts.disaster.take() {
                if disasters::start(&mut self.world, d) {
                    if let Some(e) = self.world.chronicle.back() {
                        self.cam.center_on(e.x as f32 + 0.5, e.y as f32 + 0.5);
                    }
                } else {
                    self.toast("No hay lugar para ese desastre en este mundo".into());
                }
            }
            if std::mem::take(&mut self.opts.quicksave) {
                self.save_slot(0);
            }
            for (name, x, y, r) in std::mem::take(&mut self.opts.apply) {
                if let Some(a) = action_by_name(&name) {
                    self.run_action(a, x, y, r);
                }
            }
        }

        if self.interactive() {
            self.watch_input();
            self.keyboard(dt);
        }
        self.cam.update(dt);
        self.follow_selection();
        self.cam.clamp(self.world.grid.w, self.world.grid.h);
        self.simulate(dt);
        for e in self.world.events.drain(..) {
            self.audio.event(&e, &self.cam);
            self.fx.event(&e);
        }
        self.collect_toasts();
        let look = self.sky.update(dt, &self.world, &self.cam, self.speed, self.paused);
        self.terrain.set_look(look, &mut self.world);
        let mouse_down = self.interactive() && is_mouse_button_down(MouseButton::Left);
        self.audio.update(dt, &self.world, &self.cam, mouse_down, self.sky.darkness());
        self.fx.update(dt, &self.world, &mut self.cam);

        clear_background(col(0x10243e));
        if !self.interactive() {
            // test screenshots show the land exactly as it is
            self.terrain.rush();
        }
        self.terrain.update(&mut self.world, 12, Some(&self.cam), self.map_layer);
        self.terrain.draw(&self.cam, self.world.grid.w, self.world.grid.h, self.show_territory);
        let (selected_unit, selected_city, selected_boat) = match self.selection {
            Selection::Unit(id) => (Some(id), None, None),
            Selection::City(c) => (None, Some(c), None),
            Selection::Boat(b) => (None, None, Some(b)),
            Selection::Caravan(_) | Selection::Ruin(_) | Selection::None => (None, None, None),
        };
        let selected_ruin = match self.selection {
            Selection::Ruin(r) => Some(r),
            _ => None,
        };
        let selected_caravan = match self.selection {
            Selection::Caravan(c) => Some(c),
            _ => None,
        };
        let ctx = SceneCtx {
            world: &self.world,
            art: &self.art,
            cam: &self.cam,
            alpha: self.alpha,
            time: self.time,
            selected_unit,
            selected_city,
            selected_boat,
            selected_caravan,
            selected_ruin,
            look: self.sky.look,
        };
        self.scene.draw(&ctx);
        self.fx.draw(&self.cam, &self.art);
        let tint = era::def(self.world.era.era).tint;
        if tint[3] > 0 {
            draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::from_rgba(tint[0], tint[1], tint[2], tint[3]));
        }
        self.sky.draw_night(&self.world, &self.cam, self.time);
        self.sky.draw_weather(&self.cam);
        // lightning lights up the night too
        self.fx.draw_flash();
        self.draw_routes();
        self.draw_brush();
        self.draw_ui();
        if self.interactive() {
            self.mouse_world();
        }

        self.frames += 1;
        if let Some(path) = self.opts.screenshot.clone() {
            if self.frames >= self.opts.frames {
                get_screen_data().export_png(&path);
                println!("captura guardada en {path} ({:.0} fps de media)", self.frames as f64 / self.time.max(1e-3));
                if let Some(report) = self.audio.report() {
                    println!("{report}");
                }
                return false;
            }
        }
        true
    }

    fn simulate(&mut self, dt: f32) {
        if self.paused {
            self.alpha = 1.0;
            (self.pace, self.lagging) = ((0, 0.0), None);
            return;
        }
        // steps per second: not tied to the frame rate, so the top speeds
        // run many steps in each frame
        let per_second = SPEEDS[self.speed].1 * orbis_sim::TICKS_PER_DAY as f32;
        self.acc += dt * per_second;
        let most = ((per_second * 0.1).ceil() as u32).max(64);
        let budget = sim_budget(self.speed);
        let t0 = Instant::now();
        let mut steps = 0;
        while self.acc >= 1.0 && steps < most {
            // the world gets a slice of each frame; at top speeds on a busy
            // world it simply runs a little slower than asked
            if steps > 0 && t0.elapsed() >= budget {
                break;
            }
            self.world.step();
            self.acc -= 1.0;
            steps += 1;
        }
        if self.acc >= 1.0 {
            self.acc = self.acc.min(1.0);
        }
        if steps > 0 {
            self.sim_ms = self.sim_ms * 0.9 + t0.elapsed().as_secs_f32() * 1000.0 * 0.1;
        }
        // the pace actually kept, over the last second
        self.pace.0 += steps as u64;
        self.pace.1 += dt;
        if self.pace.1 >= 1.0 {
            let days = self.pace.0 as f32 / orbis_sim::TICKS_PER_DAY as f32 / self.pace.1;
            self.lagging = (days < SPEEDS[self.speed].1 * 0.85).then_some(days);
            self.pace = (0, 0.0);
        }
        self.alpha = self.acc.clamp(0.0, 1.0);
    }

    fn collect_toasts(&mut self) {
        for e in self.world.chronicle.iter().filter(|e| e.seq > self.log_seen) {
            self.toasts.push(Toast { text: e.text.clone(), kind: e.kind, x: e.x, y: e.y, born: self.time });
            self.achievements.on_log(&e.text);
            self.audio.chronicle(e.kind, &e.text, e.x, e.y, &self.cam);
        }
        self.log_seen = self.world.log_seq;
        if self.frames % 30 == 0 {
            self.achievements.on_world(&self.world);
        }
        for i in std::mem::take(&mut self.achievements.fresh) {
            let name = achievements::ALL[i].name;
            self.toasts.push(Toast { text: format!("¡Logro: {name}!"), kind: LogKind::Faith, x: 0, y: 0, born: self.time });
            self.audio.play(Sfx::Fanfare);
        }
        let now = self.time;
        self.toasts.retain(|t| now - t.born < 12.0);
        let excess = self.toasts.len().saturating_sub(7);
        self.toasts.drain(..excess);
    }

    pub fn toast(&mut self, text: String) {
        self.toasts.push(Toast { text, kind: LogKind::Info, x: 0, y: 0, born: self.time });
    }

    fn follow_selection(&mut self) {
        if !self.follow {
            return;
        }
        match self.selection {
            Selection::Unit(id) => match self.world.units.get(id) {
                Some(u) => {
                    let (x, y) = (u.px + (u.x - u.px) * self.alpha, u.py + (u.y - u.py) * self.alpha);
                    self.cam.center_on(x, y);
                }
                None => self.follow = false,
            },
            Selection::Boat(id) => match self.world.boats.get(id as usize).and_then(|b| b.as_ref()) {
                Some(b) => {
                    let (x, y) = (b.px + (b.x - b.px) * self.alpha, b.py + (b.y - b.py) * self.alpha);
                    self.cam.center_on(x, y);
                }
                None => self.follow = false,
            },
            Selection::Caravan(id) => match self.world.caravans.get(id as usize).and_then(|c| c.as_ref()) {
                Some(c) => {
                    let (x, y) = (c.px + (c.x - c.px) * self.alpha, c.py + (c.y - c.py) * self.alpha);
                    self.cam.center_on(x, y);
                }
                None => self.follow = false,
            },
            _ => self.follow = false,
        }
    }

    fn keyboard(&mut self, dt: f32) {
        // the letters of a seed are no shortcuts
        if self.draft.typing {
            return;
        }
        if self.naming.is_some() {
            self.type_name();
            return;
        }
        let possessing = possess::held(&self.world).is_some();
        if possessing {
            self.drive();
        }
        if is_key_pressed(KeyCode::Space) {
            self.paused = !self.paused;
        }
        let digits = [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Key4, KeyCode::Key5, KeyCode::Key6, KeyCode::Key7];
        for (i, k) in digits.iter().enumerate() {
            if is_key_pressed(*k) {
                self.speed = i;
                self.paused = false;
            }
        }
        let pan = if possessing { 0.0 } else { 700.0 * dt };
        let (mut dx, mut dy) = (0.0, 0.0);
        if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) {
            dx += pan;
        }
        if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
            dx -= pan;
        }
        if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) {
            dy += pan;
        }
        if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
            dy -= pan;
        }
        if dx != 0.0 || dy != 0.0 {
            self.cam.pan_pixels(dx, dy);
            self.follow = false;
        }
        let (cx, cy) = (screen_width() / 2.0, screen_height() / 2.0);
        if is_key_pressed(KeyCode::E) || is_key_pressed(KeyCode::Equal) || is_key_pressed(KeyCode::KpAdd) {
            self.cam.zoom_at(1, cx, cy);
        }
        if is_key_pressed(KeyCode::Q) || is_key_pressed(KeyCode::Minus) || is_key_pressed(KeyCode::KpSubtract) {
            self.cam.zoom_at(-1, cx, cy);
        }
        if is_key_pressed(KeyCode::LeftBracket) {
            self.brush = (self.brush - 1).max(1);
        }
        if is_key_pressed(KeyCode::RightBracket) {
            self.brush = (self.brush + 1).min(12);
        }
        if is_key_pressed(KeyCode::K) {
            if is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift) {
                // on to the next layer of the map
                let i = MapLayer::ALL.iter().position(|&l| l == self.map_layer).unwrap_or(0);
                self.map_layer = MapLayer::ALL[(i + 1) % MapLayer::ALL.len()];
                self.show_territory = true;
                self.toast(format!("Mapa: {}", self.map_layer.name()));
            } else {
                self.show_territory = !self.show_territory;
            }
        }
        if is_key_pressed(KeyCode::R) {
            self.show_kingdoms = !self.show_kingdoms;
        }
        if is_key_pressed(KeyCode::H) || is_key_pressed(KeyCode::F1) {
            let was = self.show_help;
            self.close_dialogs();
            self.show_help = !was;
        }
        if is_key_pressed(KeyCode::L) {
            let was = self.show_laws;
            self.close_dialogs();
            self.show_laws = !was;
        }
        if is_key_pressed(KeyCode::P) {
            let was = self.show_saves;
            self.close_dialogs();
            if !was {
                self.open_saves();
            }
        }
        if is_key_pressed(KeyCode::G) {
            let was = self.show_lineages;
            self.close_dialogs();
            if !was {
                self.toggle_lineages();
            }
        }
        if is_key_pressed(KeyCode::T) {
            let was = self.show_stats;
            self.close_dialogs();
            self.show_stats = !was;
        }
        if is_key_pressed(KeyCode::M) {
            self.show_minimap = !self.show_minimap;
        }
        if is_key_pressed(KeyCode::O) {
            let was = self.show_achievements;
            self.close_dialogs();
            self.show_achievements = !was;
        }
        if is_key_pressed(KeyCode::B) {
            self.toggle_lore();
        }
        if is_key_pressed(KeyCode::I) {
            self.toggle_letters();
        }
        if is_key_pressed(KeyCode::J) {
            self.toggle_wars();
        }
        if is_key_pressed(KeyCode::U) {
            self.plot_realm = None;
            self.toggle_tales(self.tales_tab);
        }
        if is_key_pressed(KeyCode::C) {
            self.show_routes = !self.show_routes;
        }
        if is_key_pressed(KeyCode::V) {
            self.audio.toggle_mute();
            self.toast(if self.audio.settings.muted { "Sonido silenciado (V para activarlo)" } else { "Sonido activado" }.into());
        }
        if is_key_pressed(KeyCode::F5) {
            self.save_slot(0);
        }
        if is_key_pressed(KeyCode::F9) {
            if saves::read_meta(Slot::Own(0)).is_some() {
                self.load_slot(Slot::Own(0));
            } else {
                self.toast("La ranura 1 está vacía: guarda primero con F5".into());
            }
        }
        if is_key_pressed(KeyCode::N) {
            if self.show_new_world {
                self.close_dialogs();
            } else {
                self.open_new_world();
            }
        }
        if is_key_pressed(KeyCode::F) {
            self.follow = matches!(self.selection, Selection::Unit(_) | Selection::Boat(_) | Selection::Caravan(_)) && !self.follow;
        }
        if is_key_pressed(KeyCode::Tab) {
            self.cat = (self.cat + 1) % self.cats.len();
        }
        if is_key_pressed(KeyCode::Escape) && possessing {
            possess::release(&mut self.world);
            self.follow = false;
            self.toast("La criatura vuelve a su vida".into());
        } else if is_key_pressed(KeyCode::Escape) {
            if self.show_help
                || self.show_new_world
                || self.show_laws
                || self.show_saves
                || self.show_lineages
                || self.show_stats
                || self.show_achievements
                || self.show_sound
                || self.show_traits
                || self.show_lore
                || self.show_letters
                || self.show_wars
                || self.show_layers
                || self.show_menu
                || self.show_tales
                || self.show_edit
            {
                self.close_dialogs();
            } else if self.tool.is_some() {
                self.tool = None;
            } else {
                self.selection = Selection::None;
                self.follow = false;
            }
        }
        if is_key_pressed(KeyCode::F12) {
            let path = format!("orbis-{}.png", random_seed());
            get_screen_data().export_png(&path);
            self.toast(format!("Captura guardada: {path}"));
        }
    }

    /// The keys drive the creature in the god's hand.
    fn drive(&mut self) {
        let held = |k: [KeyCode; 2]| k.iter().any(|&k| is_key_down(k));
        let dx = held([KeyCode::D, KeyCode::Right]) as i8 - held([KeyCode::A, KeyCode::Left]) as i8;
        let dy = held([KeyCode::S, KeyCode::Down]) as i8 - held([KeyCode::W, KeyCode::Up]) as i8;
        if dx != 0 || dy != 0 {
            possess::command(&mut self.world, Order::Walk(dx, dy));
            self.walking = true;
            self.follow = true;
        } else if self.walking {
            possess::command(&mut self.world, Order::Stay);
            self.walking = false;
        }
        if is_key_pressed(KeyCode::X) {
            match possess::nearest_foe(&self.world, 12.0) {
                Some(t) => possess::command(&mut self.world, Order::Attack(t)),
                None => self.toast("No hay nadie a quien atacar cerca".into()),
            }
        }
    }

    /// Letters typed into a name; Enter gives it, Escape leaves it as it was.
    fn type_name(&mut self) {
        let Some((what, text)) = self.naming.as_mut() else { return };
        while let Some(c) = get_char_pressed() {
            if !c.is_control() && text.chars().count() < 40 {
                text.push(c);
            }
        }
        if is_key_pressed(KeyCode::Backspace) {
            text.pop();
        }
        if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) {
            let (what, text) = (*what, text.clone());
            self.naming = None;
            if orbis_sim::edit::rename(&mut self.world, what, &text) {
                self.touch_world();
            }
        } else if is_key_pressed(KeyCode::Escape) {
            self.naming = None;
        }
    }

    /// Starts typing a new name for something, beginning from its own.
    pub fn start_naming(&mut self, what: Named, current: &str) {
        // whatever was pressed before does not go into the name
        while get_char_pressed().is_some() {}
        self.naming = Some((what, current.to_string()));
    }

    fn mouse_world(&mut self) {
        let (mx, my) = mouse_position();
        let dragging = is_mouse_button_down(MouseButton::Right) || is_mouse_button_down(MouseButton::Middle);
        if dragging {
            if let Some((px, py)) = self.drag {
                if (mx, my) != (px, py) {
                    self.cam.pan_pixels(mx - px, my - py);
                    self.follow = false;
                }
            }
            self.drag = Some((mx, my));
        } else {
            self.drag = None;
        }
        if self.mouse_over_ui {
            self.last_tile = None;
            self.held.clear();
            return;
        }
        let wheel = mouse_wheel().1;
        if wheel != 0.0 {
            self.cam.zoom_at(if wheel > 0.0 { 1 } else { -1 }, mx, my);
        }
        let (wx, wy) = self.cam.screen_to_world(mx, my);
        let tile = (wx.floor() as i32, wy.floor() as i32);
        if self.current_tool().is_some_and(|t| t.action == Action::Hand) {
            self.hand(wx, wy);
        }
        if is_mouse_button_pressed(MouseButton::Left) {
            self.click(wx, wy, tile);
            self.last_apply = self.time;
            self.last_tile = Some(tile);
        } else if is_mouse_button_down(MouseButton::Left) {
            let repeat = self.current_tool().map_or(0.0, |t| t.repeat());
            if repeat > 0.0 && self.time - self.last_apply >= repeat as f64 {
                let brush = self.current_tool().is_some_and(|t| t.is_brush());
                let from = self.last_tile.unwrap_or(tile);
                if brush {
                    // fill the gap between mouse samples so strokes are continuous
                    let steps = (from.0 - tile.0).abs().max((from.1 - tile.1).abs()).max(1);
                    let stride = (self.reach() / 2).max(1);
                    let mut k = stride.min(steps);
                    while k <= steps {
                        let t = k as f32 / steps as f32;
                        let p = (
                            (from.0 as f32 + (tile.0 - from.0) as f32 * t).round() as i32,
                            (from.1 as f32 + (tile.1 - from.1) as f32 * t).round() as i32,
                        );
                        self.apply(p);
                        k += stride;
                    }
                    if steps % stride != 0 || from == tile {
                        self.apply(tile);
                    }
                } else {
                    self.apply(tile);
                }
                self.last_apply = self.time;
                self.last_tile = Some(tile);
            }
        } else {
            self.last_tile = None;
            self.border_from = None;
        }
    }

    /// The hand: lifts the creatures under the brush while the button is
    /// held, and lets them go where it is released.
    fn hand(&mut self, wx: f32, wy: f32) {
        if is_mouse_button_pressed(MouseButton::Left) {
            let reach = (self.brush as f32 - 0.5).max(0.8 + 6.0 / self.cam.tile_px);
            let near = self.world.units.iter().filter(|u| !u.aboard() && u.dist2(wx, wy) <= reach * reach);
            self.held = near.take(MAX_HELD).map(|u| (u.id, u.x - wx, u.y - wy, u.hp)).collect();
            self.audio.lift(!self.held.is_empty());
        } else if !is_mouse_button_down(MouseButton::Left) {
            self.held.clear();
        }
        for &(id, dx, dy, hp) in &self.held {
            powers::carry(&mut self.world, id, wx + dx, wy + dy, hp);
        }
    }

    fn click(&mut self, wx: f32, wy: f32, tile: (i32, i32)) {
        if self.tool.is_none() && possess::held(&self.world).is_some() {
            // orders for the creature in the god's hand
            let order = match possess::creature_at(&self.world, wx, wy) {
                Some(t) => Order::Attack(t),
                None => Order::Go(tile.0, tile.1),
            };
            possess::command(&mut self.world, order);
            self.follow = true;
            return;
        }
        if self.tool.is_none() {
            let reach = 0.8 + 6.0 / self.cam.tile_px;
            self.selection = if let Some(b) = self.world.boat_near(wx, wy, reach + 0.3) {
                Selection::Boat(b)
            } else if let Some(c) = self.world.caravan_near(wx, wy, reach + 0.3) {
                Selection::Caravan(c)
            } else if let Some(id) = self.world.unit_near(wx, wy, reach) {
                Selection::Unit(id)
            } else if let Some(r) = orbis_sim::ruins::ruin_at(&self.world, wx, wy, 1.0) {
                Selection::Ruin(r)
            } else if let Some(c) = self.world.city_at(tile.0, tile.1) {
                Selection::City(c)
            } else {
                Selection::None
            };
            self.follow = false;
            return;
        }
        self.apply(tile);
    }

    /// Width of the brush with the current tool: roads are drawn thin.
    fn reach(&self) -> i32 {
        if self.current_tool().is_some_and(|t| t.action == Action::Power(Power::Road)) { 1 } else { self.brush }
    }

    fn apply(&mut self, (x, y): (i32, i32)) {
        let Some(action) = self.current_tool().map(|t| t.action) else { return };
        self.run_action(action, x, y, self.reach());
    }

    fn run_action(&mut self, action: Action, x: i32, y: i32, brush: i32) {
        if !self.world.grid.in_bounds(x, y) {
            return;
        }
        if action == Action::Power(Power::Bridge) && roads::span_at(&self.world.grid, x, y).is_empty() {
            self.toast("Haz clic en el agua entre dos orillas cercanas".into());
            return;
        }
        if action == Action::Power(Power::Babel) && self.world.city_at(x, y).is_none() {
            self.toast("Haz clic sobre el territorio de una ciudad".into());
            return;
        }
        if let Action::Power(p @ (Power::Gift | Power::Silence)) = action {
            let reach = (brush - 1).max(1) as f32 + 0.5;
            let w = &self.world;
            let near = |u: &Unit| u.dist2(x as f32 + 0.5, y as f32 + 0.5) <= reach * reach;
            let (found, hint) = if p == Power::Gift {
                (w.units.iter().any(|u| species::is_sapient(u.species) && near(u)), "Haz clic sobre una persona")
            } else {
                (w.magic.mages.iter().filter_map(|m| w.units.get(m.who)).any(near), "Aquí nadie tiene el don de la magia")
            };
            if !found {
                self.toast(hint.into());
                return;
            }
            if p == Power::Gift && !w.laws.get(Law::Magic) {
                self.toast("Tendrá el don, pero la ley «Magia» está desactivada".into());
            }
        }
        if let Action::Power(p @ (Power::Awaken | Power::Legend | Power::Possess | Power::Moon | Power::Ember)) = action {
            let reach = brush.max(2) as f32 + 0.5;
            let w = &self.world;
            let near = |u: &&Unit| u.dist2(x as f32 + 0.5, y as f32 + 0.5) <= reach * reach;
            let hint = match p {
                Power::Awaken => (!w.units.iter().filter(near).any(|u| species::awakens_as(u.species).is_some()))
                    .then_some("Haz clic sobre lobos, osos, conejos o zorros: solo ellos pueden despertar"),
                Power::Legend => (!w.units.iter().filter(near).any(|u| species::def(u.species).kind == species::Kind::Monster && orbis_sim::bestiary::lord_of(w, u.id).is_none()))
                    .then_some("Haz clic sobre un monstruo que aún no tenga nombre"),
                Power::Possess => (!w.units.iter().any(|u| near(&u))).then_some("Haz clic sobre una criatura"),
                _ => (!w.units.iter().filter(near).any(|u| species::is_sapient(u.species) || species::def(u.species).kind != species::Kind::Monster))
                    .then_some("Aquí no hay nadie a quien maldecir"),
            };
            if let Some(hint) = hint {
                self.toast(hint.into());
                return;
            }
            if matches!(p, Power::Moon | Power::Ember) && !w.laws.get(Law::Blights) {
                self.toast("La ley «Males que transforman» está desactivada".into());
                return;
            }
        }
        if let Action::Power(p @ (Power::Promote | Power::Rouse)) = action {
            let reach = (brush - 1).max(1) as f32 + 0.5;
            let w = &self.world;
            let near = |u: &&Unit| species::is_sapient(u.species) && u.is_adult() && u.dist2(x as f32 + 0.5, y as f32 + 0.5) <= reach * reach;
            let army = |u: &Unit| u.kingdom.is_some_and(|k| w.warfare.army(k).is_some_and(|a| a.general != Some(u.id)));
            let hint = if p == Power::Promote {
                (!w.units.iter().filter(near).any(army)).then_some(if w.laws.get(Law::Armies) {
                    "Haz clic en alguien cuyo reino tenga un ejército en pie"
                } else {
                    "La ley «Ejércitos» está desactivada"
                })
            } else {
                (!w.units.iter().filter(near).any(|u| u.job == Job::Warrior || u.is_king())).then_some("Aquí no hay soldados")
            };
            if let Some(hint) = hint {
                self.toast(hint.into());
                return;
            }
        }
        // the player's own strokes show at once
        self.terrain.rush();
        self.autosave.touched();
        if let Some((cat, _)) = self.tool {
            let reach = brush as f32 - 0.5;
            let touched = self.world.units.iter().filter(|u| u.dist2(x as f32 + 0.5, y as f32 + 0.5) <= reach * reach).count();
            self.achievements.on_power(cat, self.cats.len(), action, touched);
        }
        match action {
            Action::Power(p) => {
                let r = match p {
                    Power::Meteor => brush.clamp(3, 8),
                    Power::Rain => brush.max(4),
                    Power::Earthquake => brush.max(5),
                    _ => brush - 1,
                };
                let (books, sent, made) = (self.world.books.list.len(), self.world.ruins.sent, self.world.relics.made);
                let woken = self.world.natures.awakened;
                if p == Power::Border {
                    // the stroke keeps working for the town it began on
                    match self.border_from.or_else(|| self.world.city_at(x, y)) {
                        Some(c) => {
                            self.border_from = Some(c);
                            shaping::claim_for(&mut self.world, c, x, y, r);
                            self.audio.power(p);
                        }
                        None if is_mouse_button_pressed(MouseButton::Left) => self.toast("Empieza a pintar dentro del territorio de una ciudad".into()),
                        None => {}
                    }
                    return;
                }
                if p == Power::Possess {
                    // the creature nearest the click, wherever the brush reaches
                    let reach = brush.max(2) as f32 + 0.5;
                    let at = (x as f32 + 0.5, y as f32 + 0.5);
                    let pick = self.world.units.iter().filter(|u| !u.aboard() && u.dist2(at.0, at.1) <= reach * reach).min_by(|a, b| a.dist2(at.0, at.1).total_cmp(&b.dist2(at.0, at.1))).map(|u| u.id);
                    if let Some(id) = pick {
                        self.audio.power(p);
                        self.take_hold(id);
                    }
                    return;
                }
                powers::apply(&mut self.world, p, x, y, r);
                self.audio.power(p);
                if p == Power::Awaken && self.world.natures.awakened == woken {
                    self.toast("Su ingenio crece: con unos cuantos más despertarán".into());
                }
                if p == Power::Muse && self.world.books.list.len() == books {
                    self.toast("Aquí no hay nadie de una ciudad a quien inspirar".into());
                }
                if p == Power::Bestow && self.world.relics.made == made {
                    self.toast("Aquí no hay nadie a quien armar".into());
                }
                if p == Power::Delve && self.world.ruins.sent == sent {
                    let w = &self.world;
                    let hint = match orbis_sim::ruins::ruin_at(w, x as f32 + 0.5, y as f32 + 0.5, r.max(3) as f32) {
                        None => "Haz clic en unas ruinas",
                        Some(id) if w.ruins.digging(id).is_some() => "Ya hay una expedición en estas ruinas",
                        Some(_) => "Ninguna ciudad cercana puede mandar a nadie por tierra",
                    };
                    self.toast(hint.into());
                }
            }
            Action::War => self.sow_discord(x, y),
            Action::Peace => self.broker_peace(x, y),
            Action::Ally => self.seal_alliance(x, y),
            Action::Plot => self.hatch_plot(x, y),
            Action::Edit => {
                let reach = 0.8 + 6.0 / self.cam.tile_px;
                if let Some(c) = self.world.city_at(x, y) {
                    self.open_editor(Some(c));
                } else if let Some(id) = self.world.unit_near(x as f32 + 0.5, y as f32 + 0.5, reach.max(1.5)) {
                    self.selection = Selection::Unit(id);
                    self.open_editor(None);
                } else {
                    self.toast("Haz clic sobre una ciudad o una criatura".into());
                }
            }
            Action::Stamp => {
                let again = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);
                match &self.stamp {
                    Some(p) if !again => {
                        shaping::paste(&mut self.world, p, x, y);
                        self.audio.power(Power::Raise);
                    }
                    _ => {
                        let r = (brush - 1).clamp(1, shaping::MAX_PATCH);
                        self.stamp = Some(shaping::copy(&self.world, x, y, r));
                        self.toast("Terreno copiado: haz clic donde quieras ponerlo".into());
                    }
                }
            }
            // the hand works while the button is held (see mouse_world)
            Action::Hand => {}
            Action::Traits => {
                let reach = 0.8 + 6.0 / self.cam.tile_px;
                match self.world.unit_near(x as f32 + 0.5, y as f32 + 0.5, reach.max(1.5)) {
                    Some(id) => {
                        self.close_dialogs();
                        self.selection = Selection::Unit(id);
                        self.show_traits = true;
                    }
                    None => self.toast("Haz clic sobre una criatura".into()),
                }
            }
        }
    }

    fn seal_alliance(&mut self, x: i32, y: i32) {
        let Some((k, home)) = self.world.city_at(x, y).and_then(|c| self.world.city(c)).map(|c| (c.kingdom, (c.cx, c.cy))) else {
            self.toast("Haz clic sobre el territorio de una ciudad".into());
            return;
        };
        let w = &self.world;
        let other = w
            .living_cities()
            .filter(|c| c.kingdom != k && !w.at_war(k, c.kingdom) && !politics::allied(w, k, c.kingdom))
            .min_by_key(|c| (c.cx - home.0).pow(2) + (c.cy - home.1).pow(2))
            .map(|c| c.kingdom);
        match other {
            Some(o) => {
                politics::force_alliance(&mut self.world, k, o);
            }
            None => self.toast("Este reino no tiene vecinos en paz con los que aliarse".into()),
        }
    }

    /// The plot tool: the chronicles open on the plots of the realm, to
    /// choose what its people should hatch.
    fn hatch_plot(&mut self, x: i32, y: i32) {
        let Some(k) = self.world.city_at(x, y).and_then(|c| self.world.city(c)).map(|c| c.kingdom) else {
            self.toast("Haz clic sobre el territorio de una ciudad".into());
            return;
        };
        if !self.world.laws.get(Law::Plots) {
            // without plots of their own, the old way: straight for the throne
            let before = self.world.log_seq;
            politics::incite_plot(&mut self.world, k);
            self.world.remove_dead();
            if self.world.log_seq == before {
                self.toast("En esta corte nadie se atreve a conspirar".into());
            }
            return;
        }
        self.close_dialogs();
        self.plot_realm = Some(k);
        self.show_tales = true;
        self.tales_tab = 0;
    }

    fn sow_discord(&mut self, x: i32, y: i32) {
        let Some(k) = self.world.city_at(x, y).and_then(|c| self.world.city(c)).map(|c| c.kingdom) else {
            self.toast("Haz clic sobre el territorio de una ciudad".into());
            return;
        };
        let Some(home) = self.world.city_at(x, y).and_then(|c| self.world.city(c)).map(|c| (c.cx, c.cy)) else { return };
        let target = self
            .world
            .living_cities()
            .filter(|c| c.kingdom != k && !self.world.at_war(k, c.kingdom))
            .min_by_key(|c| (c.cx - home.0).pow(2) + (c.cy - home.1).pow(2))
            .map(|c| c.kingdom);
        match target {
            Some(t) => civ::declare_war(&mut self.world, k, t),
            None => self.toast("Este reino no tiene vecinos con los que pelear".into()),
        }
    }

    fn broker_peace(&mut self, x: i32, y: i32) {
        let Some(k) = self.world.city_at(x, y).and_then(|c| self.world.city(c)).map(|c| c.kingdom) else {
            self.toast("Haz clic sobre el territorio de una ciudad".into());
            return;
        };
        let enemies: Vec<u32> =
            self.world.wars.iter().filter_map(|w| if w.a == k { Some(w.b) } else if w.b == k { Some(w.a) } else { None }).collect();
        if enemies.is_empty() {
            self.toast("Este reino ya está en paz".into());
        }
        for e in enemies {
            civ::make_peace(&mut self.world, k, e);
        }
    }

    /// Trade routes as dashed lines between their towns: all of them when
    /// asked for, and always those of the selected town.
    fn draw_routes(&self) {
        let w = &self.world;
        for r in orbis_sim::trade::open_routes(w) {
            let picked = matches!(self.selection, Selection::City(c) if c == r.a || c == r.b);
            if !self.show_routes && !picked {
                continue;
            }
            let (Some(a), Some(b)) = (w.city(r.a), w.city(r.b)) else { continue };
            let (ax, ay) = self.cam.world_to_screen(a.cx as f32 + 0.5, a.cy as f32 + 0.5);
            let (bx, by) = self.cam.world_to_screen(b.cx as f32 + 0.5, b.cy as f32 + 0.5);
            let (dx, dy) = (bx - ax, by - ay);
            let len = (dx * dx + dy * dy).sqrt();
            if len < 1.0 {
                continue;
            }
            let thick = if picked { 3.0 } else { 2.0 } * (self.ui_scale / 2.0).max(1.0);
            let shadow = col_a(ui::SHADOW, 0.7);
            let c = col_a(if r.sea { 0x9ad8f0 } else { 0xf2c84a }, if picked { 0.95 } else { 0.7 });
            // dashes that drift slowly from a to b, as the goods go
            let (dash, gap) = (8.0 * thick, 6.0 * thick);
            let mut t = ((self.time as f32 * 12.0) % (dash + gap)) - (dash + gap);
            while t < len {
                let (t0, t1) = (t.max(0.0), (t + dash).min(len));
                if t1 > t0 {
                    let (x0, y0, x1, y1) = (ax + dx * t0 / len, ay + dy * t0 / len, ax + dx * t1 / len, ay + dy * t1 / len);
                    draw_line(x0, y0, x1, y1, thick + 2.0, shadow);
                    draw_line(x0, y0, x1, y1, thick, c);
                }
                t += dash + gap;
            }
        }
    }

    fn draw_brush(&self) {
        if self.mouse_over_ui {
            return;
        }
        let Some(tool) = self.current_tool() else { return };
        let (mx, my) = mouse_position();
        let (wx, wy) = self.cam.screen_to_world(mx, my);
        let (tx, ty) = (wx.floor() + 0.5, wy.floor() + 0.5);
        let (sx, sy) = self.cam.world_to_screen(tx, ty);
        let c = Color::new(1.0, 1.0, 1.0, 0.55);
        if tool.is_brush() {
            let r = (self.reach() as f32 - 0.5).max(0.5) * self.cam.tile_px;
            draw_circle_lines(sx, sy, r, 1.5, c);
        } else {
            let r = match tool.action {
                Action::Power(Power::Meteor) => self.brush.clamp(3, 8) as f32,
                Action::Power(Power::Rain) => self.brush.max(4) as f32,
                Action::Power(Power::Muse) => self.brush.max(4) as f32 - 0.5,
                Action::Power(Power::Earthquake) => self.brush.max(5) as f32,
                Action::Power(Power::Cataclysm) => powers::CATACLYSM as f32,
                Action::Power(Power::Unleash(Disaster::Storm)) => 10.0,
                Action::Power(Power::Unleash(Disaster::Meteors)) => 14.0,
                Action::Power(Power::Clone | Power::Gift | Power::Silence | Power::Promote | Power::Rouse) | Action::Hand => self.brush as f32 - 0.5,
                _ => 0.0,
            } * self.cam.tile_px;
            if r > 0.0 {
                draw_circle_lines(sx, sy, r, 1.5, Color::new(1.0, 0.8, 0.5, 0.5));
            }
            if tool.action == Action::Stamp {
                // the square that will be copied, or the one about to be laid down
                let side = self.stamp.as_ref().map_or(2 * (self.brush - 1).clamp(1, shaping::MAX_PATCH) + 1, |p| p.side);
                let half = (side / 2) as f32;
                let (left, top) = self.cam.world_to_screen(wx.floor() - half, wy.floor() - half);
                let px = side as f32 * self.cam.tile_px;
                let tone = if self.stamp.is_some() { Color::new(0.6, 0.9, 1.0, 0.7) } else { Color::new(1.0, 0.8, 0.5, 0.6) };
                draw_rectangle_lines(left, top, px, px, 1.5, tone);
            }
            if tool.action == Action::Power(Power::Bridge) {
                // where the bridge would stand
                for i in roads::span_at(&self.world.grid, wx.floor() as i32, wy.floor() as i32) {
                    let (x, y) = self.world.grid.xy(i);
                    let (left, top) = self.cam.world_to_screen(x as f32, y as f32);
                    draw_rectangle(left, top, self.cam.tile_px, self.cam.tile_px, Color::new(1.0, 0.85, 0.5, 0.45));
                }
            }
            let a = (4.0 * self.ui_scale).max(self.cam.tile_px * 0.6);
            draw_line(sx - a, sy, sx + a, sy, 1.5, col(ui::ACCENT));
            draw_line(sx, sy - a, sx, sy + a, 1.5, col(ui::ACCENT));
        }
    }
}
