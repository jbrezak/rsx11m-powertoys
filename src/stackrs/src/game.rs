// game.rs - the game rules, native (R5 second half): a line-for-line
// port of the shared C module powertoys src/tetris/game.c.  The C
// file stays the oracle - the host differential (powertoys
// tests/stackrs) replays the two against the same vectors - and the
// M1 FFI bindings are gone now that the rules are Rust.
//
// Width mirror (the M1 qualification, now load-bearing for the
// arithmetic too; the SR-LAY layout proof measured this repr(C)
// mirror against C's sizeof/offsetof on the target before the FFI went
// away): C int (16) <-> i16; C unsigned long (32) <-> u32, the
// target's 32-bit scalar; C enum action <-> i16 codes.  The LCG and
// the score/lines clamps rely on u32 wrapping exactly as C's
// unsigned long does: overflow checks are off in every build (target
// and host), so `*` and `+` wrap mod 2^32 like the C original.
//
// Subset discipline throughout (R3/R4 findings): while loops only;
// no Index element access - the board, the bag and the shapes table
// are reached by pointer (ptr::poff); no inherent methods on
// primitives; no match on scalars - the C switch is an if/else
// chain; actions and errors are i16 codes.  The functions keep the
// FFI surface's pointer-based signatures, so the play/scene call
// sites are unchanged from M1.

use crate::ptr::poff;

pub const FIELD_W: i16 = 10;
pub const FIELD_H: i16 = 20;
pub const PIECES: i16 = 7;

// enum action (game.h) as i16 codes.
pub const ACT_NONE: i16 = 0;
pub const ACT_LEFT: i16 = 1;
pub const ACT_RIGHT: i16 = 2;
pub const ACT_TURN: i16 = 3;
pub const ACT_SOFT: i16 = 4;
pub const ACT_DROP: i16 = 5;
pub const ACT_PAUSE: i16 = 6;
pub const ACT_RESTART: i16 = 7;
pub const ACT_REFRESH: i16 = 8;
pub const ACT_QUIT: i16 = 9;
pub const ACT_TICK: i16 = 10;

// game.h's SCORE_MAX: 4294967295UL, the u32 mask - the LCG's `&` and
// the score/lines clamps all key off it.
pub const SCORE_MAX: u32 = 4294967295;

// draw_piece's LCG constants (the C original's Numerical Recipes
// pair); the shuffle's modulo divisor is (i + 1), never zero by the
// loop's construction.
const LCG_MUL: u32 = 1664525;
const LCG_INC: u32 = 1013904223;

/// Each low nibble describes the top row, with its low bit at the
/// left (game.c's shapes table).  The elements are u16, not u32: a
/// const alloc carries rustc's little-endian byte image while the
/// target's runtime loads multi-word scalars high word first (the
/// word-order contract, rust/README.md open item 6), so a multi-word
/// element read back word-swaps on target.  Single-word elements are
/// the agreed-safe class, and C's unsigned short values fit them.
static SHAPES: [[u16; 4]; 7] = [
    [0x00f0, 0x4444, 0x0f00, 0x2222],
    [0x0071, 0x0226, 0x0470, 0x0322],
    [0x0074, 0x0622, 0x0170, 0x0223],
    [0x0066, 0x0066, 0x0066, 0x0066],
    [0x0036, 0x0462, 0x0360, 0x0231],
    [0x0072, 0x0262, 0x0270, 0x0232],
    [0x0063, 0x0264, 0x0630, 0x0132],
];

/// lock_piece's line-clear points (game.c's function-local table);
/// u16 elements for the same word-order reason as SHAPES.
static POINTS: [u16; 5] = [0, 100, 300, 500, 800];

/// gmact's TURN wall kicks (game.c's function-local table).
static KICKS: [i16; 5] = [0, -1, 1, -2, 2];

/// The C `struct game`, field for field (game.h).  repr(C), passed by
/// pointer only.  Field arrays are reached through pointer arithmetic
/// (the subset has no Index-trait element access): field[y][x] is the
/// u8 at (y * FIELD_W + x) from the struct's base.
#[repr(C)]
pub struct Game {
    pub field: [[u8; 10]; 20], // C: unsigned char field[FIELD_H][FIELD_W]
    pub bag: [u8; 7],          // C: unsigned char bag[PIECES]
    pub remaining: i16,        // C: int
    pub random: u32,           // C: unsigned long
    pub score: u32,            // C: unsigned long
    pub lines: u32,            // C: unsigned long
    pub piece: i16,            // C: int
    pub next: i16,             // C: int
    pub rotation: i16,         // C: int
    pub x: i16,                // C: int
    pub y: i16,                // C: int
    pub paused: i16,           // C: int
    pub over: i16,             // C: int
}

/// The board as a flat row-major u8 pointer (field is the struct's
/// first member, so this is also the struct's base address).
unsafe fn field_base(g: *mut Game) -> *mut u8 {
    &mut (*g).field as *mut [[u8; 10]; 20] as *mut u8
}

/// The bag as a flat u8 pointer.
unsafe fn bag_base(g: *mut Game) -> *mut u8 {
    &mut (*g).bag as *mut [u8; 7] as *mut u8
}

/// One shapes-table word through pointers (no Index on this subset).
/// Two pointer levels: the table decays to a pointer to its rows
/// (each a [u16; 4]), poff picks the row, then the row decays to a
/// pointer to its words.
unsafe fn shape_word(piece: i16, rotation: i16) -> u16 {
    let sp: *mut [u16; 4] = &SHAPES as *const [[u16; 4]; 7] as *const [u16; 4] as *mut [u16; 4];
    let row: *mut [u16; 4] = poff(sp, piece as usize);
    let rp: *mut u16 = row as *mut u16;
    *poff(rp, rotation as usize)
}

/// int gmshap(int piece, int rotation, int x, int y) - game.c.  The
/// shift is 0..15 for every in-range call (the play/scene tiers only
/// ever pass 0..3 row/col), as in the C original.
pub unsafe fn gmshap(piece: i16, rotation: i16, x: i16, y: i16) -> i16 {
    let v = shape_word(piece, rotation);
    ((v >> ((y * 4 + x) as u16)) & 1) as i16
}

/// static int draw_piece(struct game *) - game.c.  Refills the bag
/// (0..6 then a Fisher-Yates shuffle driven by the LCG) when empty,
/// then hands out the next piece code.
unsafe fn draw_piece(g: *mut Game) -> i16 {
    if (*g).remaining == 0 {
        let bag = bag_base(g);
        let mut i: i16 = 0;
        while i < PIECES {
            *poff(bag, i as usize) = i as u8;
            i += 1;
        }
        i = PIECES - 1;
        while i > 0 {
            (*g).random = ((*g).random * LCG_MUL + LCG_INC) & SCORE_MAX;
            let j = (((*g).random >> 16) % ((i + 1) as u32)) as i16;
            let tmp = *poff(bag, j as usize);
            *poff(bag, j as usize) = *poff(bag, i as usize);
            *poff(bag, i as usize) = tmp;
            i -= 1;
        }
        (*g).remaining = PIECES;
    }
    (*g).remaining -= 1;
    *poff(bag_base(g), (*g).remaining as usize) as i16
}

/// static int fits(const struct game *, int x, int y, int rotation)
/// - game.c.  A set cell above the board's top edge is fine (the
/// piece spawns at y = -1); a set cell anywhere on the board, or any
/// cell past the right/bottom edge, is not.
unsafe fn fits(g: *const Game, x: i16, y: i16, rotation: i16) -> i16 {
    let fb: *mut u8 = &(*g).field as *const [[u8; 10]; 20] as *const u8 as *mut u8;
    let mut row: i16 = 0;
    while row < 4 {
        let mut col: i16 = 0;
        while col < 4 {
            if gmshap((*g).piece, rotation, col, row) != 0 {
                let xx = x + col;
                let yy = y + row;
                if xx < 0 || xx >= FIELD_W || yy >= FIELD_H {
                    return 0;
                }
                if yy >= 0 && *poff(fb, (yy * FIELD_W + xx) as usize) != 0 {
                    return 0;
                }
            }
            col += 1;
        }
        row += 1;
    }
    1
}

/// static void spawn(struct game *) - game.c.  The game ends at
/// spawn when the new piece does not fit where it lands (the C's
/// `!fits` - over is the negation of the fit test).
unsafe fn spawn(g: *mut Game) {
    (*g).piece = (*g).next;
    (*g).next = draw_piece(g);
    (*g).rotation = 0;
    (*g).x = 3;
    (*g).y = -1;
    if fits(g, (*g).x, (*g).y, 0) != 0 {
        (*g).over = 0;
    } else {
        (*g).over = 1;
    }
}

/// void gmstrt(struct game *, unsigned long seed) - game.c.  Zeroes
/// the struct (the C memset), seeds the LCG, draws the first piece,
/// spawns it.
pub unsafe fn gmstrt(g: *mut Game, seed: u32) {
    let base = g as *mut u8;
    let total = const { core::mem::size_of::<Game>() };
    let mut i: usize = 0;
    while i < total {
        *poff(base, i) = 0;
        i += 1;
    }
    (*g).random = seed & SCORE_MAX;
    (*g).next = draw_piece(g);
    spawn(g);
}

/// unsigned long gmlvl(const struct game *) - game.c.
pub unsafe fn gmlvl(g: *const Game) -> u32 {
    (*g).lines / 10 + 1
}

/// int gmper(const struct game *) - game.c.  The tick period in
/// centiseconds; the level's arithmetic stays in u32 (the C computes
/// in long, the subtraction never goes negative below level 15).
pub unsafe fn gmper(g: *const Game) -> i16 {
    let level = gmlvl(g);
    if level >= 15 {
        return 100;
    }
    (800 - 50 * (level - 1)) as i16
}

/// static void add_score(struct game *, unsigned long) - game.c.
/// Clamps at SCORE_MAX instead of wrapping.
unsafe fn add_score(g: *mut Game, points: u32) {
    if points > SCORE_MAX - (*g).score {
        (*g).score = SCORE_MAX;
    } else {
        (*g).score += points;
    }
}

/// static void lock_piece(struct game *) - game.c.  Cells above the
/// top edge end the game; otherwise the piece writes into the board,
/// full rows collapse down (the C's memcpy/memset pair becomes
/// byte loops through poff), the clear pays out, and the next piece
/// spawns.
unsafe fn lock_piece(g: *mut Game) {
    let fb = field_base(g);
    // rows above the top edge: any set cell ends the game
    let mut row: i16 = 0;
    while row < -(*g).y {
        let mut col: i16 = 0;
        while col < 4 {
            if gmshap((*g).piece, (*g).rotation, col, row) != 0 {
                (*g).over = 1;
                return;
            }
            col += 1;
        }
        row += 1;
    }
    // write the piece into the board (row 0 is empty by the check
    // above when y = -1, so no write lands above the board)
    row = 0;
    while row < 4 {
        let mut col: i16 = 0;
        while col < 4 {
            if gmshap((*g).piece, (*g).rotation, col, row) != 0 {
                let idx = ((*g).y + row) * FIELD_W + ((*g).x + col);
                *poff(fb, idx as usize) = ((*g).piece + 1) as u8;
            }
            col += 1;
        }
        row += 1;
    }
    // collapse: scan bottom-up, move every non-full row down to the
    // write cursor (C: memcpy of FIELD_W bytes; the byte loop below
    // is the subset's shape for it)
    let mut dest: i16 = FIELD_H - 1;
    row = FIELD_H - 1;
    while row >= 0 {
        let mut col: i16 = 0;
        while col < FIELD_W && *poff(fb, (row * FIELD_W + col) as usize) != 0 {
            col += 1;
        }
        if col != FIELD_W {
            if dest != row {
                let mut c: i16 = 0;
                while c < FIELD_W {
                    let v = *poff(fb, (row * FIELD_W + c) as usize);
                    *poff(fb, (dest * FIELD_W + c) as usize) = v;
                    c += 1;
                }
            }
            dest -= 1;
        }
        row -= 1;
    }
    let cleared = dest + 1;
    while dest >= 0 {
        let mut c: i16 = 0;
        while c < FIELD_W {
            *poff(fb, (dest * FIELD_W + c) as usize) = 0;
            c += 1;
        }
        dest -= 1;
    }
    if cleared > 0 {
        let level = gmlvl(g);
        // the C pays level * points[cleared], clamped at SCORE_MAX
        // (the guard keeps the product in range before it is formed)
        let p = *poff(&POINTS as *const [u16; 5] as *const u16 as *mut u16, cleared as usize) as u32;
        if level > SCORE_MAX / p {
            add_score(g, SCORE_MAX);
        } else {
            add_score(g, level * p);
        }
        if cleared as u32 > SCORE_MAX - (*g).lines {
            (*g).lines = SCORE_MAX;
        } else {
            (*g).lines += cleared as u32;
        }
    }
    spawn(g);
}

/// void gmact(struct game *, enum action) - game.c.  The C switch is
/// an if/else chain (no match on scalars in this subset); RESTART
/// reseeds from the current LCG state, exactly as the C does.
pub unsafe fn gmact(g: *mut Game, action: i16) {
    if action == ACT_RESTART {
        gmstrt(g, (*g).random);
        return;
    }
    if (*g).over == 0 && action == ACT_PAUSE {
        (*g).paused = if (*g).paused != 0 { 0 } else { 1 };
    }
    if (*g).paused != 0 || (*g).over != 0 {
        return;
    }
    if action == ACT_LEFT || action == ACT_RIGHT {
        let mut x = (*g).x;
        if action == ACT_LEFT {
            x -= 1;
        } else {
            x += 1;
        }
        if fits(g, x, (*g).y, (*g).rotation) != 0 {
            (*g).x = x;
        }
    } else if action == ACT_TURN {
        let rotation = ((*g).rotation + 1) % 4;
        let kp: *mut i16 = &KICKS as *const [i16; 5] as *const i16 as *mut i16;
        let mut i: i16 = 0;
        while i < 5 {
            let x = (*g).x + *poff(kp, i as usize);
            if fits(g, x, (*g).y, rotation) != 0 {
                (*g).x = x;
                (*g).rotation = rotation;
                break; // the C's kick loop exits on the first fit
            }
            i += 1;
        }
    } else if action == ACT_DROP {
        let mut i: i16 = 0;
        while fits(g, (*g).x, (*g).y + 1, (*g).rotation) != 0 {
            (*g).y += 1;
            i += 1;
        }
        add_score(g, 2 * (i as u32));
        lock_piece(g);
    } else if action == ACT_SOFT || action == ACT_TICK {
        if fits(g, (*g).x, (*g).y + 1, (*g).rotation) != 0 {
            (*g).y += 1;
            if action == ACT_SOFT {
                add_score(g, 1);
            }
        } else {
            lock_piece(g);
        }
    }
    // ACT_NONE/ACT_PAUSE-handled/ACT_RESTART-handled/ACT_REFRESH/
    // ACT_QUIT/anything else: no board effect (the C's default).
}

/// void gmview(const struct game *, unsigned char field[20][10]) -
/// game.c.  Copies the board, then overlays the falling piece (skipped
/// entirely once the game is over, as the C does).
pub unsafe fn gmview(g: *const Game, field: *mut u8) {
    let src: *mut u8 = &(*g).field as *const [[u8; 10]; 20] as *const u8 as *mut u8;
    let total = const { core::mem::size_of::<[[u8; 10]; 20]>() };
    let mut i: usize = 0;
    while i < total {
        *poff(field, i) = *poff(src, i);
        i += 1;
    }
    if (*g).over != 0 {
        return;
    }
    let mut row: i16 = 0;
    while row < 4 {
        let y = (*g).y + row;
        if y >= 0 && y < FIELD_H {
            let mut col: i16 = 0;
            while col < 4 {
                let x = (*g).x + col;
                if x >= 0 && x < FIELD_W && gmshap((*g).piece, (*g).rotation, col, row) != 0 {
                    *poff(field, (y * FIELD_W + x) as usize) = ((*g).piece + 1) as u8;
                }
                col += 1;
            }
        }
        row += 1;
    }
}
