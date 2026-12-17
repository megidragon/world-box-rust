//! Orbis: a pixel-art god simulation sandbox.

mod achievements;
mod art;
mod audio;
mod autosave;
mod camera;
mod font_data;
mod fx;
mod game;
mod music;
mod palette;
mod saves;
mod scene;
mod sky;
mod sounds;
mod synth;
mod terrain_view;
mod text;
mod tools;
mod ui;

use macroquad::prelude::*;

fn window_conf() -> Conf {
    // test screenshots ignore the mouse and the keyboard: say so
    let test = std::env::args().any(|a| a == "--screenshot");
    Conf {
        window_title: if test { "Orbis (captura de prueba, no responde al ratón)" } else { "Orbis" }.to_owned(),
        window_width: 1280,
        window_height: 800,
        window_resizable: true,
        high_dpi: false,
        sample_count: 1,
        ..Default::default()
    }
}

const USAGE: &str = "Uso: orbis [opciones]
  --seed N              semilla del mundo
  --size tiny|small|medium|large|huge
  --shape continents|pangea|archipelago|twins|innersea|lakes|blank
  --map AJUSTE=N,...    land, relief, warmth, wetness, woods, beasts, groups (0 a 4; 2 es lo normal)
                        y peoples=humanos+mareños
  --new-world           abre el diálogo de mundo nuevo
  --empty               mundo sin pueblos iniciales
  --years N             simula N años antes de empezar
  --speed 0-6           velocidad inicial (0 = x1, un día por segundo; 6 = x64)
  --zoom 0-8            nivel de zoom inicial
  --at X,Y              centra la cámara en la casilla X,Y
  --select-city         selecciona la ciudad más grande
  --kingdoms            abre la lista de reinos
  --tool NOMBRE         herramienta inicial (p. ej. Rayo)
  --ui-scale N          escala de la interfaz
  --apply PODER:X,Y[:R] aplica un poder al empezar (fire, meteor, lava, human, deer, eagle, skeleton...)
  --season NOMBRE       avanza hasta mediados de una estación (primavera, verano, otono, invierno)
  --hour H              hora del día al empezar (0-24; 22 es de noche)
  --continue            sigue con el último mundo autoguardado
  --paused              empieza en pausa
  --fps N               fotogramas por segundo como máximo en esta sesión (0 = sin límite)
  --click X,Y           simula un clic en ese punto de la pantalla en el tercer fotograma (pruebas)
  --era NOMBRE          empieza en una era (calma, bonanza, sequia, tormentas, escarcha, ignea, discordia)
  --disaster NOMBRE     desata un desastre (storm, meteors, quake, wildfire, eruption, locusts, golem, serpent, undead, embers, ogre,
                        tornado)
  --load N              carga la partida de la ranura N
  --quicksave           guarda en la ranura 1 al empezar
  --laws / --saves      abre el diálogo de leyes o el de partidas
  --lineages            abre el árbol de linajes
  --stats               abre la historia en gráficas
  --sound               abre el diálogo de sonido y rendimiento
  --volume N            volumen general de esta sesión (0-100)
  --audio               con --screenshot, carga y reproduce el sonido
  --lore                abre el árbol de saberes del mayor reino
  --books               abre los libros del mundo
  --languages           abre el árbol de las lenguas
  --wars                abre las guerras en curso
  --battles             abre las batallas del pasado
  --honours             abre los generales y los estandartes perdidos
  --relics              abre las reliquias y su historia
  --plots / --bestiary  abre las crónicas en los complots o en las bestias de leyenda
  --forges / --blights  abre las crónicas en las forjas o en los males y despertares
  --layer NOMBRE        pinta el mapa por reinos, culturas, fes, lenguas, casas o pueblos
  --edit                abre el editor de pueblos sobre la mayor ciudad
  --possess             pone en tu mano a la fiera o el monstruo con más presas
  --traits              abre el editor de rasgos de la criatura seleccionada
  --select-ruler        selecciona al soberano del reino más poblado
  --select-mage         selecciona a quien más sabe de magia
  --select-army         selecciona al general del mayor ejército
  --select-boat         selecciona un barco (una nave, si hay alguna)
  --select-caravan      selecciona una caravana o un barco mercante
  --select-wonder       selecciona la ciudad de una maravilla
  --select-ruin         selecciona unas ruinas (las que se excavan, si hay alguna)
  --select-relic        selecciona a quien lleva un arma legendaria (u otra reliquia)
  --routes              muestra las rutas comerciales
  --screenshot RUTA     guarda una captura y sale (tras --frames N)";

#[macroquad::main(window_conf)]
async fn main() {
    let opts = match game::Options::parse() {
        Ok(o) => o,
        Err(e) => {
            if !e.is_empty() {
                eprintln!("{e}\n");
            }
            eprintln!("{USAGE}");
            return;
        }
    };
    // closing the window saves the world first (see Game::frame)
    prevent_quit();
    let mut game = game::Game::new(opts);
    // frames are paced against a steady clock, so the cap holds on average
    // and a slow frame is not made up for with a burst of quick ones
    let mut deadline = std::time::Instant::now();
    while game.frame() {
        let now = std::time::Instant::now();
        match game.frame_budget() {
            Some(budget) => {
                deadline += budget;
                if deadline > now {
                    std::thread::sleep(deadline - now);
                } else {
                    deadline = now;
                }
            }
            None => deadline = now,
        }
        next_frame().await;
    }
}
