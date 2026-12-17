//! Sound for the game: effects placed in the world, ambience that follows
//! what the camera sees, generative music whose mood follows the world, and
//! the player's volume settings. Every sound is synthesized at start-up on a
//! worker thread and handed to the mixer a few at a time.

use std::collections::{HashMap, VecDeque};
use std::fs;
use std::future::Future;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::task::{Context, Poll, Waker};
use std::time::Instant;

use macroquad::audio::{PlaySoundParams, Sound, load_sound_from_bytes, play_sound, set_sound_volume};
use macroquad::prelude::{screen_height, screen_width};
use orbis_sim::World;
use orbis_sim::era::Era;
use orbis_sim::events::{Event, LogKind};
use orbis_sim::powers::Power;
use orbis_sim::season::{self, Season};
use orbis_sim::terrain::{Flora, Terrain};

use crate::camera::{Camera, ZOOMS};
use crate::music::{self, Chunk, Composer, Mood};
use crate::saves::AUTOSAVE_CHOICES;
use crate::sounds::{self, Amb, Sfx, SoundId};
use crate::synth::{self, Noise};

/// The player's mix, kept between games.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Settings {
    pub master: f32,
    pub music: f32,
    pub effects: f32,
    pub ambience: f32,
    pub muted: bool,
    /// Frames per second the game draws at most (0 = as many as the
    /// screen takes).
    pub fps: u32,
    /// Minutes between automatic saves (0 = never).
    pub autosave: u32,
}

/// Frame caps offered in the settings.
pub const FPS_CHOICES: [u32; 3] = [30, 60, 0];

impl Default for Settings {
    fn default() -> Self {
        Settings { master: 0.8, music: 0.6, effects: 0.8, ambience: 0.6, muted: false, fps: 60, autosave: 5 }
    }
}

impl Settings {
    fn file() -> PathBuf {
        crate::saves::dir().parent().map_or_else(|| PathBuf::from("sonido.txt"), |d| d.join("sonido.txt"))
    }

    pub fn parse(text: &str) -> Settings {
        let mut s = Settings::default();
        for line in text.lines() {
            let mut it = line.split_whitespace();
            let (Some(k), Some(v)) = (it.next(), it.next()) else { continue };
            let Ok(n) = v.parse::<f32>() else { continue };
            if k == "fotogramas" {
                s.fps = if FPS_CHOICES.contains(&(n as u32)) { n as u32 } else { 60 };
                continue;
            }
            if k == "autoguardado" {
                s.autosave = if AUTOSAVE_CHOICES.contains(&(n as u32)) { n as u32 } else { 5 };
                continue;
            }
            let n = (n / 100.0).clamp(0.0, 1.0);
            match k {
                "general" => s.master = n,
                "musica" => s.music = n,
                "efectos" => s.effects = n,
                "ambiente" => s.ambience = n,
                "silencio" => s.muted = n > 0.0,
                _ => {}
            }
        }
        s
    }

    /// The settings to keep: a master volume `borrowed` for the session
    /// (session, player's own) gives way to the player's, unless moved since.
    fn lasting(mut self, borrowed: Option<(f32, f32)>) -> Settings {
        if let Some((session, own)) = borrowed {
            if self.master == session {
                self.master = own;
            }
        }
        self
    }

    pub fn to_text(self) -> String {
        let p = |v: f32| (v * 100.0).round() as u32;
        format!(
            "general {}\nmusica {}\nefectos {}\nambiente {}\nsilencio {}\nfotogramas {}\nautoguardado {}\n",
            p(self.master),
            p(self.music),
            p(self.effects),
            p(self.ambience),
            if self.muted { 100 } else { 0 },
            self.fps,
            self.autosave
        )
    }

    fn gain(self, channel: f32) -> f32 {
        if self.muted { 0.0 } else { self.master * channel }
    }
}

/// Polls a future that is known to finish at once (sound loading on
/// desktop never waits).
fn now<F: Future>(f: F) -> Option<F::Output> {
    let mut f = std::pin::pin!(f);
    match f.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(v) => Some(v),
        Poll::Pending => None,
    }
}

/// What the camera is looking at, as shares of the visible tiles.
#[derive(Clone, Copy, Default, Debug)]
struct View {
    water: f32,
    high: f32,
    forest: f32,
    fires: f32,
}

/// The line to the music thread: it composes and mixes one bar ahead.
struct MusicLink {
    mood: Arc<AtomicU8>,
    ask: Sender<()>,
    chunks: Receiver<(Option<Vec<u8>>, f32, Mood, bool)>,
}

impl MusicLink {
    fn start(seed: u32) -> MusicLink {
        let mood = Arc::new(AtomicU8::new(Mood::Calm as u8));
        let (ask, asks) = mpsc::channel::<()>();
        let (tx, chunks) = mpsc::channel();
        let wanted = Arc::clone(&mood);
        std::thread::spawn(move || {
            let notes: HashMap<_, _> = sounds::instrument_notes()
                .into_iter()
                .filter_map(|id| match id {
                    SoundId::Note(i, n) => Some(((i, n), synth::halve(&sounds::render(id)))),
                    _ => None,
                })
                .collect();
            let mut composer = Composer::new(seed);
            let mut overhang = Vec::new();
            while asks.recv().is_ok() {
                composer.set_mood(Mood::from_u8(wanted.load(Ordering::Relaxed)));
                let Chunk { samples, secs, mood, resting } = music::render_bar(&mut composer, &notes, &mut overhang);
                if tx.send((samples.map(|s| synth::wav_at(&s, music::RATE as u32)), secs, mood, resting)).is_err() {
                    return;
                }
            }
        });
        // one chunk ready ahead of time
        let _ = ask.send(());
        MusicLink { mood, ask, chunks }
    }
}

pub struct Audio {
    enabled: bool,
    /// Settings are read from and written to disk.
    persist: bool,
    played: u32,
    pub settings: Settings,
    /// A master volume borrowed for this session, and the player's own.
    borrowed: Option<(f32, f32)>,
    dirty: bool,
    incoming: Option<Receiver<(usize, Vec<u8>)>>,
    ids: Vec<SoundId>,
    index: HashMap<SoundId, usize>,
    sounds: Vec<Option<Sound>>,
    loaded: usize,
    last: HashMap<Sfx, f64>,
    last_sting: f64,
    time: f64,
    rng: Noise,
    music: Option<MusicLink>,
    /// The next chunk, loaded and waiting for its turn.
    queued: Option<(Option<Sound>, f32, Mood, bool)>,
    /// Chunks still ringing.
    playing: VecDeque<Sound>,
    /// Seconds until the next chunk is due.
    music_clock: f32,
    music_gain: f32,
    /// Longest time spent handing a chunk to the mixer, in ms.
    chunk_ms: f32,
    chunk_total: (f32, u32),
    mood: Mood,
    resting: bool,
    loops: [f32; 7],
    loops_on: [bool; 7],
    view: View,
    view_clock: f32,
    rain: f32,
    swarm: f32,
    battle: f32,
    dread: f32,
}

impl Audio {
    /// `enabled` is false for test screenshots: nothing is synthesized.
    /// `volume` (0-100) overrides the master volume for this session.
    pub fn new(enabled: bool, persist: bool, volume: Option<f32>) -> Audio {
        let ids = sounds::catalogue();
        let index = ids.iter().enumerate().map(|(i, &id)| (id, i)).collect();
        let mut settings = if persist { fs::read_to_string(Settings::file()).map(|t| Settings::parse(&t)).unwrap_or_default() } else { Settings::default() };
        let borrowed = volume.map(|v| (v / 100.0, settings.master));
        if let Some((session, _)) = borrowed {
            settings.master = session;
        }
        let incoming = enabled.then(|| {
            let (tx, rx) = mpsc::channel();
            let list = ids.clone();
            std::thread::spawn(move || {
                for (i, id) in list.into_iter().enumerate() {
                    if tx.send((i, synth::wav(&sounds::render(id)))).is_err() {
                        return;
                    }
                }
            });
            rx
        });
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.subsec_nanos()).unwrap_or(7);
        Audio {
            enabled,
            persist,
            played: 0,
            settings,
            borrowed,
            dirty: false,
            incoming,
            sounds: vec![None; ids.len()],
            ids,
            index,
            loaded: 0,
            last: HashMap::new(),
            last_sting: -10.0,
            time: 0.0,
            rng: Noise::new(seed),
            music: enabled.then(|| MusicLink::start(seed ^ 0xA5A5)),
            queued: None,
            playing: VecDeque::new(),
            music_clock: 0.0,
            music_gain: 0.0,
            chunk_ms: 0.0,
            chunk_total: (0.0, 0),
            mood: Mood::Calm,
            resting: true,
            loops: [0.0; 7],
            loops_on: [false; 7],
            view: View::default(),
            view_clock: 0.0,
            rain: 0.0,
            swarm: 0.0,
            battle: 0.0,
            dread: 0.0,
        }
    }

    /// Share of the sounds ready to play.
    pub fn progress(&self) -> f32 {
        if self.ids.is_empty() { 1.0 } else { self.loaded as f32 / self.ids.len() as f32 }
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub fn mood(&self) -> Mood {
        self.mood
    }

    /// The music is in one of its silences.
    pub fn resting(&self) -> bool {
        self.resting
    }

    fn sound(&self, id: SoundId) -> Option<&Sound> {
        self.index.get(&id).and_then(|&i| self.sounds[i].as_ref())
    }

    /// The settings changed: apply them now, store them later.
    pub fn changed(&mut self) {
        self.dirty = true;
        if self.settings.muted || self.settings.master == 0.0 {
            self.silence_all();
        }
    }

    pub fn toggle_mute(&mut self) {
        self.settings.muted = !self.settings.muted;
        self.changed();
        self.save();
    }

    pub fn save(&mut self) {
        self.dirty = false;
        if !self.persist {
            return;
        }
        let path = Settings::file();
        if let Some(dir) = path.parent() {
            let _ = fs::create_dir_all(dir);
        }
        let _ = fs::write(path, self.settings.lasting(self.borrowed).to_text());
    }

    fn silence_all(&self) {
        for s in self.sounds.iter().flatten().chain(&self.playing) {
            set_sound_volume(s, 0.0);
        }
    }

    fn fire(&mut self, id: SoundId, vol: f32) {
        if vol <= 0.003 {
            return;
        }
        if let Some(s) = self.sound(id) {
            play_sound(s, PlaySoundParams { looped: false, volume: vol.min(1.5) });
            self.played += 1;
        }
    }

    /// One line on the state of the sound, for test runs.
    pub fn report(&self) -> Option<String> {
        self.enabled.then(|| {
            let loops = self.loops.iter().map(|v| format!("{v:.2}")).collect::<Vec<_>>().join(" ");
            format!(
                "sonido: {} de {} listos, {} reproducidos, compases de música en {:.1} ms de media ({:.1} como mucho), música en {:?}{}, bucles [{loops}]",
                self.loaded,
                self.ids.len(),
                self.played,
                self.chunk_total.0 / self.chunk_total.1.max(1) as f32,
                self.chunk_ms,
                self.mood(),
                if self.resting() { " (en silencio)" } else { "" }
            )
        })
    }

    /// Plays an effect at `vol` (before the player's mix), respecting its
    /// minimum gap.
    pub fn play_at(&mut self, sfx: Sfx, vol: f32) {
        if !self.enabled {
            return;
        }
        let gain = self.settings.gain(self.settings.effects);
        if gain <= 0.0 {
            return;
        }
        let last = self.last.get(&sfx).copied().unwrap_or(-10.0);
        if self.time - last < sfx.gap() {
            return;
        }
        self.last.insert(sfx, self.time);
        let v = (self.rng.unit() * sfx.variants() as f32) as u8 % sfx.variants();
        self.fire(SoundId::Sfx(sfx, v), vol * gain);
    }

    pub fn play(&mut self, sfx: Sfx) {
        self.play_at(sfx, 1.0);
    }

    /// Loudness of something happening at (x, y): nothing when far off
    /// screen, softer towards the edges and when zoomed out.
    fn spatial(cam: &Camera, x: f32, y: f32, loud: bool) -> Option<f32> {
        let (sx, sy) = cam.world_to_screen(x, y);
        let (w, h) = (screen_width().max(1.0), screen_height().max(1.0));
        let dx = (sx - w / 2.0) / (w / 2.0);
        let dy = (sy - h / 2.0) / (h / 2.0);
        let d = (dx * dx + dy * dy).sqrt();
        let reach = if loud { 3.0 } else { 1.35 };
        if d > reach {
            return None;
        }
        let edge = if d <= 1.0 { 1.0 - 0.3 * d } else { 0.7 * (1.0 - (d - 1.0) / (reach - 1.0)) };
        let zoom = (cam.tile_px.ln() / ZOOMS[ZOOMS.len() - 1].ln()).clamp(0.0, 1.0);
        let near = if loud { 0.55 + 0.45 * zoom } else { 0.25 + 0.75 * zoom };
        Some(edge.max(0.0) * near)
    }

    /// A visual event from the simulation.
    pub fn event(&mut self, e: &Event, cam: &Camera) {
        if !self.enabled {
            return;
        }
        let close = cam.tile_px >= 8.0;
        let (sfx, x, y, loud, vol) = match *e {
            Event::Hit { x, y, battle } => {
                if battle && Self::spatial(cam, x, y, false).is_some() {
                    self.battle = (self.battle + 1.0).min(40.0);
                }
                (Sfx::Hit, x, y, false, 0.8)
            }
            Event::Arrow { x0, y0, .. } => (Sfx::Arrow, x0, y0, false, 0.8),
            Event::Died { x, y, .. } if close => (Sfx::Death, x, y, false, 0.6),
            Event::Born { x, y } if close => (Sfx::Birth, x, y, false, 0.5),
            Event::BuildingDone { x, y } => (Sfx::Build, x, y, false, 0.9),
            Event::BuildingLost { x, y } => (Sfx::Collapse, x, y, false, 1.0),
            Event::Lightning { x, y } => (Sfx::Thunder, x, y, true, 1.0),
            Event::Explosion { x, y, radius } if radius <= 0.0 => (Sfx::Quake, x, y, true, 1.0),
            Event::Explosion { x, y, .. } => (Sfx::Boom, x, y, true, 1.0),
            Event::Eruption { x, y } => (Sfx::Eruption, x, y, true, 1.0),
            Event::Whirl { x, y } => (Sfx::Whirl, x, y, true, 0.9),
            Event::Trade { x, y } => (Sfx::Coins, x, y, false, 0.8),
            Event::Forge { x, y } => (Sfx::Anvil, x, y, false, 0.8),
            Event::Spell { x0, y0, .. } => (Sfx::Spell, x0, y0, false, 0.7),
            Event::Clash { x, y } => (Sfx::WarHorn, x, y, false, 0.6),
            Event::Boulder { x0, y0, fire: true, .. } => (Sfx::Boom, x0, y0, false, 0.4),
            Event::Boulder { x0, y0, .. } => (Sfx::Arrow, x0, y0, false, 1.0),
            Event::Batter { x, y } => (Sfx::Build, x, y, false, 0.7),
            Event::Spout { x, y } => (Sfx::WhaleSong, x, y, false, 0.7),
            Event::Rain { x, y, .. } => {
                if Self::spatial(cam, x, y, true).is_some() {
                    self.rain = 1.0;
                }
                (Sfx::Shower, x, y, true, 0.8)
            }
            Event::Swarm { x, y } => {
                if let Some(v) = Self::spatial(cam, x, y, true) {
                    self.swarm = self.swarm.max(v.min(1.0) + 0.3);
                }
                return;
            }
            _ => return,
        };
        if let Some(v) = Self::spatial(cam, x, y, loud) {
            self.play_at(sfx, vol * v);
        }
    }

    /// The hand closed on something, or on thin air.
    pub fn lift(&mut self, caught: bool) {
        if caught {
            self.play_at(Sfx::Pop, 0.8);
        }
    }

    /// The player used a god power. (Diplomacy is heard through the
    /// chronicle, and storms and meteors through their events.)
    pub fn power(&mut self, p: Power) {
        let sfx = match p {
            Power::Paint(Terrain::Deep | Terrain::Shallow) | Power::Lower => Sfx::Splash,
            Power::Raise | Power::Paint(_) | Power::Clear | Power::Road | Power::Bridge | Power::Weather | Power::Lode(_) => Sfx::Dig,
            Power::Forest | Power::Fertilize | Power::Biome(_) => Sfx::Grow,
            Power::Lava => Sfx::Sizzle,
            Power::Spawn(_) => Sfx::Pop,
            Power::Fire => Sfx::Ignite,
            Power::Bless | Power::Joy | Power::Muse | Power::Gift => Sfx::Bless,
            Power::Promote => Sfx::Accord,
            Power::Rouse => Sfx::WarHorn,
            Power::Delve => Sfx::Dig,
            Power::Bestow => Sfx::Bless,
            Power::Awaken => Sfx::Choir,
            Power::Moon => Sfx::Omen,
            Power::Ember => Sfx::Ignite,
            Power::Legend => Sfx::Roar,
            Power::Possess => Sfx::Spell,
            Power::Curse | Power::Spite | Power::Babel | Power::Silence => Sfx::Curse,
            Power::Mutate => Sfx::Mutate,
            Power::Plague => Sfx::Plague,
            Power::Heal | Power::Love => Sfx::Heal,
            Power::Powder => Sfx::Pop,
            Power::Clone => Sfx::Mutate,
            Power::Wall | Power::Palisade | Power::Ditch | Power::Erase(_) => Sfx::Dig,
            Power::Border | Power::Cede => Sfx::Accord,
            Power::Freeze | Power::Thaw => Sfx::Spell,
            // these are heard where they strike
            Power::Lightning | Power::Meteor | Power::Rain | Power::Earthquake | Power::Unleash(_) | Power::Cataclysm => return,
        };
        self.play_at(sfx, 0.85);
    }

    /// A new line in the chronicle: a short sting for the notable ones.
    /// (x, y) is where it happened, (0, 0) when nowhere in particular.
    pub fn chronicle(&mut self, kind: LogKind, text: &str, x: i32, y: i32, cam: &Camera) {
        if !self.enabled {
            return;
        }
        // the music darkens for great disasters, and for outbreaks in sight
        let seen = (x, y) != (0, 0) && Self::spatial(cam, x as f32 + 0.5, y as f32 + 0.5, false).is_some();
        if kind == LogKind::Disaster && (seen || !text.starts_with("Brota")) {
            self.dread = 1.0;
        }
        let monster = ["gólem", "sierpe", "guardián", "ogro", "Aves de brasa"].iter().any(|m| text.contains(m));
        let sfx = if kind == LogKind::Disaster && monster {
            Sfx::Roar
        } else {
            match kind {
                LogKind::War if text.starts_with("¡Guerra!") => Sfx::WarHorn,
                LogKind::War if text.starts_with("¡Batalla!") => Sfx::WarHorn,
                LogKind::War if text.contains(" vence a") || text.contains(" abre brecha ") => Sfx::Drums,
                LogKind::War if text.contains("recupera su estandarte") => Sfx::Accord,
                LogKind::War if text.contains("conquista") || text.contains("ha caído") || text.contains("derroca") => Sfx::Drums,
                LogKind::Peace if text.starts_with("Comercio entre") => Sfx::Coins,
                LogKind::Peace => Sfx::Accord,
                LogKind::Civ if text.contains(" funda ") => Sfx::Founding,
                LogKind::Civ if text.contains("primer reino que domina") => Sfx::Chime,
                LogKind::Civ if text.starts_with("Se alza") => Sfx::Choir,
                LogKind::Civ if text.contains("comienza a levantar") => Sfx::Build,
                LogKind::War if text.contains("pasa a manos de") => Sfx::Drums,
                LogKind::Civ if text.contains(" entra en la Edad") => Sfx::Accord,
                LogKind::Death => Sfx::Toll,
                LogKind::Era => Sfx::Gong,
                LogKind::Disaster => Sfx::Omen,
                LogKind::Faith if text.contains("funda") || text.contains("predica") => Sfx::Choir,
                LogKind::Letters if text.contains("obra maestra") || text.contains("descifran") => Sfx::Choir,
                LogKind::Letters if text.contains("ha nacido") || text.contains("el primer libro") => Sfx::Chime,
                LogKind::Letters if text.starts_with("Muere una lengua") || text.starts_with("Se pierde") => Sfx::Toll,
                LogKind::Arcane if text.contains("descubre que tiene") || text.contains("la cima de la magia") => Sfx::Chime,
                LogKind::Arcane if text.contains("se le va de las manos") || text.contains("empieza a perseguirla") => Sfx::Omen,
                LogKind::Arcane if text.contains("abre sus puertas") => Sfx::Choir,
                LogKind::Life if text.contains("surge") => Sfx::Lineage,
                LogKind::Life if text.ends_with("se han extinguido") => Sfx::Toll,
                _ => return,
            }
        };
        // stings never pile up
        let big = matches!(sfx, Sfx::WarHorn | Sfx::Gong | Sfx::Roar);
        if self.time - self.last_sting < if big { 1.5 } else { 3.0 } {
            return;
        }
        self.last_sting = self.time;
        self.play_at(sfx, 0.7);
    }

    /// Once per frame: loads sounds, steers ambience and plays the music.
    pub fn update(&mut self, dt: f32, world: &World, cam: &Camera, mouse_down: bool, darkness: f32) {
        if !self.enabled {
            return;
        }
        self.time += dt as f64;
        self.pump();
        if self.dirty && !mouse_down {
            self.save();
        }
        self.view_clock -= dt;
        if self.view_clock <= 0.0 {
            self.view_clock = 0.3;
            self.view = scan(world, cam);
        }
        self.ambience(dt, world, cam, darkness);
        self.music(dt, world);
    }

    /// Hands finished sounds to the mixer, within a small time budget.
    fn pump(&mut self) {
        let Some(rx) = &self.incoming else { return };
        let t0 = Instant::now();
        let mut done = false;
        while t0.elapsed().as_secs_f32() < 0.004 {
            match rx.try_recv() {
                Ok((i, bytes)) => {
                    if let Some(Ok(s)) = now(load_sound_from_bytes(&bytes)) {
                        self.sounds[i] = Some(s);
                    }
                    self.loaded += 1;
                }
                Err(mpsc::TryRecvError::Empty) => break,
                Err(mpsc::TryRecvError::Disconnected) => {
                    done = true;
                    break;
                }
            }
        }
        if done {
            self.incoming = None;
        }
    }

    fn ambience(&mut self, dt: f32, world: &World, cam: &Camera, darkness: f32) {
        let era = world.era.era;
        let zoom = (cam.tile_px.ln() / ZOOMS[ZOOMS.len() - 1].ln()).clamp(0.0, 1.0);
        let v = self.view;
        let k = (-dt * 1.6).exp();
        self.rain *= (-dt / 3.0).exp();
        self.swarm *= (-dt / 1.2).exp();
        self.battle *= (-dt / 12.0).exp();
        self.dread *= (-dt / 40.0).exp();
        let storm = if era == Era::Storms { 0.35 } else { 0.0 };
        let cold = if era == Era::Frost { 0.25 } else { 0.0 };
        let harsh = matches!(era, Era::Frost | Era::Fire | Era::Drought);
        // birdsong by day, crickets on mild nights; winter quietens both
        let chill = season::chill(world);
        let season = season::of(world);
        let song = match season {
            Some(Season::Spring) => 1.3,
            Some(Season::Winter) => 0.25,
            _ => 1.0,
        };
        let land = (1.0 - v.water).max(0.0);
        let close = ((zoom - 0.2) / 0.5).clamp(0.0, 1.0);
        let targets = [
            // ocean: strongest on a coast, distant from high above
            (v.water.powf(0.6) * (0.45 + 0.55 * zoom)).min(1.0),
            (0.16 + 0.55 * v.high + 0.25 * (1.0 - zoom) + storm + cold + 0.25 * chill).min(1.0),
            (v.forest * 2.2).min(1.0) * ((zoom - 0.25) / 0.5).clamp(0.0, 1.0) * if harsh { 0.25 } else { 1.0 } * song * (1.0 - darkness),
            (v.fires / 30.0).min(1.0) * (0.5 + 0.5 * zoom),
            (self.rain + storm * 0.6).min(1.0),
            self.swarm.min(1.0),
            (land * 1.4).min(1.0) * close * darkness * (1.0 - chill).powf(1.5) * if harsh { 0.4 } else { 1.0 },
        ];
        let gain = self.settings.gain(self.settings.ambience);
        for (i, amb) in Amb::ALL.into_iter().enumerate() {
            let Some(&idx) = self.index.get(&SoundId::Loop(amb)) else { continue };
            let Some(s) = &self.sounds[idx] else { continue };
            if !self.loops_on[i] {
                play_sound(s, PlaySoundParams { looped: true, volume: 0.0 });
                self.loops_on[i] = true;
            }
            self.loops[i] = self.loops[i] * k + targets[i] * (1.0 - k);
            set_sound_volume(s, self.loops[i] * gain * 0.7);
        }
    }

    fn music(&mut self, dt: f32, world: &World) {
        let mood = if self.battle > 6.0 || world.era.era == Era::Strife && self.battle > 2.0 {
            Mood::Tense
        } else if self.dread > 0.3 || matches!(world.era.era, Era::Drought | Era::Frost | Era::Fire) {
            Mood::Somber
        } else {
            Mood::Calm
        };
        let Some(link) = &self.music else { return };
        link.mood.store(mood as u8, Ordering::Relaxed);
        if self.queued.is_none() {
            if let Ok((wav, secs, m, rest)) = link.chunks.try_recv() {
                let t0 = Instant::now();
                let sound = wav.and_then(|w| now(load_sound_from_bytes(&w))).and_then(Result::ok);
                let ms = t0.elapsed().as_secs_f32() * 1000.0;
                self.chunk_ms = self.chunk_ms.max(ms);
                self.chunk_total = (self.chunk_total.0 + ms, self.chunk_total.1 + 1);
                self.queued = Some((sound, secs, m, rest));
            }
        }
        let gain = self.settings.gain(self.settings.music);
        if (gain - self.music_gain).abs() > 1e-3 {
            self.music_gain = gain;
            for s in &self.playing {
                set_sound_volume(s, gain);
            }
        }
        self.music_clock -= dt;
        if self.music_clock > 0.0 {
            return;
        }
        let Some((sound, secs, m, rest)) = self.queued.take() else { return };
        if let Some(s) = sound {
            play_sound(&s, PlaySoundParams { looped: false, volume: gain });
            self.played += 1;
            self.playing.push_back(s);
            // bars don't overlap: the one before last has ended
            while self.playing.len() > 2 {
                self.playing.pop_front();
            }
        }
        self.mood = m;
        self.resting = rest;
        // keep to the ideal schedule, so each bar meets the mixer buffer
        // where the last one ends; after a stall, start afresh
        self.music_clock = if self.music_clock < -0.25 { secs } else { self.music_clock + secs };
        let _ = link.ask.send(());
    }
}

/// Samples the visible tiles.
fn scan(world: &World, cam: &Camera) -> View {
    let g = &world.grid;
    let (x0, y0, x1, y1) = cam.view_tiles(0);
    let (x0, y0) = (x0.max(0), y0.max(0));
    let (x1, y1) = (x1.min(g.w - 1), y1.min(g.h - 1));
    if x1 < x0 || y1 < y0 {
        return View::default();
    }
    let area = ((x1 - x0 + 1) * (y1 - y0 + 1)) as f32;
    let stride = (area / 2500.0).sqrt().ceil().max(1.0) as usize;
    let (mut n, mut water, mut high, mut forest, mut fires) = (0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32);
    for y in (y0..=y1).step_by(stride) {
        for x in (x0..=x1).step_by(stride) {
            let i = g.idx(x, y);
            n += 1.0;
            match g.terrain_i(i) {
                Terrain::Deep | Terrain::Shallow => water += 1.0,
                Terrain::Mountain | Terrain::Peak => high += 1.0,
                Terrain::Hills => high += 0.4,
                _ => {}
            }
            if g.flora[i] == Flora::Tree {
                forest += 1.0;
            }
            if g.fire[i] > 0 {
                fires += 1.0;
            }
        }
    }
    let n = n.max(1.0);
    View { water: water / n, high: high / n, forest: forest / n, fires: fires * (stride * stride) as f32 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_survive_a_round_trip() {
        let s = Settings { master: 0.5, music: 0.25, effects: 1.0, ambience: 0.0, muted: true, fps: 30, autosave: 20 };
        assert_eq!(Settings::parse(&s.to_text()), s);
        // junk and missing lines fall back to the defaults
        let d = Settings::parse("general abc\nnada 3\n");
        assert_eq!(d, Settings::default());
        // only the offered frame caps are taken
        assert_eq!(Settings::parse("fotogramas 0\n").fps, 0);
        assert_eq!(Settings::parse("fotogramas 45\n").fps, 60);
        assert_eq!(Settings::parse("autoguardado 0\n").autosave, 0);
    }

    #[test]
    fn a_volume_for_the_session_is_not_kept() {
        let session = Settings { master: 0.0, ..Settings::default() };
        assert_eq!(session.lasting(Some((0.0, 0.8))).master, 0.8);
        // unless the player moves the slider
        let moved = Settings { master: 0.3, ..session };
        assert_eq!(moved.lasting(Some((0.0, 0.8))).master, 0.3);
        assert_eq!(moved.lasting(None).master, 0.3);
    }

    #[test]
    fn muting_silences_every_channel() {
        let mut s = Settings::default();
        assert!(s.gain(s.music) > 0.0);
        s.muted = true;
        assert_eq!(s.gain(s.effects), 0.0);
    }
}
