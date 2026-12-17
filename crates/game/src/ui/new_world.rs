//! The dialog that makes a new world: its shape, size and settings, who lives
//! in it, its seed, and a picture of the map to come.

use super::*;
use crate::game::SIZES;
use crate::terrain_view;
use orbis_sim::worldgen::{self, DIAL_STEPS, Dial, EVERYONE, GenParams, MapShape, NORMAL};

/// Longest seed one can type.
const SEED_LEN: usize = 18;
/// The picture of the map takes this many art pixels at most.
const PICTURE: (f32, f32) = (144.0, 108.0);
const LEFT: [&str; 5] = ["..#", ".##", "###", ".##", "..#"];
const RIGHT: [&str; 5] = ["#..", "##.", "###", "##.", "#.."];

/// The world being prepared.
pub struct Draft {
    pub params: GenParams,
    /// The seed as typed: a number, or any words.
    pub seed: String,
    /// The keyboard is writing the seed.
    pub typing: bool,
    picture: Option<(GenParams, Texture2D)>,
}

impl Draft {
    /// Starts from the settings of a world, with a seed of its own.
    pub fn new(params: &GenParams, seed: u64) -> Draft {
        Draft { params: GenParams { seed, ..params.clone() }, seed: seed.to_string(), typing: false, picture: None }
    }

    fn set_seed(&mut self, seed: u64) {
        (self.params.seed, self.seed) = (seed, seed.to_string());
    }
}

/// The seed some text stands for: itself when it is a number, else one drawn
/// from its letters. Nothing at all gives none.
pub fn seed_from(text: &str) -> Option<u64> {
    let t = text.trim();
    if t.is_empty() {
        return None;
    }
    Some(t.parse().unwrap_or_else(|_| t.to_lowercase().bytes().fold(0xcbf2_9ce4_8422_2325, |h: u64, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3)) & 0xFFFF_FFFF))
}

/// A row with a value between two arrows; -1 or 1 when one is clicked.
fn stepper(cx: &Ctx, art: &Art, row: Rect, label: &str, value: &str, ends: (bool, bool), usual: bool) -> i32 {
    let s = cx.s;
    let mid = row.y + ((row.h - 7.0 * s) / 2.0).floor();
    text::draw(art, label, row.x, mid, s, col(ui::DIM));
    let bw = 11.0 * s;
    let left = Rect::new(row.x + 56.0 * s, row.y, bw, row.h);
    let right = Rect::new(row.x + row.w - bw, row.y, bw, row.h);
    let mut step = 0;
    for (r, rows, open, by) in [(left, &LEFT, ends.0, -1), (right, &RIGHT, ends.1, 1)] {
        if open {
            let (_, c) = button(cx, r, false);
            if c {
                step = by;
            }
        } else {
            outline(r, s, col(ui::BG3));
        }
        pixels(rows, r.x + 4.0 * s, r.y + ((r.h - 5.0 * s) / 2.0).floor(), s, col(if open { ui::TEXT } else { ui::BG3 }));
    }
    let (x0, x1) = (left.x + left.w, right.x);
    let x = x0 + ((x1 - x0 - text::width(art, value, s)) / 2.0).floor();
    text::draw(art, value, x, mid, s, col(if usual { ui::TEXT } else { ui::ACCENT }));
    step
}

impl Game {
    /// Opens the dialog on the settings of the world being played.
    pub fn open_new_world(&mut self) {
        self.close_dialogs();
        self.draft = Draft::new(&self.params, crate::game::random_seed());
        self.show_new_world = true;
    }

    /// The seed takes the keys while it is being typed.
    fn type_seed(&mut self) {
        let d = &mut self.draft;
        if !d.typing {
            if d.seed.trim().is_empty() {
                d.seed = d.params.seed.to_string();
            }
            return;
        }
        while let Some(c) = get_char_pressed() {
            if (c.is_alphanumeric() || matches!(c, ' ' | '-' | '.')) && d.seed.chars().count() < SEED_LEN {
                d.seed.push(c);
            }
        }
        if is_key_pressed(KeyCode::Backspace) {
            d.seed.pop();
        }
        if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) || is_key_pressed(KeyCode::Escape) {
            d.typing = false;
        }
        if let Some(seed) = seed_from(&d.seed) {
            d.params.seed = seed;
        }
    }

    pub(super) fn new_world_dialog(&mut self, cx: &mut Ctx) {
        self.type_seed();
        let s = cx.s;
        let (row_h, left_w) = (13.0 * s, 160.0 * s);
        let rows = 2 + Dial::ALL.len();
        let w = left_w + PICTURE.0 * s + 30.0 * s;
        let h = 20.0 * s + rows as f32 * row_h + 5.0 * s + 15.0 * s + 25.0 * s + 22.0 * s + 18.0 * s;
        let r = Rect::new(((screen_width() - w) / 2.0).round(), ((screen_height() - h) / 2.0).round(), w, h);
        cx.over = true;
        panel(r, s);
        let art = &self.art;
        let mut p = self.draft.params.clone();
        let blank = p.shape == MapShape::Blank;
        text::draw(art, "Nuevo mundo", r.x + 8.0 * s, r.y + 6.0 * s, s, col(ui::ACCENT));
        let mut hint = None;

        let x = r.x + 8.0 * s;
        let mut y = r.y + 20.0 * s;
        let row = |y: f32| Rect::new(x, y, left_w, row_h - 2.0 * s);
        let wrap = |k: usize, by: i32, n: usize| (k as i32 + by).rem_euclid(n as i32) as usize;

        let k = MapShape::ALL.iter().position(|&m| m == p.shape).unwrap_or(0);
        let by = stepper(cx, art, row(y), "Forma", p.shape.name(), (true, true), k == 0);
        p.shape = MapShape::ALL[wrap(k, by, MapShape::ALL.len())];
        if cx.hit(row(y)) {
            hint = Some(p.shape.describe().to_string());
        }
        y += row_h;

        let k = size_of(&p);
        let by = stepper(cx, art, row(y), "Tamaño", SIZES[k].0, (k > 0, k + 1 < SIZES.len()), k == crate::game::USUAL_SIZE);
        if by != 0 {
            (_, p.width, p.height) = SIZES[(k as i32 + by) as usize];
        }
        if cx.hit(row(y)) {
            let heavy = if k + 1 == SIZES.len() { " Da mucho trabajo al procesador." } else { "" };
            hint = Some(format!("{} por {} casillas.{heavy}", p.width, p.height));
        }
        y += row_h;

        for d in Dial::ALL {
            let (step, info) = (p.dials[d as usize].min(DIAL_STEPS - 1), d.info());
            // a blank map has no land to shape
            let moot = blank && !matches!(d, Dial::Warmth | Dial::Wetness | Dial::Beasts);
            let value = if moot { "-" } else { info.steps[step as usize] };
            let by = stepper(cx, art, row(y), info.name, value, (!moot && step > 0, !moot && step + 1 < DIAL_STEPS), moot || step == NORMAL);
            p.dials[d as usize] = (step as i32 + by) as u8;
            if cx.hit(row(y)) {
                hint = Some(info.desc.to_string());
            }
            y += row_h;
        }

        // the map to come, each tile an art pixel as long as it fits
        let (px, py) = (x + left_w + 14.0 * s, r.y + 20.0 * s);
        let frame = Rect::new(px - s, py - s, (PICTURE.0 + 2.0) * s, (PICTURE.1 + 2.0) * s);
        draw_rectangle(frame.x, frame.y, frame.w, frame.h, col(ui::SHADOW));
        outline(frame, s, col(ui::BORDER));
        if self.draft.picture.as_ref().is_none_or(|(of, _)| !same_map(of, &p)) {
            let map = worldgen::preview(&p, PICTURE.0 as i32);
            let t = Texture2D::from_image(&terrain_view::picture(&map, p.seed));
            t.set_filter(FilterMode::Nearest);
            self.draft.picture = Some((p.clone(), t));
        }
        if let Some((_, t)) = &self.draft.picture {
            let k = (PICTURE.1 / t.height()).min(1.0) * s;
            let (mw, mh) = ((t.width() * k).round(), (t.height() * k).round());
            let (mx, my) = (px + ((PICTURE.0 * s - mw) / 2.0).round(), py + ((PICTURE.1 * s - mh) / 2.0).round());
            draw_texture_ex(t, mx, my, WHITE, DrawTextureParams { dest_size: Some(vec2(mw, mh)), ..Default::default() });
        }
        let about = format!("{}x{} · {:.0} % tierra", p.width, p.height, p.land_share() * 100.0);
        text::draw(art, &about, px + ((PICTURE.0 * s - text::width(art, &about, s)) / 2.0).floor(), py + (PICTURE.1 + 4.0) * s, s, col(ui::DIM));

        // the seed, typed or drawn
        y += 5.0 * s;
        let by = y + 2.0 * s;
        text::draw(art, "Semilla", x, by, s, col(ui::DIM));
        let field = Rect::new(x + 56.0 * s, y, 116.0 * s, 11.0 * s);
        draw_rectangle(field.x, field.y, field.w, field.h, col(ui::SHADOW));
        outline(field, s, col(if self.draft.typing { ui::ACCENT } else { ui::BORDER }));
        let tw = text::draw(art, &self.draft.seed, field.x + 4.0 * s, by, s, col(ui::TEXT));
        if self.draft.typing && (self.time * 2.0) as u64 % 2 == 0 {
            draw_rectangle(field.x + 5.0 * s + tw, by - s, s, 9.0 * s, col(ui::ACCENT));
        }
        let (b, other) = text_button(cx, art, "Otra", field.x + field.w + 3.0 * s, y, 11.0 * s, false);
        let (b2, this) = text_button(cx, art, "La de este mundo", b.x + b.w + 2.0 * s, y, 11.0 * s, false);
        if cx.hit(field) {
            hint = Some("Haz clic y escribe un número o una palabra. La misma semilla con los mismos ajustes da siempre el mismo mundo.".into());
        } else if cx.hit(b) {
            hint = Some("Una semilla al azar.".into());
        } else if cx.hit(b2) {
            hint = Some("Repite la semilla del mundo en el que estás, con estos ajustes o con otros.".into());
        }
        let in_field = cx.pressed && cx.hit(field);

        // who lives in it
        y += 15.0 * s;
        text::draw(art, "Pueblos", x, y + 6.0 * s, s, col(ui::DIM));
        let nobody = blank || p.dial(Dial::Groups) == 0;
        let mut bx = x + 56.0 * s;
        for (k, sp) in species::SAPIENTS.into_iter().enumerate() {
            let b = Rect::new(bx, y, 20.0 * s, 20.0 * s);
            let on = p.peoples & 1 << k != 0;
            let (hov, c) = button(cx, b, on && !nobody);
            draw_icon(self, Icon::Species(sp), b, s);
            if !on || nobody {
                draw_rectangle(b.x + s, b.y + s, b.w - 2.0 * s, b.h - 2.0 * s, col_a(ui::BG, 0.72));
            }
            if c {
                p.peoples ^= 1 << k;
            }
            if hov {
                let d = species::def(sp);
                hint = Some(match (blank, nobody) {
                    (true, _) => "Sin tierra no hay dónde vivir: crea pueblos tú cuando la hayas alzado.".into(),
                    (_, true) => "Con los grupos en «Ninguno» no aparece ningún pueblo.".into(),
                    _ => format!("{}: {}", d.plural, d.description),
                });
            }
            bx += 22.0 * s;
        }
        y += 25.0 * s;

        draw_rectangle(r.x + 6.0 * s, y - 2.0 * s, w - 12.0 * s, s, col(ui::BORDER));
        let hint = hint.unwrap_or_else(|| p.shape.describe().to_string());
        for (k, line) in text::wrap(art, &hint, s, w - 16.0 * s).iter().take(2).enumerate() {
            text::draw(art, line, x, y + 2.0 * s + k as f32 * 9.0 * s, s, col(ui::TEXT));
        }
        y += 22.0 * s;
        let (b, create) = text_button(cx, art, "Crear mundo", x, y, 12.0 * s, true);
        let (b, usual) = text_button(cx, art, "Todo normal", b.x + b.w + 4.0 * s, y, 12.0 * s, false);
        let (_, cancel) = text_button(cx, art, "Cancelar", b.x + b.w + 4.0 * s, y, 12.0 * s, false);

        if usual {
            p = GenParams { seed: p.seed, peoples: EVERYONE, ..Default::default() };
        }
        self.draft.params = p;
        if cx.pressed {
            if in_field && !self.draft.typing {
                clear_input_queue();
            }
            self.draft.typing = in_field;
        }
        if other {
            self.draft.set_seed(crate::game::random_seed());
        }
        if this {
            self.draft.set_seed(self.params.seed);
        }
        if cancel || cx.outside(r) {
            self.close_dialogs();
        }
        if create {
            self.close_dialogs();
            self.regenerate();
        }
    }
}

/// The size whose width is closest to a world's.
fn size_of(p: &GenParams) -> usize {
    (0..SIZES.len()).min_by_key(|&k| (SIZES[k].1 - p.width).abs()).unwrap_or(0)
}

/// Whether two settings give the same map, whoever lives in it.
fn same_map(a: &GenParams, b: &GenParams) -> bool {
    let land = |p: &GenParams| GenParams { peoples: 0, ..p.clone() }.with(Dial::Beasts, 0).with(Dial::Groups, 0);
    land(a) == land(b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn any_text_is_a_seed() {
        assert_eq!(seed_from("42"), Some(42));
        assert_eq!(seed_from(" 42 "), Some(42));
        assert_eq!(seed_from("  "), None);
        assert_eq!(seed_from("Mar en Calma"), seed_from("mar en calma"));
        assert_ne!(seed_from("mar"), seed_from("ram"));
        assert!(seed_from("-5").is_some() && seed_from("99999999999999999999999").is_some());
    }

    #[test]
    fn the_picture_is_redone_only_for_another_map() {
        let a = GenParams::default();
        assert!(same_map(&a, &GenParams { peoples: 3, ..a.clone() }.with(Dial::Beasts, 4)));
        assert!(!same_map(&a, &a.clone().with(Dial::Land, 3)));
        assert!(!same_map(&a, &GenParams { seed: 2, ..a.clone() }));
        for (k, &(_, width, height)) in SIZES.iter().enumerate() {
            assert_eq!(size_of(&GenParams { width, height, ..a.clone() }), k);
        }
    }
}
