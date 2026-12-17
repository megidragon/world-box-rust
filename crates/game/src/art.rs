//! Original pixel art, defined as text and packed into one texture atlas
//! at startup. Sprites face right; `T` pixels are the realm colour, drawn
//! through a separate white mask so they can be tinted per kingdom.

use std::collections::HashMap;

use macroquad::prelude::*;
use orbis_sim::geology::{MINERALS, Mineral};
use orbis_sim::species::{self, SpeciesId};
use orbis_sim::terrain::Biome;

use crate::font_data;
use crate::palette::{NEUTRAL_TEAM, rgb8};

pub type Spr = u16;

#[derive(Clone, Copy, Debug)]
pub struct SprRect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

#[derive(Clone, Copy)]
pub struct UnitArt {
    pub frames: [Spr; 2],
    pub masks: [Option<Spr>; 2],
    pub child: [Spr; 2],
    pub child_masks: [Option<Spr>; 2],
    /// Albino variants: same shapes, washed-out colours.
    pub pale: [Spr; 2],
    pub pale_child: [Spr; 2],
}

pub struct Icons {
    pub raise: Spr,
    pub lower: Spr,
    pub inspect: Spr,
    pub fire: Spr,
    pub lightning: Spr,
    pub meteor: Spr,
    pub rain: Spr,
    pub quake: Spr,
    pub forest: Spr,
    pub fertilize: Spr,
    pub clear: Spr,
    pub lava: Spr,
    pub war: Spr,
    pub peace: Spr,
    pub bless: Spr,
    pub curse: Spr,
    pub mutate: Spr,
    pub plague: Spr,
    pub heal: Spr,
    pub ally: Spr,
    pub plot: Spr,
    pub storm: Spr,
    pub meteors: Spr,
    pub tornado: Spr,
    pub volcano: Spr,
    pub locust: Spr,
    pub powder: Spr,
    pub cataclysm: Spr,
    pub clone: Spr,
    pub joy: Spr,
    pub love: Spr,
    pub spite: Spr,
    pub babel: Spr,
    pub muse: Spr,
    pub gift: Spr,
    pub silence: Spr,
    pub promote: Spr,
    pub rouse: Spr,
    pub delve: Spr,
    pub bestow: Spr,
    pub awaken: Spr,
    pub moon: Spr,
    pub ember: Spr,
    pub legend: Spr,
    pub possess: Spr,
    pub edit: Spr,
    pub wall: Spr,
    pub palisade: Spr,
    pub ditch: Spr,
    pub stamp: Spr,
    pub sickle: Spr,
    pub axe: Spr,
    pub pick: Spr,
    pub sponge: Spr,
    pub spade: Spr,
    pub demolish: Spr,
    pub border: Spr,
    pub cede: Spr,
    pub freeze: Spr,
    pub thaw: Spr,
    pub hand: Spr,
    pub traits: Spr,
    pub road: Spr,
    pub bridge: Spr,
    pub weather: Spr,
}

/// One season's plants, by biome and age like `Art::trees`.
#[derive(Clone, Copy)]
pub struct Seasonal {
    pub trees: [[Spr; 3]; Biome::COUNT],
    pub sapling: Spr,
    pub bush: [Spr; 2],
}

pub struct Art {
    pub tex: Texture2D,
    pub rects: Vec<SprRect>,
    pub units: Vec<UnitArt>,
    /// What a sapient looks like under the full moon's curse.
    pub feral: UnitArt,
    /// [biome][age 0..=2]
    pub trees: [[Spr; 3]; Biome::COUNT],
    pub sapling: Spr,
    pub bush: [Spr; 2],
    /// Plants in autumn colours (two palettes) and under snow.
    pub autumn: [Seasonal; 2],
    pub winter: Seasonal,
    /// By people, in the order of `species::SAPIENTS`, as the halls.
    pub houses: [Spr; PEOPLES],
    /// [people][camp, hall, keep]
    pub halls: [[Spr; 3]; PEOPLES],
    pub hall_masks: [[Option<Spr>; 3]; PEOPLES],
    pub scaffold: Spr,
    pub flame: [Spr; 3],
    pub ghost: Spr,
    /// By `events::Emote`.
    pub emotes: [Spr; 4],
    pub crown: Spr,
    /// A tent with the realm's pennant.
    pub tent: Spr,
    pub tent_mask: Option<Spr>,
    /// Siege engines at rest and as they strike, by `war::EngineKind`.
    pub engines: [[Spr; 2]; 3],
    pub carry: [Spr; 7],
    /// [mineral][nearly spent, plenty left]
    pub lodes: [[Spr; 2]; MINERALS.len()],
    pub tower: Spr,
    pub tower_mask: Option<Spr>,
    /// Wall segments: [palisade, stone].
    pub walls: [Spr; 2],
    /// Temple; its emblem is tinted with the faith's colour.
    pub temple: Spr,
    pub temple_mask: Option<Spr>,
    pub market: Spr,
    pub market_mask: Option<Spr>,
    pub granary: Spr,
    pub workshop: Spr,
    pub shelves: Spr,
    pub school: Spr,
    /// The great works, in the order of `orbis_sim::wonders::ALL`; the
    /// sanctuary flies its faith's colour.
    pub wonders: [Spr; 6],
    pub sanctuary_mask: Option<Spr>,
    /// Two walking frames of a caravan, with the realm's pennant.
    pub caravan: [Spr; 2],
    pub caravan_mask: Option<Spr>,
    pub merchant: Spr,
    pub merchant_mask: Option<Spr>,
    pub port: Spr,
    pub port_mask: Option<Spr>,
    pub boat: Spr,
    pub barrel: Spr,
    /// Rubble of a great building and two of a small one.
    pub rubble: [Spr; 3],
    pub ship: Spr,
    pub ship_mask: Option<Spr>,
    pub icons: Icons,
    pub glyphs: HashMap<char, (Spr, u8)>,
}

// ------------------------------------------------------------ people

type Rows = &'static [&'static str];
type Pal = &'static [(char, u32)];

const HUMAN: [Rows; 2] = [
    &[".hh.", ".hs.", "sTTs", ".TT.", ".dd.", ".dd."],
    &[".hh.", ".hs.", "sTTs", ".TT.", ".dd.", "d..d"],
];
const HUMAN_CHILD: [Rows; 2] = [&[".h.", ".s.", "sTs", ".d.", ".d."], &[".h.", ".s.", "sTs", ".d.", "d.d"]];
const HUMAN_PAL: Pal = &[('h', 0x5a3820), ('s', 0xf2c69a), ('d', 0x3a3044)];

const SYLVAN: [Rows; 2] = [
    &[".g..", ".gg.", ".gp.", "pTTp", ".TT.", ".TT.", ".bb."],
    &[".g..", ".gg.", ".gp.", "pTTp", ".TT.", ".TT.", "b..b"],
];
const SYLVAN_CHILD: [Rows; 2] = [&[".g.", ".p.", "pTp", ".T.", ".b."], &[".g.", ".p.", "pTp", ".T.", "b.b"]];
const SYLVAN_PAL: Pal = &[('g', 0x3c7a3a), ('p', 0xdfeec0), ('b', 0x5a3a22)];

const STONEBORN: [Rows; 2] = [
    &[".RRR.", ".rry.", "rrTrr", ".TTT.", ".rrr.", ".R.R."],
    &[".RRR.", ".rry.", "rrTrr", ".TTT.", ".rrr.", "R...R"],
];
const STONEBORN_CHILD: [Rows; 2] = [&[".RR.", ".ry.", "rTTr", ".rr."], &[".RR.", ".ry.", "rTTr", "r..r"]];
const STONEBORN_PAL: Pal = &[('R', 0x5c5c68), ('r', 0x9090a0), ('y', 0xffb030)];

const SAURIAN: [Rows; 2] = [
    &["..zz.", "..zyz", "..TT.", ".zTTz", "z.zz.", "..z.z"],
    &["..zz.", "..zyz", "..TT.", ".zTTz", "z.zz.", ".z..z"],
];
const SAURIAN_CHILD: [Rows; 2] = [&[".zz.", ".zyz", "zTT.", ".z.z"], &[".zz.", ".zyz", "zTT.", "..zz"]];
const SAURIAN_PAL: Pal = &[('z', 0x4fa05a), ('y', 0xffe050)];

// shaggy fur, a blue-grey face
const NIVAL: [Rows; 2] = [
    &[".nnn.", ".nff.", ".nnn.", "nTTTn", "nTTTn", ".NNN.", ".N.N."],
    &[".nnn.", ".nff.", ".nnn.", "nTTTn", "nTTTn", ".NNN.", "N...N"],
];
const NIVAL_CHILD: [Rows; 2] = [&[".nn.", ".nf.", "nTTn", "nTTn", ".NN."], &[".nn.", ".nf.", "nTTn", "nTTn", "N..N"]];
const NIVAL_PAL: Pal = &[('n', 0xece6da), ('N', 0xb8aea4), ('f', 0x6a88b0)];

// a coral crest over sea-green skin
const TIDEFOLK: [Rows; 2] = [
    &["cc..", "caa.", ".aka", "aTTa", ".TT.", ".aa.", ".AA."],
    &["cc..", "caa.", ".aka", "aTTa", ".TT.", ".aa.", "A..A"],
];
const TIDEFOLK_CHILD: [Rows; 2] = [&["ca.", ".ak", "aTa", ".a.", ".A."], &["ca.", ".ak", "aTa", ".a.", "A.A"]];
const TIDEFOLK_PAL: Pal = &[('a', 0x48c0b8), ('A', 0x2c8a90), ('k', 0x182838), ('c', 0xf08070)];

// The peoples woken from beasts keep their fur and their faces.
// a wolf on two legs, ears up
const HOWLER: [Rows; 2] = [
    &["g.g..", ".ggg.", ".gggk", "gTTTg", ".TTT.", ".ggg.", ".G.G."],
    &["g.g..", ".ggg.", ".gggk", "gTTTg", ".TTT.", ".ggg.", "G...G"],
];
const HOWLER_CHILD: [Rows; 2] = [&["g.g.", ".ggk", "gTTg", ".TT.", ".GG."], &["g.g.", ".ggk", "gTTg", ".TT.", "G..G"]];
const HOWLER_PAL: Pal = &[('g', 0xa4a4ae), ('G', 0x5c5c68), ('k', 0x202028)];
// broad and shaggy, with a pale muzzle
const SHAGGY: [Rows; 2] = [
    &["b...b.", ".bbbb.", ".bbbnk", "bTTTTb", "bTTTTb", ".bbbb.", ".B..B."],
    &["b...b.", ".bbbb.", ".bbbnk", "bTTTTb", "bTTTTb", ".bbbb.", "B....B"],
];
const SHAGGY_CHILD: [Rows; 2] = [&["b..b", ".bbn", "bTTb", "bTTb", ".BB."], &["b..b", ".bbn", "bTTb", "bTTb", "B..B"]];
const SHAGGY_PAL: Pal = &[('b', 0x8a6040), ('B', 0x4e3420), ('n', 0xd0aa7a), ('k', 0x2a1a10)];
// long ears and a pink nose
const BURROWER: [Rows; 2] = [
    &[".E.E", ".e.e", ".eee", ".eep", "eTTe", ".TT.", ".EE."],
    &[".E.E", ".e.e", ".eee", ".eep", "eTTe", ".TT.", "E..E"],
];
const BURROWER_CHILD: [Rows; 2] = [&["e.e", "eep", "eTe", ".T.", ".E."], &["e.e", "eep", "eTe", ".T.", "E.E"]];
const BURROWER_PAL: Pal = &[('e', 0xc0a888), ('E', 0x7a6450), ('p', 0xe89090)];
// red fur, a white-tipped tail
const VIXEN: [Rows; 2] = [
    &["r.r..", ".rrr.", ".rrwk", ".TTTr", "rTTT.", "wrrr.", ".k.k."],
    &["r.r..", ".rrr.", ".rrwk", ".TTTr", "rTTT.", "wrrr.", "k...k"],
];
const VIXEN_CHILD: [Rows; 2] = [&["r.r.", ".rwk", "rTTr", "wrr.", ".k.k"], &["r.r.", ".rwk", "rTTr", "wrr.", "k..k"]];
const VIXEN_PAL: Pal = &[('r', 0xe07830), ('w', 0xf4f0e8), ('k', 0x3a2a20)];
/// A sapient under the moon: hunched, dark, all claws.
const FERAL: [Rows; 2] = [
    &["f.f...", "fffr..", "ffffk.", ".FfFf.", "cFFFFc", ".FF.F.", ".f..f."],
    &["f.f...", "fffr..", "ffffk.", ".FfFf.", "cFFFFc", ".FF.F.", "f....f"],
];
const FERAL_PAL: Pal = &[('f', 0x4a4048), ('F', 0x2e2630), ('r', 0xff3020), ('k', 0x101010), ('c', 0xe8e4d8)];

// ------------------------------------------------------------ animals

const SHEEP: [Rows; 2] = [&[".www.", "wwwwk", "WWWW.", ".k.k."], &[".www.", "wwwwk", "WWWW.", "k...k"]];
const SHEEP_PAL: Pal = &[('w', 0xf4f2ea), ('W', 0xd4cec2), ('k', 0x34302e)];
const RABBIT: [Rows; 2] = [&["..eE", "eeee", ".e.e"], &["..eE", "eeee", "e.e."]];
const RABBIT_PAL: Pal = &[('e', 0xb09878), ('E', 0x7a6450)];
const WOLF: [Rows; 2] = [
    &["....g.", "gggggG", "GgggG.", ".G..G."],
    &["....g.", "gggggG", "GgggG.", "G...G."],
];
const WOLF_PAL: Pal = &[('g', 0x9a9aa4), ('G', 0x5c5c68)];
const BEAR: [Rows; 2] = [
    &[".....bb", ".bbbbbb", "bbbbbbn", "bbbbbb.", ".B..B.."],
    &[".....bb", ".bbbbbb", "bbbbbbn", "bbbbbb.", "B....B."],
];
const BEAR_PAL: Pal = &[('b', 0x7a5232), ('B', 0x4e3420), ('n', 0xc09a6a)];

// ------------------------------------------------------------ plants

const TEMPERATE_PAL: Pal = &[('l', 0x6cbc4c), ('L', 0x4a9a3a), ('D', 0x2f7430), ('t', 0x6e4628), ('r', 0xe03a4a)];
const TREE_TEMPERATE: [Rows; 3] = [
    &[".l.", "lLD", "LLD", ".t.", ".t."],
    &[".lLL.", "lLLLD", "LlLLD", "LLLDD", ".DDD.", "..t..", "..t.."],
    &["..lLL..", ".lLlLLD", "lLLLLLD", "LLlLLDD", "LLLLDDD", ".DDDDD.", "...t...", "..ttt.."],
];
const PINE_PAL: Pal = &[('P', 0x2e6a4c), ('p', 0x4a8a62), ('w', 0xe8f0f2), ('t', 0x5a3a24)];
const TREE_COLD: [Rows; 3] = [
    &[".P.", "PpP", "PPP", ".t.", ".t."],
    &["..w..", "..P..", ".wPP.", ".PPP.", "wPPPP", "PPPPP", "..t..", "..t.."],
    &["..w..", ".wP..", ".PPP.", "wPPP.", ".PPPP", "wPPPP", "PPPPP", "..t..", "..t.."],
];
const ARID_PAL: Pal = &[('c', 0x6aaa52), ('C', 0x3f7a3a), ('a', 0x8aa040), ('A', 0x6a8a30), ('t', 0x7a5030)];
const TREE_ARID: [Rows; 3] = [
    &[".c.", "cCc", ".C.", ".C."],
    &["..c..", "c.c..", "cCc.c", ".Cccc", "..C..", "..C.."],
    &[".aAAAa.", "aAAAAAa", "..aAa..", "...t...", "...t...", "..t.t.."],
];
const JUNGLE_PAL: Pal = &[('J', 0x2f8a3a), ('j', 0x5ab84c), ('t', 0x6a4a2a)];
const TREE_LUSH: [Rows; 3] = [
    &["J..J", ".JJ.", "JJjJ", "..t.", "..t."],
    &["JJ..JJ", ".JJJJ.", "JJjJJJ", ".JJJJ.", "..tt..", "...t..", "...t..", "..tt.."],
    &["JJ...JJ", ".JJ.JJ.", "JJJjJJJ", ".JJJJJ.", "..JjJ..", "...t...", "...t...", "...t...", "..ttt.."],
];
const WILLOW_PAL: Pal = &[('m', 0x7a9248), ('M', 0x54703a), ('t', 0x4a3a26)];
const TREE_MARSH: [Rows; 3] = [
    &[".m.", "mMm", "m.m", ".t.", "t.t"],
    &["..mm..", ".mMMm.", "mMMMMm", "mMmmMm", "m.tt.m", "..tt..", ".t..t."],
    &["..mmmm..", ".mMMMMm.", "mMMMMMMm", "mMmMMmMm", "mm.tt.mm", "m..tt..m", "...tt...", "..t..t.."],
];
const ACACIA_PAL: Pal = &[('a', 0xa2b04a), ('A', 0x7a8a34), ('t', 0x7a5230)];
const TREE_SAVANNA: [Rows; 3] = [
    &["aaa", ".A.", ".t.", ".t."],
    &[".aaaa.", "aaAaAa", "..tt..", "..t...", "..t..."],
    &["..aaaaa..", "aaaAaaAaa", ".AA.t.AA.", "...t.t...", "....t....", "....t....", "...tt...."],
];
const BLOSSOM_PAL: Pal = &[('l', 0xfcdce8), ('L', 0xf0a4c2), ('D', 0xc86c94), ('t', 0x6a4436), ('r', 0xf8e8a0)];
const GLOW_PAL: Pal = &[('r', 0x7ae0e8), ('R', 0x3ab0d0), ('l', 0xe8fcff), ('v', 0x8a60d8), ('t', 0x5a4e84)];
const TREE_RADIANT: [Rows; 3] = [
    &[".r.", "rRr", ".t.", ".t."],
    &["..r..", ".rRr.", "rRlRr", "vRRRv", "..t..", "..t.."],
    &["...r...", "..rRr..", ".rRlRr.", "rRlRlRr", "vRRRRRv", ".vvtvv.", "...t...", "..ttt.."],
];
// the same shapes through the seasons: two autumn golds and reds for the
// broadleaves, bare snowy boughs and snow-dusted needles in winter
const AUTUMN_PALS: [Pal; 2] = [
    &[('l', 0xf2b648), ('L', 0xd8782c), ('D', 0xa04a24), ('t', 0x6e4628), ('r', 0xc03040)],
    &[('l', 0xf0d050), ('L', 0xc8a032), ('D', 0x8a6a28), ('t', 0x6e4628), ('r', 0xc03040)],
];
const TEMPERATE_WINTER_PAL: Pal = &[('l', 0xf4f8fa), ('L', 0xcdd8e0), ('D', 0x86807a), ('t', 0x5e3e26), ('r', 0x9a3040)];
const PINE_WINTER_PAL: Pal = &[('P', 0x2a5e46), ('p', 0xeef2f4), ('w', 0xf6fafb), ('t', 0x5a3a24)];
const ARID_WINTER_PAL: Pal = &[('c', 0x6aaa52), ('C', 0x3f7a3a), ('a', 0xd8e0d0), ('A', 0x6a8a30), ('t', 0x7a5030)];
const JUNGLE_WINTER_PAL: Pal = &[('J', 0x2f7a3a), ('j', 0xe2eaea), ('t', 0x6a4a2a)];
const WILLOW_WINTER_PAL: Pal = &[('m', 0xdce4e0), ('M', 0x6a7a5a), ('t', 0x4a3a26)];
const ACACIA_WINTER_PAL: Pal = &[('a', 0xe4e4d4), ('A', 0x7a8a34), ('t', 0x7a5230)];
const SAPLING: Rows = &[".l.", "lLl", ".t."];
const BUSH: [Rows; 2] = [&[".LL.", "LlLL", ".DD."], &[".Lr.", "rlLr", ".DD."]];

// ------------------------------------------------------------ buildings

const HOUSE_HUMAN: Rows = &[
    "...rr...", "..rRRr..", ".rRRRRr.", "rRRRRRRr", ".WWWWWW.", ".WbWWWW.", ".WWWWdW.", ".WWWWdW.", ".wwwwdw.",
];
const HOUSE_HUMAN_PAL: Pal =
    &[('r', 0x8a2a20), ('R', 0xc04a32), ('W', 0xeadcb6), ('w', 0xc4b48e), ('b', 0x5a86c0), ('d', 0x6a4026)];
const HOUSE_SYLVAN: Rows = &[
    "..lLLl..", ".lLlLLL.", "lLLLLLLD", "LLLLLLDD", ".DDDDDD.", ".tuttut.", ".ttddtt.", ".ttddtt.", ".uudduu.",
];
const HOUSE_SYLVAN_PAL: Pal =
    &[('l', 0x6cbc4c), ('L', 0x4a9a3a), ('D', 0x2f7430), ('t', 0x8a5a32), ('u', 0x6a4024), ('d', 0x3a2416)];
const HOUSE_STONE: Rows = &["SSSSSSSS", "ssssssss", "sSsssSss", "ssssssss", "sssddsss", "sSsddsSs", "ssSddsss", "SSSddSSS"];
const HOUSE_STONE_PAL: Pal = &[('S', 0x64646e), ('s', 0x9a9aa6), ('d', 0x241e28)];
const HOUSE_SAURIAN: Rows = &["..mmmm..", ".mmmmmm.", "mmrrrrmm", "mmmmmmmm", "mMmmmmMm", "mmmddmmm", "MmmddmmM", "MMMddMMM"];
const HOUSE_SAURIAN_PAL: Pal = &[('m', 0xd0a060), ('M', 0x9a7040), ('r', 0xb8402a), ('d', 0x3a2416)];
// a round tent of hides with a painted band
const HOUSE_NIVAL: Rows = &["...pp...", "..hHHh..", ".hHHHHh.", "hHHHHHHh", "bBbBBbBb", "HHHddHHH", "HhHddHhH", "hhhddhhh"];
const HOUSE_NIVAL_PAL: Pal = &[('p', 0x5a3a24), ('H', 0xe0d8ca), ('h', 0xa89c90), ('b', 0x3c5a90), ('B', 0x6a8cc4), ('d', 0x2a2028)];
// a reed hut on stilts
const HOUSE_TIDE: Rows = &["...tt...", "..tRRt..", ".tRRRRt.", "tRRRRRRt", ".WWWWWW.", ".WcddWW.", ".WWddcW.", "uuuuuuuu", "U..UU..U"];
const HOUSE_TIDE_PAL: Pal =
    &[('t', 0x2a6a74), ('R', 0x46a4a0), ('W', 0xf0dcc0), ('c', 0xe87a6a), ('d', 0x3a3a4a), ('u', 0x9a6a3a), ('U', 0x5a3c24)];

const CAMP: Rows = &[
    "..........TT",
    "..........TT",
    "....cc....p.",
    "...cCCc...p.",
    "..cCCCCc..p.",
    ".cCCCCCCc.p.",
    "cCCCddCCCcp.",
    "cCCCddCCCc.y",
    "cCCCddCCCcFy",
    "..........ll",
];
const CAMP_PAL: Pal =
    &[('c', 0xe2d2a8), ('C', 0xb8a47a), ('d', 0x5a4030), ('p', 0x6a4a2a), ('F', 0xe05020), ('y', 0xffc040), ('l', 0x5a3a20)];
const HALL: Rows = &[
    ".....p......",
    ".....TT.....",
    ".....TTT....",
    ".....p......",
    "....rRRr....",
    "...rRRRRr...",
    "..rRRRRRRr..",
    ".rRRRRRRRRr.",
    "rRRRRRRRRRRr",
    ".WWWWWWWWWW.",
    ".WbWWddWWbW.",
    ".WWWWddWWWW.",
    ".wwwwddwwww.",
];
const KEEP: Rows = &[
    ".T........T.",
    ".TT......TT.",
    ".p........p.",
    "rRr......rRr",
    "RRR......RRR",
    "WWWrRRRRrWWW",
    "WbWRRRRRRWbW",
    "WWWWWWWWWWWW",
    "WWbWWWWWWbWW",
    "WWWWWWWWWWWW",
    "WWWWWddWWWWW",
    "wWWWWddWWWWw",
    "wwwwwddwwwww",
];
const HALL_PALS: [Pal; PEOPLES] = [
    &[('R', 0xc04a32), ('r', 0x8a2a20), ('W', 0xeadcb6), ('w', 0xc4b48e), ('d', 0x6a4026), ('b', 0x5a86c0), ('p', 0x6a4a2a)],
    &[('R', 0x4a9a3a), ('r', 0x2f7430), ('W', 0xb08a5a), ('w', 0x8a6a40), ('d', 0x3a2416), ('b', 0xe8d860), ('p', 0x6a4a2a)],
    &[('R', 0x5a5a66), ('r', 0x3a3a44), ('W', 0x9a9aa6), ('w', 0x74747e), ('d', 0x241e28), ('b', 0xffb030), ('p', 0x4a4a52)],
    &[('R', 0xb8402a), ('r', 0x803020), ('W', 0xd0a060), ('w', 0x9a7040), ('d', 0x3a2416), ('b', 0x3a2416), ('p', 0x6a4a2a)],
    &[('R', 0x5a7ab4), ('r', 0x3a5284), ('W', 0xe0d8ca), ('w', 0xa89c90), ('d', 0x2a2028), ('b', 0xffd070), ('p', 0x5a3a24)],
    &[('R', 0x46a4a0), ('r', 0x2a6a74), ('W', 0xf0dcc0), ('w', 0xccb494), ('d', 0x3a3a4a), ('b', 0xe87a6a), ('p', 0x6a4a2a)],
];
const SCAFFOLD: Rows = &["p......p", "pPPPPPPp", "p.p..p.p", "p..pp..p", "pPPPPPPp", "p.p..p.p", "p..pp..p", "pPPPPPPp"];
const SCAFFOLD_PAL: Pal = &[('p', 0x8a5a30), ('P', 0xc0904a)];

const DEER: [Rows; 2] = [
    &["....a.a", ".....a.", "wbbbbhh", ".bbbbb.", ".b..b.."],
    &["....a.a", ".....a.", "wbbbbhh", ".bbbbb.", "b....b."],
];
const DEER_PAL: Pal = &[('a', 0xd8c8a0), ('b', 0xa86a3a), ('h', 0x8a5430), ('w', 0xf2ece0)];
const GOAT: [Rows; 2] = [&["....hh", "....h.", "gggggk", "ggggg.", ".g.g.."], &["....hh", "....h.", "gggggk", "ggggg.", "g...g."]];
const GOAT_PAL: Pal = &[('g', 0xd8d4c8), ('h', 0x7a6a5a), ('k', 0xa8a090)];
const CAMEL: [Rows; 2] = [
    &[".....hh", "..cc..h", ".ccccch", "cccccc.", ".c..c..", ".c..c.."],
    &[".....hh", "..cc..h", ".ccccch", "cccccc.", ".c..c..", "c....c."],
];
const CAMEL_PAL: Pal = &[('c', 0xd0a868), ('h', 0xb08850)];
const FOX: [Rows; 2] = [&[".....rr", "w.rrrrk", ".rrrr..", ".r..r.."], &[".....rr", "w.rrrrk", ".rrrr..", "r....r."]];
const FOX_PAL: Pal = &[('r', 0xe07830), ('k', 0x3a2a20), ('w', 0xf4f0e8)];
/// Wings up and wings down.
const EAGLE: [Rows; 2] = [
    &["d.....d", "dd...dd", ".dddddh", "...dd.y", "......."],
    &[".......", "....dhy", ".ddddd.", "dd...dd", "d.....d"],
];
const EAGLE_PAL: Pal = &[('d', 0x5a4030), ('h', 0xf0ece0), ('y', 0xf0c030)];
const SKELETON: [Rows; 2] = [
    &[".ww.", ".kw.", "wwww", ".w..", ".ww.", ".w.w"],
    &[".ww.", ".kw.", "wwww", ".w..", ".ww.", "w..w"],
];
const SKELETON_PAL: Pal = &[('w', 0xe8e4d8), ('k', 0x2a2020)];
/// A darting shoal of small silver fish.
const FISH: [Rows; 2] = [&["ss...", "...ss", ".ss.."], &[".ss..", "ss..s", "...ss"]];
const FISH_PAL: Pal = &[('s', 0xd0e4f0)];
/// A whale's back breaking the surface, tail flukes and all.
const WHALE: [Rows; 2] = [
    &["t...bbbbb.", "tbbbbbbbbb", "tbbwwwwbbk", "......bb.."],
    &["....bbbbb.", "tbbbbbbbbb", "tbbwwwwbbk", "t....bb..."],
];
const WHALE_PAL: Pal = &[('b', 0x4a5a78), ('w', 0x9aa8c0), ('t', 0x3a4860), ('k', 0x101020)];
/// Only the fin shows above the water.
const SHARK: [Rows; 2] = [&["..f..", ".ff..", "ggggg"], &["..f..", ".ff..", "gggg."]];
const SHARK_PAL: Pal = &[('f', 0x7a8494), ('g', 0x2e5070)];
const CRAB: [Rows; 2] = [&["r...r", ".rrr.", "r.r.r"], &["r...r", ".rrr.", ".r.r."]];
const CRAB_PAL: Pal = &[('r', 0xe05030)];
/// A walking tree with glowing eyes and root feet.
const GUARDIAN: [Rows; 2] = [
    &[".GGgGGg..", "GGgGGGgG.", "GgYGGYgG.", ".GGGGGGG.", "b.tttt..b", ".btttt.b.", "..tttt...", "..tttt...", "..t..t...", ".tt..tt.."],
    &[".GGgGGg..", "GGgGGGgG.", "GgYGGYgG.", ".GGGGGGG.", "b.tttt..b", ".btttt.b.", "..tttt...", "..tttt...", "..tt.t...", "..t..tt.."],
];
const GUARDIAN_PAL: Pal = &[('G', 0x2f6a30), ('g', 0x4a9a3a), ('Y', 0xd0ff60), ('t', 0x6a4a2a), ('b', 0x5a3a20)];
/// A bird of flame, wings up and down.
const EMBERBIRD: [Rows; 2] = [
    &["o.....o", "oy...yo", ".ryyyrY", "...rr.y", "......."],
    &[".......", "....ryY", ".ryyyr.", "oy...yo", "o.....o"],
];
const EMBERBIRD_PAL: Pal = &[('o', 0xff5a1a), ('y', 0xffc040), ('r', 0xe03a20), ('Y', 0xfff0a0)];
/// A hulking ogre with its club.
const OGRE: [Rows; 2] = [
    &[".ggg..", ".gkg..", "gggggc", "gGGGgc", ".GGG.c", ".ggg..", ".g.g..", ".g.g.."],
    &[".ggg..", ".gkg..", "gggggc", "gGGGgc", ".GGG.c", ".ggg..", ".g..g.", "g...g."],
];
const OGRE_PAL: Pal = &[('g', 0x7a8a4a), ('k', 0x202010), ('G', 0x6a4a2a), ('c', 0x8a6a40)];

// ------------------------------------------------------------ monsters

/// A walking coal with a flame for a head.
const CINDER: [Rows; 2] = [
    &["..y.", ".yo.", ".oYo", "kokk", ".kok", ".k.k"],
    &[".y..", ".oy.", ".oYo", "kkok", ".kok", "k..k"],
];
const CINDER_PAL: Pal = &[('y', 0xffc040), ('o', 0xff5a1a), ('Y', 0xfff0a0), ('k', 0x3a2420)];
/// A great worm out of the ground, all mouth.
const WORM: [Rows; 2] = [
    &["..tWWt..", ".WkkkkW.", ".WkkkkW.", "..WwwW..", "..WwwW..", "..wWWw..", ".dwWWwd.", "dddddddd"],
    &["...tWWt.", "..WkkkkW", "..WkkkkW", "..WwwW..", "..WwwW..", "..wWWw..", ".dwWWwd.", "dddddddd"],
];
const WORM_PAL: Pal = &[('W', 0xc07a6a), ('w', 0x9a5a50), ('k', 0x2a1010), ('t', 0xf0ece0), ('d', 0x6a4a2a)];
/// A paper nest hanging from a bough.
const HIVE: [Rows; 2] = [
    &["bbbbbb", "..hh..", ".hHHh.", "hHhhHh", "hhkkhh", "hHhhHh", ".hHHh.", "..hh.."],
    &["bbbbbb", "..hh..", ".hHHh.", "hHhhHh", "hhkkhh", "hHhhHh", ".hHHh.", "y.hh.."],
];
const HIVE_PAL: Pal = &[('b', 0x5a3a22), ('h', 0xd8b870), ('H', 0xa08040), ('k', 0x201810), ('y', 0xf0d020)];
/// Striped, with wings a-blur.
const HORNET: [Rows; 2] = [&["..ww..", "..ww..", "ykykKh", "...k.."], &["......", ".www..", "ykykKh", "..k..."]];
const HORNET_PAL: Pal = &[('y', 0xf0c020), ('k', 0x201a10), ('K', 0x5a3a10), ('h', 0xd04020), ('w', 0xd8e8f0)];
/// A storm with wings, sparks under it.
const THUNDERER: [Rows; 2] = [
    &["c.......c", "cC.....Cc", ".cCCCCCCe", "..CCCC...", "...y....."],
    &[".........", "....CCCe.", ".cCCCCCC.", "cC.....Cc", "c...y...c"],
];
const THUNDERER_PAL: Pal = &[('c', 0x8a94a4), ('C', 0x4a5468), ('e', 0xfff4a0), ('y', 0x9ad8ff)];

const GOLEM: [Rows; 2] = [
    &["..rrr..", ".rRRRr.", ".rYrYr.", "rrRRRrr", "rRrrrRr", "r.RRR.r", "..r.r..", ".rr.rr."],
    &["..rrr..", ".rRRRr.", ".rYrYr.", "rrRRRrr", "rRrrrRr", "r.RRR.r", ".r...r.", "rr...rr"],
];
const GOLEM_PAL: Pal = &[('r', 0x8a8478), ('R', 0x5e5a52), ('Y', 0xffb040)];
const SERPENT: [Rows; 2] = [
    &[".....ss..", "....sSsy.", ".ss.s....", "sSSss...."],
    &[".....ss..", ".ss.sSsy.", "sSSss....", "........."],
];
const SERPENT_PAL: Pal = &[('s', 0x3aa08e), ('S', 0x236a5e), ('y', 0xfff070)];

// ------------------------------------------------------------ the sea

/// A pier with a shed and the realm's pennant.
const PORT: Rows = &["......TT", "......pT", "..rr..p.", ".rRRr.p.", "rRRRRrp.", ".WdWW.p.", ".WdWW.p.", "uuuuuuuu", "U.U..U.U"];
const PORT_PAL: Pal = &[('r', 0x6a7a8a), ('R', 0x4a5a6a), ('W', 0xd8c8a0), ('d', 0x3a2416), ('p', 0x6a4426), ('u', 0x9a6a3a), ('U', 0x5a3820)];
const BOAT: Rows = &["...p...", "...ps..", "...pss.", "uuuuuuu", ".UUUUU."];
/// Transport ship: the sail flies the realm's colour.
const SHIP: Rows = &[".....p.....", "...TTTTT...", "...TTTTT...", "...TTTTT...", ".....p.....", "uuuuuuuuuuu", ".uUUUUUUUu.", "..UUUUUUU.."];
/// A barrel of black powder, its fuse unlit.
const BARREL: Rows = &["..f..", ".uUu.", "kkkkk", "uhUhu", "kkkkk", ".UuU."];
/// What is left of a town: broken columns over fallen blocks, and the
/// stumps of a wall.
const RUBBLE: [Rows; 3] = [
    &["..cc........", "..cC....cc..", "..cC....cC..", "..cC....cC..", ".bcCb...cC..", "..cC...bcCm.", "m.cC.bb.cCb.", "bbcCbBBbcCbb", "BBBBBBmBBBBm"],
    &["c.......", "cC...c..", "cCb..cCm", "cCbbbcCb", "BBmBBBBB"],
    &["....cc..", "m...cC..", "bb..cCb.", "bBbbcCbb", "BBBBmBBB"],
];
const RUBBLE_PAL: Pal = &[('c', 0xb4b0a4), ('C', 0x8a867c), ('b', 0x9a968a), ('B', 0x6a665e), ('m', 0x5a7a3a)];
const BARREL_PAL: Pal = &[('f', 0xd8c8a0), ('u', 0x9a5a2a), ('U', 0x6a3a1a), ('h', 0xb8763a), ('k', 0x3a3238)];
const BOAT_PAL: Pal = &[('p', 0x5a3820), ('s', 0xeee8da), ('u', 0x9a6a3a), ('U', 0x5a3820)];

// ------------------------------------------------------------ effects & bits

const FLAME: [Rows; 3] = [&[".y.", "yYo", "oYo", ".o."], &[".Y.", "oyY", "oYo", ".o."], &["...", ".y.", "yYo", "oYo"]];
const FLAME_PAL: Pal = &[('y', 0xffd050), ('Y', 0xfff2b0), ('o', 0xf05a20)];
const GHOST: Rows = &[".w.", "wWw", ".w.", "w.."];
const GHOST_PAL: Pal = &[('w', 0xd8e0f0), ('W', 0xffffff)];
const CROWN: Rows = &["y.y", "yyy"];
const CROWN_PAL: Pal = &[('y', 0xffd040)];
const CARRY: [Rows; 7] = [&["rr", "rR"], &["ab", "ab"], &["ss", "sS"], &["oO", "Oo"], &["yY", "Yy"], &["wW", "ww"], &[".m", "mM"]];
const CARRY_PAL: Pal =
    &[('r', 0xe8584c), ('R', 0xa83028), ('a', 0xa0703a), ('b', 0x6a4420), ('s', 0xb0b0b8), ('S', 0x707078), ('o', 0xa86a48), ('O', 0x5a3428),
    ('y', 0xd89a20), ('Y', 0xffd84a), ('w', 0xe4e8f0), ('W', 0xffffff), ('m', 0xc03a9a), ('M', 0xff9ae0),
];

/// Lodes cropping out: rock with a vein in it, pans of salt, clusters of
/// crystals. The small ones are nearly spent.
const LODE_ROCK: [Rows; 2] = [&[".SM.", "SmsS"], &["..SS..", ".SMsS.", "SsmMsS", "smssMm"]];
const LODE_SALT: [Rows; 2] = [&[".M..", "MmMm"], &["..M...", ".MMm.M", "MMmMMm", "mMMmMm"]];
const LODE_GEMS: [Rows; 2] = [&[".M..", "mMSs"], &["..M...", ".mM.M.", ".mMmMm", "SmmsmS"]];
/// By mineral: the vein and its shine.
const LODE_TONES: [(u32, u32); MINERALS.len()] = [(0xa04a2c, 0xd8784a), (0xd89a20, 0xffe066), (0xc8ccda, 0xffffff), (0xb8328e, 0xff9ae0)];

// ------------------------------------------------------------ defences

/// Watchtower with the realm's pennant.
const TOWER: Rows = &[
    "..TT..", "..pT..", "sSsSsS", "ssssss", ".sdss.", ".ssss.", ".sSss.", ".ssss.", ".ssds.", ".Ssss.", ".ssss.", "ssddss",
];
const TOWER_PAL: Pal = &[('s', 0xa0a0ac), ('S', 0x64646e), ('d', 0x241e28), ('p', 0x6a4426)];
/// A soldier's tent.
const TENT: Rows = &["....p....", "....TT...", "...cc....", "..cwcc...", ".cwwdcc..", ".cwddcCc.", "cwwddcCCc"];
const TENT_PAL: Pal = &[('p', 0x6a4426), ('c', 0xd8ccae), ('w', 0xf0e8d0), ('C', 0xb0a282), ('d', 0x3a2c28)];
/// Ram under its roof, catapult and cannon, all facing right.
const ENGINES: [[Rows; 2]; 3] = [
    [
        &["..rrrrrr...", ".rRRRRRRr..", "..p....p...", "..phhhhhhmm", "..p....pmm.", "..pppppp...", ".kok..kok..", "..k....k..."],
        &["..rrrrrr...", ".rRRRRRRr..", "..p....p...", "..p.hhhhhhmm", "..p....p.mm", "..pppppp...", ".kok..kok..", "..k....k..."],
    ],
    [
        &["............", "ss..........", "sshh...p....", "...hhh.p....", ".....hhp....", "..hhhhhhhhh.", ".kok...kok..", "..k.....k..."],
        &["......h.....", "......hh....", ".......h....", ".......hp...", ".......hp...", "..hhhhhhhhh.", ".kok...kok..", "..k.....k..."],
    ],
    [
        &[".......ggg", "...gggggGk", "..ggggGGG.", "..hgGGG...", ".hhkok....", "hh..k....."],
        &["......ggg.", "..gggggGky", ".ggggGGG.o", ".hgGGG....", "hhkok.....", "h..k......"],
    ],
];
const ENGINE_PAL: Pal = &[
    ('r', 0x9a7a4a),
    ('R', 0x7a5c34),
    ('p', 0x6a4426),
    ('h', 0xa67846),
    ('m', 0x8a8a96),
    ('k', 0x3a2c24),
    ('o', 0x8a6236),
    ('s', 0xa8a8b0),
    ('g', 0x6a6e7a),
    ('G', 0x4a4e5a),
    ('y', 0xffd050),
];
/// Temple with the faith's emblem on its spire.
const TEMPLE: Rows = &[
    "...TT...", "..TTTT..", "...TT...", "..rRRr..", ".rRRRRr.", "rRRRRRRr", ".wcwwcw.", ".wcwwcw.", ".wcwdcw.", "wwwwwwww", "SSSSSSSS",
];
const TEMPLE_PAL: Pal = &[('r', 0x7a7a8a), ('R', 0x9a9aaa), ('w', 0xe0dccc), ('c', 0xb0aa98), ('d', 0x3a2a30), ('S', 0x8a8476)];
/// Market stalls under an awning striped in the realm's colour.
const MARKET: Rows = &["..TwTw..", ".TwTwTw.", "TwTwTwTw", "wTwTwTwT", "p......p", "p.ry.g.p", "pccoocop", "uuuuuuuu", "UuUuUuUu"];
const MARKET_PAL: Pal = &[
    ('w', 0xf2ead6),
    ('p', 0x6a4426),
    ('r', 0xe04a3a),
    ('y', 0xf0c040),
    ('g', 0x6aaa4a),
    ('c', 0xa0703a),
    ('o', 0xc8904a),
    ('u', 0x9a6a3a),
    ('U', 0x6a4426),
];
// ------------------------------------------------------------ wonders (3x3 tiles)

/// A hall of columns under a slate roof, full of scrolls.
const LIBRARY: Rows = &[
    "....bbbb....", "..bbbbbbbb..", ".bbbbbbbbbb.", "RRRRRRRRRRRR", "wpwwpwwpwwpw", "wpwwpwwpwwpw", "wpwwpwwpwwpw", "wpwwpddpwwpw", "wpwwpddpwwpw",
    "ssssssssssss", "SSSSSSSSSSSS",
];
const LIBRARY_PAL: Pal =
    &[('b', 0x4a6a9a), ('R', 0xd8d0b8), ('w', 0xece4cc), ('p', 0xb8b098), ('d', 0x4a3020), ('s', 0xc8c0a8), ('S', 0x9a9280)];
/// A striped tower with its lamp on top.
const LIGHTHOUSE: Rows = &[
    ".....yy.....", ".....YY.....", "....kkkk....", ".....rw.....", ".....wr.....", ".....rw.....", ".....wr.....", ".....rw.....", "....wrrw....",
    "....rwwr....", "....wrrw....", "...ssssss...", "..SSSSSSSS..",
];
const LIGHTHOUSE_PAL: Pal = &[('y', 0xfff0a0), ('Y', 0xffffff), ('k', 0x3a3a48), ('r', 0xc8403a), ('w', 0xf0ece0), ('s', 0x8a8478), ('S', 0x6a645c)];
/// Stone arches carrying a channel of water.
const AQUEDUCT: Rows = &["bbbbbbbbbbbb", "ssssssssssss", "sSssSssSssSs", "s..ss..ss..s", "s..ss..ss..s", "s..ss..ss..s", "S..SS..SS..S"];
const AQUEDUCT_PAL: Pal = &[('b', 0x5ab0e0), ('s', 0xd0c4a8), ('S', 0x9a8c72)];
/// Domes and awnings over a sea of stalls.
const BAZAAR: Rows = &["..y......y..", ".rRr....gGg.", "rRRRr..gGGGg", "wwwwwwwwwwww", "wcwcwccwcwcw", "wwddwwwwddww", "oooooooooooo"];
const BAZAAR_PAL: Pal = &[
    ('r', 0xd85a3a),
    ('R', 0xf07a4a),
    ('g', 0x3a9a7a),
    ('G', 0x5ac09a),
    ('y', 0xf0c040),
    ('w', 0xe8dcc0),
    ('c', 0xa0703a),
    ('d', 0x5a3a20),
    ('o', 0xb08850),
];
/// A dome open to the sky through its slit.
const OBSERVATORY: Rows = &["....dddd....", "..ddDDddd...", ".ddDDkDDdd..", ".dddDkDddd..", "wwwwwwwwwww.", "wwbwwwwwbww.", "wwbwwddwbww.", "sssssssssss."];
const OBSERVATORY_PAL: Pal = &[('d', 0x8a96a8), ('D', 0xb8c4d4), ('k', 0x202030), ('w', 0xd8d0c0), ('b', 0x4a6a9a), ('s', 0x8a8478)];
/// A stepped shrine crowned in gold, hung with its faith's colour.
const SANCTUARY: Rows =
    &[".....yy.....", "....TTTT....", "...wwwwww...", "..wwwddwww..", ".SSSSSSSSSS.", ".wwwwwwwwww.", "SSSSSSSSSSSS", "wwwwwwwwwwww", "SSSSSSSSSSSS"];
const SANCTUARY_PAL: Pal = &[('y', 0xf0c040), ('w', 0xe0d8c4), ('d', 0x4a3020), ('S', 0xb0a88c)];

/// A barn with its loft door open on the sacks of grain.
const GRANARY: Rows = &["...rr...", "..rRRr..", ".rRRRRr.", "rRRRRRRr", ".wwwwww.", ".wGGGGw.", ".wGddGw.", ".wGddGw.", "ssssssss"];
const GRANARY_PAL: Pal = &[('r', 0x9a4a2a), ('R', 0xb85a32), ('w', 0xc89a5a), ('G', 0xe8c860), ('d', 0x5a3a20), ('s', 0x8a8478)];
/// A smithy: slate roof, a chimney and the glow of the forge.
const WORKSHOP: Rows = &["......kk", "......kk", "rrrrrrkk", "RRRRRRRR", "wwwwwwww", "wddwwoow", "wddwwoow", "wddwwwww", "ssssssss"];
const WORKSHOP_PAL: Pal = &[('k', 0x5a5a62), ('r', 0x6a6a7a), ('R', 0x50505e), ('w', 0xb08a60), ('d', 0x4a2e1a), ('o', 0xff9030), ('s', 0x7a7470)];
/// A town library: a teal roof and books behind tall windows.
const SHELVES: Rows = &["...TT...", "..TttT..", ".TttttT.", "TttttttT", "wwwwwwww", "wnawwbmw", "wbnddanw", "wambbmbw", "ssssssss"];
const SHELVES_PAL: Pal = &[
    ('T', 0x2a5f62),
    ('t', 0x3c8684),
    ('w', 0xe2d6ba),
    ('n', 0xc8503e),
    ('m', 0x4670b8),
    ('a', 0xd8a83c),
    ('b', 0x5a3a24),
    ('d', 0x4a2e1a),
    ('s', 0x9a948a),
];
/// A round hall of pale stone under a starry dome, open at the top.
const SCHOOL: Rows = &["...yy...", "..vvvv..", ".vlvvvV.", "vvvlvvVV", "mmmmmmmM", "mcmmmmcM", "mcmddmcM", "mmmddmmM", "MMMMMMMM"];
const SCHOOL_PAL: Pal = &[('y', 0xffe070), ('v', 0x5560c8), ('V', 0x383f94), ('l', 0xc8d4ff), ('m', 0xe6e0ea), ('M', 0xb0a6bc), ('c', 0x70e0d0), ('d', 0x3a2a50)];
/// A covered wagon drawn by an ox, flying the realm's pennant.
const CARAVAN: [Rows; 2] = [
    &["T........", "Twwww....", "wwwwww..h", "ccccccbbh", "cccccbbb.", ".o..o.b.b"],
    &["T........", "Twwww....", "wwwwww..h", "ccccccbbh", "cccccbbb.", ".o..o..b."],
];
const CARAVAN_PAL: Pal = &[('w', 0xe8dcc0), ('c', 0x8a5a30), ('b', 0x7a5232), ('h', 0x5a3a20), ('o', 0x3a2a1c)];
/// Merchant ship: a striped sail and crates on deck.
const MERCHANT: Rows =
    &[".....p.....", "...wTwTw...", "...wTwTw...", "...wTwTw...", "..cc.p.cc..", "uuuuuuuuuuu", ".uUUUUUUUu.", "..UUUUUUU.."];
const MERCHANT_PAL: Pal = &[('p', 0x5a3820), ('w', 0xf2ead6), ('c', 0xc8904a), ('u', 0x9a6a3a), ('U', 0x5a3820)];
const PALISADE: Rows = &["u.u.", "uuuu", "uUuU", "uUuU", "uUuU", "UUUU"];
const STONE_WALL: Rows = &["s.s.", "ssss", "sSss", "ssss", "ssSs", "SSSS"];
const WALL_PAL: Pal = &[('u', 0xb88a52), ('U', 0x6a4426), ('s', 0xd0d0d8), ('S', 0x6a6a76)];

// ------------------------------------------------------------ tool icons (12x12)

const ICON_PAL: Pal = &[
    ('A', 0xf4f4f4),
    ('g', 0x6aaa4a),
    ('G', 0x4a7a3a),
    ('b', 0x4a90e0),
    ('k', 0x3a3a48),
    ('w', 0xa8d8f0),
    ('l', 0xffffff),
    ('h', 0x8a5a30),
    ('r', 0xe05020),
    ('y', 0xffa030),
    ('W', 0xfff0a0),
    ('Y', 0xffe860),
    ('m', 0x5a4a44),
    ('M', 0x8a7060),
    ('o', 0xff8a30),
    ('c', 0x9aa8b8),
    ('C', 0xe0e8f0),
    ('u', 0x8a6a42),
    ('U', 0x6a4a2a),
    ('L', 0x4a9a3a),
    ('e', 0x6cbc4c),
    ('D', 0x2f7430),
    ('t', 0x6e4628),
    ('p', 0xe08aa0),
    ('P', 0xb05a70),
    ('s', 0xd0d8e0),
    ('v', 0xb070e0),
    ('V', 0x6a3a98),
    ('q', 0x4ac0b0),
    ('Q', 0x70e080),
];
const I_RAISE: Rows = &[
    ".....AA.....",
    "....AAAA....",
    "...AAAAAA...",
    ".....AA.....",
    ".....AA.....",
    "............",
    "............",
    "....gggg....",
    "..gggggggg..",
    ".gggggggggg.",
    "gGGGGGGGGGGg",
    "GGGGGGGGGGGG",
];
const I_LOWER: Rows = &[
    ".....AA.....",
    ".....AA.....",
    "...AAAAAA...",
    "....AAAA....",
    ".....AA.....",
    "............",
    "gg........gg",
    "ggg......ggg",
    "GGGbbbbbbGGG",
    "GGGGbbbbGGGG",
    "GGGGGGGGGGGG",
    "............",
];
const I_INSPECT: Rows = &[
    "...kkkk.....",
    "..kwwwwk....",
    ".kwwllwwk...",
    ".kwlwwwwk...",
    ".kwwwwwwk...",
    ".kwwwwwwk...",
    "..kwwwwk....",
    "...kkkkhh...",
    ".......hhh..",
    "........hhh.",
    ".........hh.",
    "............",
];
const I_FIRE: Rows = &[
    ".....r......",
    "....rr......",
    "....rrr..r..",
    "...rryr.rr..",
    "..rryyrrrr..",
    "..ryyyyyrr..",
    ".rryyWyyyrr.",
    ".ryyWWWyyyr.",
    ".ryyWWWWyyr.",
    ".rryyWWyyrr.",
    "..rryyyyrr..",
    "...rrrrrr...",
];
const I_LIGHTNING: Rows = &[
    "......YYY...",
    ".....YYY....",
    "....YYY.....",
    "...YYY......",
    "..YYYYYYY...",
    "......YYY...",
    ".....YYY....",
    "....YYY.....",
    "...YY.......",
    "..YY........",
    ".Y..........",
    "............",
];
const I_METEOR: Rows = &[
    "..........o.",
    "........oo..",
    ".......oy...",
    "......oy....",
    "....mmm.....",
    "...mMMMm....",
    "..mMmMMMm...",
    "..mMMMmMm...",
    "..mMMMMMm...",
    "...mMMMm....",
    "....mmm.....",
    "............",
];
const I_RAIN: Rows = &[
    "...cccc.....",
    "..cCCCCc....",
    ".cCCCCCCcc..",
    "cCCCCCCCCCc.",
    "cCCCCCCCCCCc",
    ".cccccccccc.",
    "............",
    "..b...b...b.",
    ".b...b...b..",
    "............",
    "...b...b...b",
    "..b...b...b.",
];
const I_STORM: Rows = &[
    "....ccCc....",
    "..cCCCCCCc..",
    ".cCCCCCCCCc.",
    ".ccCCcCCccc.",
    "..cccccccc..",
    "....YY......",
    "...YY..b....",
    "..YYYY..b...",
    "....YY......",
    "...YY..b....",
    "...Y....b...",
    "............",
];
const I_METEORS: Rows = &[
    "..........yW",
    ".........yy.",
    "....yW..oy..",
    "...yy..mM...",
    "..oy...MMm..",
    ".mM....mMm..",
    ".Mm.........",
    "......yW....",
    ".....yy.....",
    "....oy......",
    "...mMm......",
    "...MMm......",
];
const I_TORNADO: Rows = &[
    ".cCCCCCCCCc.",
    "cCCCcCCCCcCc",
    ".cccccccccc.",
    "..CCCcCCCc..",
    "...cccccc...",
    "...cCCcC....",
    "....cccc....",
    "....CCc.....",
    ".....cc.....",
    ".....cC.....",
    "....uUuu....",
    "..uu.uu.uu..",
];
const I_VOLCANO: Rows = &[
    ".....yo.....",
    "...o.oy.o...",
    "....yoo.....",
    ".....rr.....",
    "....mrrm....",
    "....MrrM....",
    "...mMroMm...",
    "...MMrrMM...",
    "..mMMorMMm..",
    ".mMMmrrmMMm.",
    ".MMmMMrMMmM.",
    "mMMMMMMMMMMm",
];
const I_LOCUST: Rows = &[
    "............",
    ".........g..",
    "..g....gg.k.",
    ".k.g..gGgk..",
    "..kgGGGGgG..",
    ".kGGeGGGGAk.",
    "..GGGGGGGGk.",
    "...kG.kGkk..",
    "..kk..k.kk..",
    ".k...k...k..",
    "............",
    "............",
];
const I_POWDER: Rows = &[
    ".......W....",
    "......W.Y...",
    ".....ok.....",
    ".....k......",
    "...uUUUu....",
    "..uUhhhUu...",
    "..kkkkkkk...",
    "..uUhhhUu...",
    "..uUhhhUu...",
    "..kkkkkkk...",
    "...uUUUu....",
    "............",
];
const I_CATACLYSM: Rows = &[
    "...yyWWyy...",
    ".yyWWWWWWyy.",
    "yyWWlWWlWWyy",
    "oyyWWWWWWyyo",
    ".ooyyyyyyoo.",
    "...ooyyoo...",
    ".....yy.....",
    "....oyyo....",
    "....yyyy....",
    "..ooyyyyoo..",
    ".rroooooorr.",
    "mMmmMMmmMMmm",
];
const I_CLONE: Rows = &[
    "............",
    ".ww.....AA..",
    "wwww...AAAA.",
    "wwww...AAAA.",
    ".ww.....AA..",
    "wwww...AAAA.",
    "wwwwwk.AAAAA",
    "wwww.kkAAAA.",
    "wwww.k.AAAA.",
    ".ww.....AA..",
    ".ww.....AA..",
    "............",
];
const I_HAND: Rows = &[
    "....A.A.....",
    "..A.A.A.A...",
    "..A.A.A.A...",
    "..A.A.A.A...",
    "..AAAAAAA...",
    "A.AAAAAAA...",
    "AAAAAAAAA...",
    ".AAAAAAAA...",
    "..AAAAAA....",
    "...AAAAA....",
    "...ccccc....",
    "...CCCCC....",
];
const I_ROAD: Rows = &[
    "............",
    "....uu......",
    "...uhhu.....",
    "...uhhu.....",
    "....uhhu....",
    ".....uhhu...",
    ".....uhhhu..",
    "....uhhhu...",
    "...uhhhhu...",
    "..uhhhhu....",
    ".uhhhhhu....",
    "uhhhhhu.....",
];
const I_BRIDGE: Rows = &[
    "............",
    ".u........u.",
    ".uuuuuuuuuu.",
    ".u..u..u..u.",
    "hhhhhhhhhhhh",
    "lhhlhhlhhlhh",
    "uuuuuuuuuuuu",
    "wu.u.ww.u.uw",
    "wuwuwbbwuwuw",
    "buwubwwbuwub",
    "wwbbwwbbwwbb",
    "............",
];
const I_WEATHER: Rows = &[
    "............",
    "wwww....ww..",
    "...ww..w..w.",
    "wwwwwww..w..",
    "........ww..",
    "wwwwwwww....",
    "....WWW.....",
    "...rrrrW....",
    "..rrRrrrW.d.",
    ".rrrrrRrr..d",
    "rrRrrrrrrrd.",
    "............",
];
const I_TRAITS: Rows = &[
    "..v......q..",
    "..vVVVVVVq..",
    "...v....q...",
    "....vVVq....",
    ".....vq.....",
    ".....qv.....",
    "....qVVv....",
    "...q....v...",
    "..qVVVVVVv..",
    "..q......v..",
    "..qVVVVVVv..",
    "...q....v...",
];
const I_QUAKE: Rows = &[
    "............",
    ".k...k...k..",
    "..k.k.k.k...",
    "............",
    "uuuuukuuuuuu",
    "uuuukkuuuuuu",
    "uuuuukkuuuuu",
    "UUUUUkUUUUUU",
    "UUUUkkUUUUUU",
    "UUUUUkkUUUUU",
    "UUUUUUkUUUUU",
    "............",
];
const I_FOREST: Rows = &[
    "....eLL.....",
    "..LLeLLL....",
    ".LLeeeLLL...",
    ".LLeeLLLLD..",
    "LLLLLLLLLD..",
    ".LLLLLLLDD..",
    "..LDDLDDD...",
    "....tt......",
    "....tt......",
    "....tt......",
    "...tttt.....",
    "............",
];
const I_FERTILIZE: Rows = &[
    ".........A..",
    ".....e..AAA.",
    "....eLe..A..",
    "...eLLe.....",
    "...LLtLL....",
    ".....t......",
    ".....t......",
    "..ggggggg...",
    ".gGGGGGGGg..",
    "gGGGGGGGGGg.",
    "GGGGGGGGGGGG",
    "............",
];
const I_CLEAR: Rows = &[
    "......pppp..",
    ".....pppppp.",
    "....ppppppP.",
    "...pppppPP..",
    "..AAApPPP...",
    ".AAAAAPP....",
    ".AAAAAA.....",
    "..AAAA......",
    "............",
    "............",
    ".kkkkkkkkk..",
    "............",
];
const I_LAVA: Rows = &[
    ".....o......",
    ".....o......",
    "....ooo.....",
    "...ooyoo....",
    "...oyyyo....",
    "..ooyWyoo...",
    "..oyyWWyo...",
    "..oyyyyyo...",
    "...oyyyo....",
    "....ooo.....",
    "............",
    "............",
];
const I_WAR: Rows = &[
    "s..........s",
    ".s........s.",
    "..s......s..",
    "...s....s...",
    "....s..s....",
    ".....ss.....",
    ".....ss.....",
    "....s..s....",
    ".hhs....shh.",
    ".h........h.",
    "hh........hh",
    "............",
];
const I_PEACE: Rows = &[
    "...h........",
    "...hAAAAAA..",
    "...hAAAAAAA.",
    "...hAAAAAAAA",
    "...hAAAAAAA.",
    "...hAAAAAA..",
    "...h........",
    "...h........",
    "...h........",
    "...h........",
    "...h........",
    "..hhh.......",
];

const I_BLESS: Rows = &[
    ".....Y......",
    ".....Y......",
    "..Y..W..Y...",
    "...YWWWY....",
    "....WlW.....",
    "YYWWlllWWYY.",
    "....WlW.....",
    "...YWWWY....",
    "..Y..W..Y...",
    ".....Y......",
    ".....Y......",
    "............",
];
const I_CURSE: Rows = &[
    "............",
    "....vvvv....",
    "...vvvvvv...",
    "..vvvvvvvv..",
    "..vkkvvkkv..",
    "..vkkvvkkv..",
    "..vvvvvvvv..",
    "...vvkkvv...",
    "...vvvvvv...",
    "...vVvVvV...",
    "....vvvv....",
    "............",
];
const I_MUTATE: Rows = &[
    "..q......Q..",
    "..qAAAAAAQ..",
    "...q....Q...",
    "....q..Q....",
    ".....qQ.....",
    ".....Qq.....",
    "....Q..q....",
    "...Q....q...",
    "..QAAAAAAq..",
    "..Q......q..",
    "..QAAAAAAq..",
    "..Q......q..",
];

const I_PLAGUE: Rows = &[
    "............",
    "....eeee....",
    "..eeeeeeee..",
    ".eeDeeeeDee.",
    "eeeeeDeeeeee",
    "eeeeeeeeDeee",
    ".eDeeeeeee..",
    "..eeeeeDe...",
    "....eee.....",
    "...D...D....",
    "..D.....D...",
    "............",
];
const I_HEAL: Rows = &[
    "........DD..",
    "......DeeD..",
    ".....DeeeD..",
    "....DeleeD..",
    "...DeleeD...",
    "..DeleeD....",
    "..DeeeD.....",
    "..DeeD......",
    "..DDD.......",
    ".t..........",
    "t...........",
    "............",
];

const I_JOY: Rows = &[
    "...YYYYYY...",
    "..YyyyyyyY..",
    ".YyyyyyyyyY.",
    "YyyykyykyyyY",
    "YyyykyykyyyY",
    "YyyyyyyyyyyY",
    "YykyyyyyykyY",
    "YyykyyyykyyY",
    ".YyykkkkyyY.",
    "..YyyyyyyY..",
    "...YYYYYY...",
    "............",
];
const I_LOVE: Rows = &[
    "............",
    "..PP....PP..",
    ".PppP..PppP.",
    "PplppPPppppP",
    "PlppppppppPP",
    "PppppppppppP",
    ".PppppppppP.",
    "..PppppppP..",
    "...PppppP...",
    "....PppP....",
    ".....PP.....",
    "............",
];
const I_SPITE: Rows = &[
    "............",
    "..rr....rr..",
    ".rrrr.krrrr.",
    "rrrrrrkrrrrr",
    "rrrrrk.rrrrr",
    "rrrrrrk.rrrr",
    ".rrrrrk.rrr.",
    "..rrrk.rrr..",
    "...rrrkrr...",
    "....rkrr....",
    ".....rr.....",
    "............",
];
/// Two people talking past each other.
const I_BABEL: Rows = &[
    ".wwwww......",
    "wwkwkww.....",
    "wkkkkkw.....",
    "wwkwkww.....",
    ".wwwwwyyyyy.",
    "..wwwyyrryyy",
    "..w..yryyryy",
    ".....yyyryyy",
    ".....yyryyyy",
    "......yyyyy.",
    "........yyy.",
    "..........y.",
];
/// A quill over an open book.
const I_MUSE: Rows = &[
    ".........AC.",
    "........AAC.",
    ".......AAC..",
    "......AAC...",
    "......AC....",
    ".....uA.....",
    ".CCC.u.CCC..",
    "CAAACuCAAAC.",
    "CAkAACAAkkC.",
    "CAAkACAkAAC.",
    "hCCCChCCCCh.",
    ".hhhhhhhhh..",
];
/// A star in the colours of the arts over two cupped hands.
const I_GIFT: Rows = &[
    "......e.....",
    ".o....e....b",
    ".....eAe....",
    "....eAlAe...",
    "..ooAlllAbb.",
    "....vAlAv...",
    ".....vAv....",
    ".p....v....y",
    "......v.....",
    ".uu.......uu",
    "..uuuu.uuuu.",
    "...hhhhhhh..",
];
/// The same star gone grey and struck out.
const I_SILENCE: Rows = &[
    "..........rr",
    "......c..rr.",
    "......c.rr..",
    ".....csrr...",
    "....csrrc...",
    "..ccsrrskcc.",
    "....rrskc...",
    "...rrkkc....",
    "..rr..c.....",
    ".rr...c.....",
    "rr..........",
    "............",
];
/// A plumed helmet under a star.
const I_PROMOTE: Rows = &[
    ".....Y......",
    "...YYWYY....",
    "....YYY..rr.",
    "...Y...Yrrr.",
    "...cccc.rrr.",
    "..cCCCCcrr..",
    ".cCCCCCCcr..",
    ".cCCCCCCc...",
    ".cCkkCkkc...",
    ".cC..C..c...",
    ".cCc.C.cc...",
    "..cc...c....",
];
/// A pick over a broken column.
const I_DELVE: Rows = &[
    "....uuuu....",
    "..uuccccuu..",
    ".u..ccc..u..",
    "u....tc...u.",
    ".....tc.....",
    "....t.......",
    "...t...ss...",
    "..t....sc...",
    ".t.....sc...",
    "t....M.sc.M.",
    "...MMmMscmMM",
    "..mmmmmmmmmm",
];
/// A sword raised to the sky, shining.
const I_BESTOW: Rows = &[
    "W....W....W.",
    "..W..l..W...",
    ".....Cs.....",
    "....WCsW....",
    ".....Cs.....",
    ".....Cs.....",
    ".....Cs.....",
    ".....Cs.....",
    "...yYYYYy...",
    ".....tu.....",
    ".....tu.....",
    ".....YY.....",
];
/// A beast's head with an eye opening, rays around it.
const I_AWAKEN: Rows = &[
    "W....W....W.",
    "..W.....W...",
    "...cc..cc...",
    "...ccccccc..",
    "..cccccccc..",
    "..ccWkcccck.",
    "..cccccccckk",
    "...ccccccc..",
    "....ccccc...",
    "....cc.cc...",
    "..W......W..",
    "W....W.....W",
];
/// A full moon with a howling shadow.
const I_MOON: Rows = &[
    "....CCCC....",
    "..CCCCCCCC..",
    ".CCsCCCCCCC.",
    ".CCCCCCsCCC.",
    "CCCCCCCCCCCC",
    "CCCsCCCCCkCC",
    "CCCCCCCCkkCC",
    "CCCCCCCkkkCC",
    ".CCCCCkkkCC.",
    ".CCCCkkkkCC.",
    "..CCkkkkCC..",
    "....kkkk....",
];
/// A glowing coal splitting open.
const I_EMBER: Rows = &[
    ".....o......",
    "....oyo.....",
    "...oyWyo....",
    "...oYWYo..o.",
    "....oyo..oyo",
    ".....o....o.",
    "...mmmmmm...",
    "..mmyMmmom..",
    ".mmMmmoMmmm.",
    ".mmmomMmyMm.",
    "..mmmmmmmm..",
    "...mmmmmm...",
];
/// A crowned beast's skull.
const I_LEGEND: Rows = &[
    "..Y..Y..Y...",
    "..YYYYYYY...",
    "..YWYYYWY...",
    "............",
    "..CCCCCCC...",
    ".CCCCCCCCC..",
    ".CkkCCCkkC..",
    ".CkkCCCkkC..",
    ".CCCCkCCCC..",
    "..CCCCCCC...",
    "..C.C.C.C...",
    "............",
];
/// A hand of light holding a creature by a string.
const I_POSSESS: Rows = &[
    "...v.v.v....",
    "...v.v.v.v..",
    "...vvvvvvv..",
    "...vvvvvvv..",
    "....vvvvv...",
    "......v.....",
    "......v.....",
    "......v.....",
    ".....ss.....",
    "....ssss....",
    "....s..s....",
    "...ss..ss...",
];
const I_WALL: Rows = &[
    "............",
    "............",
    "..k......k..",
    ".ckck..ckck.",
    ".cccc..cccc.",
    ".kkkkkkkkkk.",
    ".cscccscccs.",
    ".cscccscccs.",
    ".kkkkkkkkkk.",
    ".ccsccccscc.",
    ".ccsccccscc.",
    ".kkkkkkkkkk.",
];
const I_PALISADE: Rows = &[
    "............",
    ".u..u..u..u.",
    "uU.uU.uU.uU.",
    "uU.uU.uU.uU.",
    "uUhuUhuUhuUh",
    "uU.uU.uU.uU.",
    "uU.uU.uU.uU.",
    "uU.uU.uU.uU.",
    "uUhuUhuUhuUh",
    "uU.uU.uU.uU.",
    "uU.uU.uU.uU.",
    "gggggggggggg",
];
const I_DITCH: Rows = &[
    "............",
    "............",
    "............",
    "............",
    "gggggggggggg",
    "GGGGGGGGGGGG",
    "uuu......uuu",
    "uuUbbbbbbUuu",
    "uuUbwbbwbUuu",
    "uuuUbbbbUuuu",
    "uuuuUUUUuuuu",
    "uuuuuuuuuuuu",
];
const I_STAMP: Rows = &[
    "kkkkkkk.....",
    "kgggggk.....",
    "kgbbggk.....",
    "kgggGk......",
    "kgGGkkkkkkkk",
    "kkkkkgggggGk",
    ".....kgbbgGk",
    ".....kggGGGk",
    ".....kgGGGgk",
    ".....kkkkkkk",
    "............",
    "............",
];
const I_SICKLE: Rows = &[
    "...CCCCC....",
    "..C.....C...",
    ".C.......C..",
    ".C........C.",
    "..........C.",
    ".........C..",
    "........C...",
    ".......h....",
    "......h.....",
    ".....h......",
    "....h.......",
    "...h........",
];
const I_AXE: Rows = &[
    "......cc....",
    ".....cccc...",
    "....ccccch..",
    "....cccch...",
    ".....cchc...",
    "......h.....",
    ".....h......",
    "....h.......",
    "...h........",
    "..h.........",
    ".h..........",
    "............",
];
const I_PICK: Rows = &[
    "..cccccccc..",
    ".cc..hh..cc.",
    ".c...hh...c.",
    "c....hh....c",
    ".....hh.....",
    ".....hh.....",
    ".....hh.....",
    ".....hh.....",
    ".....hh.....",
    ".....hh.....",
    ".....hh.....",
    "............",
];
const I_SPONGE: Rows = &[
    "............",
    "............",
    "..YYYYYYYY..",
    ".YYyYYYYyYY.",
    ".YYYYYyYYYY.",
    ".YyYYYYYYyY.",
    ".YYYYyYYYYY.",
    ".YYyYYYYyYY.",
    ".YYYYYYYYYY.",
    "..yyyyyyyy..",
    "............",
    "............",
];
const I_SPADE: Rows = &[
    ".....hhh....",
    "......h.....",
    "......h.....",
    "......h.....",
    "......h.....",
    "......h.....",
    "....ccccc...",
    "....ccccc...",
    "....ccccc...",
    "....ccccc...",
    ".....ccc....",
    "......c.....",
];
const I_DEMOLISH: Rows = &[
    "............",
    ".kkkk.......",
    ".kcck.......",
    ".kcckhhhhhhh",
    ".kcck.......",
    ".kkkk.......",
    "............",
    "....M..m....",
    "...MMm.Mm...",
    "..MmMMmMMm..",
    ".MMmMMMmMMm.",
    "mmmmmmmmmmmm",
];
const I_BORDER: Rows = &[
    "..r.........",
    "..rrrr......",
    "..rrrrrr....",
    "..rrrr......",
    "..h.........",
    "..h.........",
    "..h.........",
    "..h.........",
    "..h.........",
    "gggggggggggg",
    "gYYgYYgYYgYg",
    "GGGGGGGGGGGG",
];
const I_CEDE: Rows = &[
    "c.......c...",
    ".c.....c....",
    "..c...c.....",
    "...c.c......",
    "....c.......",
    "...c.c......",
    "..r...r.....",
    ".r.r.r.r....",
    ".r.r.r.r....",
    "..r...r.....",
    "............",
    "YY.YY.YY.YY.",
];
const I_FREEZE: Rows = &[
    "............",
    ".....w......",
    "..w..w..w...",
    "...w.w.w....",
    "....www.....",
    ".wwwwlwwww..",
    "....www.....",
    "...w.w.w....",
    "..w..w..w...",
    ".....w......",
    "............",
    "............",
];
const I_THAW: Rows = &[
    "....yyy.....",
    "..y.YYY.y...",
    "...YYYYY....",
    ".yYYYYYYYy..",
    "...YYYYY....",
    "..y.YYY.y...",
    "....yyy.....",
    "............",
    "wwwwwwwwwwww",
    "w.b.ww.b.ww.",
    "..b.....b...",
    "........b...",
];
/// A quill over a page.
const I_EDIT: Rows = &[
    "..........Ah",
    ".........AAh",
    "........AAh.",
    ".......AAh..",
    "..CCCCAAhC..",
    "..CCCAAhCC..",
    "..CCCAhCCC..",
    "..CCkhCCCC..",
    "..CCkCCCCC..",
    "..CkkkkkCC..",
    "..CCCCCCCC..",
    "............",
];
/// A war horn being blown.
const I_ROUSE: Rows = &[
    ".........y..",
    "......o...y.",
    "..AAA..o...y",
    ".AhhhA..o..y",
    ".Ahhhho.o..y",
    "..hhhh..o..y",
    "..uhhh.o...y",
    "...uhho...y.",
    "....uhh..y..",
    ".....uhh....",
    "......uuYY..",
    "........YY..",
];
/// What people feel, drawn over their heads: love, joy, sorrow and anger.
const EMOTES: [Rows; 4] = [
    &[".pp.pp.", "pppplpp", "ppppppp", ".ppppp.", "..ppp..", "...p..."],
    &["...YYY.", "...Y..Y", "...Y...", "...Y...", ".YYY...", ".YY...."],
    &["...b...", "..bb...", "..bwb..", ".bbwbb.", ".bbbbb.", "..bbb.."],
    &[".r..r..", ".rr.rr.", "......r", "rr.....", ".rr.rr.", "..r..r."],
];

const I_ALLY: Rows = &[
    "............",
    "............",
    "..YYY..YYY..",
    ".Y...YY...Y.",
    "Y....YY....Y",
    "Y...Y..Y...Y",
    "Y...Y..Y...Y",
    "Y....YY....Y",
    ".Y...YY...Y.",
    "..YYY..YYY..",
    "............",
    "............",
];
const I_PLOT: Rows = &[
    "..........c.",
    ".........cC.",
    "........cC..",
    ".......cC...",
    "......cC....",
    ".....cC.....",
    "..h.cC......",
    "...hC.......",
    "...hh.......",
    "..h..h......",
    ".h..........",
    "............",
];

// ------------------------------------------------------------ atlas builder

const PEOPLES: usize = species::SAPIENTS.len();
const ATLAS: u16 = 512;
const OUTLINE: [u8; 4] = [22, 18, 28, 210];

struct Builder {
    img: Image,
    x: u16,
    y: u16,
    row_h: u16,
    rects: Vec<SprRect>,
}

impl Builder {
    fn new() -> Self {
        Builder { img: Image::gen_image_color(ATLAS, ATLAS, Color::new(0.0, 0.0, 0.0, 0.0)), x: 1, y: 1, row_h: 0, rects: Vec::new() }
    }

    fn add(&mut self, w: u16, h: u16, px: impl Fn(u16, u16) -> Option<[u8; 4]>) -> Spr {
        if self.x + w + 1 >= ATLAS {
            self.x = 1;
            self.y += self.row_h + 1;
            self.row_h = 0;
        }
        assert!(self.y + h < ATLAS, "sprite atlas is full");
        let (ox, oy) = (self.x, self.y);
        for y in 0..h {
            for x in 0..w {
                if let Some(c) = px(x, y) {
                    let o = (((oy + y) as usize) * ATLAS as usize + (ox + x) as usize) * 4;
                    self.img.bytes[o..o + 4].copy_from_slice(&c);
                }
            }
        }
        self.x += w + 1;
        self.row_h = self.row_h.max(h);
        self.rects.push(SprRect { x: ox as f32, y: oy as f32, w: w as f32, h: h as f32 });
        (self.rects.len() - 1) as Spr
    }

    /// Text-art sprite. `T` pixels get a neutral tunic colour (tinted later
    /// through the mask). Outlined sprites get a 1-pixel dark rim so they read
    /// well over any terrain.
    fn ascii_ex(&mut self, rows: Rows, pal: &[(char, u32)], outline: bool) -> Spr {
        let pad = outline as i32;
        let h = rows.len() as i32;
        let w = rows.iter().map(|r| r.len()).max().unwrap_or(0) as i32;
        let at = |x: i32, y: i32| -> char {
            if x < 0 || y < 0 || y >= h {
                return '.';
            }
            rows[y as usize].as_bytes().get(x as usize).copied().unwrap_or(b'.') as char
        };
        let solid = |c: char| !matches!(c, '.' | ' ');
        self.add((w + 2 * pad) as u16, (h + 2 * pad) as u16, |x, y| {
            let (x, y) = (x as i32 - pad, y as i32 - pad);
            match at(x, y) {
                '.' | ' ' => {
                    let rim = outline && [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(dx, dy)| solid(at(x + dx, y + dy)));
                    rim.then_some(OUTLINE)
                }
                'T' => Some(rgb8(NEUTRAL_TEAM)),
                c => Some(rgb8(pal.iter().find(|p| p.0 == c).map(|p| p.1).unwrap_or_else(|| panic!("no colour for '{c}'")))),
            }
        })
    }

    fn ascii(&mut self, rows: Rows, pal: Pal) -> Spr {
        self.ascii_ex(rows, pal, false)
    }

    fn outlined(&mut self, rows: Rows, pal: &[(char, u32)]) -> Spr {
        self.ascii_ex(rows, pal, true)
    }

    /// White silhouette of the `T` pixels (aligned with the outlined sprite
    /// when `outline` is set), or None when there are none.
    fn mask_ex(&mut self, rows: Rows, outline: bool) -> Option<Spr> {
        if !rows.iter().any(|r| r.contains('T')) {
            return None;
        }
        let pad = outline as u16;
        let h = rows.len() as u16;
        let w = rows.iter().map(|r| r.len()).max().unwrap_or(0) as u16;
        Some(self.add(w + 2 * pad, h + 2 * pad, |x, y| {
            if x < pad || y < pad || y - pad >= h {
                return None;
            }
            (rows[(y - pad) as usize].as_bytes().get((x - pad) as usize) == Some(&b'T')).then_some([255, 255, 255, 255])
        }))
    }

    fn unit(&mut self, adult: [Rows; 2], child: [Rows; 2], pal: Pal) -> UnitArt {
        let pale: Vec<(char, u32)> = pal.iter().map(|&(c, v)| (c, wash(v))).collect();
        let frames = [self.outlined(adult[0], pal), self.outlined(adult[1], pal)];
        let pale_frames = [self.outlined(adult[0], &pale), self.outlined(adult[1], &pale)];
        // animals use the same rows for young and adults: no need to bake them twice
        let same = adult == child;
        UnitArt {
            frames,
            masks: [self.mask_ex(adult[0], true), self.mask_ex(adult[1], true)],
            child: if same { frames } else { [self.outlined(child[0], pal), self.outlined(child[1], pal)] },
            child_masks: [self.mask_ex(child[0], true), self.mask_ex(child[1], true)],
            pale: pale_frames,
            pale_child: if same { pale_frames } else { [self.outlined(child[0], &pale), self.outlined(child[1], &pale)] },
        }
    }
}

/// Washes a colour out towards a pinkish white, for albino creatures.
fn wash(c: u32) -> u32 {
    let mix = |sh: u32, to: f32| {
        let v = ((c >> sh) & 0xff) as f32;
        ((v + (to - v) * 0.62).round() as u32).min(255) << sh
    };
    mix(16, 246.0) | mix(8, 236.0) | mix(0, 230.0)
}

/// Characters baked into the atlas for the interface font.
fn font_chars() -> impl Iterator<Item = char> {
    (' '..='~').chain("áéíóúüñÁÉÍÓÚÜÑ¿¡ºª«»·…".chars())
}

impl Art {
    pub fn load() -> Art {
        let mut b = Builder::new();

        let pals = [HUMAN_PAL, SYLVAN_PAL, STONEBORN_PAL, SAURIAN_PAL];
        let mut units = vec![
            b.unit(HUMAN, HUMAN_CHILD, pals[0]),
            b.unit(SYLVAN, SYLVAN_CHILD, pals[1]),
            b.unit(STONEBORN, STONEBORN_CHILD, pals[2]),
            b.unit(SAURIAN, SAURIAN_CHILD, pals[3]),
        ];
        for (rows, pal) in [
            (SHEEP, SHEEP_PAL),
            (RABBIT, RABBIT_PAL),
            (WOLF, WOLF_PAL),
            (BEAR, BEAR_PAL),
            (GOLEM, GOLEM_PAL),
            (SERPENT, SERPENT_PAL),
            (DEER, DEER_PAL),
            (GOAT, GOAT_PAL),
            (CAMEL, CAMEL_PAL),
            (FOX, FOX_PAL),
            (EAGLE, EAGLE_PAL),
            (SKELETON, SKELETON_PAL),
            (FISH, FISH_PAL),
            (WHALE, WHALE_PAL),
            (SHARK, SHARK_PAL),
            (CRAB, CRAB_PAL),
            (GUARDIAN, GUARDIAN_PAL),
            (EMBERBIRD, EMBERBIRD_PAL),
            (OGRE, OGRE_PAL),
        ] {
            units.push(b.unit(rows, rows, pal));
        }
        units.push(b.unit(NIVAL, NIVAL_CHILD, NIVAL_PAL));
        units.push(b.unit(TIDEFOLK, TIDEFOLK_CHILD, TIDEFOLK_PAL));
        units.push(b.unit(HOWLER, HOWLER_CHILD, HOWLER_PAL));
        units.push(b.unit(SHAGGY, SHAGGY_CHILD, SHAGGY_PAL));
        units.push(b.unit(BURROWER, BURROWER_CHILD, BURROWER_PAL));
        units.push(b.unit(VIXEN, VIXEN_CHILD, VIXEN_PAL));
        for (rows, pal) in [(CINDER, CINDER_PAL), (WORM, WORM_PAL), (HIVE, HIVE_PAL), (HORNET, HORNET_PAL), (THUNDERER, THUNDERER_PAL)] {
            units.push(b.unit(rows, rows, pal));
        }
        debug_assert_eq!(units.len(), species::COUNT);
        let feral = b.unit(FERAL, FERAL, FERAL_PAL);

        let tree = |b: &mut Builder, rows: [Rows; 3], pal: Pal| [b.ascii(rows[0], pal), b.ascii(rows[1], pal), b.ascii(rows[2], pal)];
        // Biome order matches orbis_sim::terrain::Biome.
        let trees = [
            tree(&mut b, TREE_TEMPERATE, TEMPERATE_PAL),
            tree(&mut b, TREE_ARID, ARID_PAL),
            tree(&mut b, TREE_COLD, PINE_PAL),
            tree(&mut b, TREE_LUSH, JUNGLE_PAL),
            tree(&mut b, TREE_MARSH, WILLOW_PAL),
            tree(&mut b, TREE_SAVANNA, ACACIA_PAL),
            tree(&mut b, TREE_TEMPERATE, BLOSSOM_PAL),
            tree(&mut b, TREE_RADIANT, GLOW_PAL),
        ];
        let sapling = b.ascii(SAPLING, TEMPERATE_PAL);
        let bush = [b.ascii(BUSH[0], TEMPERATE_PAL), b.ascii(BUSH[1], TEMPERATE_PAL)];
        let autumn = AUTUMN_PALS.map(|pal| Seasonal {
            // only the temperate woods turn
            trees: [tree(&mut b, TREE_TEMPERATE, pal), trees[1], trees[2], trees[3], trees[4], trees[5], trees[6], trees[7]],
            sapling: b.ascii(SAPLING, pal),
            bush: [b.ascii(BUSH[0], pal), b.ascii(BUSH[1], pal)],
        });
        let winter = Seasonal {
            trees: [
                tree(&mut b, TREE_TEMPERATE, TEMPERATE_WINTER_PAL),
                tree(&mut b, TREE_ARID, ARID_WINTER_PAL),
                tree(&mut b, TREE_COLD, PINE_WINTER_PAL),
                tree(&mut b, TREE_LUSH, JUNGLE_WINTER_PAL),
                tree(&mut b, TREE_MARSH, WILLOW_WINTER_PAL),
                tree(&mut b, TREE_SAVANNA, ACACIA_WINTER_PAL),
                tree(&mut b, TREE_TEMPERATE, TEMPERATE_WINTER_PAL),
                trees[7],
            ],
            sapling: b.ascii(SAPLING, TEMPERATE_WINTER_PAL),
            bush: [b.ascii(BUSH[0], TEMPERATE_WINTER_PAL), b.ascii(BUSH[1], TEMPERATE_WINTER_PAL)],
        };

        let houses = [
            b.outlined(HOUSE_HUMAN, HOUSE_HUMAN_PAL),
            b.outlined(HOUSE_SYLVAN, HOUSE_SYLVAN_PAL),
            b.outlined(HOUSE_STONE, HOUSE_STONE_PAL),
            b.outlined(HOUSE_SAURIAN, HOUSE_SAURIAN_PAL),
            b.outlined(HOUSE_NIVAL, HOUSE_NIVAL_PAL),
            b.outlined(HOUSE_TIDE, HOUSE_TIDE_PAL),
        ];
        let camp = b.outlined(CAMP, CAMP_PAL);
        let camp_mask = b.mask_ex(CAMP, true);
        let mut halls = [[0; 3]; PEOPLES];
        let mut hall_masks = [[None; 3]; PEOPLES];
        for (s, pal) in HALL_PALS.iter().enumerate() {
            halls[s] = [camp, b.outlined(HALL, pal), b.outlined(KEEP, pal)];
            hall_masks[s] = [camp_mask, b.mask_ex(HALL, true), b.mask_ex(KEEP, true)];
        }
        let scaffold = b.outlined(SCAFFOLD, SCAFFOLD_PAL);
        let flame = [b.ascii(FLAME[0], FLAME_PAL), b.ascii(FLAME[1], FLAME_PAL), b.ascii(FLAME[2], FLAME_PAL)];
        let ghost = b.ascii(GHOST, GHOST_PAL);
        let emotes = EMOTES.map(|e| b.outlined(e, ICON_PAL));
        let crown = b.outlined(CROWN, CROWN_PAL);
        let carry = CARRY.map(|c| b.ascii(c, CARRY_PAL));
        let lodes = MINERALS.map(|m| {
            let (vein, shine) = LODE_TONES[m as usize];
            let pal = [('S', 0x9a9aa4), ('s', 0x74747e), ('m', vein), ('M', shine)];
            let rows = match m {
                Mineral::Iron | Mineral::Gold => LODE_ROCK,
                Mineral::Salt => LODE_SALT,
                Mineral::Gems => LODE_GEMS,
            };
            rows.map(|r| b.outlined(r, &pal))
        });
        let tower = b.outlined(TOWER, TOWER_PAL);
        let tent = b.outlined(TENT, TENT_PAL);
        let tent_mask = b.mask_ex(TENT, true);
        let engines = ENGINES.map(|e| e.map(|r| b.outlined(r, ENGINE_PAL)));
        let tower_mask = b.mask_ex(TOWER, true);
        let walls = [b.ascii(PALISADE, WALL_PAL), b.ascii(STONE_WALL, WALL_PAL)];
        let temple = b.outlined(TEMPLE, TEMPLE_PAL);
        let temple_mask = b.mask_ex(TEMPLE, true);
        let market = b.outlined(MARKET, MARKET_PAL);
        let market_mask = b.mask_ex(MARKET, true);
        let granary = b.outlined(GRANARY, GRANARY_PAL);
        let wonders = [
            b.outlined(LIBRARY, LIBRARY_PAL),
            b.outlined(LIGHTHOUSE, LIGHTHOUSE_PAL),
            b.outlined(AQUEDUCT, AQUEDUCT_PAL),
            b.outlined(BAZAAR, BAZAAR_PAL),
            b.outlined(OBSERVATORY, OBSERVATORY_PAL),
            b.outlined(SANCTUARY, SANCTUARY_PAL),
        ];
        let sanctuary_mask = b.mask_ex(SANCTUARY, true);
        let workshop = b.outlined(WORKSHOP, WORKSHOP_PAL);
        let shelves = b.outlined(SHELVES, SHELVES_PAL);
        let school = b.outlined(SCHOOL, SCHOOL_PAL);
        let caravan = [b.outlined(CARAVAN[0], CARAVAN_PAL), b.outlined(CARAVAN[1], CARAVAN_PAL)];
        let caravan_mask = b.mask_ex(CARAVAN[0], true);
        let merchant = b.outlined(MERCHANT, MERCHANT_PAL);
        let merchant_mask = b.mask_ex(MERCHANT, true);
        let port = b.outlined(PORT, PORT_PAL);
        let port_mask = b.mask_ex(PORT, true);
        let boat = b.outlined(BOAT, BOAT_PAL);
        let barrel = b.outlined(BARREL, BARREL_PAL);
        let rubble = RUBBLE.map(|r| b.outlined(r, RUBBLE_PAL));
        let ship = b.outlined(SHIP, BOAT_PAL);
        let ship_mask = b.mask_ex(SHIP, true);

        let icons = Icons {
            raise: b.ascii(I_RAISE, ICON_PAL),
            lower: b.ascii(I_LOWER, ICON_PAL),
            inspect: b.ascii(I_INSPECT, ICON_PAL),
            fire: b.ascii(I_FIRE, ICON_PAL),
            lightning: b.ascii(I_LIGHTNING, ICON_PAL),
            meteor: b.ascii(I_METEOR, ICON_PAL),
            rain: b.ascii(I_RAIN, ICON_PAL),
            quake: b.ascii(I_QUAKE, ICON_PAL),
            forest: b.ascii(I_FOREST, ICON_PAL),
            fertilize: b.ascii(I_FERTILIZE, ICON_PAL),
            clear: b.ascii(I_CLEAR, ICON_PAL),
            lava: b.ascii(I_LAVA, ICON_PAL),
            war: b.ascii(I_WAR, ICON_PAL),
            peace: b.ascii(I_PEACE, ICON_PAL),
            bless: b.ascii(I_BLESS, ICON_PAL),
            curse: b.ascii(I_CURSE, ICON_PAL),
            mutate: b.ascii(I_MUTATE, ICON_PAL),
            plague: b.ascii(I_PLAGUE, ICON_PAL),
            heal: b.ascii(I_HEAL, ICON_PAL),
            ally: b.ascii(I_ALLY, ICON_PAL),
            plot: b.ascii(I_PLOT, ICON_PAL),
            storm: b.ascii(I_STORM, ICON_PAL),
            meteors: b.ascii(I_METEORS, ICON_PAL),
            tornado: b.ascii(I_TORNADO, ICON_PAL),
            volcano: b.ascii(I_VOLCANO, ICON_PAL),
            locust: b.ascii(I_LOCUST, ICON_PAL),
            powder: b.ascii(I_POWDER, ICON_PAL),
            cataclysm: b.ascii(I_CATACLYSM, ICON_PAL),
            clone: b.ascii(I_CLONE, ICON_PAL),
            joy: b.ascii(I_JOY, ICON_PAL),
            love: b.ascii(I_LOVE, ICON_PAL),
            spite: b.ascii(I_SPITE, ICON_PAL),
            babel: b.ascii(I_BABEL, ICON_PAL),
            muse: b.ascii(I_MUSE, ICON_PAL),
            gift: b.ascii(I_GIFT, ICON_PAL),
            silence: b.ascii(I_SILENCE, ICON_PAL),
            promote: b.ascii(I_PROMOTE, ICON_PAL),
            rouse: b.ascii(I_ROUSE, ICON_PAL),
            delve: b.ascii(I_DELVE, ICON_PAL),
            bestow: b.ascii(I_BESTOW, ICON_PAL),
            awaken: b.ascii(I_AWAKEN, ICON_PAL),
            moon: b.ascii(I_MOON, ICON_PAL),
            ember: b.ascii(I_EMBER, ICON_PAL),
            legend: b.ascii(I_LEGEND, ICON_PAL),
            possess: b.ascii(I_POSSESS, ICON_PAL),
            edit: b.ascii(I_EDIT, ICON_PAL),
            wall: b.ascii(I_WALL, ICON_PAL),
            palisade: b.ascii(I_PALISADE, ICON_PAL),
            ditch: b.ascii(I_DITCH, ICON_PAL),
            stamp: b.ascii(I_STAMP, ICON_PAL),
            sickle: b.ascii(I_SICKLE, ICON_PAL),
            axe: b.ascii(I_AXE, ICON_PAL),
            pick: b.ascii(I_PICK, ICON_PAL),
            sponge: b.ascii(I_SPONGE, ICON_PAL),
            spade: b.ascii(I_SPADE, ICON_PAL),
            demolish: b.ascii(I_DEMOLISH, ICON_PAL),
            border: b.ascii(I_BORDER, ICON_PAL),
            cede: b.ascii(I_CEDE, ICON_PAL),
            freeze: b.ascii(I_FREEZE, ICON_PAL),
            thaw: b.ascii(I_THAW, ICON_PAL),
            hand: b.ascii(I_HAND, ICON_PAL),
            traits: b.ascii(I_TRAITS, ICON_PAL),
            road: b.ascii(I_ROAD, &[('u', 0x7a5a36), ('h', 0xd0a872)]),
            bridge: b.ascii(I_BRIDGE, &[('u', 0x7a5230), ('h', 0xc49660), ('l', 0xa67846), ('w', 0x5cb2cc), ('b', 0x3478b0)]),
            weather: b.ascii(I_WEATHER, &[('w', 0xe4eef6), ('W', 0x9ab4cc), ('r', 0xa89c90), ('R', 0x786c64), ('d', 0xd8b070)]),
        };

        let mut glyphs = HashMap::new();
        for c in font_chars() {
            let Some(rows) = font_data::glyph(c) else { continue };
            let used = rows.iter().fold(0u8, |a, r| a | r);
            if used == 0 {
                let s = b.add(1, 1, |_, _| None);
                glyphs.insert(c, (s, 2));
                continue;
            }
            let left = (0usize..5).find(|&col| used & (0x10 >> col) != 0).unwrap();
            let right = (0usize..5).rev().find(|&col| used & (0x10 >> col) != 0).unwrap();
            let w = (right - left + 1) as u16;
            let s = b.add(w, 7, |x, y| (rows[y as usize] & (0x10 >> (x as usize + left)) != 0).then_some([255, 255, 255, 255]));
            glyphs.insert(c, (s, w as u8));
        }

        let tex = Texture2D::from_image(&b.img);
        tex.set_filter(FilterMode::Nearest);
        Art {
            tex,
            rects: b.rects,
            units,
            feral,
            trees,
            sapling,
            bush,
            autumn,
            winter,
            houses,
            halls,
            hall_masks,
            scaffold,
            flame,
            ghost,
            emotes,
            crown,
            tent,
            tent_mask,
            engines,
            carry,
            lodes,
            tower,
            tower_mask,
            walls,
            temple,
            temple_mask,
            market,
            market_mask,
            granary,
            workshop,
            shelves,
            school,
            wonders,
            sanctuary_mask,
            caravan,
            caravan_mask,
            merchant,
            merchant_mask,
            port,
            port_mask,
            boat,
            barrel,
            rubble,
            ship,
            ship_mask,
            icons,
            glyphs,
        }
    }

    #[inline]
    pub fn size(&self, s: Spr) -> (f32, f32) {
        let r = self.rects[s as usize];
        (r.w, r.h)
    }

    /// Draws a sprite with its top-left corner at (x, y), `scale` screen pixels per art pixel.
    pub fn draw(&self, s: Spr, x: f32, y: f32, scale: f32, flip: bool, color: Color) {
        let r = self.rects[s as usize];
        draw_texture_ex(
            &self.tex,
            x,
            y,
            color,
            DrawTextureParams {
                dest_size: Some(vec2(r.w * scale, r.h * scale)),
                source: Some(Rect::new(r.x, r.y, r.w, r.h)),
                flip_x: flip,
                ..Default::default()
            },
        );
    }

    /// Only the first `rows` pixels of a sprite from the top.
    pub fn draw_top(&self, s: Spr, rows: f32, x: f32, y: f32, scale: f32, flip: bool, color: Color) {
        let r = self.rects[s as usize];
        let h = r.h.min(rows);
        let params =
            DrawTextureParams { dest_size: Some(vec2(r.w * scale, h * scale)), source: Some(Rect::new(r.x, r.y, r.w, h)), flip_x: flip, ..Default::default() };
        draw_texture_ex(&self.tex, x, y, color, params);
    }

    pub fn unit(&self, species: SpeciesId) -> &UnitArt {
        &self.units[species as usize]
    }
}
