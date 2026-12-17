//! The chronicles of plots, great beasts, forges and blights; the layers of
//! the map and their legend; the editor of peoples and the box where new
//! names are typed; and the strip that shows the creature in a god's hand.

use super::*;
use crate::terrain_view::{MapLayer, town_group};
use orbis_sim::awakening;
use orbis_sim::edit::{self, Named};
use orbis_sim::plots::Scheme;
use orbis_sim::possess;
use orbis_sim::smithy::Material;
use orbis_sim::unit::UnitId;
use orbis_sim::World;

const TABS: [&str; 4] = ["Complots", "Bestias", "Forjas", "Males y despertares"];
/// Groups listed in the legend of a map layer.
const LEGEND: usize = 8;

/// A row of buttons that wraps; returns the label clicked and the height used.
fn button_rows(cx: &Ctx, art: &Art, labels: &[(&str, bool)], x: f32, y: f32, room: f32) -> (Option<usize>, f32) {
    let s = cx.s;
    let (mut bx, mut by) = (x, y);
    let mut hit = None;
    for (i, &(label, on)) in labels.iter().enumerate() {
        let bw = text::width(art, label, s) + 8.0 * s;
        if bx > x && bx + bw > x + room {
            bx = x;
            by += 14.0 * s;
        }
        let (b, c) = text_button(cx, art, label, bx, by, 12.0 * s, on);
        if c {
            hit = Some(i);
        }
        bx += b.w + 3.0 * s;
    }
    (hit, by - y + 14.0 * s)
}

/// "hace 3 años", "este año".
fn ago(w: &World, day: u64) -> String {
    match w.day().saturating_sub(day) / DAYS_PER_YEAR {
        0 => "este año".to_string(),
        1 => "hace un año".to_string(),
        n => format!("hace {n} años"),
    }
}

impl Game {
    /// The layers of the map, under their button in the top bar.
    pub(super) fn layers_menu(&mut self, cx: &mut Ctx) {
        let s = cx.s;
        let art = &self.art;
        let mut options: Vec<(Option<MapLayer>, &str)> = vec![(None, "Sin capa")];
        options.extend(MapLayer::ALL.map(|l| (Some(l), l.name())));
        let w = 66.0 * s;
        let h = 5.0 * s + options.len() as f32 * 13.0 * s;
        let x = self.layers_anchor.min(screen_width() - w - 4.0 * s).max(4.0 * s);
        let r = Rect::new(x, 17.0 * s, w, h);
        cx.claim(r);
        panel(r, s);
        let mut pick = None;
        for (k, &(l, name)) in options.iter().enumerate() {
            let on = match l {
                None => !self.show_territory,
                Some(l) => self.show_territory && self.map_layer == l,
            };
            let (_, c) = text_button(cx, art, name, r.x + 3.0 * s, r.y + 3.0 * s + k as f32 * 13.0 * s, 12.0 * s, on);
            if c {
                pick = Some(l);
            }
        }
        match pick {
            Some(None) => self.show_territory = false,
            Some(Some(l)) => {
                self.show_territory = true;
                self.map_layer = l;
            }
            None => {}
        }
        if pick.is_some() || cx.outside(r) {
            self.show_layers = false;
        }
    }

    /// Which colour is which, when the map shows more than realms.
    pub(super) fn layer_legend(&self, cx: &mut Ctx) {
        let layer = self.map_layer;
        if !self.show_territory || layer == MapLayer::Realms {
            return;
        }
        let s = cx.s;
        let art = &self.art;
        let w = &self.world;
        // (group, colour, towns), the largest first
        let mut groups: Vec<(u32, u32, u32)> = Vec::new();
        for c in w.living_cities() {
            let Some((g, color)) = town_group(w, layer, c) else { continue };
            match groups.iter_mut().find(|e| e.0 == g) {
                Some(e) => e.2 += 1,
                None => groups.push((g, color, 1)),
            }
        }
        groups.sort_by(|a, b| b.2.cmp(&a.2).then(a.0.cmp(&b.0)));
        let name = |g: u32| -> String {
            match layer {
                MapLayer::Realms => w.kingdom(g).map_or(String::new(), |k| k.name.clone()),
                MapLayer::Cultures => w.cultures.get(g as usize).map_or(String::new(), |c| format!("de {}", c.name)),
                MapLayer::Faiths => w.religions.get(g as usize).map_or(String::new(), |r| r.name.clone()),
                MapLayer::Tongues => w.tongues.list.get(g as usize).map_or(String::new(), |t| capitalise(&t.name)),
                MapLayer::Houses => society::clan_name(w, g).map_or(String::new(), |c| c.to_string()),
                MapLayer::Peoples => species::def(g as u8).plural.to_string(),
            }
        };
        let more = groups.len().saturating_sub(LEGEND);
        let rows = groups.len().clamp(1, LEGEND) + 1 + (more > 0) as usize;
        let lw = 160.0 * s;
        let lh = 6.0 * s + rows as f32 * 9.0 * s;
        let r = Rect::new(4.0 * s, screen_height() - 40.0 * s - lh - 6.0 * s, lw, lh);
        cx.claim(r);
        panel(r, s);
        let x = r.x + 5.0 * s;
        let mut y = r.y + 4.0 * s;
        text::draw(art, &format!("Mapa: {}", layer.name()), x, y, s, col(ui::ACCENT));
        if groups.is_empty() {
            y += 9.0 * s;
            let none = if layer == MapLayer::Houses { "Ningún reino tiene dinastía" } else { "Ninguna ciudad" };
            text::draw(art, none, x, y, s, col(ui::DIM));
        }
        for &(g, c, n) in groups.iter().take(LEGEND) {
            y += 9.0 * s;
            draw_rectangle(x, y + s, 6.0 * s, 5.0 * s, col(c));
            let towns = if n == 1 { "1 ciudad".to_string() } else { format!("{n} ciudades") };
            let label = text::fit(art, &name(g), s, lw - 62.0 * s);
            text::draw(art, &label, x + 9.0 * s, y, s, col(ui::TEXT));
            text::draw(art, &towns, r.x + lw - 5.0 * s - text::width(art, &towns, s), y, s, col(ui::DIM));
        }
        if more > 0 {
            y += 9.0 * s;
            text::draw(art, &format!("y {more} más"), x, y, s, col(ui::DIM));
        }
    }

    /// Plots, great beasts, forges, blights and awakenings.
    pub(super) fn tales_dialog(&mut self, cx: &mut Ctx) {
        const ROWS: usize = 22;
        let s = cx.s;
        let art = &self.art;
        let w = &self.world;
        let (dw, row_h) = (410.0 * s, 10.0 * s);
        let dh = 26.0 * s + ROWS as f32 * row_h + 22.0 * s;
        let r = Rect::new(((screen_width() - dw) / 2.0).round(), ((screen_height() - dh) / 2.0).round(), dw, dh);
        cx.over = true;
        panel(r, s);
        let (left, right) = (r.x + 8.0 * s, r.x + dw - 8.0 * s);
        let room = right - left;
        let mut tab = self.tales_tab;
        let mut bx = left;
        for (i, name) in TABS.iter().enumerate() {
            let (b, clicked) = text_button(cx, art, name, bx, r.y + 4.0 * s, 12.0 * s, self.tales_tab == i);
            if clicked {
                tab = i;
            }
            bx += b.w + 2.0 * s;
        }
        let bottom = r.y + dh - 20.0 * s;
        let mut y = r.y + 24.0 * s;
        let fits = |y: f32| y + row_h <= bottom;
        let head = |y: &mut f32, t: &str| {
            if fits(*y) {
                text::draw(art, t, left, *y, s, col(ui::ACCENT));
                *y += row_h;
            }
        };
        let put = |y: &mut f32, t: &str, c: u32| {
            if fits(*y) {
                text::draw(art, &text::fit(art, t, s, room), left, *y, s, col(c));
                *y += row_h;
            }
        };
        // a row that can be clicked to go to someone
        let row = |y: &mut f32, t: &str, side: &str, c: u32, go: &mut Option<(UnitId, f32, f32)>, who: Option<&orbis_sim::unit::Unit>| {
            if !fits(*y) {
                return;
            }
            let band = Rect::new(r.x + 5.0 * s, *y - 2.0 * s, dw - 10.0 * s, row_h);
            if let Some(u) = who.filter(|_| cx.hit(band)) {
                draw_rectangle(band.x, band.y, band.w, band.h, col(ui::BG2));
                if cx.pressed {
                    *go = Some((u.id, u.x, u.y));
                }
            }
            let sw = text::width(art, side, s);
            text::draw(art, &text::fit(art, t, s, room - sw - 8.0 * s), left, *y, s, col(c));
            text::draw(art, side, right - sw, *y, s, col(ui::DIM));
            *y += row_h;
        };
        let mut go: Option<(UnitId, f32, f32)> = None;
        let mut incite: Option<Scheme> = None;
        let hint: String;
        match self.tales_tab {
            0 => {
                let p = &w.plots;
                if let Some(k) = self.plot_realm.and_then(|k| w.kingdom(k)) {
                    head(&mut y, &format!("¿Qué tramará la gente de {}?", k.name));
                    let labels: Vec<(&str, bool)> = Scheme::ALL.iter().map(|s| (s.name(), false)).collect();
                    let (hit, used) = button_rows(cx, art, &labels, left, y, room);
                    incite = hit.map(|i| Scheme::ALL[i]);
                    y += used + 4.0 * s;
                }
                let live: Vec<_> = p.list.iter().filter(|p| p.active()).collect();
                head(&mut y, if live.is_empty() { "Nadie conspira ahora mismo" } else { "En marcha" });
                for pl in live.iter().rev() {
                    let leader = w.units.get(pl.leader);
                    let side = format!("{:.0} % · sospecha {:.0} %", pl.progress * 100.0, pl.suspicion * 100.0);
                    row(&mut y, &format!("{} ({})", pl.title(w), pl.realm_name), &side, PLOT, &mut go, leader);
                    let n = pl.members.len() + 1;
                    let target = pl.target.and_then(|t| w.kingdom(t)).map_or(String::new(), |t| format!(", contra {}", t.name));
                    let since = ago(w, pl.started);
                    put(&mut y, &format!("   {n} conjurados{target}, desde {since}"), ui::DIM);
                }
                let ended: Vec<_> = p.list.iter().filter(|p| !p.active()).collect();
                if !ended.is_empty() {
                    y += 3.0 * s;
                    head(&mut y, "Acabados");
                }
                for pl in ended.iter().rev() {
                    let Some((day, how)) = pl.end else { continue };
                    let side = format!("{} · año {}", how.name(), day / DAYS_PER_YEAR);
                    let c = match how {
                        orbis_sim::plots::Outcome::Done => ui::TEXT,
                        _ => ui::DIM,
                    };
                    row(&mut y, &format!("{} ({})", pl.title(w), pl.realm_name), &side, c, &mut go, None);
                }
                hint = format!("{} tramados, {} logrados, {} descubiertos. La herramienta «Complot» elige qué trama una ciudad.", p.hatched, p.done, p.uncovered);
            }
            1 => {
                let b = &w.bestiary;
                let alive: Vec<_> = b.lords.iter().filter(|l| l.died.is_none()).collect();
                head(&mut y, if alive.is_empty() { "No queda ninguna bestia de leyenda" } else { "Bestias de leyenda" });
                for l in alive.iter().rev() {
                    let who = w.units.get(l.unit);
                    let kills = match l.kills {
                        1 => "1 víctima".to_string(),
                        n => format!("{n} víctimas"),
                    };
                    let line = format!("{}, {}", l.called(), species::def(l.species).name.to_lowercase());
                    row(&mut y, &line, &format!("{kills} · desde el año {}", l.born / DAYS_PER_YEAR), GOLD, &mut go, who);
                }
                let fallen: Vec<_> = b.lords.iter().filter(|l| l.died.is_some()).collect();
                if !fallen.is_empty() {
                    y += 3.0 * s;
                    head(&mut y, "Caídas");
                }
                for l in fallen.iter().rev() {
                    let how = match &l.slayer {
                        Some(k) => format!("abatida por {k}"),
                        None => "desaparecida".to_string(),
                    };
                    let year = l.died.unwrap_or(0) / DAYS_PER_YEAR;
                    row(&mut y, &format!("{} ({})", l.called(), how), &format!("año {year}"), ui::DIM, &mut go, None);
                }
                hint = format!("Tragatierras: {} · avisperos: {} · tronadores: {} · simas abiertas: {}. Algunos monstruos nacen con nombre.", b.worms, b.hives, b.thunderers, b.chasms);
            }
            2 => {
                let a = &w.armoury;
                let mats = Material::ALL.iter().zip(a.by_material).map(|(m, n)| format!("{} {n}", m.name())).collect::<Vec<_>>().join(", ");
                put(&mut y, &format!("{} piezas forjadas", a.made), ui::TEXT);
                put(&mut y, &format!("Por material: {mats}"), ui::DIM);
                put(&mut y, &format!("Rotas: {} · obras maestras: {} · armas que se volvieron leyenda: {}", a.broken, a.masterpieces, a.legends), ui::TEXT);
                y += 3.0 * s;
                // the finest pieces carried now
                let mut best: Vec<(&Item, &orbis_sim::unit::Unit)> = Vec::new();
                for u in w.units.iter().filter(|u| species::is_sapient(u.species)) {
                    for i in [smithy::weapon_of(w, u.id), smithy::armour_of(w, u.id)].into_iter().flatten() {
                        best.push((i, u));
                    }
                }
                best.sort_by_key(|b| std::cmp::Reverse((b.0.quality as u8, b.0.kills, b.0.material as u8)));
                head(&mut y, if best.is_empty() { "Nadie lleva armas forjadas" } else { "Las mejores piezas en uso" });
                for (i, u) in best.iter().take(12) {
                    let town = u.city.and_then(|c| w.city(c)).map_or("sin ciudad", |c| c.name.as_str());
                    row(&mut y, &capitalise(&item_line(i)), &format!("{}, {town}", u.name), quality_color(i.quality), &mut go, Some(u));
                }
                let stores: Vec<String> = a.star.iter().filter(|e| e.1 > 0).filter_map(|&(c, n)| w.city(c).map(|c| format!("{} ({n})", c.name))).collect();
                if !stores.is_empty() {
                    y += 3.0 * s;
                    put(&mut y, &format!("Hierro estelar guardado en {}", listed(&stores.iter().map(|s| s.as_str()).collect::<Vec<_>>())), 0x9ab0ff);
                }
                hint = "Madera, piedra, hierro, acero con forja y hierro estelar caído del cielo. Seis muertes hacen leyenda a una obra maestra.".to_string();
            }
            _ => {
                let bl = &w.blights;
                let (mut moon, mut ember) = (0, 0);
                for u in w.units.iter() {
                    match blight::of(w, u.id) {
                        Some(blight::Blight::Moon) => moon += 1,
                        Some(blight::Blight::Ember) => ember += 1,
                        None => {}
                    }
                }
                let dom = w.day() % orbis_sim::DAYS_PER_MONTH;
                let moon_line = if blight::full_moon(w) {
                    "Hay luna llena: los malditos son lobizones".to_string()
                } else {
                    let left = (14 + orbis_sim::DAYS_PER_MONTH - dom) % orbis_sim::DAYS_PER_MONTH;
                    if left == 1 { "Mañana hay luna llena".to_string() } else { format!("Faltan {left} días para la luna llena") }
                };
                head(&mut y, "Males que transforman");
                put(&mut y, &moon_line, if blight::full_moon(w) { 0xe05050 } else { ui::DIM });
                put(&mut y, &format!("Mal de luna: {moon} lo llevan ahora, {} contagios en total, {} noches de lobizón", bl.cursed, bl.turned), ui::TEXT);
                put(&mut y, &format!("Brasa viva: {ember} la llevan ahora, {} contagios en total; {} sanaron", bl.burnt, bl.cured), ui::TEXT);
                y += 3.0 * s;
                head(&mut y, "Despertares");
                let n = w.natures.awakened;
                put(&mut y, &match n {
                    0 => "Ningún linaje de bestias ha despertado todavía".to_string(),
                    1 => "Un linaje de bestias ha despertado como pueblo".to_string(),
                    n => format!("{n} linajes de bestias han despertado como pueblos"),
                }, ui::TEXT);
                let mut near: Vec<(f32, &Lineage)> = w
                    .lineages
                    .iter()
                    .filter(|l| l.extinct.is_none() && l.alive > 0)
                    .filter_map(|l| awakening::progress(w, l.id).filter(|&p| p > 0.0).map(|p| (p, l)))
                    .collect();
                near.sort_by(|a, b| b.0.total_cmp(&a.0));
                for (p, l) in near.iter().take(6) {
                    let people = species::awakens_as(l.species).map_or("", |sp| species::def(sp).plural);
                    let side = format!("{:.0} % hacia {}", p * 100.0, people.to_lowercase());
                    put(&mut y, &format!("{} ({} vivos)", l.name, l.alive), LIFE);
                    y -= row_h;
                    let sw = text::width(art, &side, s);
                    if fits(y) {
                        text::draw(art, &side, right - sw, y, s, col(ui::DIM));
                    }
                    y += row_h;
                }
                let woke: Vec<String> = w
                    .lineages
                    .iter()
                    .filter(|l| species::AWAKENED.contains(&l.species) && l.alive > 0)
                    .map(|l| format!("{} ({})", l.name, l.alive))
                    .collect();
                if !woke.is_empty() {
                    put(&mut y, &format!("Pueblos despiertos: {}", woke.join(", ")), LIFE);
                }
                y += 3.0 * s;
                put(&mut y, &format!("Naturalezas ganadas al ramificarse los linajes: {}; perdidas: {}", w.natures.gained, w.natures.lost), ui::DIM);
                hint = "Cada luna llena el maldito se vuelve lobizón y su mordisco contagia; de quien arde por dentro nace un ascua.".to_string();
            }
        }
        let foot_y = bottom - 2.0 * s;
        draw_rectangle(r.x + 6.0 * s, foot_y - 3.0 * s, dw - 12.0 * s, s, col(ui::BORDER));
        let (b, close) = text_button(cx, art, "Cerrar", left, r.y + dh - 16.0 * s, 12.0 * s, false);
        let hint_lines = text::wrap(art, &hint, s, right - b.x - b.w - 8.0 * s);
        for (k, l) in hint_lines.iter().take(2).enumerate() {
            text::draw(art, l, b.x + b.w + 6.0 * s, foot_y + k as f32 * 8.0 * s, s, col(ui::DIM));
        }
        self.tales_tab = tab;
        if let (Some(scheme), Some(k)) = (incite, self.plot_realm) {
            if orbis_sim::plots::incite(&mut self.world, k, scheme) {
                self.touch_world();
                self.toast(format!("Empieza a tramarse: {}", scheme.name().to_lowercase()));
            } else {
                self.toast("En esa corte nadie se presta a ello".into());
            }
        }
        if let Some((id, x, y)) = go {
            self.selection = Selection::Unit(id);
            self.cam.center_on(x, y);
            self.show_tales = false;
        } else if close || cx.outside(r) {
            self.show_tales = false;
            self.plot_realm = None;
        }
    }

    /// The editor of peoples: a town's culture, faith, language, ruling
    /// house and names; or the nature of a creature's lineage.
    pub(super) fn edit_dialog(&mut self, cx: &mut Ctx) {
        match self.edit_city.filter(|&c| self.world.city(c).is_some()) {
            Some(c) => self.edit_town(cx, c),
            None => match self.selection {
                Selection::Unit(id) if self.world.units.get(id).is_some() => self.edit_lineage(cx, id),
                _ => self.show_edit = false,
            },
        }
    }

    fn edit_town(&mut self, cx: &mut Ctx, cid: u32) {
        enum Do {
            Name(Named, String),
            Custom(Custom, bool),
            Tenet(Tenet, bool),
            NewCulture,
            Culture(u32),
            NewFaith,
            Faith(Option<u32>),
            Tongue(u32),
            House(u32),
        }
        let s = cx.s;
        let art = &self.art;
        let w = &self.world;
        let Some(c) = w.city(cid) else { return };
        let (dw, dh) = (400.0 * s, 262.0 * s);
        let r = Rect::new(((screen_width() - dw) / 2.0).round(), ((screen_height() - dh) / 2.0).round(), dw, dh);
        cx.over = true;
        panel(r, s);
        let (left, right) = (r.x + 8.0 * s, r.x + dw - 8.0 * s);
        let room = right - left;
        let mut todo: Option<Do> = None;
        let mut y = r.y + 6.0 * s;
        text::draw(art, &format!("Editar {}", c.name), left, y, s, col(ui::ACCENT));
        y += 14.0 * s;
        // a label, then buttons after it; returns the button clicked
        let line = |y: f32, label: &str, value: &str, color: u32, buttons: &[&str]| -> Option<usize> {
            let mut x = left + text::draw(art, label, left, y + 2.0 * s, s, col(ui::DIM)) + 4.0 * s;
            x += text::draw(art, &text::fit(art, value, s, 150.0 * s), x, y + 2.0 * s, s, col(color)) + 6.0 * s;
            let mut hit = None;
            for (i, b) in buttons.iter().enumerate() {
                let (rect, c) = text_button(cx, art, b, x, y, 12.0 * s, false);
                if c {
                    hit = Some(i);
                }
                x += rect.w + 3.0 * s;
            }
            hit
        };
        // the town and its realm
        if line(y, "Ciudad", &c.name, ui::TEXT, &["Renombrar"]).is_some() {
            todo = Some(Do::Name(Named::City(cid), c.name.clone()));
        }
        y += 14.0 * s;
        if let Some(k) = w.kingdom(c.kingdom) {
            if line(y, "Reino", &k.name, ui::TEXT, &["Renombrar"]).is_some() {
                todo = Some(Do::Name(Named::Realm(k.id), k.name.clone()));
            }
            y += 14.0 * s;
            // the houses with grown people in the realm, the largest first
            let mut houses: Vec<(u32, u32)> = Vec::new();
            for u in w.units.iter().filter(|u| u.kingdom == Some(k.id) && u.is_adult()) {
                match houses.iter_mut().find(|h| h.0 == u.clan) {
                    Some(h) => h.1 += 1,
                    None => houses.push((u.clan, 1)),
                }
            }
            houses.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
            let ruling = k.dynasty.and_then(|d| society::clan_name(w, d)).unwrap_or("ninguna");
            let pos = houses.iter().position(|h| Some(h.0) == k.dynasty);
            match line(y, "Casa reinante", ruling, 0xe0c080, &["<", ">", "Renombrar"]) {
                Some(2) => {
                    if let Some(d) = k.dynasty {
                        todo = Some(Do::Name(Named::House(d), ruling.to_string()));
                    }
                }
                Some(i) if !houses.is_empty() => {
                    let n = houses.len();
                    let next = match (pos, i) {
                        (Some(p), 0) => (p + n - 1) % n,
                        (Some(p), _) => (p + 1) % n,
                        (None, _) => 0,
                    };
                    if Some(houses[next].0) != k.dynasty {
                        todo = Some(Do::House(houses[next].0));
                    }
                }
                _ => {}
            }
            y += 14.0 * s;
        }
        y += 3.0 * s;
        // culture
        let culture = w.cultures.get(c.culture as usize);
        let others: Vec<u32> = w.cultures.iter().filter(|k| k.extinct.is_none() && k.species == c.species).map(|k| k.id).collect();
        let name = culture.map_or("ninguna".to_string(), |k| format!("de {}", k.name));
        match line(y, "Cultura", &name, 0xb8a0e8, &["<", ">", "Nueva", "Renombrar"]) {
            Some(i @ 0..=1) if !others.is_empty() => {
                let n = others.len();
                let next = match others.iter().position(|&k| k == c.culture) {
                    Some(p) if i == 0 => others[(p + n - 1) % n],
                    Some(p) => others[(p + 1) % n],
                    None => others[0],
                };
                todo = Some(Do::Culture(next));
            }
            Some(2) => todo = Some(Do::NewCulture),
            Some(3) => {
                if let Some(k) = culture {
                    todo = Some(Do::Name(Named::Culture(k.id), k.name.clone()));
                }
            }
            _ => {}
        }
        y += 14.0 * s;
        let mut hovered: Option<(&str, &str)> = None;
        if let Some(k) = culture {
            let labels: Vec<(&str, bool)> = Custom::ALL.iter().map(|m| (m.info().name, k.customs & (1 << *m as u16) != 0)).collect();
            let (hit, used) = button_rows(cx, art, &labels, left + 8.0 * s, y, room - 8.0 * s);
            if let Some(i) = hit {
                let m = Custom::ALL[i];
                todo = Some(Do::Custom(m, !labels[i].1));
            }
            // what a custom means, on hover
            let (mut bx, mut by) = (left + 8.0 * s, y);
            for m in Custom::ALL {
                let bw = text::width(art, m.info().name, s) + 8.0 * s;
                if bx > left + 8.0 * s && bx + bw > right {
                    bx = left + 8.0 * s;
                    by += 14.0 * s;
                }
                if cx.hit(Rect::new(bx, by, bw, 12.0 * s)) {
                    hovered = Some((m.info().name, m.info().desc));
                }
                bx += bw + 3.0 * s;
            }
            y += used + 3.0 * s;
        }
        // faith
        let faith = c.religion.and_then(|f| w.religions.get(f as usize));
        let faiths: Vec<u32> = w.religions.iter().filter(|f| f.extinct.is_none()).map(|f| f.id).collect();
        let fname = faith.map_or("ninguna".to_string(), |f| f.name.clone());
        let fcol = faith.map_or(ui::DIM, |f| f.color);
        match line(y, "Fe", &fname, fcol, &["<", ">", "Nueva", "Ninguna", "Renombrar"]) {
            Some(i @ 0..=1) if !faiths.is_empty() => {
                let n = faiths.len();
                let next = match c.religion.and_then(|f| faiths.iter().position(|&x| x == f)) {
                    Some(p) if i == 0 => faiths[(p + n - 1) % n],
                    Some(p) => faiths[(p + 1) % n],
                    None => faiths[0],
                };
                todo = Some(Do::Faith(Some(next)));
            }
            Some(2) => todo = Some(Do::NewFaith),
            Some(3) if faith.is_some() => todo = Some(Do::Faith(None)),
            Some(4) => {
                if let Some(f) = faith {
                    todo = Some(Do::Name(Named::Faith(f.id), f.name.clone()));
                }
            }
            _ => {}
        }
        y += 14.0 * s;
        if let Some(f) = faith {
            let labels: Vec<(&str, bool)> = Tenet::ALL.iter().map(|t| (t.info().name, f.tenets & (1 << *t as u8) != 0)).collect();
            let (hit, used) = button_rows(cx, art, &labels, left + 8.0 * s, y, room - 8.0 * s);
            if let Some(i) = hit {
                todo = Some(Do::Tenet(Tenet::ALL[i], !labels[i].1));
            }
            let (mut bx, mut by) = (left + 8.0 * s, y);
            for t in Tenet::ALL {
                let bw = text::width(art, t.info().name, s) + 8.0 * s;
                if bx > left + 8.0 * s && bx + bw > right {
                    bx = left + 8.0 * s;
                    by += 14.0 * s;
                }
                if cx.hit(Rect::new(bx, by, bw, 12.0 * s)) {
                    hovered = Some((t.info().name, t.info().desc));
                }
                bx += bw + 3.0 * s;
            }
            y += used + 3.0 * s;
        }
        // language
        let tongue = tongue::of_city(w, cid);
        let tongues: Vec<u32> = w.tongues.list.iter().filter(|t| t.cities > 0 || Some(t.id) == tongue.map(|t| t.id)).map(|t| t.id).collect();
        let tname = tongue.map_or("ninguna".to_string(), |t| capitalise(&t.name));
        match line(y, "Lengua", &tname, LETTERS, &["<", ">", "Renombrar"]) {
            Some(i @ 0..=1) if !tongues.is_empty() => {
                let n = tongues.len();
                let next = match tongue.and_then(|t| tongues.iter().position(|&x| x == t.id)) {
                    Some(p) if i == 0 => tongues[(p + n - 1) % n],
                    Some(p) => tongues[(p + 1) % n],
                    None => tongues[0],
                };
                todo = Some(Do::Tongue(next));
            }
            Some(2) => {
                if let Some(t) = tongue {
                    todo = Some(Do::Name(Named::Tongue(t.id), t.name.clone()));
                }
            }
            _ => {}
        }
        let foot_y = r.y + dh - 38.0 * s;
        draw_rectangle(r.x + 6.0 * s, foot_y - 3.0 * s, dw - 12.0 * s, s, col(ui::BORDER));
        let help = match hovered {
            Some((name, desc)) => format!("{name}: {desc}"),
            None => "Los cambios valen desde ya: la gente sigue sus nuevas costumbres, reza a su nueva fe y habla su nueva lengua.".to_string(),
        };
        for (k, l) in text::wrap(art, &help, s, room).iter().take(2).enumerate() {
            text::draw(art, l, left, foot_y + k as f32 * 8.0 * s, s, col(ui::DIM));
        }
        let (_, close) = text_button(cx, art, "Cerrar", left, r.y + dh - 16.0 * s, 12.0 * s, false);
        let w = &mut self.world;
        let changed = match todo {
            Some(Do::Name(what, current)) => {
                self.start_naming(what, &current);
                false
            }
            Some(Do::Custom(m, on)) => edit::set_custom(w, w.city(cid).map_or(0, |c| c.culture), m, on),
            Some(Do::Tenet(t, on)) => match w.city(cid).and_then(|c| c.religion) {
                Some(f) => edit::set_tenet(w, f, t, on),
                None => false,
            },
            Some(Do::NewCulture) => edit::new_culture(w, cid).is_some(),
            Some(Do::Culture(k)) => edit::adopt_culture(w, cid, k),
            Some(Do::NewFaith) => {
                let made = edit::new_faith(w, cid).is_some();
                if !made {
                    self.toast("Esa ciudad no tiene a nadie que pueda predicar".into());
                }
                made
            }
            Some(Do::Faith(f)) => edit::convert(&mut self.world, cid, f),
            Some(Do::Tongue(t)) => edit::speak(w, cid, t),
            Some(Do::House(h)) => {
                let k = w.city(cid).map(|c| c.kingdom).unwrap_or(0);
                let done = edit::enthrone(w, k, h);
                if !done {
                    self.toast("Esa casa no tiene a nadie mayor de edad en el reino".into());
                }
                done
            }
            None => false,
        };
        if changed {
            self.touch_world();
            self.terrain.rush();
        }
        if self.naming.is_none() && (close || cx.outside(r)) {
            self.show_edit = false;
            self.edit_city = None;
        }
    }

    fn edit_lineage(&mut self, cx: &mut Ctx, id: UnitId) {
        let s = cx.s;
        let art = &self.art;
        let w = &self.world;
        let Some(u) = w.units.get(id) else { return };
        let Some(l) = w.lineages.get(u.lineage as usize) else { return };
        let def = species::def(u.species);
        let (dw, dh) = (330.0 * s, 150.0 * s);
        let r = Rect::new(((screen_width() - dw) / 2.0).round(), ((screen_height() - dh) / 2.0).round(), dw, dh);
        cx.over = true;
        panel(r, s);
        let (left, right) = (r.x + 8.0 * s, r.x + dw - 8.0 * s);
        let mut y = r.y + 6.0 * s;
        text::draw(art, &text::fit(art, &format!("Linaje: {}", l.name), s, dw - 80.0 * s), left, y, s, col(ui::ACCENT));
        let (_, rename) = text_button(cx, art, "Renombrar", right - text::width(art, "Renombrar", s) - 8.0 * s, y - 2.0 * s, 12.0 * s, false);
        y += 12.0 * s;
        text::draw(art, &format!("{} · {} vivos · generación {}", def.name, l.alive, u.generation), left, y, s, col(ui::DIM));
        y += 12.0 * s;
        text::draw(art, "Naturalezas", left, y, s, col(ui::DIM));
        y += 10.0 * s;
        let bits = nature::stored(w, u.lineage);
        let labels: Vec<(&str, bool)> = Nature::ALL.iter().map(|n| (n.info().name, bits & n.bit() != 0)).collect();
        let (hit, used) = button_rows(cx, art, &labels, left, y, right - left);
        let mut hovered = None;
        let (mut bx, mut by) = (left, y);
        for n in Nature::ALL {
            let bw = text::width(art, n.info().name, s) + 8.0 * s;
            if bx > left && bx + bw > right {
                bx = left;
                by += 14.0 * s;
            }
            if cx.hit(Rect::new(bx, by, bw, 12.0 * s)) {
                hovered = Some(n);
            }
            bx += bw + 3.0 * s;
        }
        y += used + 4.0 * s;
        let mut wake = false;
        let mut name_creature = false;
        if let Some(t) = awakening::describe(w, u.lineage) {
            text::draw(art, &t, left, y + 2.0 * s, s, col(LIFE));
            let (_, c) = text_button(cx, art, "Despertarlo", right - text::width(art, "Despertarlo", s) - 8.0 * s, y, 12.0 * s, false);
            wake = c;
            y += 14.0 * s;
        }
        if species::is_sapient(u.species) {
            let (_, c) = text_button(cx, art, &format!("Renombrar a {}", u.name), left, y, 12.0 * s, false);
            name_creature = c;
        }
        let foot_y = r.y + dh - 30.0 * s;
        draw_rectangle(r.x + 6.0 * s, foot_y - 3.0 * s, dw - 12.0 * s, s, col(ui::BORDER));
        let help = match hovered {
            Some(n) => format!("{}: {}", n.info().name, n.info().desc),
            None => "Las naturalezas pasan a las ramas que nazcan de este linaje.".to_string(),
        };
        if let Some(l) = text::wrap(art, &help, s, right - left).first() {
            text::draw(art, l, left, foot_y, s, col(ui::DIM));
        }
        let (_, close) = text_button(cx, art, "Cerrar", left, r.y + dh - 16.0 * s, 12.0 * s, false);
        let (lineage, lname, uname) = (u.lineage, l.name.clone(), u.name.clone());
        if let Some(i) = hit
            && edit::set_nature(&mut self.world, lineage, Nature::ALL[i], !labels[i].1)
        {
            self.touch_world();
        }
        if rename {
            self.start_naming(Named::Lineage(lineage), &lname);
        }
        if name_creature {
            self.start_naming(Named::Creature(id), &uname);
        }
        if wake {
            if awakening::nudge(&mut self.world, lineage) && self.world.natures.awakened > 0 {
                self.touch_world();
            }
            if self.world.lineages.get(lineage as usize).is_some_and(|l| l.extinct.is_some()) {
                self.toast("¡Han despertado!".into());
                self.show_edit = false;
            } else {
                self.toast("Su ingenio crece: con unos cuantos más despertarán".into());
            }
        }
        if self.naming.is_none() && (close || cx.outside(r)) {
            self.show_edit = false;
        }
    }

    /// The box where a new name is typed.
    pub(super) fn naming_box(&mut self, cx: &mut Ctx) {
        let Some((_, text)) = &self.naming else { return };
        let s = cx.s;
        let art = &self.art;
        let (dw, dh) = (220.0 * s, 46.0 * s);
        let r = Rect::new(((screen_width() - dw) / 2.0).round(), ((screen_height() - dh) / 2.0).round() - 60.0 * s, dw, dh);
        cx.over = true;
        panel(r, s);
        let left = r.x + 8.0 * s;
        text::draw(art, "Nuevo nombre", left, r.y + 6.0 * s, s, col(ui::ACCENT));
        let field = Rect::new(left, r.y + 17.0 * s, dw - 16.0 * s, 12.0 * s);
        draw_rectangle(field.x, field.y, field.w, field.h, col(ui::BG2));
        let caret = if ((self.time * 2.0) as u64).is_multiple_of(2) { "_" } else { "" };
        let shown = text::fit(art, &format!("{text}{caret}"), s, field.w - 6.0 * s);
        text::draw(art, &shown, field.x + 3.0 * s, field.y + 2.5 * s, s, col(ui::TEXT));
        text::draw(art, "Intro para aceptar, Esc para dejarlo", left, r.y + 33.0 * s, s, col(ui::DIM));
    }

    /// Who the god is driving, and how.
    pub(super) fn possession_hud(&mut self, cx: &mut Ctx) {
        let w = &self.world;
        let Some(u) = possess::held(w).and_then(|id| w.units.get(id)) else { return };
        let s = cx.s;
        let art = &self.art;
        let def = species::def(u.species);
        let who = if u.name.is_empty() || !species::is_sapient(u.species) { def.name.to_string() } else { format!("{}, {}", u.name, def.name.to_lowercase()) };
        let kills = match w.possession.kills {
            0 => String::new(),
            1 => " · 1 víctima".to_string(),
            n => format!(" · {n} víctimas"),
        };
        let top = format!("En tu mano: {who}{kills}");
        let keys = "WASD mover · clic: ir o atacar · X: atacar al más cercano · Esc: soltar";
        let dw = text::width(art, keys, s).max(text::width(art, &top, s)) + 16.0 * s;
        let dh = 34.0 * s;
        let r = Rect::new(((screen_width() - dw) / 2.0).round(), screen_height() - 40.0 * s - dh - 6.0 * s, dw, dh);
        cx.claim(r);
        panel(r, s);
        text::draw(art, &top, r.x + 8.0 * s, r.y + 5.0 * s, s, col(0xd070ff));
        let frac = (u.hp.max(0) as f32 / u.max_hp.max(1) as f32).clamp(0.0, 1.0);
        let bw = 60.0 * s;
        let bx = r.x + dw - 8.0 * s - bw;
        draw_rectangle(bx, r.y + 6.0 * s, bw, 5.0 * s, col(ui::SHADOW));
        draw_rectangle(bx, r.y + 6.0 * s, bw * frac, 5.0 * s, if frac > 0.4 { col(ui::GREEN) } else { col(ui::RED) });
        text::draw(art, keys, r.x + 8.0 * s, r.y + 19.0 * s, s, col(ui::DIM));
    }
}
