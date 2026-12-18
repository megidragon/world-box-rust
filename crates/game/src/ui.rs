//! Pixel-art interface: top bar, toolbar, inspector, realm list, chronicle
//! toasts, city labels and dialogs. Immediate mode: drawn and hit-tested in
//! the same pass, every frame.

use macroquad::prelude::*;
mod new_world;
mod tales;
pub use new_world::Draft;

use orbis_sim::bestiary;
use orbis_sim::blight;
use orbis_sim::body::{self, State};
use orbis_sim::geology::{self, MINERALS, Mineral};
use orbis_sim::nature::{self, Nature};
use orbis_sim::plots;
use orbis_sim::smithy::{self, Item, Quality};
use orbis_sim::era::{self, ERAS};
use orbis_sim::laws::{LAWS, Law, Laws};
use orbis_sim::civ::{self, BuildingKind, TIER_NAMES};
use orbis_sim::defense::{ARMOURS, WALLS, WEAPONS};
use orbis_sim::sea::{self, Mission, Voyage};
use orbis_sim::politics;
use orbis_sim::trade;
use orbis_sim::religion::{self, Tenet};
use orbis_sim::society::{self, Custom};
use orbis_sim::genetics::{self, Lineage};
use orbis_sim::heart;
use orbis_sim::magic::{self, Stance};
use orbis_sim::books::{self, Book, Genre, Volume};
use orbis_sim::relics::{self, Place, Relic};
use orbis_sim::tongue;
use orbis_sim::traits::{self, Group, Tone, Trait};
use orbis_sim::{DAYS_PER_YEAR, TICKS_PER_DAY, TICKS_PER_YEAR};
use orbis_sim::events::LogKind;
use orbis_sim::species::{self, Kind};
use orbis_sim::terrain::Terrain;
use orbis_sim::unit::{Job, Task, Work};
use orbis_sim::war::{self, Stage};

use crate::art::Art;
use crate::game::{Game, SPEEDS, Selection, era_label};
use crate::saves::{self, Slot};
use crate::palette::{col, col_a, ui};
use crate::scene::{draw_standard, team_color};
use crate::text;
use crate::tools::{Category, Icon};

/// Height of a category tab, side of a power button and the pitch of their
/// grid, in art pixels.
const TAB_H: f32 = 16.0;
const TOOL: f32 = 24.0;
const STEP: f32 = TOOL + 2.0;
/// Where the panels that hang under the top row begin, on each side.
const TOP_LEFT: f32 = 30.0;
const TOP_RIGHT: f32 = 22.0;

/// The powers dock, measured in screen pixels.
struct Dock {
    cols: usize,
    h: f32,
    grid_x: f32,
    /// Width of the description, or nothing when there is no room for it.
    desc_w: f32,
    map: Option<(f32, f32)>,
}

struct Ctx {
    s: f32,
    mouse: Vec2,
    pressed: bool,
    over: bool,
    /// A button was clicked this frame (for the click sound).
    clicked: std::cell::Cell<bool>,
}

impl Ctx {
    fn hit(&self, r: Rect) -> bool {
        r.contains(self.mouse)
    }

    /// A click outside `r` that no button took: it closes a dialog. The
    /// click that opens a dialog from the top bar is not one of these.
    fn outside(&self, r: Rect) -> bool {
        self.pressed && !self.hit(r) && !self.clicked.get()
    }

    fn claim(&mut self, r: Rect) {
        if self.hit(r) {
            self.over = true;
        }
    }
}

fn outline(r: Rect, t: f32, c: Color) {
    draw_rectangle(r.x, r.y, r.w, t, c);
    draw_rectangle(r.x, r.y + r.h - t, r.w, t, c);
    draw_rectangle(r.x, r.y, t, r.h, c);
    draw_rectangle(r.x + r.w - t, r.y, t, r.h, c);
}

fn panel(r: Rect, s: f32) {
    draw_rectangle(r.x, r.y + r.h, r.w, s, col_a(ui::SHADOW, 0.45));
    draw_rectangle(r.x, r.y, r.w, r.h, col(ui::BG));
    outline(r, s, col(ui::EDGE));
    draw_rectangle(r.x + s, r.y + s, r.w - 2.0 * s, s, col(ui::LIT));
    draw_rectangle(r.x + s, r.y + r.h - 2.0 * s, r.w - 2.0 * s, s, col(ui::SHADE));
}

/// Button frame; returns (hovered, clicked).
fn button(cx: &Ctx, r: Rect, active: bool) -> (bool, bool) {
    let hovered = cx.hit(r);
    let (bg, lit) = if active {
        (ui::GOLD_BG, ui::GOLD_LIT)
    } else if hovered {
        (ui::BG3, ui::HILITE)
    } else {
        (ui::BG2, ui::BTN_LIT)
    };
    draw_rectangle(r.x, r.y, r.w, r.h, col(bg));
    draw_rectangle(r.x + cx.s, r.y + cx.s, r.w - 2.0 * cx.s, cx.s, col(lit));
    draw_rectangle(r.x + cx.s, r.y + r.h - 2.0 * cx.s, r.w - 2.0 * cx.s, cx.s, col(if active { ui::SHADE } else { ui::BTN_SHADE }));
    outline(r, cx.s, col(if active { ui::ACCENT } else { ui::EDGE }));
    let clicked = hovered && cx.pressed;
    if clicked {
        cx.clicked.set(true);
    }
    (hovered, clicked)
}

fn text_button(cx: &Ctx, art: &Art, label: &str, x: f32, y: f32, h: f32, active: bool) -> (Rect, bool) {
    padded_button(cx, art, label, x, y, h, active, 4.0)
}

/// A text button with `pad` art pixels on each side of the label.
#[allow(clippy::too_many_arguments)]
fn padded_button(cx: &Ctx, art: &Art, label: &str, x: f32, y: f32, h: f32, active: bool, pad: f32) -> (Rect, bool) {
    let s = cx.s;
    let w = text::width(art, label, s) + 2.0 * pad * s;
    let r = Rect::new(x, y, w, h);
    let (_, clicked) = button(cx, r, active);
    let c = if active { col(ui::ACCENT) } else { col(ui::TEXT) };
    text::draw(art, label, x + pad * s, y + ((h - 7.0 * s) / 2.0).floor(), s, c);
    (r, clicked)
}

fn kind_color(k: LogKind) -> u32 {
    match k {
        LogKind::War => ui::RED,
        LogKind::Peace => ui::GREEN,
        LogKind::Civ => ui::ACCENT,
        LogKind::Disaster => 0xf08a3a,
        LogKind::Death => 0x9a94a8,
        LogKind::Info => ui::BLUE,
        LogKind::Era => 0xc8a0f0,
        LogKind::Life => LIFE,
        LogKind::Faith => FAITH,
        LogKind::Letters => LETTERS,
        LogKind::Arcane => ARCANE,
    }
}

/// Colour of lineages and other matters of life.
const LIFE: u32 = 0x6ad0b0;
/// Colour of faiths in the chronicle and their dogmas.
const FAITH: u32 = 0xf0d070;
/// Languages and books.
const LETTERS: u32 = 0xe0b48a;
/// Magic and those who have it.
const ARCANE: u32 = 0xb0a0ff;
const GOLD: u32 = 0xf2c84a;
/// Plots and those who hatch them.
const PLOT: u32 = 0xc890e0;
const LORE_COLOR: u32 = 0x9ad0f0;

/// From red to green, how well someone feels.
fn mood_color(mood: i8) -> u32 {
    match mood {
        ..=-50 => 0xe05050,
        -49..=-15 => 0xe0a060,
        -14..=19 => 0xd8d0b8,
        20..=49 => 0xa8d870,
        _ => 0x70e080,
    }
}

const WONDER: u32 = 0xf0d890;

/// The spine of each kind of book.
fn genre_color(g: Genre) -> u32 {
    match g {
        Genre::Chronicle => 0xc8503e,
        Genre::Treatise => 0x5a8ad0,
        Genre::Poems => 0xd880b0,
        Genre::Sacred => FAITH,
        Genre::Travels => 0x60b088,
        Genre::Tales => 0xa880d8,
    }
}

/// "A, B y C".
/// What is proper to a realm's name: "Valdor", of "Reino de Valdor".
fn proper(name: &str) -> &str {
    name.rsplit_once(" de ").map_or(name, |n| n.1)
}

fn listed(names: &[&str]) -> String {
    match names {
        [most @ .., last] if !most.is_empty() => {
            let low = last.to_lowercase();
            let and = if low.starts_with('i') || low.starts_with("hi") { "e" } else { "y" };
            format!("{} {and} {last}", most.join(", "))
        }
        _ => names.concat(),
    }
}

fn capitalise(t: &str) -> String {
    let mut c = t.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}

fn tone_color(t: Tone) -> u32 {
    match t {
        Tone::Good => ui::GREEN,
        Tone::Bad => ui::RED,
        Tone::Mixed => 0xe0b050,
        Tone::Neutral => 0xb8b0c8,
    }
}

const CHIP_H: f32 = 10.0;
const CHIP_ROW: f32 = 11.0;

/// A labelled tag in the inspector with an explanation on hover.
#[derive(Clone, Copy)]
struct Chip {
    label: &'static str,
    color: u32,
    /// Kind of tag, shown next to the label in the tooltip.
    kind: &'static str,
    desc: &'static str,
}

fn trait_chip(t: Trait) -> Chip {
    let i = t.info();
    Chip { label: i.name, color: tone_color(i.tone), kind: i.group.name(), desc: i.desc }
}

fn custom_chip(c: Custom) -> Chip {
    let i = c.info();
    Chip { label: i.name, color: 0xb8a0e8, kind: "Costumbre", desc: i.desc }
}

fn tenet_chip(t: Tenet) -> Chip {
    let i = t.info();
    Chip { label: i.name, color: FAITH, kind: "Dogma", desc: i.desc }
}

fn state_chip(s: State) -> Chip {
    let i = s.info();
    Chip { label: i.name, color: i.color, kind: "Estado", desc: i.desc }
}

fn nature_chip(n: Nature) -> Chip {
    let i = n.info();
    Chip { label: i.name, color: LIFE, kind: "Naturaleza del linaje", desc: i.desc }
}

/// Colour of a forged piece by how well it came out.
fn quality_color(q: Quality) -> u32 {
    match q {
        Quality::Crude => 0xa89a8a,
        Quality::Common => ui::TEXT,
        Quality::Fine => 0x9ad070,
        Quality::Superb => 0x70b0ff,
        Quality::Masterly => GOLD,
    }
}

/// "espada de acero buena (40 golpes)".
fn item_line(i: &Item) -> String {
    let mut s = i.title();
    if i.kills > 0 {
        s.push_str(&format!(", {} {}", i.kills, if i.kills == 1 { "muerte" } else { "muertes" }));
    }
    s
}

/// Lays chips out in rows: (chip, x offset, row, width).
fn chip_layout(art: &Art, chips: &[Chip], s: f32, max_w: f32) -> Vec<(Chip, f32, usize, f32)> {
    let mut out = Vec::new();
    let (mut x, mut row) = (0.0, 0);
    for &c in chips {
        let w = text::width(art, c.label, s) + 6.0 * s;
        if x > 0.0 && x + w > max_w {
            x = 0.0;
            row += 1;
        }
        out.push((c, x, row, w));
        x += w + 2.0 * s;
    }
    out
}

fn article(species: u8) -> &'static str {
    if species::def(species).fem { "las" } else { "los" }
}

/// A line in a history chart.
struct Series {
    name: String,
    color: Color,
    values: Vec<f32>,
}

/// Rounds a chart's top up to 1, 2 or 5 times a power of ten.
fn nice_top(max: f32) -> f32 {
    let max = max.max(1.0);
    let p = 10f32.powf(max.log10().floor());
    [1.0, 2.0, 5.0, 10.0].iter().map(|m| m * p).find(|&v| v >= max).unwrap_or(10.0 * p)
}

/// Draws a line chart; returns the data index under the mouse, if any.
fn line_chart(cx: &Ctx, art: &Art, r: Rect, years: &[u32], series: &[Series]) -> Option<usize> {
    let s = cx.s;
    draw_rectangle(r.x, r.y, r.w, r.h, col(ui::SHADOW));
    outline(r, s, col(ui::BORDER));
    let n = years.len();
    if n < 2 {
        let msg = "Aún no hay historia: deja pasar algún año";
        text::draw(art, msg, r.x + (r.w - text::width(art, msg, s)) / 2.0, r.y + r.h / 2.0 - 4.0 * s, s, col(ui::DIM));
        return None;
    }
    let top = nice_top(series.iter().flat_map(|se| se.values.iter().copied()).fold(0.0, f32::max));
    let pad_l = text::width(art, &format!("{top}"), s) + 8.0 * s;
    let plot = Rect::new(r.x + pad_l, r.y + 6.0 * s, r.w - pad_l - 6.0 * s, r.h - 20.0 * s);
    for f in [0.0f32, 0.5, 1.0] {
        let y = (plot.y + plot.h * (1.0 - f)).round();
        draw_rectangle(plot.x, y, plot.w, s.max(1.0), col_a(ui::BORDER, if f == 0.0 { 1.0 } else { 0.5 }));
        let label = format!("{}", (top * f).round());
        text::draw(art, &label, plot.x - text::width(art, &label, s) - 4.0 * s, y - 3.0 * s, s, col(ui::DIM));
    }
    for (k, i) in [0, n / 2, n - 1].into_iter().enumerate() {
        let label = format!("año {}", years[i]);
        let x = plot.x + plot.w * i as f32 / (n - 1) as f32 - [0.0, 0.5, 1.0][k] * text::width(art, &label, s);
        text::draw(art, &label, x, plot.y + plot.h + 4.0 * s, s, col(ui::DIM));
    }
    let at = |i: usize, v: f32| (plot.x + plot.w * i as f32 / (n - 1) as f32, plot.y + plot.h * (1.0 - v / top));
    for se in series {
        for i in 1..n.min(se.values.len()) {
            let (x0, y0) = at(i - 1, se.values[i - 1]);
            let (x1, y1) = at(i, se.values[i]);
            draw_line(x0, y0, x1, y1, (1.5 * s).max(1.0), se.color);
        }
    }
    if !cx.hit(plot) {
        return None;
    }
    let i = (((cx.mouse.x - plot.x) / plot.w) * (n - 1) as f32).round().clamp(0.0, (n - 1) as f32) as usize;
    let x = at(i, 0.0).0.round();
    draw_rectangle(x, plot.y, s.max(1.0), plot.h, col_a(ui::HILITE, 0.6));
    Some(i)
}

/// Lineages of a species, depth-first from its root: (id, depth).
fn lineage_tree(all: &[Lineage], species: u8) -> Vec<(u32, usize)> {
    fn walk(all: &[Lineage], id: u32, depth: usize, out: &mut Vec<(u32, usize)>) {
        out.push((id, depth));
        for child in all.iter().filter(|l| l.parent == Some(id)) {
            walk(all, child.id, depth + 1, out);
        }
    }
    let mut out = Vec::new();
    walk(all, genetics::root(all, species), 0, &mut out);
    out
}

/// Where a lineage comes from and what sets it apart.
fn describe_lineage(all: &[Lineage], l: &Lineage) -> String {
    let mut out = match l.parent.and_then(|p| all.get(p as usize)) {
        Some(p) => format!("Surgió en el año {} en {}, a partir de {} {}.", l.founded / DAYS_PER_YEAR, l.place, article(l.species), p.name),
        None => "Linaje original de la especie.".to_string(),
    };
    let own: Vec<&str> = traits::iter(l.signature).map(|t| t.info().name).collect();
    if !own.is_empty() {
        out.push_str(&format!(" Rasgos propios: {}.", own.join(", ")));
    }
    if l.peak > 0 {
        out.push_str(&format!(" Llegó a tener {} miembros.", l.peak));
    }
    out
}

fn terrain_swatch(t: Terrain) -> (u32, u32) {
    match t {
        Terrain::Deep => (0x1e4a82, 0x3a6aa6),
        Terrain::Shallow => (0x4494c0, 0x8ad0e0),
        Terrain::Sand => (0xe0cf8f, 0xc8b070),
        Terrain::Land => (0x69a440, 0x4f8a30),
        Terrain::Hills => (0x7a8a48, 0x5a6a34),
        Terrain::Mountain => (0x8a8078, 0x625a54),
        Terrain::Peak => (0xf0f4f7, 0xb0bccc),
    }
}

fn draw_icon(game: &Game, icon: Icon, r: Rect, s: f32) {
    draw_icon_k(game, icon, r, s, s)
}

/// The same, with plain icons drawn `k` screen pixels to the art pixel.
fn draw_icon_k(game: &Game, icon: Icon, r: Rect, s: f32, k: f32) {
    let art = &game.art;
    match icon {
        Icon::Sprite(spr) => {
            let (w, h) = art.size(spr);
            art.draw(spr, r.x + ((r.w - w * k) / 2.0).floor(), r.y + ((r.h - h * k) / 2.0).floor(), k, false, WHITE);
        }
        Icon::Big(spr) => {
            let (w, h) = art.size(spr);
            let k = 2.0 * s;
            art.draw(spr, r.x + ((r.w - w * k) / 2.0).floor(), r.y + ((r.h - h * k) / 2.0).floor(), k, false, WHITE);
        }
        Icon::Terrain(t) => {
            let (a, b) = terrain_swatch(t);
            let (x, y, z) = (r.x + 5.0 * s, r.y + 5.0 * s, r.w - 10.0 * s);
            draw_rectangle(x, y, z, z, col(a));
            draw_rectangle(x, y + z - 3.0 * s, z, 3.0 * s, col(b));
            draw_rectangle(x + 2.0 * s, y + 2.0 * s, 2.0 * s, s, col(0xffffff));
            outline(Rect::new(x, y, z, z), s, col(ui::SHADOW));
        }
        Icon::Biome(b) => {
            let (grass, soil) = crate::terrain_view::biome_swatch(b);
            let (x, y, z) = (r.x + 4.0 * s, r.y + 4.0 * s, r.w - 8.0 * s);
            draw_rectangle(x, y, z, z, col(grass));
            draw_rectangle(x, y + z - 3.0 * s, z, 3.0 * s, col(soil));
            outline(Rect::new(x, y, z, z), s, col(ui::SHADOW));
            let tree = art.trees[b as usize][2];
            let (w, h) = art.size(tree);
            art.draw(tree, x + ((z - w * s) / 2.0).floor(), y + z - (h + 2.0) * s, s, false, WHITE);
        }
        Icon::Species(sp) => {
            let ua = art.unit(sp);
            let k = 2.0 * s;
            let (w, h) = art.size(ua.frames[0]);
            let (x, y) = (r.x + ((r.w - w * k) / 2.0).floor(), r.y + ((r.h - h * k) / 2.0).floor());
            art.draw(ua.frames[0], x, y, k, false, WHITE);
            if let Some(m) = ua.masks[0] {
                art.draw(m, x, y, k, false, col(ui::ACCENT));
            }
        }
    }
}

/// Draws a little picture given as rows of '#'.
fn pixels(rows: &[&str], x: f32, y: f32, s: f32, c: Color) {
    for (j, row) in rows.iter().enumerate() {
        for (i, ch) in row.chars().enumerate() {
            if ch == '#' {
                draw_rectangle(x + i as f32 * s, y + j as f32 * s, s, s, c);
            }
        }
    }
}

/// A 7x7 pixel speaker, with sound waves or, when muted, a cross.
fn speaker_icon(x: f32, y: f32, s: f32, muted: bool) {
    const BODY: [&str; 7] = ["...#...", "..##...", "####...", "####...", "####...", "..##...", "...#..."];
    const WAVES: [&str; 7] = [".......", ".....#.", "......#", "......#", "......#", ".....#.", "......."];
    const CROSS: [&str; 7] = [".......", ".......", "....#.#", ".....#.", "....#.#", ".......", "......."];
    pixels(&BODY, x, y, s, col(ui::TEXT));
    if muted {
        pixels(&CROSS, x, y, s, col(ui::RED));
    } else {
        pixels(&WAVES, x, y, s, col(ui::DIM));
    }
}

/// The sun by day (golden at dawn and dusk), the moon by night.
fn clock_icon(x: f32, y: f32, s: f32, hour: f32, darkness: f32) {
    const SUN: [&str; 7] = ["...#...", ".#...#.", "..###..", "#.###.#", "..###..", ".#...#.", "...#..."];
    const MOON: [&str; 7] = ["..###..", ".##....", "##.....", "##.....", "##.....", ".##....", "..###.."];
    if darkness > 0.5 {
        pixels(&MOON, x, y, s, col(0xdfe6f4));
    } else {
        let low = !(7.5..17.5).contains(&hour);
        pixels(&SUN, x, y, s, col(if low { 0xf0a050 } else { 0xf6d860 }));
    }
}

impl Game {
    pub fn draw_ui(&mut self) {
        let s = self.ui_scale;
        let live = self.interactive();
        let (mut mx, mut my) = if live { mouse_position() } else { (-1000.0, -1000.0) };
        let mut pressed = live && is_mouse_button_pressed(MouseButton::Left);
        if let Some((x, y)) = self.opts.click.filter(|_| self.frames == 3) {
            (mx, my, pressed) = (x, y, true);
        }
        let mut cx = Ctx { s, mouse: vec2(mx, my), pressed, over: false, clicked: std::cell::Cell::new(false) };
        self.city_labels(&cx);
        self.war_marks(&cx);
        self.lode_label(&cx);
        self.toasts_ui(&mut cx);
        self.top_bar(&mut cx);
        self.toolbar(&mut cx);
        self.layer_legend(&mut cx);
        self.possession_hud(&mut cx);
        if self.show_kingdoms {
            self.kingdom_list(&mut cx);
        }
        if self.selection != Selection::None {
            self.inspector(&mut cx);
        }
        if self.show_laws {
            self.laws_dialog(&mut cx);
        }
        if self.show_saves {
            self.saves_dialog(&mut cx);
        }
        if self.show_lineages {
            self.lineages_dialog(&mut cx);
        }
        if self.show_stats {
            self.stats_dialog(&mut cx);
        }
        if self.show_achievements {
            self.achievements_dialog(&mut cx);
        }
        if self.show_sound {
            self.sound_dialog(&mut cx);
        }
        if self.show_traits {
            self.traits_dialog(&mut cx);
        }
        if self.show_lore {
            self.lore_dialog(&mut cx);
        }
        if self.show_letters {
            self.letters_dialog(&mut cx);
        }
        if self.show_wars {
            self.wars_dialog(&mut cx);
        }
        if self.show_help {
            self.help(&mut cx);
        }
        if self.show_new_world {
            self.new_world_dialog(&mut cx);
        }
        if self.show_tales {
            self.tales_dialog(&mut cx);
        }
        if self.show_edit {
            self.edit_dialog(&mut cx);
        }
        if self.show_layers {
            self.layers_menu(&mut cx);
        }
        if self.show_menu {
            self.main_menu(&mut cx);
        }
        if self.naming.is_some() {
            self.naming_box(&mut cx);
        }
        self.mouse_over_ui = cx.over;
        if cx.clicked.get() {
            self.audio.play(crate::sounds::Sfx::Click);
        }
    }

    /// What lies under the mouse, when it is a lode.
    fn lode_label(&self, cx: &Ctx) {
        let (wx, wy) = self.cam.screen_to_world(cx.mouse.x, cx.mouse.y);
        let (x, y) = (wx.floor() as i32, wy.floor() as i32);
        if self.mouse_over_ui || !self.world.grid.in_bounds(x, y) {
            return;
        }
        let Some(l) = geology::lode_at(&self.world, self.world.grid.idx(x, y)) else { return };
        let left = if l.left == 1 { "queda 1 carga".to_string() } else { format!("quedan {} cargas", l.left) };
        let label = format!("Veta de {}: {left}", l.mineral.name());
        let s = cx.s;
        let w = text::width(&self.art, &label, s) + 6.0 * s;
        let (sx, sy) = self.cam.world_to_screen(x as f32 + 0.5, y as f32);
        let r = Rect::new((sx - w / 2.0).round(), (sy - 16.0 * s).round(), w, 11.0 * s);
        draw_rectangle(r.x, r.y, r.w, r.h, col_a(ui::BG, 0.9));
        outline(r, s, col(ui::BORDER));
        text::draw(&self.art, &label, r.x + 3.0 * s, r.y + 2.0 * s, s, col(ui::TEXT));
    }

    fn city_labels(&self, cx: &Ctx) {
        let art = &self.art;
        let detailed = self.cam.detailed();
        let ls = if detailed && self.cam.tile_px >= 12.0 { cx.s } else { (cx.s - 1.0).max(1.0) };
        let (x0, y0, x1, y1) = self.cam.view_tiles(4);
        for c in self.world.living_cities() {
            if c.cx < x0 || c.cx > x1 || c.cy < y0 || c.cy > y1 || (!detailed && c.pop < 12 && self.cam.tile_px < 3.0) {
                continue;
            }
            let hall_h = self.world.building(c.hall).filter(|b| b.kind == BuildingKind::Hall).map_or(12.0, |_| match c.tier {
                0 => 10.0,
                1 | 2 => 13.0,
                _ => 13.0,
            });
            let (sx, top) = self.cam.world_to_screen(c.cx as f32 + 0.5, (c.cy + 2) as f32);
            let top = if detailed { top - hall_h * self.cam.tile_px / 4.0 } else { top - 2.0 * self.cam.tile_px };
            let label = format!("{} {}", c.name, c.pop);
            let w = text::width(art, &label, ls) + 6.0 * ls;
            let (x, y) = ((sx - w / 2.0).round(), (top - 12.0 * ls).round());
            let kc = team_color(&self.world, Some(c.kingdom));
            draw_rectangle(x + ls, y + ls, w, 10.0 * ls, col_a(ui::SHADOW, 0.6));
            draw_rectangle(x, y, w, 10.0 * ls, col_a(ui::BG, 0.85));
            draw_rectangle(x, y, 2.0 * ls, 10.0 * ls, kc);
            let capital = self.world.kingdom(c.kingdom).is_some_and(|k| k.capital == Some(c.id));
            let name_c = if capital { col(ui::ACCENT) } else { col(ui::TEXT) };
            let nw = text::draw(art, &c.name, x + 4.0 * ls, y + 2.0 * ls, ls, name_c);
            text::draw(art, &c.pop.to_string(), x + 4.0 * ls + nw + 4.0 * ls, y + 2.0 * ls, ls, col(ui::DIM));
            if c.siege > 0 {
                let p = c.siege_progress().min(1.0);
                draw_rectangle(x, y + 10.0 * ls, w, 2.0 * ls, col(ui::SHADOW));
                draw_rectangle(x, y + 10.0 * ls, w * p, 2.0 * ls, col(ui::RED));
            }
        }
    }

    /// Crossed swords over the battles being fought and, from afar, the
    /// standards of the armies on campaign.
    fn war_marks(&self, cx: &Ctx) {
        let w = &self.world;
        let art = &self.art;
        let now = get_time();
        let on_screen = |x: f32, y: f32| x > -20.0 && y > -20.0 && x < screen_width() + 20.0 && y < screen_height() + 20.0;
        if !self.cam.detailed() {
            let s = (cx.s - 1.0).max(1.0);
            for a in w.warfare.armies.iter().filter(|a| !matches!(a.stage, Stage::Muster)) {
                let Some(g) = a.general.and_then(|g| w.units.get(g)) else { continue };
                let (x, y) = self.cam.world_to_screen(g.x, g.y);
                if on_screen(x, y) {
                    draw_standard(x.round(), y.round(), 11.0, s, team_color(w, Some(a.realm)), now + a.realm as f64);
                }
            }
        }
        for f in w.warfare.fights.iter().filter(|f| f.named) {
            let (x, y) = self.cam.world_to_screen(f.x, f.y);
            if !on_screen(x, y) {
                continue;
            }
            let s = cx.s;
            let bob = ((now * 4.0).sin() * 1.5) as f32;
            let up = if self.cam.detailed() { 5.0 * self.cam.tile_px } else { 14.0 * s };
            let (ix, iy) = ((x - 6.0 * s).round(), (y - up - (12.0 - bob) * s).round());
            for (dx, dy) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
                art.draw(art.icons.war, ix + dx * s, iy + dy * s, s, false, col(ui::SHADOW));
            }
            art.draw(art.icons.war, ix, iy, s, false, WHITE);
            // how many stand on either side
            let (a, b) = (f.here[0].to_string(), f.here[1].to_string());
            let aw = text::width(art, &a, s);
            let (ca, cb) = (crate::palette::kingdom(f.colors[0]), crate::palette::kingdom(f.colors[1]));
            let bw = text::width(art, &b, s);
            let (ly, gap) = (iy + 2.0 * s, 3.0 * s);
            for (t, tx, tw, c) in [(&a, ix - gap - aw - 3.0 * s, aw, ca), (&b, ix + 12.0 * s + gap, bw, cb)] {
                draw_rectangle(tx, ly - 1.0 * s, tw + 3.0 * s, 10.0 * s, col_a(ui::BG, 0.85));
                draw_rectangle(tx, ly + 8.0 * s, tw + 3.0 * s, s, c);
                text::draw(art, t, tx + 2.0 * s, ly, s, col(ui::TEXT));
            }
        }
    }

    /// How the powers dock fits the window and the open category.
    fn dock(&self, s: f32) -> Dock {
        let w = screen_width() / s;
        let grid_x = 73.0;
        let map = self
            .show_minimap
            .then(|| {
                let (gw, gh) = (self.world.grid.w as f32, self.world.grid.h as f32);
                let k = (70.0 / gw).min(50.0 / gh);
                ((gw * k).round(), (gh * k).round())
            })
            .filter(|m| w >= grid_x + 5.0 * STEP + m.0 + 9.0);
        let avail = w - grid_x - 4.0 - map.map_or(0.0, |m| m.0 + 5.0);
        let fit = |room: f32| ((room + 2.0) / STEP).floor().max(1.0) as usize;
        // two rows hold the longest category in twelve columns: when those
        // and the description fit side by side, both go in
        let with_desc = fit(avail - 105.0);
        let cols = if with_desc >= 12 { with_desc.min(13) } else { fit(avail).min(13) };
        let rows = self.cats[self.cat].tools.len().div_ceil(cols).max(2);
        let left = avail - cols as f32 * STEP - 3.0;
        Dock {
            cols,
            h: (6.0 + rows as f32 * STEP - 2.0 + 5.0) * s,
            grid_x: grid_x * s,
            desc_w: if left >= 80.0 { left * s } else { 0.0 },
            map: map.map(|m| (m.0 * s, m.1 * s)),
        }
    }

    /// How much of the foot of the window the dock and its tabs take.
    pub(super) fn bottom_h(&self, s: f32) -> f32 {
        self.dock(s).h + TAB_H * s
    }

    fn top_bar(&mut self, cx: &mut Ctx) {
        let s = cx.s;
        let sw = screen_width();
        let (m, h) = (4.0 * s, 14.0 * s);
        let art = &self.art;

        // the menus hang from the right corner
        let labels = [("Menú", self.show_menu), ("Leyes", self.show_laws), ("Reinos", self.show_kingdoms), ("Crónicas", self.show_tales)];
        let mut rx = sw - m;
        let mut clicked = None;
        for (i, (label, active)) in labels.into_iter().enumerate() {
            rx -= text::width(art, label, s) + 12.0 * s;
            let (r, c) = padded_button(cx, art, label, rx, m, h, active, 6.0);
            cx.claim(r);
            if c {
                clicked = Some(i);
            }
            if i == 0 {
                self.layers_anchor = r.x + r.w;
            }
            rx -= 2.0 * s;
        }
        let limit = rx - 2.0 * s;

        // the date: the year writ large, the season and its day, and the age
        let year = format!("Año {}", self.world.year());
        let yw = text::width(art, &year, 2.0 * s);
        let into_year = self.world.tick % TICKS_PER_YEAR;
        let season = orbis_sim::season::of(&self.world);
        let day = match season {
            Some(_) => into_year % orbis_sim::season::LENGTH / TICKS_PER_DAY + 1,
            None => into_year / TICKS_PER_DAY + 1,
        };
        let day = format!("día {day}");
        let age = era::def(self.world.era.era);
        let first = 10.0 * s + season.map_or(0.0, |n| text::width(art, n.name(), s) + 4.0 * s) + text::width(art, &day, s);
        let dr = Rect::new(m, m, 5.0 * s + yw + 6.0 * s + first.max(text::width(art, age.name, s)) + 6.0 * s, 22.0 * s);
        cx.claim(dr);
        panel(dr, s);
        text::draw(art, &year, dr.x + 5.0 * s, dr.y + 4.0 * s, 2.0 * s, col(ui::ACCENT));
        let tx = dr.x + 5.0 * s + yw + 6.0 * s;
        clock_icon(tx, dr.y + 3.0 * s, s, self.sky.hour, self.sky.darkness());
        let mut x = tx + 10.0 * s;
        if let Some(n) = season {
            x += text::draw(art, n.name(), x, dr.y + 3.0 * s, s, col(n.color())) + 4.0 * s;
        }
        text::draw(art, &day, x, dr.y + 3.0 * s, s, col(ui::DIM));
        text::draw(art, age.name, tx, dr.y + 12.0 * s, s, col(age.color));

        // the world at a glance: as many chips as fit, without their names
        // when the window is narrow
        let stats = [
            (Icon::Species(species::HUMAN), "Población", self.world.sapient_population()),
            (Icon::Sprite(art.icons.border), "Ciudades", self.world.living_cities().count() as u32),
            (Icon::Sprite(art.icons.promote), "Reinos", self.world.living_kingdoms().count() as u32),
            (Icon::Sprite(art.icons.war), "Guerras", self.world.wars.len() as u32),
        ];
        let x0 = dr.x + dr.w + 6.0 * s;
        let chip_w = |label: &str, v: u32, named: bool| {
            17.0 * s + text::width(art, &v.to_string(), s) + if named { 3.0 * s + text::width(art, label, s) } else { 0.0 } + 5.0 * s
        };
        let named = x0 + stats.iter().map(|&(_, l, v)| chip_w(l, v, true) + 2.0 * s).sum::<f32>() <= limit;
        let mut x = x0;
        for (icon, label, v) in stats {
            let w = chip_w(label, v, named);
            if x + w > limit {
                break;
            }
            let r = Rect::new(x, m, w, h);
            cx.claim(r);
            panel(r, s);
            draw_icon(self, icon, Rect::new(x + 3.0 * s, m + s, 12.0 * s, 12.0 * s), s);
            let c = if label == "Guerras" && v > 0 { col(0xff9a8c) } else { col(ui::TEXT) };
            let nx = x + 17.0 * s;
            let nw = text::draw(art, &v.to_string(), nx, m + 4.0 * s, s, c);
            if named {
                text::draw(art, label, nx + nw + 3.0 * s, m + 4.0 * s, s, col(ui::DIM));
            }
            x += w + 2.0 * s;
        }
        // when the world cannot keep up with the chosen speed, say how fast
        // it really goes
        let (perf, perf_c) = match self.lagging {
            Some(days) => (format!("real x{:.0}", days.max(1.0)), col(ui::RED)),
            None => (format!("{:.1} ms", self.sim_ms), col_a(ui::TEXT, 0.7)),
        };
        let pw = text::width(art, &perf, s) + 6.0 * s;
        if x + 2.0 * s + pw <= limit {
            draw_rectangle(x + 2.0 * s, m + 2.0 * s, pw, 10.0 * s, col_a(ui::EDGE, 0.6));
            text::draw(art, &perf, x + 5.0 * s, m + 4.0 * s, s, perf_c);
        }

        match clicked {
            Some(0) => {
                self.show_layers = false;
                self.show_menu = !self.show_menu;
            }
            // one dialog at a time: opening one from the bar closes the rest
            Some(1) => {
                let was = self.show_laws;
                self.close_dialogs();
                self.show_laws = !was;
            }
            Some(2) => self.show_kingdoms = !self.show_kingdoms,
            Some(3) => {
                let was = self.show_tales;
                self.close_dialogs();
                if !was {
                    self.plot_realm = None;
                    self.show_tales = true;
                }
            }
            _ => {}
        }
    }

    /// Everything that is not worth a button of its own on the top row.
    fn main_menu(&mut self, cx: &mut Ctx) {
        let s = cx.s;
        let items = [
            ("Capas del mapa", self.show_layers),
            ("Historia", self.show_stats),
            ("Linajes", self.show_lineages),
            ("Logros", self.show_achievements),
            ("Partidas", self.show_saves),
            ("Nuevo mundo", self.show_new_world),
            ("Sonido", self.show_sound),
            ("Ayuda", self.show_help),
        ];
        let w = 96.0 * s;
        let r = Rect::new((self.layers_anchor - w).max(4.0 * s), TOP_RIGHT * s, w, 5.0 * s + items.len() as f32 * 13.0 * s);
        cx.claim(r);
        panel(r, s);
        let mut pick = None;
        for (k, (label, on)) in items.into_iter().enumerate() {
            let b = Rect::new(r.x + 3.0 * s, r.y + 3.0 * s + k as f32 * 13.0 * s, w - 6.0 * s, 12.0 * s);
            let (_, c) = button(cx, b, on);
            text::draw(&self.art, label, b.x + 5.0 * s, b.y + 2.0 * s, s, col(if on { ui::ACCENT } else { ui::TEXT }));
            if k == 6 {
                let a = &self.audio.settings;
                speaker_icon(b.x + b.w - 11.0 * s, b.y + 2.5 * s, s, a.muted || a.master == 0.0);
            }
            if c {
                pick = Some((k, on));
            }
        }
        if let Some((k, was_open)) = pick {
            self.close_dialogs();
            if !was_open {
                match k {
                    0 => self.show_layers = true,
                    1 => self.show_stats = true,
                    2 => self.toggle_lineages(),
                    3 => self.show_achievements = true,
                    4 => self.open_saves(),
                    5 => self.open_new_world(),
                    6 => self.show_sound = true,
                    _ => self.show_help = true,
                }
            }
        } else if cx.outside(r) {
            self.show_menu = false;
        }
    }

    fn toolbar(&mut self, cx: &mut Ctx) {
        let s = cx.s;
        let (sw, sh) = (screen_width(), screen_height());
        let d = self.dock(s);
        let bar = Rect::new(0.0, sh - d.h, sw, d.h);
        cx.claim(bar);
        let tab_y = bar.y - TAB_H * s + s;
        let tab_w = |c: &Category, on: bool| if on { 22.0 * s + text::width(&self.art, c.name, s) } else { 18.0 * s };
        let tabs_w: f32 = self.cats.iter().enumerate().map(|(i, c)| tab_w(c, i == self.cat) + s).sum();

        // the clock sits on the dock, to the right of the tabs; above them
        // when the window is too narrow for both
        let speed_w = |i: usize| text::width(&self.art, SPEEDS[i].0, s) + 8.0 * s;
        let pause_w = text::width(&self.art, "Reanudar", s) + 10.0 * s;
        let clock_w = 4.0 * s + pause_w + (0..SPEEDS.len()).map(|i| speed_w(i) + s).sum::<f32>();
        let raised = 4.0 * s + tabs_w + 6.0 * s + clock_w + 4.0 * s > sw;
        let clock = Rect::new(sw - 4.0 * s - clock_w, bar.y - 20.0 * s - if raised { TAB_H * s + s } else { 0.0 }, clock_w, 18.0 * s);
        cx.claim(clock);
        panel(clock, s);
        let (mut x, y) = (clock.x + 2.0 * s, clock.y + 2.0 * s);
        let pr = Rect::new(x, y, pause_w, 14.0 * s);
        let (_, pause_click) = button(cx, pr, self.paused);
        let pause_label = if self.paused { "Reanudar" } else { "Pausa" };
        let px = pr.x + ((pause_w - text::width(&self.art, pause_label, s)) / 2.0).floor();
        text::draw(&self.art, pause_label, px, y + 3.0 * s, s, col(if self.paused { ui::ACCENT } else { ui::TEXT }));
        x += pause_w + s;
        let mut speed_click = None;
        for (i, speed) in SPEEDS.iter().enumerate() {
            let (r, c) = text_button(cx, &self.art, speed.0, x, y, 14.0 * s, !self.paused && self.speed == i);
            if c {
                speed_click = Some(i);
            }
            x += r.w + s;
        }
        if let Some(i) = speed_click {
            self.speed = i;
            self.paused = false;
        }
        if pause_click {
            self.paused = !self.paused;
        }

        // the dock, and the tabs that stand on it: the open one is part of it
        draw_rectangle(bar.x, bar.y, bar.w, bar.h, col(ui::DOCK));
        draw_rectangle(0.0, bar.y, sw, s, col(ui::EDGE));
        draw_rectangle(0.0, bar.y + s, sw, s, col(ui::LIT));
        let mut x = 4.0 * s;
        let mut tab_click = None;
        let mut tab_tip: Option<(&'static str, Rect)> = None;
        for (i, c) in self.cats.iter().enumerate() {
            let on = i == self.cat;
            let w = tab_w(c, on);
            let r = if on { Rect::new(x, tab_y, w, TAB_H * s + s) } else { Rect::new(x, tab_y + 2.0 * s, w, TAB_H * s - 3.0 * s) };
            let hov = cx.hit(r);
            cx.claim(r);
            let fill = if on {
                ui::DOCK
            } else if hov {
                ui::BG3
            } else {
                ui::BG
            };
            draw_rectangle(r.x, r.y, r.w, r.h, col(fill));
            let side = if on { TAB_H * s } else { r.h };
            draw_rectangle(r.x, r.y, r.w, s, col(ui::EDGE));
            draw_rectangle(r.x, r.y, s, side, col(ui::EDGE));
            draw_rectangle(r.x + r.w - s, r.y, s, side, col(ui::EDGE));
            draw_rectangle(r.x + s, r.y + s, r.w - 2.0 * s, s, col(if on { ui::LIT } else { ui::BORDER }));
            draw_icon(self, c.icon, Rect::new(r.x + 3.0 * s, r.y + if on { 3.0 * s } else { 2.0 * s }, 12.0 * s, 12.0 * s), s);
            if on {
                text::draw(&self.art, c.name, r.x + 18.0 * s, r.y + 5.0 * s, s, col(ui::ACCENT));
            } else if hov {
                tab_tip = Some((c.name, r));
                if cx.pressed {
                    cx.clicked.set(true);
                    tab_click = Some(i);
                }
            }
            x += w + s;
        }
        if let Some(i) = tab_click {
            self.cat = i;
        }

        // the looking glass and the brush
        let y0 = bar.y + 6.0 * s;
        let bs = TOOL * s;
        let ks = (1.5 * s).floor().max(1.0);
        let inspect = Rect::new(4.0 * s, y0, bs, bs);
        let (hov, clicked) = button(cx, inspect, self.tool.is_none());
        draw_icon_k(self, Icon::Sprite(self.art.icons.inspect), inspect, s, ks);
        const LOOK: (&str, &str) = ("Inspeccionar", "Haz clic en una criatura o una ciudad para ver sus detalles. Atajo: Esc.");
        let mut tip: Option<(&'static str, &'static str, Rect)> = None;
        if hov {
            tip = Some((LOOK.0, LOOK.1, inspect));
        }
        if clicked {
            self.tool = None;
        }
        text::draw(&self.art, "Pincel", 33.0 * s, y0 + 3.0 * s, s, col(ui::DIM));
        text::draw(&self.art, &self.brush.to_string(), 33.0 * s, y0 + 13.0 * s, s, col(ui::TEXT));
        let minus = Rect::new(4.0 * s, y0 + STEP * s, 31.0 * s, bs);
        let plus = Rect::new(37.0 * s, y0 + STEP * s, 31.0 * s, bs);
        let (_, m) = button(cx, minus, false);
        text::draw(&self.art, "-", minus.x + 14.0 * s, minus.y + 9.0 * s, s, col(ui::TEXT));
        let (_, p) = button(cx, plus, false);
        text::draw(&self.art, "+", plus.x + 13.0 * s, plus.y + 9.0 * s, s, col(ui::TEXT));
        if p {
            self.brush = (self.brush + 1).min(12);
        }
        if m {
            self.brush = (self.brush - 1).max(1);
        }
        draw_rectangle(70.0 * s, y0, s, d.h - 11.0 * s, col(ui::EDGE));

        // the powers of the open category
        let mut tool_click = None;
        for (i, t) in self.cats[self.cat].tools.iter().enumerate() {
            let r = Rect::new(d.grid_x + (i % d.cols) as f32 * STEP * s, y0 + (i / d.cols) as f32 * STEP * s, bs, bs);
            let (hov, clicked) = button(cx, r, self.tool == Some((self.cat, i)));
            draw_icon_k(self, t.icon, r, s, ks);
            if hov {
                tip = Some((t.name, t.desc, r));
            }
            if clicked {
                tool_click = Some(i);
            }
        }
        if let Some(i) = tool_click {
            self.tool = Some((self.cat, i));
        }

        // what the power under the mouse does, or else the one in hand
        let mut told = false;
        if d.desc_w > 0.0 {
            let r = Rect::new(d.grid_x + d.cols as f32 * STEP * s + 3.0 * s, y0, d.desc_w, d.h - 11.0 * s);
            draw_rectangle(r.x, r.y, r.w, r.h, col(ui::WELL));
            outline(r, s, col(ui::EDGE));
            let (name, desc, mine) = match (tip, self.current_tool()) {
                (Some((n, t, _)), _) => (n, t, n != LOOK.0),
                (None, Some(t)) => (t.name, t.desc, true),
                (None, None) => (LOOK.0, LOOK.1, false),
            };
            let art = &self.art;
            let nw = text::draw(art, name, r.x + 5.0 * s, r.y + 4.0 * s, s, col(ui::ACCENT));
            let cat = self.cats[self.cat].name;
            let cw = text::width(art, cat, s);
            if mine && nw + cw + 16.0 * s <= r.w {
                text::draw(art, cat, r.x + r.w - cw - 5.0 * s, r.y + 4.0 * s, s, col(ui::DIM));
            }
            let lines = text::wrap(art, desc, s, r.w - 10.0 * s);
            let room = (((r.h - 17.0 * s) / (9.0 * s)).floor() as usize).max(1);
            told = lines.len() <= room;
            for (k, l) in lines.iter().take(room).enumerate() {
                let cut = k + 1 == room && lines.len() > room;
                let l = if cut { format!("{}…", l.trim_end_matches(['.', ',', ' '])) } else { l.clone() };
                text::draw(art, &l, r.x + 5.0 * s, r.y + 15.0 * s + k as f32 * 9.0 * s, s, col(ui::TEXT));
            }
        }
        if let Some((mw, mh)) = d.map {
            let r = Rect::new(sw - 4.0 * s - mw, y0 + ((d.h - 11.0 * s - mh) / 2.0).floor(), mw, mh);
            self.minimap(cx, r);
        }

        // a floating note for what the dock has no room to tell
        let note = match (tip, tab_tip) {
            (Some((name, desc, r)), _) if !told => Some((name, desc, r)),
            (_, Some((name, r))) => Some((name, "", r)),
            _ => None,
        };
        if let Some((name, desc, r)) = note {
            let lines = text::wrap(&self.art, desc, s, 170.0 * s);
            let w = lines.iter().map(|l| text::width(&self.art, l, s)).fold(text::width(&self.art, name, s), f32::max) + 10.0 * s;
            let h = lines.len() as f32 * 9.0 * s + if lines.is_empty() { 17.0 * s } else { 18.0 * s };
            let x = r.x.min(sw - w - 4.0 * s).max(4.0 * s);
            let y = r.y.min(bar.y) - h - 3.0 * s;
            panel(Rect::new(x, y, w, h), s);
            text::draw(&self.art, name, x + 5.0 * s, y + 5.0 * s, s, col(ui::ACCENT));
            for (k, l) in lines.iter().enumerate() {
                text::draw(&self.art, l, x + 5.0 * s, y + 5.0 * s + (k as f32 + 1.0) * 9.0 * s + 2.0 * s, s, col(ui::TEXT));
            }
        }
    }

    fn toasts_ui(&mut self, cx: &mut Ctx) {
        let s = cx.s;
        let art = &self.art;
        let base = screen_height() - self.bottom_h(s) - 4.0 * s;
        let mut goto = None;
        let max_w = (screen_width() * 0.5).max(160.0 * s);
        for (k, t) in self.toasts.iter().rev().enumerate() {
            let age = (self.time - t.born) as f32;
            let a = if age > 9.0 { (12.0 - age) / 3.0 } else { 1.0 }.clamp(0.0, 1.0);
            let line = text::fit(art, &t.text, s, max_w);
            let w = text::width(art, &line, s) + 10.0 * s;
            let h = 11.0 * s;
            let r = Rect::new(4.0 * s, base - (k as f32 + 1.0) * (h + 2.0 * s), w, h);
            let hovered = cx.hit(r);
            cx.claim(r);
            draw_rectangle(r.x, r.y, r.w, r.h, col_a(ui::BG, 0.82 * a));
            draw_rectangle(r.x, r.y, 2.0 * s, r.h, col_a(kind_color(t.kind), a));
            let tc = if hovered { ui::ACCENT } else { ui::TEXT };
            text::draw(art, &line, r.x + 5.0 * s, r.y + 2.0 * s, s, col_a(tc, a));
            if hovered && cx.pressed && (t.x, t.y) != (0, 0) {
                goto = Some((t.x as f32 + 0.5, t.y as f32 + 0.5));
            }
        }
        if let Some((x, y)) = goto {
            self.cam.center_on(x, y);
            self.follow = false;
        }
    }

    fn kingdom_list(&mut self, cx: &mut Ctx) {
        let s = cx.s;
        let art = &self.art;
        let mut realms: Vec<_> = self.world.living_kingdoms().collect();
        realms.sort_by(|a, b| b.pop.cmp(&a.pop));
        let row_h = 11.0 * s;
        let shown = realms.len().min(((screen_height() - self.bottom_h(s) - (TOP_LEFT + 50.0) * s) / row_h).max(1.0) as usize);
        let w = 160.0 * s;
        let h = 18.0 * s + shown as f32 * row_h + 4.0 * s;
        let r = Rect::new(4.0 * s, TOP_LEFT * s, w, h);
        cx.claim(r);
        panel(r, s);
        text::draw(art, &format!("Reinos ({})", realms.len()), r.x + 5.0 * s, r.y + 5.0 * s, s, col(ui::ACCENT));
        let label = "Guerras (J)";
        let (_, wars_click) = text_button(cx, art, label, r.x + w - text::width(art, label, s) - 11.0 * s, r.y + 2.0 * s, 12.0 * s, self.show_wars);
        let mut pick = None;
        let mut hovered: Option<(u32, f32)> = None;
        for (k, realm) in realms.iter().take(shown).enumerate() {
            let y = r.y + 16.0 * s + k as f32 * row_h;
            let row = Rect::new(r.x + 2.0 * s, y, w - 4.0 * s, row_h);
            let hov = cx.hit(row);
            if hov {
                draw_rectangle(row.x, row.y, row.w, row.h, col(ui::BG2));
            }
            draw_rectangle(r.x + 5.0 * s, y + 2.0 * s, 6.0 * s, 6.0 * s, crate::palette::kingdom(realm.color));
            let at_war = self.world.wars_of(realm.id) > 0;
            let pop = format!("{}", realm.pop);
            let pw = text::width(art, &pop, s);
            // one pip per age of knowledge
            let age = orbis_sim::lore::age(realm.known);
            let pips = (age + 1) as f32 * 3.0 * s;
            for a in 0..=age {
                draw_rectangle(r.x + w - pw - 15.0 * s - pips + a as f32 * 3.0 * s, y + 4.0 * s, 2.0 * s, 2.0 * s, col(LORE_COLOR));
            }
            let name = text::fit(art, &realm.name, s, w - pw - pips - 32.0 * s);
            text::draw(art, &name, r.x + 14.0 * s, y + 2.0 * s, s, if hov { col(ui::ACCENT) } else { col(ui::TEXT) });
            text::draw(art, &pop, r.x + w - pw - 12.0 * s, y + 2.0 * s, s, col(ui::DIM));
            if at_war {
                draw_rectangle(r.x + w - 8.0 * s, y + 3.0 * s, 3.0 * s, 4.0 * s, col(ui::RED));
            }
            if hov {
                hovered = Some((realm.id, y));
                if cx.pressed {
                    pick = realm.capital;
                }
            }
        }
        // what the realm under the mouse knows
        if let Some((kid, y)) = hovered.and_then(|(id, y)| self.world.kingdom(id).map(|k| (k.id, y))) {
            use orbis_sim::lore;
            let k = self.world.kingdom(kid).unwrap();
            let tw = 180.0 * s;
            let names: Vec<&str> = lore::ALL.iter().filter(|l| k.known & l.bit() != 0).map(|l| l.info().name).collect();
            let list = if names.is_empty() { "Aún no ha descubierto nada.".to_string() } else { names.join(", ") + "." };
            let wrapped = text::wrap(art, &list, s, tw - 12.0 * s);
            let studying = k.studying.and_then(|t| lore::ALL.get(t as usize)).filter(|l| k.known & l.bit() == 0).map(|l| format!("Estudia {}", l.info().name.to_lowercase()));
            let th = 22.0 * s + wrapped.len() as f32 * 9.0 * s + if studying.is_some() { 10.0 * s } else { 0.0 };
            let tr = Rect::new(r.x + w + 4.0 * s, y.min(screen_height() - th - 4.0 * s), tw, th);
            panel(tr, s);
            text::draw(art, lore::AGES[lore::age(k.known)], tr.x + 6.0 * s, tr.y + 5.0 * s, s, col(LORE_COLOR));
            for (i, line) in wrapped.iter().enumerate() {
                text::draw(art, line, tr.x + 6.0 * s, tr.y + 16.0 * s + i as f32 * 9.0 * s, s, col(ui::TEXT));
            }
            if let Some(st) = studying {
                text::draw(art, &st, tr.x + 6.0 * s, tr.y + 17.0 * s + wrapped.len() as f32 * 9.0 * s, s, col(ui::DIM));
            }
        }
        if wars_click {
            self.toggle_wars();
        }
        if let Some(c) = pick {
            if let Some(city) = self.world.city(c) {
                self.cam.center_on(city.cx as f32 + 0.5, city.cy as f32 + 0.5);
            }
            self.selection = Selection::City(c);
            self.follow = false;
        }
    }

    fn inspector(&mut self, cx: &mut Ctx) {
        enum Line {
            Title(String, Color),
            Text(String, Color),
            Pair(&'static str, String, Color),
            /// Up to two short pairs side by side.
            Duo(Vec<(&'static str, String, Color)>),
            Bar(&'static str, f32, Color),
            Chips(Vec<Chip>),
            Gap,
            /// What follows goes on the tab of this name.
            Tab(&'static str),
            /// A heading within a tab.
            Head(&'static str),
        }
        enum Portrait {
            Unit(u8, Color),
            Banner(Color),
        }
        if self.inspect_for != self.selection {
            self.inspect_for = self.selection;
            self.inspect_tab = self.opts.tab.take().unwrap_or(0);
        }
        let mut portrait: Option<Portrait> = None;
        let mut lines: Vec<Line> = Vec::new();
        let mut follow_button = false;
        let w = &self.world;
        match self.selection {
            Selection::Unit(id) => {
                let Some(u) = w.units.get(id) else {
                    self.selection = Selection::None;
                    return;
                };
                let def = species::def(u.species);
                let sapient = def.kind == Kind::Sapient;
                let lord = bestiary::lord_of(w, u.id);
                let title = match lord {
                    _ if sapient => u.name.clone(),
                    Some(l) => l.called(),
                    None => def.name.to_string(),
                };
                let gold = u.is_king() || lord.is_some();
                lines.push(Line::Title(title, if gold { col(ui::ACCENT) } else { col(ui::TEXT) }));
                let mut role = def.name.to_string();
                if u.is_king() {
                    role.push_str(" · soberano");
                } else if lord.is_some() {
                    role.push_str(" · de leyenda");
                } else if !u.is_adult() {
                    role.push_str(" · cría");
                }
                if w.possession.who == Some(u.id) {
                    role.push_str(" · en tu mano");
                }
                lines.push(Line::Text(role, col(ui::DIM)));
                lines.push(Line::Gap);
                portrait = Some(Portrait::Unit(u.species, team_color(w, u.kingdom)));
                lines.push(Line::Tab("Vida"));
                lines.push(Line::Pair("Edad", format!("{} años", u.age_years()), col(ui::TEXT)));
                lines.push(Line::Bar("Salud", u.hp.max(0) as f32 / u.max_hp as f32, col(ui::GREEN)));
                let hunger = (u.hunger as f32 / (u.eat_every() as f32 * 2.0)).min(1.0);
                lines.push(Line::Bar("Hambre", hunger, col(0xe0a040)));
                if body::tires(u.species) && w.laws.get(Law::Needs) {
                    lines.push(Line::Bar("Cansancio", body::fatigue(w, u.id) as f32 / 100.0, col(0x8aa0e0)));
                }
                if sapient {
                    lines.push(Line::Pair("Oficio", u.job.name().to_string(), col(ui::TEXT)));
                }
                let winter = orbis_sim::season::of(w) == Some(orbis_sim::season::Season::Winter);
                let doing = match u.task {
                    Task::Idle | Task::Wait { .. } if u.species == species::BEAR && winter => "Hibernando",
                    Task::Work { work: Work::Mine, tx, ty, .. } => match geology::lode_at(w, w.grid.idx(tx, ty)).map(|l| l.mineral) {
                        Some(Mineral::Iron) => "Picando hierro",
                        Some(Mineral::Gold) => "Buscando oro",
                        Some(Mineral::Salt) => "Recogiendo sal",
                        Some(Mineral::Gems) => "Tallando gemas",
                        None => u.activity(),
                    },
                    Task::Move { .. } | Task::Idle | Task::Wait { .. } if species::flies(u.species) => "Volando",
                    Task::Move { .. } if species::undead(u.species) => "Vagando",
                    Task::Rampage { .. } if u.species == species::GUARDIAN => "Persigue a los leñadores",
                    Task::Rampage { .. } if u.species == species::OGRE => "Va a asaltar una despensa",
                    Task::Idle | Task::Wait { .. } if u.species == species::GUARDIAN => "Dormido entre los árboles",
                    Task::Move { .. } | Task::Idle | Task::Wait { .. } if species::swims(u.species) => "Nadando",
                    Task::Move { .. } | Task::Idle | Task::Wait { .. } if sapient && u.city.is_some_and(|c| heart::feasting(w, c)) => "De fiesta",
                    Task::Move { .. } | Task::Idle | Task::Wait { .. } if species::wades(u.species) && w.grid.terrain(u.tile().0, u.tile().1) == Terrain::Shallow => "Nadando",
                    _ => u.activity(),
                };
                let doing = orbis_sim::ruins::doing(w, u).unwrap_or_else(|| doing.to_string());
                let doing = if body::has(w, u.id, State::Asleep) {
                    "Duerme".to_string()
                } else if body::feral(w, u.id) {
                    "Caza bajo la luna llena".to_string()
                } else {
                    doing
                };
                lines.push(Line::Pair("Hace", doing, col(ui::TEXT)));
                let states: Vec<State> = body::active(w, u.id).into_iter().filter(|&s| s != State::Infected).collect();
                if !states.is_empty() {
                    lines.push(Line::Chips(states.into_iter().map(state_chip).collect()));
                }
                if let Some(b) = blight::of(w, u.id) {
                    lines.push(Line::Pair("Lleva", b.name().to_string(), col(0xc04040)));
                }
                if let Some(l) = lord {
                    let n = |n: u32| format!("{n} {}", if n == 1 { "víctima" } else { "víctimas" });
                    lines.push(Line::Pair("Leyenda", format!("nació el año {}, {}", l.born / DAYS_PER_YEAR, n(l.kills)), col(0xffa040)));
                }
                if let Some(t) = plots::about(w, u) {
                    lines.push(Line::Text(t, col(PLOT)));
                }
                if w.ruins.party_of(u.id).is_some_and(|p| p.members.first() == Some(&u.id)) {
                    lines.push(Line::Text("Encabeza la expedición".to_string(), col(GOLD)));
                }
                for r in w.relics.held_by(u.id) {
                    lines.push(Line::Text(format!("Lleva {}", r.the()), col(GOLD)));
                }
                if sapient {
                    let mood = w.hearts.mood(u.id);
                    lines.push(Line::Pair("Ánimo", heart::mood_name(mood).to_string(), col(mood_color(mood))));
                }
                if let Some(m) = w.magic.mage(u.id).filter(|_| u.has(Trait::Mage)) {
                    let i = m.art.info();
                    lines.push(Line::Pair("Magia", format!("{} · {}", i.name, m.rank_name()), col(i.color)));
                    lines.push(Line::Bar("Fuerza", m.power as f32 / 100.0, col(i.color)));
                    if u.kingdom.is_some_and(|k| w.magic.standing(k).court == Some(u.id)) {
                        lines.push(Line::Text("Sirve en la corte con su magia".to_string(), col(ARCANE)));
                    }
                }
                if let Some(a) = u.kingdom.and_then(|k| w.warfare.army(k)).filter(|_| sapient) {
                    if a.general == Some(u.id) {
                        lines.push(Line::Text(format!("Al mando del ejército ({} en armas)", a.men), col(GOLD)));
                        lines.push(Line::Text(capitalise(&war::status(w, a)), col(ui::DIM)));
                    } else if a.bearer == Some(u.id) {
                        lines.push(Line::Text("Porta el estandarte de su reino".to_string(), col(GOLD)));
                    }
                }
                if let Some(r) = w.warfare.record(u.id) {
                    let n = |n: u16, one: &str| format!("{n} {one}{}", if n == 1 { "" } else { "s" });
                    lines.push(Line::Pair("Batallas", format!("{}, {}", n(r.won, "ganada"), n(r.lost, "perdida")), col(ui::TEXT)));
                }
                if let Some(d) = (u.illness > 0).then(|| w.diseases.get(u.illness as usize - 1)).flatten() {
                    lines.push(Line::Pair("Enfermo de", d.name.clone(), col(0x9ad060)));
                }
                if let Some((res, n)) = u.carry {
                    let what = trade::resource_name(res);
                    lines.push(Line::Pair("Lleva", format!("{n} de {what}"), col(ui::TEXT)));
                }
                if u.kills > 0 {
                    lines.push(Line::Pair("Bajas", u.kills.to_string(), col(ui::RED)));
                }
                match smithy::weapon_of(w, u.id).filter(|_| !smithy::wields_relic(w, u.id)) {
                    Some(i) => lines.push(Line::Pair("Arma", item_line(i), col(quality_color(i.quality)))),
                    None if u.weapon > 0 => lines.push(Line::Pair("Arma", WEAPONS[u.weapon.min(3) as usize].0.to_string(), col(ui::TEXT))),
                    None => {}
                }
                match smithy::armour_of(w, u.id) {
                    Some(i) => lines.push(Line::Pair("Defensa", item_line(i), col(quality_color(i.quality)))),
                    None if u.armour > 0 => lines.push(Line::Pair("Armadura", ARMOURS[u.armour.min(2) as usize].0.to_string(), col(ui::TEXT))),
                    None => {}
                }
                if sapient {
                    let city = u.city.and_then(|c| w.city(c)).map_or("Nómada".to_string(), |c| c.name.clone());
                    lines.push(Line::Pair("Ciudad", city, col(ui::TEXT)));
                    if let Some(k) = u.kingdom.and_then(|k| w.kingdom(k)) {
                        lines.push(Line::Pair("Reino", k.name.clone(), crate::palette::kingdom(k.color)));
                    }
                }
                lines.push(Line::Tab("Sangre"));
                if let Some(l) = w.lineages.get(u.lineage as usize) {
                    lines.push(Line::Pair("Linaje", l.name.clone(), col(LIFE)));
                }
                let natures: Vec<Chip> = nature::natures_of(nature::of(w, u.lineage)).map(nature_chip).collect();
                if !natures.is_empty() {
                    lines.push(Line::Chips(natures));
                }
                if let Some(t) = orbis_sim::awakening::describe(w, u.lineage) {
                    lines.push(Line::Text(t, col(LIFE)));
                }
                lines.push(Line::Pair("Generación", u.generation.to_string(), col(ui::TEXT)));
                if let Some(house) = society::clan_name(w, u.clan) {
                    lines.push(Line::Pair("Casa", house.to_string(), col(0xe0c080)));
                }
                if u.children > 0 {
                    lines.push(Line::Pair("Hijos", u.children.to_string(), col(ui::TEXT)));
                }
                if sapient {
                    lines.push(Line::Tab("Lazos"));
                }
                if let Some(m) = w.hearts.mind(u.id).filter(|_| sapient) {
                    let name = |id| w.units.get(id).map(|o: &orbis_sim::unit::Unit| o.name.clone());
                    if let Some(mate) = m.mate.and_then(name) {
                        lines.push(Line::Pair("Pareja", mate, col(0xf090a8)));
                    }
                    let mut bonds = m.bonds.clone();
                    bonds.sort_by_key(|b| -(b.feeling as i32).abs());
                    let who = |f: &dyn Fn(i8) -> bool| -> Vec<String> {
                        bonds.iter().filter(|b| f(b.feeling) && Some(b.who) != m.mate).filter_map(|b| name(b.who)).take(2).collect()
                    };
                    let (friends, rivals) = (who(&|f| f >= heart::FRIEND), who(&|f| f <= heart::RIVAL));
                    if !friends.is_empty() {
                        lines.push(Line::Pair("Amistades", friends.join(", "), col(ui::GREEN)));
                    }
                    if !rivals.is_empty() {
                        lines.push(Line::Pair("Rencores", rivals.join(", "), col(ui::RED)));
                    }
                    if let Some(f) = &m.feud {
                        lines.push(Line::Text(format!("Ha jurado vengar a {}", f.victim), col(ui::RED)));
                    }
                    let today = w.day();
                    let mut past = m.memories.clone();
                    past.sort_by(|a, b| b.weight(today).abs().total_cmp(&a.weight(today).abs()));
                    for e in past.iter().filter(|e| e.weight(today).abs() >= 4.0).take(2) {
                        let i = e.cause.info();
                        lines.push(Line::Text(i.text.to_string(), col(if i.weight > 0 { 0xb8d8a0 } else { 0xd8a8a0 })));
                    }
                }
                for b in books::by(w, u.id).collect::<Vec<_>>().iter().rev().take(2) {
                    lines.push(Line::Text(format!("Escribió «{}»", b.title), col(LETTERS)));
                }
                lines.push(Line::Tab("Sangre"));
                lines.push(Line::Head("Rasgos"));
                let shown: Vec<Trait> = traits::iter(u.traits).collect();
                if shown.is_empty() {
                    lines.push(Line::Text("Sin rasgos destacables".to_string(), col(ui::DIM)));
                } else {
                    let mut chips: Vec<Chip> = shown.into_iter().filter(|&t| t != Trait::Mage).map(trait_chip).collect();
                    if let Some(m) = w.magic.mage(u.id).filter(|_| u.has(Trait::Mage)) {
                        let i = m.art.info();
                        chips.push(Chip { label: Trait::Mage.info().name, color: i.color, kind: i.name, desc: i.desc });
                    }
                    lines.push(Line::Chips(chips));
                }
                let hidden: Vec<String> = traits::iter(genetics::carried(u.genes)).map(|t| t.info().name.to_lowercase()).collect();
                if !hidden.is_empty() {
                    lines.push(Line::Text(format!("Portador de: {}", hidden.join(", ")), col(ui::DIM)));
                }
                follow_button = true;
            }
            Selection::City(cid) => {
                let Some(c) = w.city(cid) else {
                    self.selection = Selection::None;
                    return;
                };
                let def = species::def(c.species);
                lines.push(Line::Title(c.name.clone(), col(ui::ACCENT)));
                lines.push(Line::Text(format!("{} de {}", TIER_NAMES[c.tier as usize], def.plural), col(ui::DIM)));
                if let Some(k) = w.kingdom(c.kingdom) {
                    let capital = if k.capital == Some(c.id) { " (capital)" } else { "" };
                    lines.push(Line::Text(format!("{}{capital}", k.name), crate::palette::kingdom(k.color)));
                }
                lines.push(Line::Gap);
                portrait = Some(Portrait::Banner(team_color(w, Some(c.kingdom))));
                lines.push(Line::Tab("Ciudad"));
                lines.push(Line::Pair("Habitantes", format!("{} ({} adultos)", c.pop, c.adults), col(ui::TEXT)));
                let sick = w.census.city_members.get(cid as usize).map_or(0, |m| {
                    m.iter().filter(|&&i| w.units.get_idx(i).is_some_and(|u| u.city == Some(cid) && u.illness > 0)).count()
                });
                if sick > 0 {
                    lines.push(Line::Pair("Enfermos", sick.to_string(), col(0x9ad060)));
                }
                if c.pop > 0 {
                    let mood = heart::city_mood(w, cid);
                    let party = if heart::feasting(w, cid) { ", de fiesta" } else { "" };
                    lines.push(Line::Pair("Ánimo", format!("{}{party}", heart::mood_name(mood)), col(mood_color(mood))));
                }
                if let Some(k) = w.cultures.get(c.culture as usize) {
                    lines.push(Line::Tab("Gentes"));
                    lines.push(Line::Pair("Cultura", format!("de {}", k.name), col(0xb8a0e8)));
                    lines.push(Line::Chips(society::customs_of(k.customs).map(custom_chip).collect()));
                }
                if let Some(r) = c.religion.and_then(|r| w.religions.get(r as usize)) {
                    lines.push(Line::Tab("Gentes"));
                    lines.push(Line::Pair("Religión", r.name.clone(), col(r.color)));
                    lines.push(Line::Chips(religion::tenets_of(r.tenets).map(tenet_chip).collect()));
                }
                if let Some(t) = tongue::of_city(w, cid) {
                    lines.push(Line::Tab("Gentes"));
                    lines.push(Line::Pair("Idioma", t.name.clone(), col(LETTERS)));
                    if let Some(m) = tongue::meaning(w, cid) {
                        lines.push(Line::Text(format!("{} significa «{m}»", c.name), col(ui::DIM)));
                    }
                }
                let held = books::shelf(w, cid).len();
                if held > 0 || books::library_of(w, cid).is_some() {
                    let place = if books::library_of(w, cid).is_some() { " en la biblioteca" } else { "" };
                    lines.push(Line::Tab("Gentes"));
                    lines.push(Line::Pair("Libros", format!("{held}{place}"), col(LETTERS)));
                }
                for r in w.relics.kept_in(cid) {
                    lines.push(Line::Tab("Ciudad"));
                    lines.push(Line::Text(format!("Guarda {}", r.the()), col(GOLD)));
                }
                let mut kin: Vec<(u32, u32)> = Vec::new();
                for &idx in w.census.city_members.get(cid as usize).map_or(&[][..], |m| &m[..]) {
                    let Some(u) = w.units.get_idx(idx).filter(|u| u.city == Some(cid)) else { continue };
                    match kin.iter_mut().find(|k| k.0 == u.lineage) {
                        Some(k) => k.1 += 1,
                        None => kin.push((u.lineage, 1)),
                    }
                }
                let total: u32 = kin.iter().map(|k| k.1).sum();
                if let Some(l) = kin.iter().max_by_key(|k| k.1).and_then(|k| w.lineages.get(k.0 as usize).map(|l| (l, k.1))) {
                    let name = if l.1 < total { format!("{} y otros", l.0.name) } else { l.0.name.clone() };
                    lines.push(Line::Tab("Gentes"));
                    lines.push(Line::Pair("Linaje", name, col(LIFE)));
                }
                lines.push(Line::Tab("Ciudad"));
                lines.push(Line::Pair("Viviendas", format!("{} plazas", c.housing), col(ui::TEXT)));
                lines.push(Line::Tab("Bienes"));
                let cap = orbis_sim::crafts::food_cap_in(w, c);
                lines.push(Line::Pair("Comida", format!("{} de {cap}", c.food), col(if c.food < c.pop as i32 { ui::RED } else { ui::TEXT })));
                if c.granaries > 0 {
                    let g = if c.granaries == 1 { "1 granero".to_string() } else { format!("{} graneros", c.granaries) };
                    lines.push(Line::Pair("Despensa", g, col(0xe8c860)));
                }
                if c.workshop {
                    lines.push(Line::Pair("Taller", "con forja".to_string(), col(0xff9a40)));
                }
                // the finished great works share a line
                let mut works: Vec<&str> = Vec::new();
                for b in c.buildings.iter().filter_map(|&b| w.building(b)).filter(|b| b.kind == BuildingKind::Wonder) {
                    if let Some(wd) = orbis_sim::wonders::of_building(w, b.id) {
                        if b.done() {
                            works.push(wd.info().name);
                        } else {
                            let pct = b.progress as u32 * 100 / b.needed.max(1) as u32;
                            lines.push(Line::Pair("En obras", format!("{} ({pct} %)", wd.info().name), col(WONDER)));
                        }
                    }
                }
                match works[..] {
                    [] => {}
                    [one] => lines.push(Line::Pair("Maravilla", one.to_string(), col(WONDER))),
                    _ => lines.push(Line::Text(format!("Maravillas: {}", works.join(", ")), col(WONDER))),
                }
                let fields = if def.orchards { "Huertos" } else { "Cultivos" };
                let mut stock = vec![("Madera", c.wood), ("Piedra", c.stone), (fields, c.farms as i32)];
                if c.ore > 0 {
                    stock.push(("Mineral", c.ore));
                }
                for two in stock.chunks(2) {
                    lines.push(Line::Duo(two.iter().map(|(k, n)| (*k, n.to_string(), col(ui::TEXT))).collect()));
                }
                let mut lodes = [0; MINERALS.len()];
                geology::lodes_of(w, cid).for_each(|l| lodes[l.mineral as usize] += 1);
                let lodes: Vec<String> = MINERALS.iter().zip(lodes).filter(|&(_, n)| n > 0).map(|(m, n)| format!("{n} de {}", m.name())).collect();
                if !lodes.is_empty() {
                    lines.push(Line::Pair("Vetas", lodes.join(", "), col(0xd0a872)));
                }
                lines.push(Line::Tab("Ciudad"));
                lines.push(Line::Pair("Territorio", format!("{} casillas", c.tiles), col(ui::TEXT)));
                if let Some(r) = w.roadworks.get(cid as usize).filter(|r| !r.tiles.is_empty()) {
                    let to = w.city(r.to).map_or("", |c| c.name.as_str());
                    lines.push(Line::Pair(if r.paving { "Empiedra" } else { "Abre camino" }, format!("a {to} ({})", r.tiles.len()), col(0xd0a872)));
                }
                let towers = c.buildings.iter().filter(|&&b| w.building(b).is_some_and(|b| b.kind == BuildingKind::Tower && b.done())).count();
                if c.walls > 0 || towers > 0 {
                    let mut d = if c.walls > 0 { WALLS[c.walls.min(2) as usize].0.to_string() } else { String::new() };
                    if towers > 0 {
                        let t = if towers == 1 { "1 torre".to_string() } else { format!("{towers} torres") };
                        d = if d.is_empty() { t } else { format!("{d}, {t}") };
                    }
                    lines.push(Line::Pair("Defensas", d, col(ui::TEXT)));
                }
                if let Some(p) = sea::port_of(w, cid) {
                    let boats = sea::boats_of(w, p.id).count();
                    let v = match (p.done(), boats) {
                        (false, _) => "en obras".to_string(),
                        (true, 1) => "1 barco".to_string(),
                        (true, n) => format!("{n} barcos"),
                    };
                    lines.push(Line::Pair("Puerto", v, col(ui::BLUE)));
                }
                lines.push(Line::Tab("Bienes"));
                // the market and its trade
                let market = c.buildings.iter().filter_map(|&b| w.building(b)).find(|b| b.kind == BuildingKind::Market);
                if market.is_some() || c.gold > 0 {
                    lines.push(Line::Pair("Oro", c.gold.to_string(), col(GOLD)));
                }
                if let Some(m) = market {
                    let v = if !m.done() {
                        "en obras".to_string()
                    } else if c.traded_last > 0 {
                        format!("{} mercancías al año", c.traded_last)
                    } else {
                        "abierto".to_string()
                    };
                    lines.push(Line::Pair("Mercado", v, col(ui::TEXT)));
                    let partners: Vec<String> = trade::routes_of(w, cid)
                        .filter_map(|r| Some((w.city(if r.a == cid { r.b } else { r.a })?, r.sea)))
                        .map(|(o, sea)| format!("{}{}", o.name, if sea { " por mar" } else { "" }))
                        .collect();
                    if !partners.is_empty() {
                        lines.push(Line::Text(format!("Comercia con {}", listed(&partners.iter().map(|p| p.as_str()).collect::<Vec<_>>())), col(GOLD)));
                    }
                }
                lines.push(Line::Tab("Ciudad"));
                lines.push(Line::Head("Oficios"));
                let jobs = [Job::Farmer, Job::Gatherer, Job::Woodcutter, Job::Miner, Job::Builder, Job::Warrior];
                let busy: Vec<Job> = jobs.into_iter().filter(|&j| c.jobs[j as usize] > 0).collect();
                for two in busy.chunks(2) {
                    lines.push(Line::Duo(two.iter().map(|&j| (j.name(), c.jobs[j as usize].to_string(), col(ui::DIM))).collect()));
                }
                if let Some(k) = w.kingdom(c.kingdom) {
                    lines.push(Line::Tab("Reino"));
                    if let Some(king) = k.king.and_then(|id| w.units.get(id)) {
                        let name = match civ::epithet(king.traits) {
                            Some(e) => format!("{} el {e}", king.name),
                            None => king.name.clone(),
                        };
                        lines.push(Line::Pair("Soberano", name, col(ui::ACCENT)));
                    }
                    if let Some(house) = k.dynasty.and_then(|d| society::clan_name(w, d)) {
                        let since = k.dynasty_since / DAYS_PER_YEAR;
                        lines.push(Line::Pair("Dinastía", format!("{house} (año {since})"), col(0xe0c080)));
                    }
                    lines.push(Line::Duo(vec![("Ciudades", k.cities.to_string(), col(ui::TEXT)), ("Ejército", k.army.to_string(), col(ui::TEXT))]));
                    {
                        use orbis_sim::lore::{self, Lore};
                        let age = lore::AGES[lore::age(k.known)].trim_start_matches("Edad ");
                        lines.push(Line::Pair("Edad", age.to_string(), col(LORE_COLOR)));
                        lines.push(Line::Pair("Saberes", format!("{} de {}", k.known.count_ones(), lore::COUNT), col(LORE_COLOR)));
                        let held: Vec<&str> = orbis_sim::wonders::of_realm(w, k.id).map(|wd| wd.info().name).filter(|n| !works.contains(n)).collect();
                        if !held.is_empty() {
                            lines.push(Line::Text(format!("En el reino: {}", held.join(", ")), col(WONDER)));
                        }
                        if let Some(t) = k.studying.and_then(|t| lore::ALL.get(t as usize).copied()).filter(|l: &Lore| k.known & l.bit() == 0) {
                            let pct = (k.lore / lore::cost(w, k.id, t) * 100.0).min(99.0) as u32;
                            lines.push(Line::Pair("Estudia", format!("{} ({pct} %)", t.info().name), col(ui::DIM)));
                        }
                    }
                    let gifted = magic::of_kingdom(w, k.id).count();
                    let stance = magic::stance(w, k.id);
                    if gifted > 0 || stance != Stance::Unmoved {
                        let how = match stance {
                            Stance::Unmoved => "tolerada",
                            Stance::Welcome => "bien vista",
                            Stance::Fear => "perseguida",
                        };
                        let who = if gifted > 0 { format!(" ({gifted})") } else { String::new() };
                        lines.push(Line::Pair("Magia", format!("{how}{who}"), col(if stance == Stance::Fear { ui::RED } else { ARCANE })));
                    }
                    let treasury: i32 = w.living_cities().filter(|t| t.kingdom == k.id).map(|t| t.gold).sum();
                    if treasury > 0 {
                        lines.push(Line::Pair("Tesoro", treasury.to_string(), col(GOLD)));
                    }
                    if let Some(lord) = k.overlord.and_then(|l| w.kingdom(l)) {
                        lines.push(Line::Pair("Vasallo de", lord.name.clone(), crate::palette::kingdom(lord.color)));
                    }
                    let vassals = politics::vassals_of(w, k.id).count();
                    if vassals > 0 {
                        lines.push(Line::Pair("Vasallos", vassals.to_string(), col(ui::TEXT)));
                    }
                    let allies: Vec<&str> = politics::allies_of(w, k.id).filter_map(|a| w.kingdom(a)).map(|a| a.name.as_str()).collect();
                    if !allies.is_empty() {
                        lines.push(Line::Text(format!("Aliado de {}", listed(&allies)), col(ui::GREEN)));
                    }
                    for war in w.wars.iter().filter(|x| x.a == k.id || x.b == k.id) {
                        let other = if war.a == k.id { war.b } else { war.a };
                        if let Some(o) = w.kingdom(other) {
                            lines.push(Line::Text(format!("En guerra con {}", o.name), col(ui::RED)));
                        }
                    }
                    if let Some(a) = w.warfare.army(k.id) {
                        let who = a.general.and_then(|g| w.units.get(g)).map_or(String::new(), |g| format!(" al mando de {}", g.name));
                        lines.push(Line::Text(format!("Su ejército, {} en armas{who}, {}", a.men, war::status(w, a)), col(GOLD)));
                    }
                    let won: Vec<&str> = war::trophies_of(w, k.id).map(|t| t.name.as_str()).collect();
                    if !won.is_empty() {
                        lines.push(Line::Text(format!("Guarda el estandarte de {}", listed(&won)), col(GOLD)));
                    }
                    if let Some(h) = w.warfare.trophies.iter().find(|t| t.of == k.id).and_then(|t| w.kingdom(t.by)) {
                        lines.push(Line::Text(format!("Perdió su estandarte a manos de {}", h.name), col(0xd8a8a0)));
                    }
                }
                lines.push(Line::Tab("Ciudad"));
                if c.siege > 0 {
                    lines.push(Line::Bar("Asedio", c.siege_progress(), col(ui::RED)));
                }
            }
            Selection::Boat(id) => {
                let Some(b) = w.boats.get(id as usize).and_then(|b| b.as_ref()) else {
                    self.selection = Selection::None;
                    return;
                };
                lines.push(Line::Title(b.name().to_string(), col(ui::TEXT)));
                let home = w.city(b.city).map_or("Sin puerto".to_string(), |c| format!("Del puerto de {}", c.name));
                lines.push(Line::Text(home, col(ui::DIM)));
                if let Some(k) = w.kingdom(b.kingdom) {
                    lines.push(Line::Text(k.name.clone(), crate::palette::kingdom(k.color)));
                }
                lines.push(Line::Gap);
                lines.push(Line::Pair("Hace", b.activity().to_string(), col(ui::TEXT)));
                let mission = match &b.voyage {
                    Voyage::Boarding { mission, .. } | Voyage::Sailing { mission, .. } => Some(*mission),
                    _ => None,
                };
                match mission {
                    Some(Mission::Colony) => lines.push(Line::Pair("Rumbo a", "nuevas tierras".to_string(), col(ui::TEXT))),
                    Some(Mission::Invasion { target }) => {
                        let t = w.city(target).map_or("?".to_string(), |c| c.name.clone());
                        lines.push(Line::Pair("Ataca a", t, col(ui::RED)));
                    }
                    None => {}
                }
                if !b.passengers.is_empty() || matches!(b.voyage, Voyage::Boarding { .. }) {
                    lines.push(Line::Pair("Pasaje", format!("{} de {}", b.passengers.len(), sea::CAPACITY), col(ui::TEXT)));
                }
                if !b.expected.is_empty() {
                    lines.push(Line::Pair("Por embarcar", b.expected.len().to_string(), col(ui::DIM)));
                }
                if b.catch > 0 {
                    lines.push(Line::Pair("Pesca", format!("{} de comida", b.catch), col(ui::TEXT)));
                }
                follow_button = true;
            }
            Selection::Caravan(id) => {
                let Some(c) = w.caravans.get(id as usize).and_then(|c| c.as_ref()) else {
                    self.selection = Selection::None;
                    return;
                };
                lines.push(Line::Title(c.name().to_string(), col(ui::TEXT)));
                if let Some(k) = w.kingdom(c.kingdom) {
                    lines.push(Line::Text(k.name.clone(), crate::palette::kingdom(k.color)));
                }
                lines.push(Line::Gap);
                let name = |t: u32| w.city(t).map_or("?".to_string(), |t| t.name.clone());
                lines.push(Line::Pair("Sale de", name(c.from), col(ui::TEXT)));
                lines.push(Line::Pair("Rumbo a", name(c.to), col(ui::TEXT)));
                let cargo = match c.cargo {
                    Some((r, n)) => format!("{n} de {}", trade::resource_name(r)),
                    None => "baratijas".to_string(),
                };
                lines.push(Line::Pair("Carga", cargo, col(GOLD)));
                if let Some(r) = w.routes.get(c.route as usize).and_then(|r| r.as_ref()) {
                    lines.push(Line::Pair("Viajes", r.trips.to_string(), col(ui::DIM)));
                    lines.push(Line::Pair("Desde", format!("el año {}", r.founded / DAYS_PER_YEAR), col(ui::DIM)));
                }
                follow_button = true;
            }
            Selection::Ruin(id) => {
                let Some(r) = w.ruins.get(id) else {
                    self.selection = Selection::None;
                    return;
                };
                lines.push(Line::Title(r.title(), col(ui::TEXT)));
                let people = species::def(r.species).plural.to_lowercase();
                lines.push(Line::Text(format!("{} de los {people}", orbis_sim::civ::TIER_NAMES[r.tier as usize]), col(ui::DIM)));
                if !r.realm.is_empty() {
                    lines.push(Line::Text(r.realm.clone(), crate::palette::kingdom(r.color)));
                }
                lines.push(Line::Gap);
                lines.push(Line::Pair("Fundada", format!("el año {}", r.founded / DAYS_PER_YEAR), col(ui::TEXT)));
                let ago = w.year().saturating_sub(r.fell_year());
                let ago = match ago {
                    0 => "este año".to_string(),
                    1 => "hace un año".to_string(),
                    n => format!("hace {n} años"),
                };
                lines.push(Line::Pair("Cayó", format!("el año {}, {ago}", r.fell_year()), col(ui::TEXT)));
                let gold = if r.gold > 0 { format!("{} monedas", r.gold) } else { "nada".to_string() };
                lines.push(Line::Pair("Oro enterrado", gold, col(GOLD)));
                lines.push(Line::Pair("Libros", if r.books.is_empty() { "ninguno".to_string() } else { r.books.len().to_string() }, col(LETTERS)));
                for v in r.books.iter().take(3) {
                    if let Some(b) = w.books.list.get(v.book as usize) {
                        let last = if b.copies == 0 { ", sin otra copia" } else { "" };
                        lines.push(Line::Text(format!("«{}»{last}", b.title), col(LETTERS)));
                    }
                }
                let visits = match r.searched {
                    0 => "nadie ha excavado aún".to_string(),
                    1 => "una vez".to_string(),
                    n => format!("{n} veces"),
                };
                for o in w.relics.buried_in(id) {
                    lines.push(Line::Text(format!("{}, entre los escombros", o.title()), col(GOLD)));
                }
                lines.push(Line::Pair("Exploradas", visits, col(ui::TEXT)));
                if r.dread > 0 && w.laws.get(Law::Monsters) {
                    lines.push(Line::Text("Sus muertos no descansan".to_string(), col(ui::RED)));
                }
                if let Some(p) = w.ruins.digging(id) {
                    let town = w.city(p.city).map_or("?".to_string(), |c| c.name.clone());
                    let text = match p.leg {
                        orbis_sim::ruins::Leg::Out => format!("Viene una expedición de {town}"),
                        orbis_sim::ruins::Leg::Dig => format!("Excava aquí una expedición de {town}"),
                        orbis_sim::ruins::Leg::Back => format!("Una expedición vuelve de aquí a {town}"),
                    };
                    lines.push(Line::Gap);
                    lines.push(Line::Text(text, col(GOLD)));
                    lines.push(Line::Pair("La encabeza", p.leader.clone(), col(ui::TEXT)));
                }
            }
            Selection::None => return,
        }

        let s = cx.s;
        let art = &self.art;
        let pw = 176.0 * s;
        let content_w = pw - 12.0 * s;
        // the head is the name and what it is, up to the first gap; the
        // rest goes to its tabs, in the order they first turn up
        let cut = lines.iter().position(|l| matches!(l, Line::Gap)).map_or(lines.len(), |i| i + 1);
        let body = lines.split_off(cut);
        let head = lines;
        let mut tabs: Vec<(&'static str, Vec<Line>)> = Vec::new();
        let mut at = 0;
        for l in body {
            if let Line::Tab(name) = l {
                at = tabs.iter().position(|t| t.0 == name).unwrap_or_else(|| {
                    tabs.push((name, Vec::new()));
                    tabs.len() - 1
                });
            } else {
                if tabs.is_empty() {
                    tabs.push(("", Vec::new()));
                }
                tabs[at].1.push(l);
            }
        }
        for t in tabs.iter_mut() {
            while matches!(t.1.first(), Some(Line::Gap)) {
                t.1.remove(0);
            }
            while matches!(t.1.last(), Some(Line::Gap | Line::Head(_))) {
                t.1.pop();
            }
        }
        tabs.retain(|t| !t.1.is_empty());
        if tabs.is_empty() {
            tabs.push(("", Vec::new()));
        }
        let tabbed = tabs.len() > 1;
        let tab = self.inspect_tab.min(tabs.len() - 1);
        let rows_h = |ls: &[Line], line_h: f32, gap: f32| -> f32 {
            ls.iter()
                .map(|l| match l {
                    Line::Title(..) => 12.0 * s,
                    Line::Gap => gap,
                    Line::Head(_) => line_h + 5.0 * s,
                    Line::Text(t, _) => text::wrap(art, t, s, content_w).len().max(1) as f32 * line_h,
                    Line::Chips(ts) => chip_layout(art, ts, s, content_w).last().map_or(0, |c| c.2 + 1) as f32 * CHIP_ROW * s,
                    _ => line_h,
                })
                .sum()
        };
        let mut buttons: Vec<(&str, bool, u8)> = Vec::new();
        if matches!(self.selection, Selection::City(_)) {
            buttons.extend([("Saberes (B)", self.show_lore, 1), ("Libros (I)", self.show_letters, 2), ("Editar", self.show_edit, 4)]);
        }
        if follow_button {
            buttons.push((if self.follow { "No seguir" } else { "Seguir (F)" }, self.follow, 0));
            if matches!(self.selection, Selection::Unit(_)) {
                buttons.extend([("Rasgos", self.show_traits, 3), ("Linaje", self.show_edit, 4)]);
            }
        }
        // the head: a portrait, the name as large as it fits, and its lines
        let title = head.iter().find_map(|l| if let Line::Title(t, c) = l { Some((t.as_str(), *c)) } else { None }).unwrap_or(("", WHITE));
        let subs: Vec<(String, Color)> = head.iter().filter_map(|l| if let Line::Text(t, c) = l { Some((t.clone(), *c)) } else { None }).collect();
        let inset = if portrait.is_some() { 28.0 * s } else { 0.0 };
        let name_w = content_w - inset - 13.0 * s;
        let big = text::width(art, title.0, 2.0 * s) <= name_w;
        let title_h = if big { 16.0 * s } else { 10.0 * s };
        let head_h = (5.0 * s + title_h + subs.len() as f32 * 9.0 * s + 2.0 * s).max(if portrait.is_some() { 30.0 * s } else { 0.0 });
        let tabs_h = if tabbed { 13.0 * s } else { 0.0 };
        let foot_h = if buttons.is_empty() { 0.0 } else { 18.0 * s };
        // every tab is as tall as the longest, so the sheet does not jump;
        // when that is too much for the window, the lines close up
        let room = screen_height() - self.bottom_h(s) - (TOP_RIGHT + 6.0) * s - head_h - tabs_h - foot_h;
        let tallest = |line_h: f32, gap: f32| tabs.iter().map(|t| rows_h(&t.1, line_h, gap)).fold(0.0, f32::max) + 9.0 * s;
        let spacing = [(10.0 * s, 4.0 * s), (9.0 * s, 3.0 * s), (8.0 * s, 2.0 * s)];
        let (line_h, gap) = spacing.into_iter().find(|&(l, g)| tallest(l, g) <= room).unwrap_or(spacing[2]);
        let h = head_h + tabs_h + tallest(line_h, gap) + foot_h;
        let r = Rect::new(screen_width() - pw - 4.0 * s, TOP_RIGHT * s, pw, h);
        cx.claim(r);
        panel(r, s);
        let x = r.x + 6.0 * s;
        if let Some(p) = &portrait {
            let tile = Rect::new(r.x + 5.0 * s, r.y + 5.0 * s, 22.0 * s, 22.0 * s);
            draw_rectangle(tile.x, tile.y, tile.w, tile.h, col(ui::WELL));
            outline(tile, s, col(ui::EDGE));
            match *p {
                Portrait::Unit(sp, team) => {
                    let ua = art.unit(sp);
                    let (uw, uh) = art.size(ua.frames[0]);
                    let k = if uw * 3.0 <= 20.0 && uh * 3.0 <= 20.0 { 3.0 * s } else { 2.0 * s };
                    let (px, py) = (tile.x + ((tile.w - uw * k) / 2.0).floor(), tile.y + ((tile.h - uh * k) / 2.0).floor());
                    art.draw(ua.frames[0], px, py, k, false, WHITE);
                    if let Some(m) = ua.masks[0] {
                        art.draw(m, px, py, k, false, team);
                    }
                }
                Portrait::Banner(c) => {
                    draw_rectangle(tile.x + 5.0 * s, tile.y + 3.0 * s, s, 16.0 * s, col(0x8a7a60));
                    draw_rectangle(tile.x + 6.0 * s, tile.y + 4.0 * s, 11.0 * s, 9.0 * s, c);
                    draw_rectangle(tile.x + 6.0 * s, tile.y + 4.0 * s, 11.0 * s, s, col_a(0xffffff, 0.35));
                    draw_rectangle(tile.x + 6.0 * s, tile.y + 11.0 * s, 11.0 * s, 2.0 * s, col_a(0x000000, 0.3));
                }
            }
        }
        let tx = x + inset;
        let mut y = r.y + 5.0 * s;
        if big {
            text::draw(art, title.0, tx, y, 2.0 * s, title.1);
        } else {
            text::draw(art, &text::fit(art, title.0, s, name_w), tx, y + s, s, title.1);
        }
        y += title_h;
        for (t, c) in &subs {
            text::draw(art, &text::fit(art, t, s, content_w - inset), tx, y, s, *c);
            y += 9.0 * s;
        }
        let close = Rect::new(r.x + r.w - 14.0 * s, r.y + 3.0 * s, 11.0 * s, 11.0 * s);
        let (_, close_click) = button(cx, close, false);
        text::draw(art, "x", close.x + 3.0 * s, close.y + 2.0 * s, s, col(ui::TEXT));

        // the tabs
        let mut tab_click = None;
        if tabbed {
            let ty = r.y + head_h;
            let tw = ((pw - 2.0 * s) / tabs.len() as f32).floor();
            draw_rectangle(r.x + s, ty, pw - 2.0 * s, tabs_h, col(ui::DOCK));
            for (i, t) in tabs.iter().enumerate() {
                let last = i + 1 == tabs.len();
                let tr = Rect::new(r.x + s + i as f32 * tw, ty, if last { pw - 2.0 * s - i as f32 * tw } else { tw }, tabs_h);
                let (on, hov) = (i == tab, cx.hit(tr));
                if on {
                    draw_rectangle(tr.x, tr.y, tr.w, tr.h, col(ui::BG));
                    draw_rectangle(tr.x, tr.y + s, tr.w, 2.0 * s, col(ui::ACCENT));
                } else if hov {
                    draw_rectangle(tr.x, tr.y, tr.w, tr.h, col(ui::BG2));
                }
                if !last {
                    draw_rectangle(tr.x + tr.w - s, tr.y, s, tr.h, col(ui::EDGE));
                }
                if !on {
                    draw_rectangle(tr.x, tr.y + tr.h - s, tr.w, s, col(ui::EDGE));
                }
                let lw = text::width(art, t.0, s);
                text::draw(art, t.0, tr.x + ((tr.w - lw) / 2.0).floor(), tr.y + 4.0 * s, s, col(if on { ui::ACCENT } else { ui::TEXT }));
                if hov && cx.pressed && !on {
                    cx.clicked.set(true);
                    tab_click = Some(i);
                }
            }
            draw_rectangle(r.x + s, ty, pw - 2.0 * s, s, col(ui::EDGE));
        }

        let mut y = r.y + head_h + tabs_h + 5.0 * s;
        let mut hovered: Option<(Chip, Rect)> = None;
        for l in &tabs[tab].1 {
            match l {
                Line::Chips(chips) => {
                    let layout = chip_layout(art, chips, s, content_w);
                    for &(chip, dx, row, cw) in &layout {
                        let cr = Rect::new(x + dx, y + row as f32 * CHIP_ROW * s, cw, CHIP_H * s);
                        let hov = cx.hit(cr);
                        draw_rectangle(cr.x, cr.y, cr.w, cr.h, col_a(chip.color, if hov { 0.35 } else { 0.16 }));
                        text::draw(art, chip.label, cr.x + 3.0 * s, cr.y + s, s, col(chip.color));
                        if hov {
                            hovered = Some((chip, cr));
                        }
                    }
                    y += layout.last().map_or(0, |c| c.2 + 1) as f32 * CHIP_ROW * s;
                }
                Line::Title(t, c) => {
                    text::draw(art, &text::fit(art, t, s, content_w - 12.0 * s), x, y, s, *c);
                    y += 12.0 * s;
                }
                Line::Head(t) => {
                    text::draw(art, t, x, y + 2.0 * s, s, col(ui::HILITE));
                    draw_rectangle(x, y + line_h + 2.0 * s, content_w, s, col(ui::SHADE));
                    y += line_h + 5.0 * s;
                }
                Line::Text(t, c) => {
                    for part in text::wrap(art, t, s, content_w) {
                        text::draw(art, &part, x, y, s, *c);
                        y += line_h;
                    }
                }
                Line::Pair(k, v, c) => {
                    let kw = text::draw(art, k, x, y, s, col(ui::DIM));
                    let v = text::fit(art, v, s, content_w - kw - 6.0 * s);
                    let vw = text::width(art, &v, s);
                    text::draw(art, &v, r.x + r.w - 6.0 * s - vw, y, s, *c);
                    y += line_h;
                }
                Line::Duo(two) => {
                    let half = (content_w - 8.0 * s) / 2.0;
                    for (i, (k, v, c)) in two.iter().enumerate() {
                        let x = x + i as f32 * (half + 8.0 * s);
                        let vw = text::width(art, v, s);
                        text::draw(art, &text::fit(art, k, s, half - vw - 3.0 * s), x, y, s, col(ui::DIM));
                        text::draw(art, v, x + half - vw, y, s, *c);
                    }
                    y += line_h;
                }
                Line::Bar(k, f, c) => {
                    text::draw(art, k, x, y, s, col(ui::DIM));
                    let bw = content_w * 0.55;
                    let bx = r.x + r.w - 6.0 * s - bw;
                    draw_rectangle(bx - s, y, bw + 2.0 * s, 7.0 * s, col(ui::EDGE));
                    draw_rectangle(bx, y + s, bw, 5.0 * s, col(ui::WELL));
                    draw_rectangle(bx, y + s, bw * f.clamp(0.0, 1.0), 5.0 * s, *c);
                    y += line_h;
                }
                Line::Gap => y += gap,
                Line::Tab(_) => {}
            }
        }
        if let Some((chip, cr)) = hovered {
            let max_w = 150.0 * s;
            let desc = text::wrap(art, chip.desc, s, max_w);
            let head_w = text::width(art, chip.label, s) + 6.0 * s + text::width(art, chip.kind, s);
            let tw = desc.iter().map(|l| text::width(art, l, s)).fold(head_w, f32::max) + 10.0 * s;
            let th = (desc.len() as f32 + 1.0) * 9.0 * s + 10.0 * s;
            let tr = Rect::new(r.x - tw - 4.0 * s, cr.y.min(screen_height() - th - self.bottom_h(s) - 6.0 * s).max(TOP_RIGHT * s), tw, th);
            panel(tr, s);
            let nx = text::draw(art, chip.label, tr.x + 5.0 * s, tr.y + 5.0 * s, s, col(chip.color));
            text::draw(art, chip.kind, tr.x + 11.0 * s + nx, tr.y + 5.0 * s, s, col(ui::DIM));
            for (k, l) in desc.iter().enumerate() {
                text::draw(art, l, tr.x + 5.0 * s, tr.y + 7.0 * s + (k as f32 + 1.0) * 9.0 * s, s, col(ui::TEXT));
            }
        }
        // the foot: what can be done with it, always in the same place
        let mut pressed_button = None;
        if !buttons.is_empty() {
            let fy = r.y + h - foot_h;
            draw_rectangle(r.x + s, fy, pw - 2.0 * s, foot_h - s, col(ui::DOCK));
            draw_rectangle(r.x + s, fy, pw - 2.0 * s, s, col(ui::EDGE));
            let bw = ((pw - 6.0 * s - (buttons.len() as f32 - 1.0) * 2.0 * s) / buttons.len() as f32).floor();
            for (i, &(label, active, what)) in buttons.iter().enumerate() {
                let b = Rect::new(r.x + 3.0 * s + i as f32 * (bw + 2.0 * s), fy + 3.0 * s, bw, 12.0 * s);
                let (_, c) = button(cx, b, active);
                let lw = text::width(art, label, s);
                text::draw(art, label, b.x + ((bw - lw) / 2.0).floor(), b.y + 2.0 * s, s, col(if active { ui::ACCENT } else { ui::TEXT }));
                if c {
                    pressed_button = Some(what);
                }
            }
        }
        let (follow_click, lore_click, letters_click, traits_click, edit_click) =
            (pressed_button == Some(0), pressed_button == Some(1), pressed_button == Some(2), pressed_button == Some(3), pressed_button == Some(4));
        if let Some(i) = tab_click {
            self.inspect_tab = i;
        }
        if close_click {
            self.selection = Selection::None;
            self.follow = false;
        }
        if follow_click {
            self.follow = !self.follow;
        }
        if lore_click {
            self.toggle_lore();
        }
        if letters_click {
            self.toggle_letters();
        }
        if traits_click {
            let was = self.show_traits;
            self.close_dialogs();
            self.show_traits = !was;
        }
        if edit_click {
            let was = self.show_edit;
            match self.selection {
                _ if was => self.close_dialogs(),
                Selection::City(c) => self.open_editor(Some(c)),
                _ => self.open_editor(None),
            }
        }
    }

    /// What a realm knows, what it studies and what lies ahead, from the
    /// first crafts on the left to the last arts on the right.
    fn lore_dialog(&mut self, cx: &mut Ctx) {
        use orbis_sim::lore::{self, Lore};
        let s = cx.s;
        let art = &self.art;
        let mut realms: Vec<(u32, u32)> = self.world.living_kingdoms().map(|k| (k.pop, k.id)).collect();
        realms.sort_by(|a, b| b.cmp(a));
        let Some(at) = realms.iter().position(|r| Some(r.1) == self.lore_realm).or(if realms.is_empty() { None } else { Some(0) }) else {
            self.show_lore = false;
            return;
        };
        let k = self.world.kingdom(realms[at].1).unwrap();
        let (kid, known) = (k.id, k.known);
        let studying = k.studying.and_then(|t| lore::ALL.get(t as usize).copied()).filter(|l| known & l.bit() == 0);

        // each tier is a column; what hangs from the same root stays close
        let (box_w, box_h, step_x, step_y) = (76.0 * s, 13.0 * s, 94.0 * s, 20.0 * s);
        let mut row = [0.0f32; lore::COUNT];
        let mut columns: Vec<Vec<Lore>> = Vec::new();
        for tier in 0..lore::TIERS as u8 {
            let mut col: Vec<Lore> = lore::ALL.into_iter().filter(|l| l.info().tier == tier).collect();
            let root = |l: &Lore| {
                let n = l.info().needs;
                if n.is_empty() { 99.0 } else { n.iter().map(|n| row[*n as usize]).sum::<f32>() / n.len() as f32 }
            };
            if tier > 0 {
                col.sort_by(|a, b| root(a).total_cmp(&root(b)));
            }
            for (i, l) in col.iter().enumerate() {
                row[*l as usize] = i as f32 - (col.len() as f32 - 1.0) / 2.0;
            }
            columns.push(col);
        }
        let tallest = columns.iter().map(|c| c.len()).max().unwrap_or(1) as f32;
        let w = step_x * (lore::TIERS as f32 - 1.0) + box_w + 16.0 * s;
        let h = 34.0 * s + tallest * step_y + 42.0 * s;
        let r = Rect::new(((screen_width() - w) / 2.0).round(), ((screen_height() - h) / 2.0).round(), w, h);
        cx.over = true;
        panel(r, s);

        // whose it is, with arrows to leaf through the realms
        let mut turn = 0i32;
        let (b, back) = text_button(cx, art, "<", r.x + 8.0 * s, r.y + 5.0 * s, 12.0 * s, false);
        let (b, next) = text_button(cx, art, ">", b.x + b.w + 2.0 * s, r.y + 5.0 * s, 12.0 * s, false);
        if realms.len() > 1 {
            turn = next as i32 - back as i32;
        }
        let x = b.x + b.w + 6.0 * s;
        draw_rectangle(x, r.y + 8.0 * s, 6.0 * s, 6.0 * s, crate::palette::kingdom(k.color));
        text::draw(art, &k.name, x + 9.0 * s, r.y + 7.0 * s, s, col(ui::ACCENT));
        let about = format!("{} · {} de {} · {:.0} de saber al año", lore::AGES[lore::age(known)], known.count_ones(), lore::COUNT, lore::yearly_gain(&self.world, kid));
        text::draw(art, &about, r.x + 8.0 * s, r.y + 21.0 * s, s, col(LORE_COLOR));

        let mid = r.y + 34.0 * s + tallest * step_y / 2.0;
        let place = |l: Lore| Rect::new(r.x + 8.0 * s + l.info().tier as f32 * step_x, (mid + row[l as usize] * step_y - box_h / 2.0).round(), box_w, box_h);
        for l in lore::ALL {
            let to = place(l);
            for n in l.info().needs {
                let from = place(*n);
                let c = col(if known & n.bit() != 0 { LORE_COLOR } else { ui::BORDER });
                // out of the box, across in the gap beside it, and in
                let (x0, y0) = (from.x + from.w, (from.y + box_h / 2.0).round());
                let (x1, y1) = (to.x, (to.y + box_h / 2.0).round());
                let bend = (x1 - (6.0 + (*n as usize % 3) as f32 * 3.0) * s).round();
                draw_rectangle(x0, y0, bend - x0 + s, s, c);
                draw_rectangle(bend, y0.min(y1), s, (y1 - y0).abs() + s, c);
                draw_rectangle(bend, y1, x1 - bend, s, c);
            }
        }
        let ready: Vec<Lore> = lore::available(known).collect();
        let (mut hint, mut inspire) = (None, None);
        for l in lore::ALL {
            let b = place(l);
            let has = known & l.bit() != 0;
            let can = ready.contains(&l);
            let hov = cx.hit(b);
            let (fill, edge, ink) = match (has, can) {
                (true, _) => (0x24485a, LORE_COLOR, 0xe4f4fc),
                (_, true) => (ui::BG2, ui::DIM, ui::TEXT),
                _ => (ui::BG, ui::BORDER, ui::BORDER),
            };
            draw_rectangle(b.x, b.y, b.w, b.h, col(fill));
            if studying == Some(l) {
                let done = (k.lore / lore::cost(&self.world, kid, l)).clamp(0.0, 1.0);
                draw_rectangle(b.x, b.y, (b.w * done).round(), b.h, col(0x2c3a4a));
            }
            outline(b, s, col(if hov { ui::HILITE } else if studying == Some(l) { ui::ACCENT } else { edge }));
            let name = l.info().name;
            let tw = text::width(art, name, s);
            text::draw(art, name, (b.x + (b.w - tw) / 2.0).round(), b.y + 3.0 * s, s, col(if studying == Some(l) { ui::ACCENT } else { ink }));
            if hov {
                hint = Some(l);
                if can && cx.pressed {
                    inspire = Some(l);
                }
            }
        }

        let fy = r.y + h - 40.0 * s;
        draw_rectangle(r.x + 6.0 * s, fy, w - 12.0 * s, s, col(ui::BORDER));
        let (first, second) = match hint {
            Some(l) => {
                let needs: Vec<&str> = l.info().needs.iter().filter(|n| known & n.bit() == 0).map(|n| n.info().name).collect();
                let state = if known & l.bit() != 0 {
                    "Ya lo domina.".to_string()
                } else if needs.is_empty() {
                    "A su alcance: haz clic para inspirárselo.".to_string()
                } else {
                    format!("Antes necesita: {}.", needs.join(" y "))
                };
                (format!("{}: {}", l.info().name, l.info().desc), state)
            }
            None => ("Pasa el ratón por un saber para ver qué aporta.".to_string(), "Haz clic en uno al alcance del reino para inspirárselo.".to_string()),
        };
        text::draw(art, &text::fit(art, &first, s, w - 16.0 * s), r.x + 8.0 * s, fy + 4.0 * s, s, col(if hint.is_some() { ui::TEXT } else { ui::DIM }));
        text::draw(art, &second, r.x + 8.0 * s, fy + 13.0 * s, s, col(ui::DIM));
        let (_, close) = text_button(cx, art, "Cerrar", r.x + 8.0 * s, r.y + h - 16.0 * s, 12.0 * s, false);
        self.lore_realm = Some(realms[(at as i32 + turn).rem_euclid(realms.len() as i32) as usize].1);
        if let Some(l) = inspire {
            if lore::inspire(&mut self.world, kid, l) {
                cx.clicked.set(true);
                self.touch_world();
            }
        }
        if close || cx.outside(r) {
            self.show_lore = false;
        }
    }

    /// The books of a town or of the whole world, and the languages they
    /// are written in.
    fn letters_dialog(&mut self, cx: &mut Ctx) {
        const ROWS: usize = 15;
        let s = cx.s;
        let art = &self.art;
        let w = &self.world;
        let (dw, row_h) = (400.0 * s, 10.0 * s);
        let dh = 24.0 * s + (ROWS + 1) as f32 * row_h + 6.0 * s + 6.0 * 9.0 * s + 22.0 * s;
        let r = Rect::new(((screen_width() - dw) / 2.0).round(), ((screen_height() - dh) / 2.0).round(), dw, dh);
        cx.over = true;
        panel(r, s);
        let (left, right) = (r.x + 8.0 * s, r.x + dw - 8.0 * s);
        let mut bx = left;
        let mut tab = self.letters_tab;
        for (i, name) in ["Libros", "Idiomas"].iter().enumerate() {
            let (b, clicked) = text_button(cx, art, name, bx, r.y + 4.0 * s, 12.0 * s, self.letters_tab == i);
            if clicked {
                tab = i;
            }
            bx += b.w + 2.0 * s;
        }
        let top = r.y + 24.0 * s;
        let fy = top + (ROWS + 1) as f32 * row_h + 4.0 * s;
        draw_rectangle(r.x + 6.0 * s, fy - 2.0 * s, dw - 12.0 * s, s, col(ui::BORDER));
        // the notes at the foot: a heading, then text wrapped to the width
        let foot = |lines: &[(String, u32)]| {
            let mut k = 0;
            for (t, c) in lines {
                for part in text::wrap(art, t, s, dw - 16.0 * s) {
                    if k < 6 {
                        text::draw(art, &part, left, fy + 2.0 * s + k as f32 * 9.0 * s, s, col(*c));
                    }
                    k += 1;
                }
            }
        };
        let cut = |t: &str, x: f32, y: f32, room: f32, c: u32| {
            text::draw(art, &text::fit(art, t, s, room), x, y, s, col(c));
        };
        let (mut page, mut city, mut chosen) = (self.letters_page, self.letters_city, self.letters_tongue);
        let mut go = None;
        if self.letters_tab == 0 {
            let here = city.and_then(|c| w.city(c));
            let mut list: Vec<(&Book, Option<Volume>)> = match here {
                Some(c) => books::shelf(w, c.id).iter().filter_map(|&v| w.books.list.get(v.book as usize).map(|b| (b, Some(v)))).collect(),
                None => w.books.list.iter().map(|b| (b, None)).collect(),
            };
            // those still read first, from the most copied to the rarest
            list.sort_by_key(|(b, _)| (std::cmp::Reverse(b.copies), std::cmp::Reverse(b.id)));
            let pages = list.len().div_ceil(ROWS).max(1);
            page = page.min(pages - 1);
            bx += 8.0 * s;
            for (label, on) in [(here.map(|c| format!("De {}", c.name)), true), (Some("De todo el mundo".to_string()), false)] {
                let Some(label) = label else { continue };
                let (b, clicked) = text_button(cx, art, &label, bx, r.y + 4.0 * s, 12.0 * s, here.is_some() == on);
                if clicked && !on {
                    (city, page) = (None, 0);
                }
                bx += b.w + 2.0 * s;
            }
            let lost = list.iter().filter(|b| b.0.copies == 0).count();
            let about = match (list.len(), lost) {
                (1, 0) => "1 libro".to_string(),
                (n, 0) => format!("{n} libros"),
                (n, 1) => format!("{n} libros, 1 perdido"),
                (n, l) => format!("{n} libros, {l} perdidos"),
            };
            text::draw(art, &about, right - text::width(art, &about, s), r.y + 7.0 * s, s, col(ui::DIM));
            let columns = [left + 8.0 * s, left + 174.0 * s, left + 246.0 * s, left + 322.0 * s, right];
            for (x, t) in columns.iter().zip(["Título", "Escrito por", "Género", "Año"]) {
                text::draw(art, t, *x, top, s, col(ui::DIM));
            }
            text::draw(art, "Copias", right - text::width(art, "Copias", s), top, s, col(ui::DIM));
            let mut read = None;
            for (k, (b, v)) in list.iter().skip(page * ROWS).take(ROWS).enumerate() {
                let y = top + (k + 1) as f32 * row_h;
                let row = Rect::new(r.x + 5.0 * s, y - 2.0 * s, dw - 10.0 * s, row_h);
                let hov = cx.hit(row);
                if hov {
                    draw_rectangle(row.x, row.y, row.w, row.h, col(ui::BG2));
                    read = Some((*b, *v));
                    if cx.pressed {
                        go = w.living_cities().find(|c| books::shelf(w, c.id).iter().any(|v| v.book == b.id)).map(|c| (c.cx, c.cy));
                    }
                }
                let alive = b.copies > 0;
                // its spine, in the colour of its kind
                draw_rectangle(left, y, 4.0 * s, 7.0 * s, col(if alive { genre_color(b.genre) } else { ui::BORDER }));
                let ink = if !alive { ui::DIM } else if b.great { GOLD } else { ui::TEXT };
                cut(&b.title, columns[0], y, columns[1] - columns[0] - 6.0 * s, ink);
                cut(&b.author, columns[1], y, columns[2] - columns[1] - 6.0 * s, if alive { ui::TEXT } else { ui::DIM });
                cut(b.genre.name(), columns[2], y, columns[3] - columns[2] - 4.0 * s, ui::DIM);
                text::draw(art, &(b.written / DAYS_PER_YEAR).to_string(), columns[3], y, s, col(ui::DIM));
                let n = if alive { b.copies.to_string() } else { "perdido".to_string() };
                text::draw(art, &n, right - text::width(art, &n, s), y, s, col(if alive { ui::TEXT } else { ui::RED }));
            }
            if list.is_empty() {
                for (i, l) in text::wrap(art, "Todavía no se ha escrito ningún libro: hace falta un reino que domine la escritura.", s, right - left).iter().enumerate() {
                    text::draw(art, l, left, top + (i + 1) as f32 * row_h, s, col(ui::DIM));
                }
            }
            match read {
                Some((b, v)) => {
                    let name = |t: u32| w.tongues.list.get(t as usize).map_or("?", |t| t.name.as_str());
                    let great = if b.great { ", obra maestra" } else { "" };
                    let mut about = format!("{}{great}. Escrito en {} en el año {}, en {}.", b.genre.name(), b.town, b.written / DAYS_PER_YEAR, name(b.tongue));
                    if let Some(v) = v.filter(|v| v.tongue != b.tongue) {
                        about.push_str(&format!(" Esta copia está traducida al {}.", name(v.tongue)));
                    }
                    if let Some((c, _)) = here.zip(v).filter(|(c, v)| !books::legible(w, c.id, *v)) {
                        about.push_str(&format!(" En {} nadie sabe leerlo.", c.name));
                    }
                    let holders: Vec<&str> =
                        w.living_cities().filter(|c| books::shelf(w, c.id).iter().any(|v| v.book == b.id)).map(|c| c.name.as_str()).collect();
                    let fate = match b.lost {
                        Some(t) => format!("La última copia se perdió en el año {}.", t / DAYS_PER_YEAR),
                        None if holders.len() > 4 => format!("Está en {} y {} ciudades más. {}", holders[..3].join(", "), holders.len() - 3, b.genre.effect()),
                        None => format!("Está en {}. {}", listed(&holders), b.genre.effect()),
                    };
                    foot(&[(format!("«{}», de {}", b.title, b.author), LETTERS), (about, ui::DIM), (b.summary.clone(), ui::TEXT), (fate, ui::DIM)]);
                }
                None => foot(&[("Pasa el ratón por un libro para saber de qué trata; haz clic para ir a una ciudad que lo guarda.".to_string(), ui::DIM)]),
            }
            if pages > 1 {
                let y = r.y + dh - 16.0 * s;
                let label = format!("{} de {pages}", page + 1);
                let lw = text::width(art, &label, s);
                let (_, next) = text_button(cx, art, ">", right - 12.0 * s, y, 12.0 * s, false);
                text::draw(art, &label, right - 16.0 * s - lw, y + 3.0 * s, s, col(ui::DIM));
                let (_, back) = text_button(cx, art, "<", right - 33.0 * s - lw, y, 12.0 * s, false);
                page = (page as i32 + next as i32 - back as i32).clamp(0, pages as i32 - 1) as usize;
            }
        } else {
            // each language under the one it comes from; those long dead and
            // childless give way when there are too many
            let all = &w.tongues.list;
            let mut rows: Vec<(u32, usize)> = Vec::new();
            let mut stack: Vec<(u32, usize)> = all.iter().rev().filter(|t| t.parent.is_none()).map(|t| (t.id, 0)).collect();
            while let Some((id, depth)) = stack.pop() {
                rows.push((id, depth));
                stack.extend(all.iter().rev().filter(|t| t.parent == Some(id)).map(|t| (t.id, depth + 1)));
            }
            while rows.len() > ROWS + 1 {
                let childless = |k: usize| rows.get(k + 1).is_none_or(|n| n.1 <= rows[k].1);
                let dead = (0..rows.len()).filter(|&k| childless(k) && all[rows[k].0 as usize].cities == 0);
                match dead.min_by_key(|&k| all[rows[k].0 as usize].peak) {
                    Some(k) => rows.remove(k),
                    None => break,
                };
            }
            rows.truncate(ROWS + 1);
            if all.is_empty() {
                foot(&[("Todavía no hay idiomas: cada pueblo trae el suyo al fundar su primera ciudad.".to_string(), ui::DIM)]);
            }
            let lw = 168.0 * s;
            let mut read = chosen.filter(|&t| (t as usize) < all.len()).or(all.iter().max_by_key(|t| t.speakers).map(|t| t.id));
            for (k, &(id, depth)) in rows.iter().enumerate() {
                let t = &all[id as usize];
                let y = top + k as f32 * row_h;
                let row = Rect::new(r.x + 5.0 * s, y - 2.0 * s, lw, row_h);
                let hov = cx.hit(row);
                if hov || read == Some(id) {
                    draw_rectangle(row.x, row.y, row.w, row.h, col(if hov { ui::BG3 } else { ui::BG2 }));
                }
                if hov && cx.pressed {
                    (chosen, read) = (Some(id), Some(id));
                }
                let x = left + depth.min(6) as f32 * 8.0 * s;
                if depth > 0 {
                    draw_rectangle(x - 6.0 * s, y + 3.0 * s, 4.0 * s, s, col(ui::BORDER));
                }
                let alive = t.cities > 0;
                let n = if alive { t.speakers.to_string() } else { "muerta".to_string() };
                let nw = text::width(art, &n, s);
                cut(&t.name, x, y, row.x + lw - nw - 10.0 * s - x, if alive { LETTERS } else { ui::DIM });
                text::draw(art, &n, row.x + lw - nw - 4.0 * s, y, s, col(ui::DIM));
            }
            let x0 = r.x + 5.0 * s + lw + 8.0 * s;
            draw_rectangle(x0 - 4.0 * s, top - 2.0 * s, s, (ROWS + 1) as f32 * row_h, col(ui::BORDER));
            if let Some(t) = read.and_then(|t| all.get(t as usize)) {
                let parent = t.parent.and_then(|p| all.get(p as usize));
                let cw = (right - x0) / 2.0;
                for (k, c) in tongue::CONCEPTS.iter().enumerate() {
                    let (x, y) = (x0 + (k / 16) as f32 * cw, top + (k % 16) as f32 * row_h);
                    text::draw(art, c.name, x, y, s, col(ui::DIM));
                    let word = t.words.get(k).map_or("", |s| s.as_str());
                    let ink = if t.borrowed >> k & 1 != 0 {
                        GOLD
                    } else if parent.is_some_and(|p| p.words.get(k).is_some_and(|o| o != word)) {
                        LIFE
                    } else {
                        ui::TEXT
                    };
                    cut(word, x + 46.0 * s, y, cw - 48.0 * s, ink);
                }
                let people = species::def(t.species).plural.to_lowercase();
                let origin = match parent {
                    Some(p) => format!("Nació en {} en el año {}, a partir del {}.", t.origin, t.founded / DAYS_PER_YEAR, p.name),
                    None => format!("Una de las primeras lenguas de los {people}, nacida en {}.", t.origin),
                };
                let now = match t.extinct.filter(|_| t.cities == 0) {
                    Some(d) => format!("Nadie la habla desde el año {}.", d / DAYS_PER_YEAR),
                    None if t.cities == 1 => format!("La hablan {} personas en una ciudad.", t.speakers),
                    None => format!("La hablan {} personas en {} ciudades.", t.speakers, t.cities),
                };
                let written = w.books.list.iter().filter(|b| b.tongue == t.id).count();
                let shelf = match written {
                    0 => String::new(),
                    1 => " Se ha escrito un libro en ella.".to_string(),
                    n => format!(" Se han escrito {n} libros en ella."),
                };
                foot(&[
                    (capitalise(&t.name), LETTERS),
                    (format!("{origin} {now}{shelf}"), ui::TEXT),
                    ("En verde, las palabras que han cambiado desde su lengua madre; en dorado, las que tomó de otras.".to_string(), ui::DIM),
                ]);
            }
        }
        let (_, close) = text_button(cx, art, "Cerrar", left, r.y + dh - 16.0 * s, 12.0 * s, false);
        if tab != self.letters_tab {
            page = 0;
        }
        (self.letters_tab, self.letters_page, self.letters_city, self.letters_tongue) = (tab, page, city, chosen);
        if let Some((x, y)) = go {
            self.cam.center_on(x as f32, y as f32);
            self.show_letters = false;
        }
        if close || cx.outside(r) {
            self.show_letters = false;
        }
    }

    /// The wars going on with their armies, the battles of the past, and
    /// those who made a name in them.
    fn wars_dialog(&mut self, cx: &mut Ctx) {
        const ROWS: usize = 18;
        let s = cx.s;
        let art = &self.art;
        let w = &self.world;
        let (dw, row_h) = (400.0 * s, 10.0 * s);
        let dh = 24.0 * s + (ROWS + 1) as f32 * row_h + 6.0 * s + 3.0 * 9.0 * s + 22.0 * s;
        let r = Rect::new(((screen_width() - dw) / 2.0).round(), ((screen_height() - dh) / 2.0).round(), dw, dh);
        cx.over = true;
        panel(r, s);
        let (left, right) = (r.x + 8.0 * s, r.x + dw - 8.0 * s);
        let (mut tab, mut page) = (self.wars_tab, self.wars_page);
        let mut bx = left;
        for (i, name) in ["Guerras", "Batallas", "Honores", "Reliquias"].iter().enumerate() {
            let (b, clicked) = text_button(cx, art, name, bx, r.y + 4.0 * s, 12.0 * s, self.wars_tab == i);
            if clicked {
                (tab, page) = (i, 0);
            }
            bx += b.w + 2.0 * s;
        }
        let top = r.y + 24.0 * s;
        let fy = top + (ROWS + 1) as f32 * row_h + 4.0 * s;
        draw_rectangle(r.x + 6.0 * s, fy - 2.0 * s, dw - 12.0 * s, s, col(ui::BORDER));
        let foot = |lines: &[(String, u32)]| {
            let wrapped = lines.iter().flat_map(|(t, c)| text::wrap(art, t, s, dw - 16.0 * s).into_iter().map(move |l| (l, *c)));
            for (k, (part, c)) in wrapped.take(4).enumerate() {
                text::draw(art, &part, left, fy + 2.0 * s + k as f32 * 9.0 * s, s, col(c));
            }
        };
        let cut = |t: &str, x: f32, y: f32, room: f32, c: Color| text::draw(art, &text::fit(art, t, s, room), x, y, s, c);
        let about = |t: String| text::draw(art, &t, right - text::width(art, &t, s), r.y + 7.0 * s, s, col(ui::DIM));
        let chip = |x: f32, y: f32, c: Color| draw_rectangle(x, y, 6.0 * s, 6.0 * s, c);
        let mut go: Option<(f32, f32)> = None;
        let mut pages = 1;
        match self.wars_tab {
            0 => {
                const EACH: usize = 6;
                let wars = &w.wars;
                pages = wars.len().div_ceil(ROWS / EACH).max(1);
                page = page.min(pages - 1);
                about(match wars.len() {
                    0 => "El mundo está en paz".to_string(),
                    1 => "1 guerra en curso".to_string(),
                    n => format!("{n} guerras en curso"),
                });
                for (k, war) in wars.iter().skip(page * (ROWS / EACH)).take(ROWS / EACH).enumerate() {
                    let y = top + (k * EACH) as f32 * row_h;
                    let sides = [war.a, war.b].map(|k| w.kingdom(k));
                    let (Some(a), Some(b)) = (sides[0], sides[1]) else { continue };
                    let since = w.day().saturating_sub(war.since);
                    let long = match since / DAYS_PER_YEAR {
                        0 => "desde este año".to_string(),
                        1 => "desde hace un año".to_string(),
                        n => format!("desde hace {n} años"),
                    };
                    let mut x = left;
                    x += cut(&a.name, x, y, 140.0 * s, col(ui::ACCENT));
                    x += text::draw(art, " contra ", x, y, s, col(ui::DIM));
                    cut(&b.name, x, y, 140.0 * s, col(ui::ACCENT));
                    text::draw(art, &long, right - text::width(art, &long, s), y, s, col(ui::DIM));
                    for (i, side) in [a, b].into_iter().enumerate() {
                        let y = y + (1 + i * 2) as f32 * row_h;
                        let row = Rect::new(r.x + 5.0 * s, y - 2.0 * s, dw - 10.0 * s, 2.0 * row_h);
                        let army = w.warfare.army(side.id);
                        let general = army.and_then(|a| a.general).and_then(|g| w.units.get(g));
                        if cx.hit(row) {
                            draw_rectangle(row.x, row.y, row.w, row.h, col(ui::BG2));
                            if cx.pressed {
                                let seat = side.capital.and_then(|c| w.city(c)).map(|c| (c.cx as f32 + 0.5, c.cy as f32 + 0.5));
                                go = general.map(|g| (g.x, g.y)).or(seat);
                            }
                        }
                        chip(left + 6.0 * s, y, crate::palette::kingdom(side.color));
                        let line = match army {
                            Some(a) => {
                                let who = general.map_or(String::new(), |g| format!(" al mando de {}", g.name));
                                format!("{} en armas{who}: {}", a.men, war::status(w, a))
                            }
                            None => "Sin ejército: solo le queda la guardia de sus ciudades".to_string(),
                        };
                        cut(&line, left + 16.0 * s, y, right - left - 18.0 * s, col(if army.is_some() { ui::TEXT } else { ui::DIM }));
                        let n = |n: u32, one: &str, many: &str| if n == 1 { format!("1 {one}") } else { format!("{n} {many}") };
                        let mut facts = vec![
                            n(war.gains[i], "ciudad tomada", "ciudades tomadas"),
                            n(war.losses[i], "persona caída", "personas caídas"),
                        ];
                        if let Some(e) = army.and_then(|a| a.engine) {
                            let name = e.kind.info().name.to_lowercase();
                            facts.push(if e.done() { format!("{name} en posición") } else { format!("{name} en construcción") });
                        }
                        text::draw(art, &facts.join(" · "), left + 16.0 * s, y + 9.0 * s, s, col(ui::DIM));
                    }
                }
                if wars.is_empty() {
                    text::draw(art, "Ningún reino está en guerra.", left, top, s, col(ui::DIM));
                }
                foot(&[("Haz clic en un bando para ir a su ejército o, si no lo tiene, a su capital.".to_string(), ui::DIM)]);
            }
            1 => {
                let list = &w.warfare.battles;
                pages = list.len().div_ceil(ROWS).max(1);
                page = page.min(pages - 1);
                about(match w.warfare.fought {
                    1 => "1 batalla".to_string(),
                    n => format!("{n} batallas"),
                });
                let columns = [left, left + 28.0 * s, left + 204.0 * s, right - 42.0 * s];
                for (x, t) in columns.iter().zip(["Año", "Batalla", "Vence y pierde", "Fuerzas"]) {
                    text::draw(art, t, *x, top, s, col(ui::DIM));
                }
                let mut read = None;
                for (k, b) in list.iter().rev().skip(page * ROWS).take(ROWS).enumerate() {
                    let y = top + (k + 1) as f32 * row_h;
                    let row = Rect::new(r.x + 5.0 * s, y - 2.0 * s, dw - 10.0 * s, row_h);
                    if cx.hit(row) {
                        draw_rectangle(row.x, row.y, row.w, row.h, col(ui::BG2));
                        read = Some(b);
                        if cx.pressed {
                            go = Some((b.x, b.y));
                        }
                    }
                    let great = b.force[0] + b.force[1] >= 20;
                    text::draw(art, &b.year().to_string(), columns[0], y, s, col(ui::DIM));
                    cut(&b.title(), columns[1], y, columns[2] - columns[1] - 6.0 * s, col(if great { GOLD } else { ui::TEXT }));
                    // the victor first; both faded when nobody won
                    let first = b.winner.unwrap_or(0) as usize;
                    let half = (columns[3] - columns[2]) / 2.0;
                    for (i, side) in [first, 1 - first].into_iter().enumerate() {
                        let x = columns[2] + i as f32 * half;
                        chip(x, y, crate::palette::kingdom(b.colors[side]));
                        let c = if b.winner.is_some() && i == 0 { ui::TEXT } else { ui::DIM };
                        cut(proper(&b.names[side]), x + 9.0 * s, y, half - 13.0 * s, col(c));
                    }
                    text::draw(art, &format!("{} - {}", b.force[first], b.force[1 - first]), columns[3], y, s, col(ui::TEXT));
                }
                if list.is_empty() {
                    text::draw(art, "Todavía no se ha librado ninguna batalla digna de ese nombre.", left, top + row_h, s, col(ui::DIM));
                }
                match read {
                    Some(b) => {
                        let side = |k: usize| {
                            let lead = b.generals[k].as_ref().map_or(String::new(), |g| format!(" al mando de {g}"));
                            let more = match b.sides[k].len() {
                                0 | 1 => String::new(),
                                2 => " y un aliado".to_string(),
                                n => format!(" y {} aliados", n - 1),
                            };
                            format!("{}{more}: {} en liza{lead}, {} caídos", b.names[k], b.force[k], b.fallen[k])
                        };
                        let first = b.winner.unwrap_or(0) as usize;
                        let end = if b.winner.is_some() { "" } else { " Nadie venció." };
                        foot(&[
                            (format!("{}, año {}.{end}", b.title(), b.year()), GOLD),
                            (format!("{}.", side(first)), ui::TEXT),
                            (format!("{}.", side(1 - first)), ui::DIM),
                        ]);
                    }
                    None => foot(&[("Pasa el ratón por una batalla para saber cómo fue; haz clic para ir al lugar.".to_string(), ui::DIM)]),
                }
            }
            3 => {
                // those with most story first, the lost ones last; the story
                // of the one under the mouse on the right
                const EACH: usize = 2;
                let half = (right - left) * 0.46;
                let x1 = left + half + 8.0 * s;
                draw_rectangle(x1 - 6.0 * s, top - 2.0 * s, s, (ROWS + 1) as f32 * row_h, col(ui::BORDER));
                let mut list: Vec<&Relic> = w.relics.list.iter().collect();
                list.sort_by_key(|r| (r.place == Place::Lost, std::cmp::Reverse(r.story.len()), r.id));
                let per = ROWS / EACH;
                pages = list.len().div_ceil(per).max(1);
                page = page.min(pages - 1);
                let about_n = w.relics.about().count();
                about(match (about_n, w.relics.lost) {
                    (1, 0) => "1 reliquia".to_string(),
                    (n, 0) => format!("{n} reliquias"),
                    (n, l) => format!("{n} reliquias y {l} perdidas"),
                });
                let mut read = list.get(page * per).copied();
                for (k, r) in list.iter().skip(page * per).take(per).enumerate() {
                    let y = top + (k * EACH) as f32 * row_h;
                    let row = Rect::new(left - 3.0 * s, y - 2.0 * s, half + 2.0 * s, EACH as f32 * row_h);
                    let lost = r.place == Place::Lost;
                    if cx.hit(row) {
                        draw_rectangle(row.x, row.y, row.w, row.h, col(ui::BG2));
                        read = Some(r);
                        if cx.pressed {
                            go = relics::spot(w, r);
                        }
                    }
                    chip(left, y, if r.realm.is_some() { crate::palette::kingdom(r.color) } else { col(ui::DIM) });
                    let ink = if lost { ui::DIM } else if matches!(r.kind, relics::Kind::Blade | relics::Kind::Crown) { GOLD } else { ui::TEXT };
                    cut(&r.title(), left + 9.0 * s, y, half - 9.0 * s, col(ink));
                    cut(&relics::whereabouts(w, r), left + 9.0 * s, y + 9.0 * s, half - 9.0 * s, col(ui::DIM));
                }
                if list.is_empty() {
                    text::draw(art, "Aún no hay reliquias en este mundo.", left, top, s, col(ui::DIM));
                }
                if let Some(r) = read {
                    let room = right - x1;
                    let mut y = top;
                    text::draw(art, &text::fit(art, &r.title(), s, room), x1, y, s, col(GOLD));
                    y += row_h;
                    let hands = match r.hands {
                        0 => "sin dueño".to_string(),
                        1 => "1 mano".to_string(),
                        n => format!("{n} manos"),
                    };
                    let made = format!("{} · año {} · {hands}", r.kind.name(), r.year());
                    cut(&made, x1, y, room, col(ui::DIM));
                    y += row_h;
                    let mut told: Vec<(String, u32)> = Vec::new();
                    for d in &r.story {
                        for (j, part) in text::wrap(art, &format!("Año {}: {}", d.year(), d.text), s, room).into_iter().enumerate() {
                            told.push((if j == 0 { part } else { format!("  {part}") }, ui::TEXT));
                        }
                    }
                    let fits = ROWS - 2;
                    if told.len() > fits {
                        // the first line, how it all began, and the latest
                        let tail = told.split_off(told.len() - (fits - 2));
                        told.truncate(1);
                        told.push(("…".to_string(), ui::DIM));
                        told.extend(tail);
                    }
                    for (part, c) in told {
                        text::draw(art, &part, x1, y, s, col(c));
                        y += row_h;
                    }
                }
                let effect = read.map_or("", |r| r.kind.effect());
                foot(&[(format!("{effect} Haz clic en una reliquia para ir a donde está."), ui::DIM)]);
            }
            _ => {
                let half = (right - left) / 2.0;
                let x1 = left + half + 4.0 * s;
                draw_rectangle(x1 - 6.0 * s, top - 2.0 * s, s, (ROWS + 1) as f32 * row_h, col(ui::BORDER));
                text::draw(art, "Generales", left, top, s, col(ui::DIM));
                text::draw(art, "Estandartes perdidos", x1, top, s, col(ui::DIM));
                let names = war::generals(w);
                for (k, n) in names.iter().take(ROWS).enumerate() {
                    let y = top + (k + 1) as f32 * row_h;
                    let row = Rect::new(r.x + 5.0 * s, y - 2.0 * s, half - 4.0 * s, row_h);
                    if cx.hit(row) {
                        draw_rectangle(row.x, row.y, row.w, row.h, col(ui::BG2));
                        if cx.pressed {
                            go = n.who.and_then(|g| w.units.get(g)).map(|u| (u.x, u.y));
                        }
                    }
                    chip(left, y, crate::palette::kingdom(n.color));
                    let tally = format!("{} - {}", n.won, n.lost);
                    let tw = text::width(art, &tally, s);
                    let ink = match n.who {
                        Some(g) if w.warfare.led_by(g).is_some() => GOLD,
                        Some(_) => ui::TEXT,
                        None => ui::DIM,
                    };
                    let nw = cut(&n.name, left + 9.0 * s, y, 90.0 * s, col(ink));
                    cut(proper(&n.realm), left + 15.0 * s + nw, y, half - nw - tw - 34.0 * s, col(ui::DIM));
                    text::draw(art, &tally, left + half - 12.0 * s - tw, y, s, col(if n.won > n.lost { ui::GREEN } else { ui::DIM }));
                }
                if names.is_empty() {
                    text::draw(art, "Nadie se ha hecho un nombre aún.", left, top + row_h, s, col(ui::DIM));
                }
                for (k, t) in w.warfare.trophies.iter().rev().take(ROWS / 2).enumerate() {
                    let y = top + (k * 2 + 1) as f32 * row_h;
                    // the cloth itself, in its colours
                    draw_rectangle(x1, y, s, 15.0 * s, col(0xb08040));
                    draw_rectangle(x1 + s, y, 8.0 * s, 8.0 * s, crate::palette::kingdom(t.color));
                    draw_rectangle(x1 + s, y + 3.0 * s, 8.0 * s, s, col_a(0xffffff, 0.35));
                    cut(&t.name, x1 + 14.0 * s, y, right - x1 - 14.0 * s, col(ui::TEXT));
                    let holder = w.kingdom(t.by).map_or("otro reino", |k| proper(&k.name));
                    cut(&format!("En {holder} desde el año {}", t.day / DAYS_PER_YEAR), x1 + 14.0 * s, y + 9.0 * s, right - x1 - 14.0 * s, col(ui::DIM));
                }
                if w.warfare.trophies.is_empty() {
                    text::draw(art, "Todos los reinos conservan el suyo.", x1, top + row_h, s, col(ui::DIM));
                }
                foot(&[(
                    "Batallas ganadas y perdidas: en dorado, quienes mandan un ejército ahora; en gris, quienes ya han muerto. Un reino recupera su estandarte al vencer a quien lo guarda o tomarle una ciudad."
                        .to_string(),
                    ui::DIM,
                )]);
            }
        }
        if pages > 1 {
            let y = r.y + dh - 16.0 * s;
            let label = format!("{} de {pages}", page + 1);
            let lw = text::width(art, &label, s);
            let (_, next) = text_button(cx, art, ">", right - 12.0 * s, y, 12.0 * s, false);
            text::draw(art, &label, right - 16.0 * s - lw, y + 3.0 * s, s, col(ui::DIM));
            let (_, back) = text_button(cx, art, "<", right - 33.0 * s - lw, y, 12.0 * s, false);
            page = (page as i32 + next as i32 - back as i32).clamp(0, pages as i32 - 1) as usize;
        }
        let (_, close) = text_button(cx, art, "Cerrar", left, r.y + dh - 16.0 * s, 12.0 * s, false);
        (self.wars_tab, self.wars_page) = (tab, page);
        if let Some((x, y)) = go {
            self.cam.center_on(x, y);
            self.show_wars = false;
        }
        if close || cx.outside(r) {
            self.show_wars = false;
        }
    }

    /// Every trait the selected creature can have, to give or take away.
    /// The blood and the character of a creature: its genes, copy by copy,
    /// and the traits it was not born with.
    fn traits_dialog(&mut self, cx: &mut Ctx) {
        let s = cx.s;
        let art = &self.art;
        let Some((id, u)) = (match self.selection {
            Selection::Unit(id) => self.world.units.get(id).map(|u| (id, u)),
            _ => None,
        }) else {
            self.show_traits = false;
            return;
        };
        let def = species::def(u.species);
        let sapient = def.kind == Kind::Sapient;
        let wide = screen_width() / s;
        let cols = if wide >= 540.0 {
            4
        } else if wide >= 410.0 {
            3
        } else {
            2
        };
        let (cw, ch) = (128.0 * s, 22.0 * s);
        let w = 12.0 * s + cols as f32 * cw + (cols as f32 - 1.0) * 2.0 * s;
        let room = w - 12.0 * s;
        let genes: Vec<Trait> = Trait::ALL.into_iter().filter(|t| t.info().group == Group::Hereditary).collect();
        let head_h = 32.0 * s;
        let genes_y = head_h + 12.0 * s;
        let mut y = genes_y + genes.len().div_ceil(cols) as f32 * (ch + 2.0 * s) + 2.0 * s;
        // the traits that are not in the blood, in rows, group by group
        let mut spots: Vec<(Trait, f32, f32)> = Vec::new();
        let mut heads: Vec<(Group, f32)> = Vec::new();
        for group in [Group::Character, Group::Acquired] {
            // beasts have instincts, not character
            if group == Group::Character && !sapient {
                continue;
            }
            heads.push((group, y));
            y += 12.0 * s;
            let mut x = 0.0;
            for t in Trait::ALL.into_iter().filter(|t| t.info().group == group && (sapient || *t != Trait::Mage)) {
                let bw = text::width(art, t.info().name, s) + 8.0 * s;
                if x + bw > room {
                    x = 0.0;
                    y += 14.0 * s;
                }
                spots.push((t, x, y));
                x += bw + 2.0 * s;
            }
            y += 16.0 * s;
        }
        let hint_y = y + 2.0 * s;
        let h = hint_y + 30.0 * s + 6.0 * s;
        let r = Rect::new(((screen_width() - w) / 2.0).round(), ((screen_height() - h) / 2.0).round().max(2.0 * s), w, h);
        cx.over = true;
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(), col_a(ui::EDGE, 0.45));
        panel(r, s);
        let left = r.x + 6.0 * s;

        // the head: who it is
        let tile = Rect::new(left, r.y + 5.0 * s, 22.0 * s, 22.0 * s);
        draw_rectangle(tile.x, tile.y, tile.w, tile.h, col(ui::WELL));
        outline(tile, s, col(ui::EDGE));
        let ua = art.unit(u.species);
        let (uw, uh) = art.size(ua.frames[0]);
        let k = if uw * 3.0 <= 20.0 && uh * 3.0 <= 20.0 { 3.0 * s } else { 2.0 * s };
        let (px, py) = (tile.x + ((tile.w - uw * k) / 2.0).floor(), tile.y + ((tile.h - uh * k) / 2.0).floor());
        art.draw(ua.frames[0], px, py, k, false, WHITE);
        if let Some(m) = ua.masks[0] {
            art.draw(m, px, py, k, false, team_color(&self.world, u.kingdom));
        }
        let who = if sapient { u.name.clone() } else { def.name.to_lowercase() };
        let title = format!("Rasgos de {who}");
        let tx = left + 28.0 * s;
        if text::width(art, &title, 2.0 * s) <= room - 44.0 * s {
            text::draw(art, &title, tx, r.y + 5.0 * s, 2.0 * s, col(ui::ACCENT));
        } else {
            text::draw(art, &title, tx, r.y + 8.0 * s, s, col(ui::ACCENT));
        }
        let mut sub = def.name.to_string();
        if let Some(l) = self.world.lineages.get(u.lineage as usize) {
            sub.push_str(&format!(" · linaje {}", l.name));
        }
        sub.push_str(&format!(" · generación {}", u.generation));
        text::draw(art, &text::fit(art, &sub, s, room - 30.0 * s), tx, r.y + 21.0 * s, s, col(ui::DIM));
        let xr = Rect::new(r.x + w - 14.0 * s, r.y + 3.0 * s, 11.0 * s, 11.0 * s);
        let (_, x_click) = button(cx, xr, false);
        text::draw(art, "x", xr.x + 3.0 * s, xr.y + 2.0 * s, s, col(ui::TEXT));

        // the genes: two copies each
        let gy = r.y + genes_y;
        text::draw(art, "Genes: pasan a sus crías", left, gy - 10.0 * s, s, col(ui::HILITE));
        let how = "Dos copias, A y B. Al dominante le basta una; el recesivo pide las dos.";
        let hw = text::width(art, how, s);
        if hw + 110.0 * s <= room {
            text::draw(art, how, r.x + w - 6.0 * s - hw, gy - 10.0 * s, s, col(ui::DIM));
        }
        let (mut hint, mut gene_click, mut toggle) = (None, None, None);
        for (i, &t) in genes.iter().enumerate() {
            let info = t.info();
            let c = Rect::new(left + (i % cols) as f32 * (cw + 2.0 * s), gy + (i / cols) as f32 * (ch + 2.0 * s), cw, ch);
            let bit = t.bit() as u32;
            let copies = [u.genes[0] & bit != 0, u.genes[1] & bit != 0];
            let has = u.has(t);
            let (state, sc) = match (has, copies) {
                (true, _) => ("se muestra", ui::GREEN),
                (false, [false, false]) => ("no lo lleva", ui::DIM),
                // a dominant gene, or both copies of a recessive one, that
                // its opposite cancels out
                (false, [a, b]) if info.dominant || (a && b) => ("anulado", 0xe0a040),
                _ => ("lo porta", 0xe0a040),
            };
            draw_rectangle(c.x, c.y, c.w, c.h, col(if has { ui::GOLD_BG } else { ui::BG2 }));
            outline(c, s, col(if has { ui::ACCENT } else { ui::EDGE }));
            let pips = [Rect::new(c.x + cw - 27.0 * s, c.y + 5.0 * s, 12.0 * s, 12.0 * s), Rect::new(c.x + cw - 14.0 * s, c.y + 5.0 * s, 12.0 * s, 12.0 * s)];
            let kind = if info.dominant { "dom" } else { "rec" };
            let kx = pips[0].x - 3.0 * s - text::width(art, kind, s);
            text::draw(art, kind, kx, c.y + 8.0 * s, s, col(ui::DIM));
            text::draw(art, &text::fit(art, info.name, s, kx - c.x - 6.0 * s), c.x + 4.0 * s, c.y + 3.0 * s, s, col(ui::TEXT));
            text::draw(art, state, c.x + 4.0 * s, c.y + 12.0 * s, s, col(sc));
            for (copy, p) in pips.into_iter().enumerate() {
                let on = copies[copy];
                let hov = cx.hit(p);
                draw_rectangle(p.x, p.y, p.w, p.h, col(if on { ui::ACCENT } else { ui::WELL }));
                outline(p, s, col(if hov { ui::HILITE } else { ui::EDGE }));
                text::draw(art, if copy == 0 { "A" } else { "B" }, p.x + 4.0 * s, p.y + 3.0 * s, s, col(if on { ui::EDGE } else { ui::DIM }));
                if hov && cx.pressed {
                    cx.clicked.set(true);
                    gene_click = Some((t, copy, !on));
                }
            }
            if cx.hit(c) {
                hint = Some(t);
            }
        }
        for (g, y) in heads {
            text::draw(art, g.name(), left, r.y + y, s, col(ui::HILITE));
        }
        for (t, x, y) in spots {
            let has = u.has(t);
            let (b, hit) = text_button(cx, art, t.info().name, left + x, r.y + y, 12.0 * s, has);
            if cx.hit(b) {
                hint = Some(t);
            }
            if hit {
                toggle = Some((t, !has));
            }
        }

        // what the trait under the mouse does, and the way out
        let well = Rect::new(left, r.y + hint_y, room, 30.0 * s);
        draw_rectangle(well.x, well.y, well.w, well.h, col(ui::WELL));
        outline(well, s, col(ui::EDGE));
        let close_w = text::width(art, "Cerrar", s) + 12.0 * s;
        let mutate_w = text::width(art, "Mutar al azar", s) + 12.0 * s;
        let by = well.y + 9.0 * s;
        let (_, close) = padded_button(cx, art, "Cerrar", well.x + well.w - close_w - 5.0 * s, by, 12.0 * s, false, 6.0);
        let (_, mutate) = padded_button(cx, art, "Mutar al azar", well.x + well.w - close_w - mutate_w - 8.0 * s, by, 12.0 * s, false, 6.0);
        let text_w = well.w - close_w - mutate_w - 20.0 * s;
        let (name, line, c) = match hint {
            Some(t) => {
                let i = t.info();
                let name = match i.group {
                    Group::Hereditary => format!("{} · {}", i.name, if i.dominant { "dominante" } else { "recesivo" }),
                    g => format!("{} · {}", i.name, g.name().to_lowercase()),
                };
                (name, i.desc, col(tone_color(i.tone)))
            }
            None => ("Rasgos".to_string(), "Haz clic en una copia, A o B, para ponerla o quitarla, o en un rasgo para darlo o quitarlo.", col(ui::ACCENT)),
        };
        text::draw(art, &name, well.x + 5.0 * s, well.y + 3.0 * s, s, c);
        for (k, l) in text::wrap(art, line, s, text_w).iter().take(2).enumerate() {
            text::draw(art, l, well.x + 5.0 * s, well.y + 12.0 * s + k as f32 * 9.0 * s, s, col(ui::TEXT));
        }

        if gene_click.is_some() || toggle.is_some() || mutate {
            let world = &mut self.world;
            if let Some(u) = world.units.get_mut(id) {
                if let Some((t, copy, on)) = gene_click {
                    orbis_sim::powers::set_gene(u, t, copy, on);
                }
                if let Some((t, on)) = toggle {
                    orbis_sim::powers::give_trait(u, t, on);
                }
                if mutate {
                    orbis_sim::powers::mutate(&mut world.rng, u);
                }
            }
            magic::muster(&mut self.world);
            self.touch_world();
        }
        if close || x_click || cx.outside(r) {
            self.show_traits = false;
        }
    }

    fn laws_dialog(&mut self, cx: &mut Ctx) {
        let s = cx.s;
        let art = &self.art;
        let columns: [&[&str]; 2] = [&["Civilización", "Naturaleza"], &["Criaturas", "Desastres", "Mundo"]];
        let rows_in = |groups: &[&str]| -> usize { groups.iter().map(|g| 1 + LAWS.iter().filter(|l| l.group == *g).count()).sum() };
        let rows = columns.iter().map(|c| rows_in(c)).max().unwrap_or(0);
        let (col_w, row_h) = (150.0 * s, 10.0 * s);
        let w = 2.0 * col_w + 18.0 * s;
        let laws_h = rows as f32 * row_h;
        let h = 20.0 * s + laws_h + 6.0 * s + 40.0 * s + 22.0 * s + 18.0 * s;
        let r = Rect::new(((screen_width() - w) / 2.0).round(), ((screen_height() - h) / 2.0).round(), w, h);
        cx.over = true;
        panel(r, s);
        text::draw(art, "Leyes del mundo", r.x + 8.0 * s, r.y + 6.0 * s, s, col(ui::ACCENT));

        let mut hint: Option<String> = None;
        let mut toggle: Option<Law> = None;
        for (ci, groups) in columns.iter().enumerate() {
            let x0 = r.x + 8.0 * s + ci as f32 * (col_w + 2.0 * s);
            let mut y = r.y + 20.0 * s;
            for g in groups.iter() {
                text::draw(art, g, x0, y, s, col(ui::DIM));
                y += row_h;
                for info in LAWS.iter().filter(|l| l.group == *g) {
                    let row = Rect::new(x0, y - s, col_w, row_h);
                    let hov = cx.hit(row);
                    if hov {
                        draw_rectangle(row.x, row.y, row.w, row.h, col(ui::BG2));
                        hint = Some(info.desc.to_string());
                    }
                    let on = self.world.laws.get(info.law);
                    let b = Rect::new(x0 + 2.0 * s, y, 7.0 * s, 7.0 * s);
                    draw_rectangle(b.x, b.y, b.w, b.h, col(if on { ui::GREEN } else { ui::BG3 }));
                    outline(b, s, col(if hov { ui::HILITE } else { ui::BORDER }));
                    text::draw(art, info.name, x0 + 13.0 * s, y, s, col(if on { ui::TEXT } else { ui::DIM }));
                    if hov && cx.pressed {
                        toggle = Some(info.law);
                    }
                    y += row_h;
                }
            }
        }

        let mut y = r.y + 20.0 * s + laws_h + 4.0 * s;
        draw_rectangle(r.x + 6.0 * s, y, w - 12.0 * s, s, col(ui::BORDER));
        y += 4.0 * s;
        let current = self.world.era.era;
        let d = era::def(current);
        let status = if self.world.laws.get(Law::Eras) {
            format!("Era actual: {} (quedan {} años)", d.name, self.world.era.years_left(self.world.day()))
        } else {
            format!("Era actual: {} (ciclo detenido)", d.name)
        };
        text::draw(art, &status, r.x + 8.0 * s, y, s, col(d.color));
        y += 11.0 * s;
        let mut bx = r.x + 8.0 * s;
        let mut pick = None;
        for e in ERAS {
            let label = era_label(e);
            let bw = text::width(art, label, s) + 8.0 * s;
            if bx + bw > r.x + w - 8.0 * s {
                bx = r.x + 8.0 * s;
                y += 13.0 * s;
            }
            let (b, clicked) = text_button(cx, art, label, bx, y, 11.0 * s, e == current);
            if cx.hit(b) {
                let ed = era::def(e);
                hint = Some(format!("{}: {}. Haz clic para que empiece ahora.", ed.name, ed.desc));
            }
            if clicked {
                pick = Some(e);
            }
            bx += bw + 2.0 * s;
        }
        y += 15.0 * s;
        let help = hint.unwrap_or_else(|| "Pasa el ratón por una ley para ver qué hace; haz clic para activarla o desactivarla. Tus poderes siempre funcionan.".to_string());
        for (k, line) in text::wrap(art, &help, s, w - 16.0 * s).iter().take(2).enumerate() {
            text::draw(art, line, r.x + 8.0 * s, y + k as f32 * 9.0 * s, s, col(ui::TEXT));
        }
        let by = r.y + h - 16.0 * s;
        let (b1, reset) = text_button(cx, art, "Valores por defecto", r.x + 8.0 * s, by, 12.0 * s, false);
        let (_, close) = text_button(cx, art, "Cerrar", r.x + 8.0 * s + b1.w + 4.0 * s, by, 12.0 * s, false);

        if let Some(l) = toggle {
            self.world.laws.toggle(l);
            self.touch_world();
        }
        if let Some(e) = pick {
            era::start(&mut self.world, e);
            self.touch_world();
        }
        if reset {
            self.world.laws = Laws::default();
        }
        if close || (cx.outside(r)) {
            self.show_laws = false;
        }
    }

    fn lineages_dialog(&mut self, cx: &mut Ctx) {
        let s = cx.s;
        let art = &self.art;
        let w = &self.world;
        let row_h = 10.0 * s;
        // the peoples and the beasts (monsters have no family trees)
        let listed: Vec<usize> = species::all_peoples().chain(species::ANIMALS).map(|sp| sp as usize).collect();
        let list_rows = listed.len().max(18);
        let dw = 400.0 * s;
        let dh = 22.0 * s + list_rows as f32 * row_h + 8.0 * s + 3.0 * 9.0 * s + 22.0 * s;
        let r = Rect::new(((screen_width() - dw) / 2.0).round(), ((screen_height() - dh) / 2.0).round(), dw, dh);
        cx.over = true;
        panel(r, s);
        let tx = text::draw(art, "Linajes", r.x + 8.0 * s, r.y + 6.0 * s, s, col(ui::ACCENT));
        text::draw(art, "cada especie y las ramas que han surgido de ella", r.x + 16.0 * s + tx, r.y + 6.0 * s, s, col(ui::DIM));
        let top = r.y + 22.0 * s;
        let mut hint: Option<String> = None;

        // species
        let sw = 118.0 * s;
        let mut pick_species = None;
        for (k, &sp) in listed.iter().enumerate() {
            let y = top + k as f32 * row_h;
            let row = Rect::new(r.x + 6.0 * s, y - s, sw, row_h);
            let alive = w.census.species[sp];
            let active = self.lineage_species == sp;
            let hov = cx.hit(row);
            if active || hov {
                draw_rectangle(row.x, row.y, row.w, row.h, col(if active { ui::BG3 } else { ui::BG2 }));
            }
            let def = species::def(sp as u8);
            let c = if active {
                ui::ACCENT
            } else if alive == 0 {
                ui::DIM
            } else {
                ui::TEXT
            };
            text::draw(art, def.plural, row.x + 3.0 * s, y, s, col(c));
            let n = if alive == 0 { "-".to_string() } else { alive.to_string() };
            text::draw(art, &n, row.x + row.w - text::width(art, &n, s) - 3.0 * s, y, s, col(ui::DIM));
            if hov {
                let branches = w.lineages.iter().filter(|l| l.species as usize == sp && l.extinct.is_none() && l.alive > 0).count();
                hint = Some(format!("{}: {}. {} con vida, en {} linajes.", def.plural, def.description, alive, branches));
                if cx.pressed {
                    pick_species = Some(sp);
                }
            }
        }

        // its family tree
        let lx = r.x + 6.0 * s + sw + 10.0 * s;
        let lw = r.x + dw - 8.0 * s - lx;
        draw_rectangle(lx - 6.0 * s, top - 2.0 * s, s, list_rows as f32 * row_h, col(ui::BORDER));
        let all = &w.lineages;
        let mut rows = lineage_tree(all, self.lineage_species as u8);
        if rows.len() > list_rows {
            // too long: leave out branches long gone without living descendants
            let mut keep = vec![false; all.len()];
            for l in all.iter().filter(|l| l.extinct.is_none() && l.alive > 0) {
                let mut at = Some(l.id);
                while let Some(id) = at {
                    keep[id as usize] = true;
                    at = all[id as usize].parent;
                }
            }
            rows.retain(|&(id, depth)| depth == 0 || keep[id as usize]);
        }
        let hidden = rows.len().saturating_sub(list_rows);
        if hidden > 0 {
            rows.truncate(list_rows - 1);
        }
        let mut focus = None;
        for (k, &(id, depth)) in rows.iter().enumerate() {
            let y = top + k as f32 * row_h;
            let l = &all[id as usize];
            let row = Rect::new(lx - 3.0 * s, y - 2.0 * s, lw + 3.0 * s, row_h);
            let hov = cx.hit(row);
            if hov {
                draw_rectangle(row.x, row.y, row.w, row.h, col(ui::BG2));
                hint = Some(describe_lineage(all, l));
            }
            let alive = l.extinct.is_none() && l.alive > 0;
            let x = lx + depth as f32 * 8.0 * s;
            if depth > 0 {
                draw_rectangle(x - 6.0 * s, y + 3.0 * s, 4.0 * s, s, col(ui::BORDER));
            }
            draw_rectangle(x, y + 2.0 * s, 3.0 * s, 3.0 * s, col(if alive { LIFE } else { ui::DIM }));
            let right = match (alive, l.extinct) {
                (true, _) => l.alive.to_string(),
                (false, Some(t)) => format!("extinto en el año {}", t / DAYS_PER_YEAR),
                (false, None) => "sin miembros".to_string(),
            };
            let rw = text::width(art, &right, s);
            let name = text::fit(art, &l.name, s, (lx + lw - rw - 8.0 * s) - (x + 6.0 * s));
            text::draw(art, &name, x + 6.0 * s, y, s, col(if alive { ui::TEXT } else { ui::DIM }));
            text::draw(art, &right, lx + lw - rw, y, s, col(ui::DIM));
            if hov && cx.pressed && alive {
                focus = Some(id);
            }
        }
        if hidden > 0 {
            let y = top + rows.len() as f32 * row_h;
            text::draw(art, &format!("... y {} linajes más", hidden + 1), lx, y, s, col(ui::DIM));
        }

        let fy = top + list_rows as f32 * row_h + 4.0 * s;
        draw_rectangle(r.x + 6.0 * s, fy - 2.0 * s, dw - 12.0 * s, s, col(ui::BORDER));
        let help = hint.unwrap_or_else(|| {
            "Pasa el ratón por un linaje para ver de dónde viene y qué rasgos lo distinguen; haz clic en uno vivo para ir a uno de sus miembros.".to_string()
        });
        for (k, line) in text::wrap(art, &help, s, dw - 16.0 * s).iter().take(3).enumerate() {
            text::draw(art, line, r.x + 8.0 * s, fy + 2.0 * s + k as f32 * 9.0 * s, s, col(ui::TEXT));
        }
        let (_, close) = text_button(cx, art, "Cerrar", r.x + 8.0 * s, r.y + dh - 16.0 * s, 12.0 * s, false);

        if let Some(sp) = pick_species {
            self.lineage_species = sp;
        }
        if let Some(id) = focus {
            if let Some((uid, x, y)) = self.world.units.iter().find(|u| u.lineage == id).map(|u| (u.id, u.x, u.y)) {
                self.selection = Selection::Unit(uid);
                self.cam.center_on(x, y);
                self.follow = true;
                self.show_lineages = false;
            }
        }
        if close || (cx.outside(r)) {
            self.show_lineages = false;
        }
    }

    fn stats_dialog(&mut self, cx: &mut Ctx) {
        const TABS: [&str; 4] = ["Pueblos", "Fauna", "Reinos", "Mundo"];
        use crate::palette::SPECIES as SPECIES_COLORS;
        let s = cx.s;
        let art = &self.art;
        let w = &self.world;
        let dw = 430.0 * s;
        let dh = 250.0 * s;
        let r = Rect::new(((screen_width() - dw) / 2.0).round(), ((screen_height() - dh) / 2.0).round(), dw, dh);
        cx.over = true;
        panel(r, s);
        let tx = text::draw(art, "Historia", r.x + 8.0 * s, r.y + 6.0 * s, s, col(ui::ACCENT));
        let mut bx = r.x + 16.0 * s + tx;
        let mut tab_click = None;
        for (i, t) in TABS.iter().enumerate() {
            let (b, clicked) = text_button(cx, art, t, bx, r.y + 3.0 * s, 11.0 * s, self.stats_tab == i);
            if clicked {
                tab_click = Some(i);
            }
            bx += b.w + 2.0 * s;
        }
        let years: Vec<u32> = w.history.iter().map(|y| y.year).collect();
        let per = |sp: u8| w.history.iter().map(move |y| y.species.get(sp as usize).copied().unwrap_or(0) as f32).collect::<Vec<f32>>();
        let series: Vec<Series> = match self.stats_tab {
            0 => species::all_peoples()
                .map(|sp| Series { name: species::def(sp).plural.to_string(), color: col(SPECIES_COLORS[sp as usize]), values: per(sp) })
                .filter(|l| species::SAPIENTS.iter().any(|&sp| species::def(sp).plural == l.name) || l.values.iter().any(|&v| v > 0.0))
                .collect(),
            1 => species::ANIMALS
                .iter()
                .map(|&sp| Series { name: species::def(sp).plural.to_string(), color: col(SPECIES_COLORS[sp as usize]), values: per(sp) })
                .collect(),
            2 => {
                let mut realms: Vec<_> = w.living_kingdoms().collect();
                realms.sort_by(|a, b| b.pop.cmp(&a.pop));
                realms
                    .iter()
                    .take(6)
                    .map(|k| Series {
                        name: k.name.clone(),
                        color: crate::palette::kingdom(k.color),
                        values: w.history.iter().map(|y| y.realm_pop(k.id).unwrap_or(0) as f32).collect(),
                    })
                    .collect()
            }
            _ => {
                let pick = |f: fn(&orbis_sim::history::YearStats) -> u16| w.history.iter().map(|y| f(y) as f32).collect::<Vec<f32>>();
                vec![
                    Series { name: "Ciudades".into(), color: col(ui::ACCENT), values: pick(|y| y.cities) },
                    Series { name: "Reinos".into(), color: col(ui::BLUE), values: pick(|y| y.kingdoms) },
                    Series { name: "Guerras".into(), color: col(ui::RED), values: pick(|y| y.wars) },
                    Series { name: "Barcos".into(), color: col(0x8ad0e0), values: pick(|y| y.boats) },
                    Series { name: "Religiones".into(), color: col(FAITH), values: pick(|y| y.faiths) },
                    Series { name: "Rutas comerciales".into(), color: col(GOLD), values: pick(|y| y.routes) },
                ]
            }
        };
        let legend_w = 120.0 * s;
        let chart = Rect::new(r.x + 8.0 * s, r.y + 20.0 * s, dw - legend_w - 20.0 * s, dh - 42.0 * s);
        let hover = line_chart(cx, art, chart, &years, &series);
        // legend: colour, name and the value at the hovered year (or the last)
        let lx = chart.x + chart.w + 8.0 * s;
        let at = hover.unwrap_or(years.len().saturating_sub(1));
        let year_label = years.get(at).map_or(String::new(), |y| format!("Año {y}"));
        text::draw(art, &year_label, lx, chart.y, s, col(ui::DIM));
        for (k, se) in series.iter().enumerate() {
            let y = chart.y + 12.0 * s + k as f32 * 11.0 * s;
            draw_rectangle(lx, y + 2.0 * s, 5.0 * s, 3.0 * s, se.color);
            let v = se.values.get(at).map_or("-".to_string(), |v| format!("{}", v.round()));
            let vw = text::width(art, &v, s);
            let name = text::fit(art, &se.name, s, legend_w - vw - 14.0 * s);
            text::draw(art, &name, lx + 8.0 * s, y, s, col(ui::TEXT));
            text::draw(art, &v, r.x + dw - 8.0 * s - vw, y, s, col(ui::DIM));
        }
        let (_, close) = text_button(cx, art, "Cerrar", r.x + 8.0 * s, r.y + dh - 16.0 * s, 12.0 * s, false);
        if let Some(i) = tab_click {
            self.stats_tab = i;
        }
        if close || (cx.outside(r)) {
            self.show_stats = false;
        }
    }

    /// The whole world in a corner: click (or drag) to fly there.
    /// The whole world in the corner of the dock.
    fn minimap(&mut self, cx: &mut Ctx, r: Rect) {
        let s = cx.s;
        let (gw, gh) = (self.world.grid.w as f32, self.world.grid.h as f32);
        let k = r.w / gw;
        let frame = Rect::new(r.x - s, r.y - s, r.w + 2.0 * s, r.h + 2.0 * s);
        cx.claim(frame);
        self.terrain.draw_mini(r, self.show_territory);
        outline(frame, s, col(ui::EDGE));
        // what the camera sees
        let (x0, y0, x1, y1) = self.cam.view_tiles(0);
        let to = |x: i32, y: i32| (r.x + (x.clamp(0, gw as i32) as f32) * k, r.y + (y.clamp(0, gh as i32) as f32) * k);
        let (ax, ay) = to(x0, y0);
        let (bx, by) = to(x1 + 1, y1 + 1);
        outline(Rect::new(ax.round(), ay.round(), (bx - ax).max(2.0).round(), (by - ay).max(2.0).round()), s.max(1.0), col(0xffffff));
        if let Selection::Unit(id) = self.selection {
            if let Some(u) = self.world.units.get(id) {
                draw_rectangle(r.x + u.x * k - s, r.y + u.y * k - s, 2.0 * s, 2.0 * s, col(ui::ACCENT));
            }
        }
        let held = cx.hit(r) && (cx.pressed || (self.interactive() && is_mouse_button_down(MouseButton::Left)));
        if held {
            let (wx, wy) = ((cx.mouse.x - r.x) / k, (cx.mouse.y - r.y) / k);
            self.cam.center_on(wx, wy);
            self.follow = false;
        }
    }

    fn achievements_dialog(&mut self, cx: &mut Ctx) {
        use crate::achievements::ALL;
        let s = cx.s;
        let art = &self.art;
        let per_col = ALL.len().div_ceil(2);
        let (col_w, row_h) = (175.0 * s, 11.0 * s);
        let dw = 2.0 * col_w + 18.0 * s;
        let dh = 22.0 * s + per_col as f32 * row_h + 4.0 * s + 2.0 * 9.0 * s + 24.0 * s;
        let r = Rect::new(((screen_width() - dw) / 2.0).round(), ((screen_height() - dh) / 2.0).round(), dw, dh);
        cx.over = true;
        panel(r, s);
        let title = format!("Logros ({} de {})", self.achievements.count(), ALL.len());
        text::draw(art, &title, r.x + 8.0 * s, r.y + 6.0 * s, s, col(ui::ACCENT));
        let mut hint = None;
        for (i, a) in ALL.iter().enumerate() {
            let (c, k) = (i / per_col, i % per_col);
            let x = r.x + 8.0 * s + c as f32 * (col_w + 2.0 * s);
            let y = r.y + 22.0 * s + k as f32 * row_h;
            let row = Rect::new(x, y - s, col_w, row_h);
            let done = self.achievements.is_unlocked(i);
            if cx.hit(row) {
                draw_rectangle(row.x, row.y, row.w, row.h, col(ui::BG2));
                hint = Some(a.desc);
            }
            let mark = Rect::new(x + 2.0 * s, y + s, 6.0 * s, 6.0 * s);
            draw_rectangle(mark.x, mark.y, mark.w, mark.h, col(if done { FAITH } else { ui::BG3 }));
            outline(mark, s, col(ui::BORDER));
            text::draw(art, a.name, x + 12.0 * s, y, s, col(if done { ui::TEXT } else { ui::DIM }));
        }
        let fy = r.y + 22.0 * s + per_col as f32 * row_h + 4.0 * s;
        draw_rectangle(r.x + 6.0 * s, fy - 2.0 * s, dw - 12.0 * s, s, col(ui::BORDER));
        let help = hint.unwrap_or("Pasa el ratón por un logro para ver cómo se consigue. Se guardan entre partidas.");
        for (k, line) in text::wrap(art, help, s, dw - 16.0 * s).iter().take(2).enumerate() {
            text::draw(art, line, r.x + 8.0 * s, fy + 2.0 * s + k as f32 * 9.0 * s, s, col(ui::TEXT));
        }
        let (_, close) = text_button(cx, art, "Cerrar", r.x + 8.0 * s, r.y + dh - 16.0 * s, 12.0 * s, false);
        if close || (cx.outside(r)) {
            self.show_achievements = false;
        }
    }

    fn sound_dialog(&mut self, cx: &mut Ctx) {
        use crate::music::Mood;
        let s = cx.s;
        let (w, row_h) = (230.0 * s, 16.0 * s);
        let h = 22.0 * s + 4.0 * row_h + 14.0 * s + 16.0 * s + 2.0 * 9.0 * s + 22.0 * s;
        let r = Rect::new(((screen_width() - w) / 2.0).round(), ((screen_height() - h) / 2.0).round(), w, h);
        cx.over = true;
        panel(r, s);
        let art = &self.art;
        text::draw(art, "Sonido y rendimiento", r.x + 8.0 * s, r.y + 6.0 * s, s, col(ui::ACCENT));
        let live = self.interactive();
        let down = live && is_mouse_button_down(MouseButton::Left);
        if !down {
            self.sound_drag = None;
        }
        let set = self.audio.settings;
        let rows = [("General", set.master), ("Música", set.music), ("Efectos", set.effects), ("Ambiente", set.ambience)];
        let label_w = rows.iter().map(|r| text::width(art, r.0, s)).fold(0.0, f32::max);
        let mut changed = None;
        for (i, (label, value)) in rows.iter().enumerate() {
            let y = r.y + 22.0 * s + i as f32 * row_h;
            text::draw(art, label, r.x + 8.0 * s, y + 2.0 * s, s, col(ui::TEXT));
            let track = Rect::new(r.x + 14.0 * s + label_w, y + s, w - label_w - 52.0 * s, 9.0 * s);
            let grab = Rect::new(track.x - 3.0 * s, track.y - 3.0 * s, track.w + 6.0 * s, track.h + 6.0 * s);
            if cx.pressed && cx.hit(grab) {
                self.sound_drag = Some(i);
            }
            let mut v = *value;
            if self.sound_drag == Some(i) {
                v = ((cx.mouse.x - track.x) / track.w).clamp(0.0, 1.0);
                // snap to whole fives
                v = (v * 20.0).round() / 20.0;
                if v != *value {
                    changed = Some((i, v));
                }
            }
            draw_rectangle(track.x, track.y + 3.0 * s, track.w, 3.0 * s, col(ui::BG3));
            draw_rectangle(track.x, track.y + 3.0 * s, track.w * v, 3.0 * s, col(if set.muted { ui::DIM } else { ui::ACCENT }));
            let knob = Rect::new((track.x + track.w * v - 2.0 * s).round(), track.y, 4.0 * s, 9.0 * s);
            let hot = self.sound_drag == Some(i) || cx.hit(grab);
            draw_rectangle(knob.x, knob.y, knob.w, knob.h, col(if hot { ui::HILITE } else { ui::TEXT }));
            outline(knob, s, col(ui::SHADOW));
            let pct = format!("{}%", (v * 100.0).round() as u32);
            text::draw(art, &pct, track.x + track.w + 6.0 * s, y + 2.0 * s, s, col(ui::DIM));
        }
        if let Some((i, v)) = changed {
            let st = &mut self.audio.settings;
            match i {
                0 => st.master = v,
                1 => st.music = v,
                2 => st.effects = v,
                _ => st.ambience = v,
            }
            self.audio.changed();
            if i == 0 || i == 2 {
                self.audio.play(crate::sounds::Sfx::Click);
            }
        }
        // mute switch
        let y = r.y + 22.0 * s + 4.0 * row_h + 2.0 * s;
        let box_r = Rect::new(r.x + 8.0 * s, y, 9.0 * s, 9.0 * s);
        let (_, toggle) = button(cx, box_r, set.muted);
        if set.muted {
            draw_rectangle(box_r.x + 2.0 * s, box_r.y + 2.0 * s, 5.0 * s, 5.0 * s, col(ui::ACCENT));
        }
        text::draw(art, "Silenciar todo (tecla V)", box_r.x + box_r.w + 5.0 * s, y + s, s, col(ui::TEXT));
        if toggle {
            self.audio.toggle_mute();
        }
        // frame cap: fewer frames, less work for the computer
        let y = y + 14.0 * s;
        text::draw(art, "Fotogramas", r.x + 8.0 * s, y + 2.0 * s, s, col(ui::TEXT));
        let mut bx = r.x + 14.0 * s + text::width(art, "Fotogramas", s);
        for fps in crate::audio::FPS_CHOICES {
            let label = if fps == 0 { "Sin límite".to_string() } else { fps.to_string() };
            let (b, hit) = text_button(cx, art, &label, bx, y, 11.0 * s, set.fps == fps);
            bx += b.w + 3.0 * s;
            if hit && set.fps != fps {
                self.audio.settings.fps = fps;
                self.audio.changed();
                self.audio.play(crate::sounds::Sfx::Click);
            }
        }
        // what is playing
        let fy = y + 16.0 * s;
        draw_rectangle(r.x + 6.0 * s, fy - 2.0 * s, w - 12.0 * s, s, col(ui::BORDER));
        let status = if !self.audio.is_enabled() {
            "Sin sonido en las capturas de prueba.".to_string()
        } else if self.audio.progress() < 1.0 {
            format!("Afinando instrumentos... {}%", (self.audio.progress() * 100.0) as u32)
        } else if self.audio.resting() {
            "La música calla un rato; volverá.".to_string()
        } else {
            let mood = match self.audio.mood() {
                Mood::Calm => "calma",
                Mood::Tense => "tensión: hay combates a la vista",
                Mood::Somber => "pesar: tiempos duros",
            };
            format!("Música en {mood}")
        };
        text::draw(art, &status, r.x + 8.0 * s, fy + 2.0 * s, s, col(ui::DIM));
        text::draw(art, "Todo el sonido se sintetiza en el momento.", r.x + 8.0 * s, fy + 11.0 * s, s, col_a(ui::DIM, 0.7));
        let (_, close) = text_button(cx, art, "Cerrar", r.x + 8.0 * s, r.y + h - 16.0 * s, 12.0 * s, false);
        if close || (cx.outside(r) && self.sound_drag.is_none()) {
            self.show_sound = false;
            self.audio.save();
        }
    }

    fn saves_dialog(&mut self, cx: &mut Ctx) {
        let s = cx.s;
        let art = &self.art;
        let row_h = 24.0 * s;
        let w = 310.0 * s;
        let auto_h = 14.0 * s;
        let h = 20.0 * s + saves::SLOTS as f32 * row_h + (saves::AUTOSAVES + 1) as f32 * auto_h + 38.0 * s;
        let r = Rect::new(((screen_width() - w) / 2.0).round(), ((screen_height() - h) / 2.0).round(), w, h);
        cx.over = true;
        panel(r, s);
        text::draw(art, "Partidas guardadas", r.x + 8.0 * s, r.y + 6.0 * s, s, col(ui::ACCENT));
        let mut save_to = None;
        let mut load_from = None;
        for slot in 0..saves::SLOTS {
            let y = r.y + 18.0 * s + slot as f32 * row_h;
            let row = Rect::new(r.x + 4.0 * s, y, w - 8.0 * s, row_h - 2.0 * s);
            draw_rectangle(row.x, row.y, row.w, row.h, col(if slot % 2 == 0 { ui::BG2 } else { ui::BG }));
            let tx = row.x + 4.0 * s;
            let label_w = text::draw(art, &format!("Ranura {}", slot + 1), tx, y + 3.0 * s, s, col(ui::ACCENT)) + 6.0 * s;
            let info = self.slots.get(slot).and_then(|m| m.as_ref());
            // buttons right-aligned: [Guardar | Sobrescribir] [Cargar]
            let save_label = if info.is_some() { "Sobrescribir" } else { "Guardar" };
            let load_w = text::width(art, "Cargar", s) + 8.0 * s;
            let save_w = text::width(art, save_label, s) + 8.0 * s;
            let load_x = row.x + row.w - 4.0 * s - load_w;
            let save_x = load_x - 3.0 * s - save_w;
            let text_w = save_x - tx - 6.0 * s;
            match info {
                None => {
                    text::draw(art, "Vacía", tx, y + 12.0 * s, s, col(ui::DIM));
                }
                Some(Ok(m)) => {
                    let head = format!("Año {} · {} hab. · {} reinos · {} ciudades", m.year, m.population, m.kingdoms, m.cities);
                    let head = text::fit(art, &head, s, text_w - label_w);
                    text::draw(art, &head, tx + label_w, y + 3.0 * s, s, col(ui::TEXT));
                    let sub = format!(
                        "{} · {} {}x{} · {}",
                        m.era,
                        m.params.shape.name(),
                        m.params.width,
                        m.params.height,
                        saves::ago(m.saved_at)
                    );
                    text::draw(art, &text::fit(art, &sub, s, text_w), tx, y + 12.0 * s, s, col(ui::DIM));
                }
                Some(Err(e)) => {
                    let msg = text::fit(art, &format!("Ilegible: {e}"), s, text_w);
                    text::draw(art, &msg, tx, y + 12.0 * s, s, col(ui::RED));
                }
            }
            let (_, save) = text_button(cx, art, save_label, save_x, y + 5.0 * s, 12.0 * s, false);
            if save {
                save_to = Some(slot);
            }
            if matches!(info, Some(Ok(_))) {
                let (_, load) = text_button(cx, art, "Cargar", load_x, y + 5.0 * s, 12.0 * s, false);
                if load {
                    load_from = Some(Slot::Own(slot));
                }
            }
        }
        // the worlds the game keeps on its own, and how often
        let ay = r.y + 20.0 * s + saves::SLOTS as f32 * row_h;
        draw_rectangle(r.x + 6.0 * s, ay - s, w - 12.0 * s, s, col(ui::BORDER));
        let mut bx = r.x + 8.0 * s + text::draw(art, "Autoguardado", r.x + 8.0 * s, ay + 4.0 * s, s, col(ui::ACCENT)) + 8.0 * s;
        let mut every = None;
        for m in saves::AUTOSAVE_CHOICES {
            let label = if m == 0 { "No".to_string() } else { format!("{m} min") };
            let (b, hit) = text_button(cx, art, &label, bx, ay + 2.0 * s, 11.0 * s, self.audio.settings.autosave == m);
            bx += b.w + 3.0 * s;
            if hit {
                every = Some(m);
            }
        }
        for (k, info) in self.autosaves.iter().enumerate() {
            let y = ay + 2.0 * s + (k + 1) as f32 * auto_h;
            let load_w = text::width(art, "Cargar", s) + 8.0 * s;
            let load_x = r.x + w - 8.0 * s - load_w;
            let room = load_x - r.x - 14.0 * s;
            let (line, c) = match info {
                None => ("Vacío".to_string(), ui::DIM),
                Some(Ok(m)) => (format!("Año {} · {} hab. · {} ciudades · {}", m.year, m.population, m.cities, saves::ago(m.saved_at)), ui::TEXT),
                Some(Err(e)) => (format!("Ilegible: {e}"), ui::RED),
            };
            text::draw(art, &text::fit(art, &line, s, room), r.x + 8.0 * s, y + 3.0 * s, s, col(c));
            if matches!(info, Some(Ok(_))) {
                let (_, load) = text_button(cx, art, "Cargar", load_x, y, 12.0 * s, false);
                if load {
                    load_from = Some(Slot::Auto(k));
                }
            }
        }
        let fy = r.y + h - 15.0 * s;
        let (b, close) = text_button(cx, art, "Cerrar", r.x + 8.0 * s, fy, 12.0 * s, false);
        let note = format!("F5 guarda en la ranura 1, F9 la carga · {}", saves::dir().display());
        let note = text::fit(art, &note, s, w - b.w - 24.0 * s);
        text::draw(art, &note, r.x + 14.0 * s + b.w, fy + 3.0 * s, s, col(ui::DIM));

        if let Some(m) = every {
            self.audio.settings.autosave = m;
            self.audio.save();
        }
        if let Some(slot) = save_to {
            self.save_slot(slot);
        }
        if let Some(slot) = load_from {
            self.load_slot(slot);
        }
        if close || (cx.outside(r)) {
            self.show_saves = false;
        }
    }

    fn help(&mut self, cx: &mut Ctx) {
        let s = cx.s;
        let art = &self.art;
        let rows = [
            ("Clic izquierdo", "usar el poder elegido"),
            ("Clic derecho / rueda + arrastrar", "mover la cámara"),
            ("Rueda, Q / E", "zoom"),
            ("WASD / flechas", "desplazarse"),
            ("Espacio", "pausa"),
            ("1 - 7", "velocidad del tiempo: x1 es un día por segundo"),
            ("[  ]", "tamaño del pincel"),
            ("Tab", "siguiente categoría"),
            ("K / Mayús+K", "mostrar el mapa político / cambiar de capa"),
            ("R", "lista de reinos"),
            ("F", "seguir a la criatura elegida"),
            ("L", "leyes del mundo y eras"),
            ("P", "partidas guardadas"),
            ("G", "linajes y genética"),
            ("T", "historia en gráficas"),
            ("M", "mostrar u ocultar el minimapa"),
            ("O", "logros"),
            ("B", "árbol de saberes"),
            ("I", "libros e idiomas"),
            ("J", "guerras y batallas"),
            ("U", "complots, bestias, forjas y males"),
            ("X (poseyendo)", "atacar al más cercano; Esc la suelta"),
            ("V", "silenciar o activar el sonido"),
            ("C", "mostrar u ocultar las rutas comerciales"),
            ("F5 / F9", "guardado y carga rápidos"),
            ("N", "nuevo mundo"),
            ("Esc", "inspeccionar / cerrar"),
            ("F12", "captura de pantalla"),
        ];
        let kw = rows.iter().map(|r| text::width(art, r.0, s)).fold(0.0, f32::max);
        let vw = rows.iter().map(|r| text::width(art, r.1, s)).fold(0.0, f32::max);
        let w = kw + vw + 24.0 * s;
        let h = 26.0 * s + rows.len() as f32 * 10.0 * s;
        let r = Rect::new(((screen_width() - w) / 2.0).round(), ((screen_height() - h) / 2.0).round(), w, h);
        cx.over = true;
        panel(r, s);
        text::draw(art, "Controles", r.x + 8.0 * s, r.y + 6.0 * s, s, col(ui::ACCENT));
        for (k, (a, b)) in rows.iter().enumerate() {
            let y = r.y + 20.0 * s + k as f32 * 10.0 * s;
            text::draw(art, a, r.x + 8.0 * s, y, s, col(ui::TEXT));
            text::draw(art, b, r.x + 16.0 * s + kw, y, s, col(ui::DIM));
        }
        if cx.outside(r) {
            self.show_help = false;
        }
    }
}
