/// Compile-time packer: encodes a 16x16 sprite using 3 bits per pixel (128 bytes total).
pub const fn pack_sprite(rows: [&str; 16]) -> [u64; 16] {
    let mut out = [0u64; 16];
    let mut r = 0;
    while r < 16 {
        let bytes = rows[r].as_bytes();
        assert!(bytes.len() == 16);
        let mut word = 0u64;
        let mut c = 0;
        while c < 16 {
            let v: u64 = match bytes[c] {
                b'.' => 0,
                b'R' => 1,
                b'S' => 2,
                b'B' => 3,
                b'D' => 4,
                b'G' => 5,
                b'W' => 6,
                b'A' => 7,
                _ => panic!("unknown sprite pixel char"),
            };
            word |= v << (c * 3);
            c += 1;
        }
        out[r] = word;
        r += 1;
    }
    out
}

#[inline]
pub const fn sample_sprite(sprite: &[u64; 16], x: usize, y: usize, flip_x: bool) -> u8 {
    let sx = if flip_x { 15 - x } else { x };
    ((sprite[y] >> (sx * 3)) & 0x7) as u8
}

#[derive(Copy, Clone)]
pub struct Costume {
    pub name: &'static str,
    /// Indices 1..=7 map to R, S, B, D, G, W, A (0 is always transparent).
    pub colors: [u32; 8],
}

pub const COSTUMES: [Costume; 5] = [
    Costume {
        name: "Classic Mario",
        colors: [
            0x0000_0000,
            0xFFE5_2521, // R: Crimson cap/tunic
            0xFFFBD09C,  // S: Warm skin
            0xFF25_63EB, // B: Royal blue overalls
            0xFF1E_161A, // D: Dark hair/eyes/mustache/boots
            0xFFFACC15,  // G: Gold buttons/coins
            0xFFF8_FAFC, // W: White gloves/emblem
            0xFFB4_5309, // A: Warm amber/bronze
        ],
    },
    Costume {
        name: "Dark Shadow Mario",
        colors: [
            0x0000_0000,
            0xFFE1_1D48, // R: Neon rose-crimson
            0xFFF1_C29B, // S: Muted peach
            0xFF1E_293B, // B: Slate-obsidian overalls
            0xFF09_0B10, // D: Deep obsidian
            0xFFFACC15,  // G: Gold buttons/coins
            0xFFE2_E8F0, // W: Cool silver-white
            0xFF9F_1239, // A: Deep ruby shade
        ],
    },
    Costume {
        name: "Luigi (Emerald)",
        colors: [
            0x0000_0000,
            0xFF22_C55E, // R: Emerald cap/tunic
            0xFFFBD09C,  // S: Warm skin
            0xFF1D_4ED8, // B: Cobalt overalls
            0xFF1E_161A, // D: Dark outline/boots
            0xFFFACC15,  // G: Gold buttons/coins
            0xFFF8_FAFC, // W: White gloves
            0xFFB4_5309, // A: Warm amber
        ],
    },
    Costume {
        name: "Fire Mario",
        colors: [
            0x0000_0000,
            0xFFF8_FAFC, // R: White cap/overalls top
            0xFFFBD09C,  // S: Warm skin
            0xFFDC_2626, // B: Bright fire red overalls
            0xFF1E_161A, // D: Dark outline/boots
            0xFFFACC15,  // G: Gold buttons/coins
            0xFFFB_923C, // W: Ember orange trim/gloves
            0xFFB4_5309, // A: Warm amber
        ],
    },
    Costume {
        name: "Gold Star Mario",
        colors: [
            0x0000_0000,
            0xFFFACC15,  // R: Bright star gold
            0xFFFEF08A,  // S: Radiant cream
            0xFFF5_9E0B, // B: Amber gold overalls
            0xFF29_1B09, // D: Deep bronze
            0xFFFDE047,  // G: Bright gold
            0xFFFF_FFFF, // W: Pure white shine
            0xFFD9_7706, // A: Deep amber
        ],
    },
];

pub const MARIO_IDLE: [u64; 16] = pack_sprite([
    "....RRRRRR......",
    "...RRRRWWRR.....",
    "..RRRRRRRRRRR...",
    "..DDDSSSSS......",
    ".DSDSSSSSDSS....",
    ".DSDDSSSSSDSSS..",
    ".DDSSSSSDDDD....",
    "...SSSSSSSS.....",
    "..RRRBRRR.......",
    ".RRRRBRRBRRR....",
    "WRRBBBBBBBRRW...",
    "WW.BBGBBGBB.WW..",
    "...BBBBBBBB.....",
    "...BBB..BBB.....",
    "..DDD....DDD....",
    ".DDDD....DDDD...",
]);

pub const MARIO_BLINK: [u64; 16] = pack_sprite([
    "....RRRRRR......",
    "...RRRRWWRR.....",
    "..RRRRRRRRRRR...",
    "..DDDSSSSS......",
    ".DSDSSSSSSSS....",
    ".DSDDSSSSDDSSS..",
    ".DDSSSSSDDDD....",
    "...SSSSSSSS.....",
    "..RRRBRRR.......",
    ".RRRRBRRBRRR....",
    "WRRBBBBBBBRRW...",
    "WW.BBGBBGBB.WW..",
    "...BBBBBBBB.....",
    "...BBB..BBB.....",
    "..DDD....DDD....",
    ".DDDD....DDDD...",
]);

pub const MARIO_WALK_1: [u64; 16] = pack_sprite([
    "....RRRRRR......",
    "...RRRRWWRR.....",
    "..RRRRRRRRRRR...",
    "..DDDSSSSS......",
    ".DSDSSSSSDSS....",
    ".DSDDSSSSSDSSS..",
    ".DDSSSSSDDDD....",
    "...SSSSSSSS.....",
    "..RRRBRRRR......",
    ".RRRRBRRBRRWW...",
    ".WRRBBBBBBBRW...",
    "..W.BBGBBGBB....",
    "...BBBBBBBB.....",
    "..BBB....BBB....",
    ".DDD......DDD...",
    ".DDDD.....DDDD..",
]);

pub const MARIO_WALK_2: [u64; 16] = pack_sprite([
    "................",
    "....RRRRRR......",
    "...RRRRWWRR.....",
    "..RRRRRRRRRRR...",
    "..DDDSSSSS......",
    ".DSDSSSSSDSS....",
    ".DSDDSSSSSDSSS..",
    ".DDSSSSSDDDD....",
    "...SSSSSSSS.....",
    "..RRRRBRRR......",
    "..RRRBBBBBRR....",
    "...WRBGBBGBRW...",
    "...WBBBBBBBBW...",
    "....BBBBBBB.....",
    "....DDD.DDD.....",
    "...DDDD.DDDD....",
]);

pub const MARIO_JUMP: [u64; 16] = pack_sprite([
    ".............WW.",
    "....RRRRRR...WW.",
    "...RRRRWWRR..RR.",
    "..RRRRRRRRRRRR..",
    "..DDDSSSSS...R..",
    ".DSDSSSSSDSS.R..",
    ".DSDDSSSSSDSSS..",
    ".DDSSSSSDDDD....",
    "...SSSSSSSS.....",
    ".WRRRBRRR.......",
    "WW.RRBBBBBRR....",
    "...BBGBBGBB.....",
    "..BBBBBBBBBB....",
    "..BBB....BBBB...",
    ".DDD......DDDD..",
    "................",
]);

pub const MARIO_WAVE: [u64; 16] = pack_sprite([
    "................",
    "....RRRRRR......",
    "...RRRRWWRR.....",
    "..RRRRRRRRRRR...",
    "..DDDSSSSS......",
    ".DSDSSSSSDSS.WW.",
    ".DSDDSSSSSDSSWW.",
    ".DDSSSSSDDDD.RR.",
    "...SSSSSSSS.RR..",
    "..RRRBRRRRRRR...",
    ".WRRRBBBBBR.....",
    ".WW.BBGBBGBB....",
    "...BBBBBBBB.....",
    "...BBB..BBB.....",
    "..DDD....DDD....",
    ".DDDD....DDDD...",
]);

pub const MARIO_SIT: [u64; 16] = pack_sprite([
    "................",
    "................",
    "....RRRRRR......",
    "...RRRRWWRR.....",
    "..RRRRRRRRRRR...",
    "..DDDSSSSS......",
    ".DSDSSSSSDSS....",
    ".DSDDSSSSSDSSS..",
    ".DDSSSSSDDDD....",
    "...SSSSSSSS.....",
    "..RRRRBRRR......",
    ".WRRRBBBBBRW....",
    ".WW.BBGBBGBB....",
    "...BBBBBBBBDDD..",
    "..BBBBBBBBDDDD..",
    "................",
]);

pub const MARIO_SLEEP: [u64; 16] = pack_sprite([
    "................",
    "................",
    "....RRRRRR......",
    "...RRRRWWRR.....",
    "..RRRRRRRRRRR...",
    "..DDDSSSSS......",
    ".DSDSSSSSSSS....",
    ".DSDDSSSSDDSSS..",
    ".DDSSSSSDDDD....",
    "...SSSSSSSS.....",
    "..RRRRBRRR......",
    ".RRRRBBBBBR.....",
    "..WRBBGBBGBBW...",
    "...BBBBBBBBDDD..",
    "..BBBBBBBBDDDD..",
    "................",
]);

pub const MARIO_HOLD: [u64; 16] = pack_sprite([
    ".WW........WW...",
    ".WW.RRRRRR.WW...",
    "..RRRRRWWRRRR...",
    "..RRRRRRRRRRR...",
    "..DDDSSSSS......",
    ".DSDSSSSSDSS....",
    ".DSDDSSSSSDSSS..",
    ".DDSSSSSDDDD....",
    "...SSSSSSSS.....",
    "...RRRBRRR......",
    "...BBBBBBB......",
    "...BBGBBGB......",
    "...BBBBBBB......",
    "..BBB...BBB.....",
    "..DDD...DDD.....",
    "................",
]);

pub const Q_BLOCK_ACTIVE: [u64; 16] = pack_sprite([
    ".DDDDDDDDDDDDDD.",
    "DGGGGGGGGGGGGGAD",
    "DGDGGGGGGGGGGDAD",
    "DGGGGGGGGGGGGGAD",
    "DGGGGWWWWGGGGGAD",
    "DGGGWWDDWWGGGGAD",
    "DGGGWWDDWWGGGGAD",
    "DGGGGGGWWGGGGGAD",
    "DGGGGGGWWGGGGGAD",
    "DGGGGGGDDGGGGGAD",
    "DGGGGGGGGGGGGGAD",
    "DGGGGGGWWGGGGGAD",
    "DGGGGGGDDGGGGGAD",
    "DGDAAAAAAAAAAADD",
    "DAAAAAAAAAAAAAAD",
    ".DDDDDDDDDDDDDD.",
]);

pub const Q_BLOCK_USED: [u64; 16] = pack_sprite([
    ".DDDDDDDDDDDDDD.",
    "DAAAAAAAAAAAAAAD",
    "DADAAAAAAAAAADAD",
    "DAAAAAAAAAAAAAAD",
    "DAAAAAAAAAAAAAAD",
    "DAAAAAAAAAAAAAAD",
    "DAAAAAAAAAAAAAAD",
    "DAAAAAAAAAAAAAAD",
    "DAAAAAAAAAAAAAAD",
    "DAAAAAAAAAAAAAAD",
    "DAAAAAAAAAAAAAAD",
    "DAAAAAAAAAAAAAAD",
    "DAAAAAAAAAAAAAAD",
    "DADAAAAAAAAAADAD",
    "DAAAAAAAAAAAAAAD",
    ".DDDDDDDDDDDDDD.",
]);

pub const COIN_FRAMES: [[u64; 16]; 3] = [
    pack_sprite([
        "................",
        "......DDDD......",
        "....DDGGGGDD....",
        "...DGWWGGGGAD...",
        "...DGWGGGGDAD...",
        "..DGWGGWWGGDAD..",
        "..DGWGGWGAGDAD..",
        "..DGWGGWGAGDAD..",
        "..DGWGGWGAGDAD..",
        "..DGWGGWGAGDAD..",
        "..DGWGGWWGGDAD..",
        "...DGGGGGGDAD...",
        "...DGGGGGGADD...",
        "....DDAAAADD....",
        "......DDDD......",
        "................",
    ]),
    pack_sprite([
        "................",
        "......DDDD......",
        ".....DGGGGD.....",
        "....DGWGGGAD....",
        "....DGWGGDAD....",
        "....DGWGGDAD....",
        "....DGWGGDAD....",
        "....DGWGGDAD....",
        "....DGWGGDAD....",
        "....DGWGGDAD....",
        "....DGWGGDAD....",
        "....DGGGGDAD....",
        ".....DAAAAD.....",
        "......DDDD......",
        "................",
        "................",
    ]),
    pack_sprite([
        "................",
        ".......DD.......",
        "......DGGD......",
        "......DWGD......",
        "......DWGD......",
        "......DWGD......",
        "......DWGD......",
        "......DWGD......",
        "......DWGD......",
        "......DWGD......",
        "......DWGD......",
        "......DGAD......",
        "......DAAD......",
        ".......DD.......",
        "................",
        "................",
    ]),
];

/// General-purpose palette for props and effects (pipes, stars, fireballs, emotes).
pub const EFFECT_PALETTE: [u32; 8] = [
    0x0000_0000,
    0xFF22_C55E, // 1 (R): Bright emerald
    0xFF86_EFAC, // 2 (S): Light green highlight
    0xFF15_803D, // 3 (B): Deep pipe green
    0xFF14_1820, // 4 (D): Dark outline / eyes
    0xFFFA_CC15, // 5 (G): Gold
    0xFFF8_FAFC, // 6 (W): White shine
    0xFFFB_7185, // 7 (A): Coral / fireball / heart
];

pub const PIPE_TOP: [u64; 16] = pack_sprite([
    ".DDDDDDDDDDDDDD.",
    "DSSRRRRRRRRRRBDD",
    "DSWRRWRRRRRRBBBD",
    "DSSRRRRRRRRRRBDD",
    "DSSRRRRRRRRRRBDD",
    ".DDDDDDDDDDDDDD.",
    "..DSWRRRRRBBBBD.",
    "..DSWRRRRRBBBBD.",
    "..DSWRRRRRBBBBD.",
    "..DSWRRRRRBBBBD.",
    "..DSWRRRRRBBBBD.",
    "..DSWRRRRRBBBBD.",
    "..DSWRRRRRBBBBD.",
    "..DSWRRRRRBBBBD.",
    "..DSWRRRRRBBBBD.",
    "..DSWRRRRRBBBBD.",
]);

pub const STAR_ITEM: [u64; 16] = pack_sprite([
    ".......DD.......",
    "......DGGD......",
    "......DGGD......",
    ".....DGWGGD.....",
    ".DDDDDGWGGDDDDD.",
    "DGGGGGGGGGGGGGGD",
    ".DGGGGDGGDGGGGD.",
    "..DGGGDGGDGGGD..",
    "...DGGDGGDGGD...",
    "...DGGGGGGGGD...",
    "..DGGGGGGGGGGD..",
    "..DGGGD..DGGGD..",
    ".DGGGD....DGGGD.",
    ".DGGD......DGGD.",
    ".DDD........DDD.",
    "................",
]);

pub const FIREBALL_FRAMES: [[u64; 16]; 2] = [
    pack_sprite([
        "................",
        "................",
        "................",
        "......DDDD......",
        ".....DAAAAD.....",
        "....DAGGGWAD....",
        "....DAGGWWAD....",
        "....DAGGGWAD....",
        ".....DAAAAD.....",
        "......DDDD......",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
    ]),
    pack_sprite([
        "................",
        "................",
        "................",
        "......DDDD......",
        ".....DGGGGD.....",
        "....DAWWGGAD....",
        "....DAGGGWAD....",
        "....DAAAGGAD....",
        ".....DAAAAD.....",
        "......DDDD......",
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
    ]),
];

/// Tiny 5x5 pixel "Z" glyph stored in 25 bits of a `u32` (4 bytes total!).
pub const GLYPH_Z: u32 = 0b11111_00010_00100_01000_11111;

/// Tiny 5x5 pixel heart glyph stored in 25 bits of a `u32`.
pub const GLYPH_HEART: u32 = 0b01010_11111_11111_01110_00100;

/// Tiny 5x5 pixel musical eighth-note glyph stored in 25 bits of a `u32`.
pub const GLYPH_NOTE: u32 = 0b00111_00101_00100_01100_01100;

/// Tiny 5x5 pixel exclamation glyph stored in 25 bits of a `u32`.
pub const GLYPH_BANG: u32 = 0b00100_00100_00100_00000_00100;

/// Tiny 7x5 "+1" badge stored row-by-row (5 rows of 7 bits).
pub const GLYPH_PLUS1: [u8; 5] = [
    0b010_0_010,
    0b111_0_110,
    0b010_0_010,
    0b000_0_010,
    0b000_0_111,
];

/// Tiny 7x5 "+3" badge for star bonuses.
pub const GLYPH_PLUS3: [u8; 5] = [
    0b010_0_111,
    0b111_0_001,
    0b010_0_111,
    0b000_0_001,
    0b000_0_111,
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sprites_fit_128_bytes_per_frame() {
        assert_eq!(core::mem::size_of_val(&MARIO_IDLE), 128);
        assert_eq!(core::mem::size_of_val(&Q_BLOCK_ACTIVE), 128);
        assert_eq!(core::mem::size_of_val(&PIPE_TOP), 128);
        assert_eq!(core::mem::size_of_val(&STAR_ITEM), 128);
        assert_eq!(sample_sprite(&MARIO_IDLE, 4, 0, false), 1); // R
        assert_eq!(sample_sprite(&MARIO_IDLE, 15 - 4, 0, true), 1);
    }
}
