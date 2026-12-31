// logic_host.rs - the Rust side of the stackrs host differential
// (handoff R5 second half).  It compiles the crate's logic tier -
// ptr.rs, game.rs, keys.rs, plus display.rs and scene.rs for the
// scene smoke - natively on the host (no RSX, no FFI) by pulling the
// sources in with #[path], replays tests/stackrs/vectors.txt exactly
// as oracle.c replays them through the C modules, and prints the
// same trace.  run.sh diffs the two traces: the native rules must be
// behaviourally identical to the C oracle on every vector.
//
// The logic tier is host-compilable by construction (M3 moved poff
// out of the system module into ptr.rs so game/keys/scene never
// touch sys.rs); the terminal, the VT100 writer and the play loop
// stay target-side - the C oracle has no counterpart for them, so
// the scene tier is covered here by a recording-Display smoke test
// instead of a trace.
//
// Build: rustc -Coverflow-checks=off (the rules rely on u32 wrapping
// like C's unsigned long; see game.rs) - run.sh carries the command.

#[path = "../../src/stackrs/src/display.rs"]
mod display;
#[path = "../../src/stackrs/src/game.rs"]
mod game;
#[path = "../../src/stackrs/src/keys.rs"]
mod keys;
#[path = "../../src/stackrs/src/ptr.rs"]
mod ptr;
#[path = "../../src/stackrs/src/scene.rs"]
mod scene;

use game::{Game, FIELD_H, FIELD_W, PIECES};
use ptr::poff;

// --- the recording Display for the scene smoke (guide 10.1's
// recording Sink shape): counts what the scene asks for ---

struct RecDisplay {
    begins: usize,
    resets: usize,
    frames: usize,
    ends: usize,
    cells: Vec<(i16, i16, i16)>,
    next_cells: Vec<(i16, i16, i16)>,
    values: Vec<(i16, u32)>,
    statuses: Vec<i16>,
}

impl RecDisplay {
    fn new() -> RecDisplay {
        RecDisplay {
            begins: 0,
            resets: 0,
            frames: 0,
            ends: 0,
            cells: Vec::new(),
            next_cells: Vec::new(),
            values: Vec::new(),
            statuses: Vec::new(),
        }
    }
}

impl display::Display for RecDisplay {
    fn begin(&mut self, reset: bool) {
        self.begins += 1;
        if reset {
            self.resets += 1;
        }
    }
    fn end(&mut self) {
        self.ends += 1;
    }
    fn frame(&mut self) {
        self.frames += 1;
    }
    fn cell(&mut self, x: i16, y: i16, color: i16) {
        self.cells.push((x, y, color));
    }
    fn clear_next(&mut self) {
        self.next_cells.clear();
    }
    fn next_cell(&mut self, x: i16, y: i16, color: i16) {
        self.next_cells.push((x, y, color));
    }
    fn value(&mut self, slot: i16, n: u32) {
        self.values.push((slot, n));
    }
    fn status(&mut self, s: i16) {
        self.statuses.push(s);
    }
    fn failed(&self) -> bool {
        false
    }
}

// --- the scene smoke: first frame is a full redraw, an unchanged
// frame emits nothing, a moved piece redraws only the changed cells

fn scene_smoke() {
    let mut g = Game {
        field: [[0; 10]; 20],
        bag: [0; 7],
        remaining: 0,
        random: 0,
        score: 0,
        lines: 0,
        piece: 0,
        next: 0,
        rotation: 0,
        x: 0,
        y: 0,
        paused: 0,
        over: 0,
    };
    unsafe {
        game::gmstrt(&mut g as *mut Game, 42);
        let gp: *const Game = &g as *const Game;
        let mut scene = scene::Scene::new();
        let mut d = RecDisplay::new();

        // first draw: the screen is unknown -> full frame
        assert!(scene.draw(gp, &mut d));
        assert_eq!(d.begins, 1);
        assert_eq!(d.resets, 1);
        assert_eq!(d.frames, 1);
        assert_eq!(d.ends, 1);
        // the falling piece's visible cells (rows above the top edge
        // are skipped by gmview, as the C does) and the incoming
        // piece's four cells
        let mut expected = 0;
        let mut row: i16 = 0;
        while row < 4 {
            let mut col: i16 = 0;
            while col < 4 {
                if g.y + row >= 0 && game::gmshap(g.piece, g.rotation, col, row) != 0 {
                    expected += 1;
                }
                col += 1;
            }
            row += 1;
        }
        assert_eq!(d.cells.len(), expected);
        assert_eq!(d.next_cells.len(), 4);
        // score, level, rows, then the status
        assert_eq!(d.values.len(), 3);
        assert_eq!(d.values[0].0, display::SLOT_SCORE);
        assert_eq!(d.values[1].0, display::SLOT_LEVEL);
        assert_eq!(d.values[2].0, display::SLOT_ROWS);
        assert_eq!(d.statuses.len(), 1);
        assert_eq!(d.statuses[0], display::ST_RUNNING);

        // an unchanged frame: the scene short-circuits, nothing goes
        // out (scene.cpp's `same`)
        let (b, e, c) = (d.begins, d.ends, d.cells.len());
        assert!(scene.draw(gp, &mut d));
        assert_eq!(d.begins, b);
        assert_eq!(d.ends, e);
        assert_eq!(d.cells.len(), c);

        // move the piece: only the cells whose view value changed are
        // redrawn (the dirty diff), and the frame is not a reset
        game::gmact(&mut g as *mut Game, game::ACT_RIGHT);
        assert!(scene.draw(gp, &mut d));
        assert_eq!(d.begins, b + 1);
        assert_eq!(d.resets, 1); // still the valid cache: no reset
        assert_eq!(d.frames, 1); // no frame redraw either
        assert_eq!(d.ends, e + 1);
        assert!(d.cells.len() > c && d.cells.len() <= c + 8);
    }
    // the PASS line goes to stderr: the C oracle has no scene
    // counterpart, and run.sh diffs stdout only
    eprintln!("scene smoke PASS");
}

// --- the vector replay: same directives, same trace as oracle.c ---

fn action_code(name: &str) -> i16 {
    if name == "LEFT" {
        return game::ACT_LEFT;
    }
    if name == "RIGHT" {
        return game::ACT_RIGHT;
    }
    if name == "TURN" {
        return game::ACT_TURN;
    }
    if name == "SOFT" {
        return game::ACT_SOFT;
    }
    if name == "DROP" {
        return game::ACT_DROP;
    }
    if name == "PAUSE" {
        return game::ACT_PAUSE;
    }
    if name == "RESTART" {
        return game::ACT_RESTART;
    }
    if name == "REFRESH" {
        return game::ACT_REFRESH;
    }
    if name == "QUIT" {
        return game::ACT_QUIT;
    }
    if name == "TICK" {
        return game::ACT_TICK;
    }
    if name == "NONE" {
        return game::ACT_NONE;
    }
    panic!("unknown action '{}'", name);
}

fn set_field(g: &mut Game, name: &str, value: i64) {
    if name == "piece" {
        g.piece = value as i16;
    } else if name == "next" {
        g.next = value as i16;
    } else if name == "rotation" {
        g.rotation = value as i16;
    } else if name == "x" {
        g.x = value as i16;
    } else if name == "y" {
        g.y = value as i16;
    } else if name == "paused" {
        g.paused = value as i16;
    } else if name == "over" {
        g.over = value as i16;
    } else if name == "remaining" {
        g.remaining = value as i16;
    } else if name == "score" {
        g.score = value as u32;
    } else if name == "lines" {
        g.lines = value as u32;
    } else if name == "random" {
        g.random = value as u32;
    } else {
        panic!("unknown field '{}'", name);
    }
}

fn emit_dump(g: &Game) {
    unsafe {
        println!(
            "D {} {} {} {} {} {} {} {} {} {} {}",
            g.random, g.score, g.lines, g.remaining, g.piece, g.next, g.rotation, g.x, g.y,
            g.paused, g.over
        );
        let mut b = String::from("B");
        let mut i: usize = 0;
        while i < 7 {
            b.push(' ');
            b.push_str(&(*poff(&g.bag as *const [u8; 7] as *const u8 as *mut u8, i)).to_string());
            i += 1;
        }
        println!("{}", b);
        // the board and the gmview overlay, row by row
        let fb: *mut u8 = &g.field as *const [[u8; 10]; 20] as *const u8 as *mut u8;
        let mut view = [[0u8; 10]; 20];
        let vb: *mut u8 = &mut view as *mut [[u8; 10]; 20] as *mut u8;
        game::gmview(g, vb);
        // all F rows, then all V rows - the C oracle's order (the
        // trace format in vectors.txt documents it)
        let mut row: usize = 0;
        while row < FIELD_H as usize {
            let mut f = String::from("F");
            let mut col: usize = 0;
            while col < FIELD_W as usize {
                let idx = row * (FIELD_W as usize) + col;
                f.push(' ');
                f.push_str(&(*poff(fb, idx)).to_string());
                col += 1;
            }
            println!("{}", f);
            row += 1;
        }
        row = 0;
        while row < FIELD_H as usize {
            let mut v = String::from("V");
            let mut col: usize = 0;
            while col < FIELD_W as usize {
                let idx = row * (FIELD_W as usize) + col;
                v.push(' ');
                v.push_str(&(*poff(vb, idx)).to_string());
                col += 1;
            }
            println!("{}", v);
            row += 1;
        }
    }
}

fn emit_shapes() {
    unsafe {
        let mut p: i16 = 0;
        while p < PIECES {
            let mut r: i16 = 0;
            while r < 4 {
                let mut cells: i16 = 0;
                let mut y: i16 = 0;
                while y < 4 {
                    let mut x: i16 = 0;
                    while x < 4 {
                        if game::gmshap(p, r, x, y) != 0 {
                            cells += 1;
                        }
                        x += 1;
                    }
                    y += 1;
                }
                println!("S {} {} {}", p, r, cells);
                r += 1;
            }
            p += 1;
        }
    }
}

fn main() {
    let path = std::env::args().nth(1).expect("usage: logic_host <vectors>");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| {
        eprintln!("logic_host: cannot read {}: {}", path, e);
        std::process::exit(2);
    });
    let mut g = Game {
        field: [[0; 10]; 20],
        bag: [0; 7],
        remaining: 0,
        random: 0,
        score: 0,
        lines: 0,
        piece: 0,
        next: 0,
        rotation: 0,
        x: 0,
        y: 0,
        paused: 0,
        over: 0,
    };
    let mut key_state: i16 = 0;
    for line in text.lines() {
        let tok: Vec<&str> = line.split_whitespace().collect();
        if tok.is_empty() || tok[0] == "#" {
            continue;
        }
        if tok[0] == "seed" {
            let seed: u32 = tok[1].parse().expect("seed needs one number");
            unsafe {
                game::gmstrt(&mut g as *mut Game, seed);
            }
            key_state = 0;
            emit_dump(&g);
        } else if tok[0] == "dump" {
            emit_dump(&g);
        } else if tok[0] == "shapes" {
            emit_shapes();
        } else if tok[0] == "set" {
            let value: i64 = tok[2].parse().expect("set needs a number");
            set_field(&mut g, tok[1], value);
        } else if tok[0] == "setfield" {
            let y: i16 = tok[1].parse().expect("setfield needs y");
            let x: i16 = tok[2].parse().expect("setfield needs x");
            let v: u8 = tok[3].parse().expect("setfield needs a value");
            assert!(y >= 0 && (y as usize) < FIELD_H as usize
                && x >= 0 && (x as usize) < FIELD_W as usize,
                "setfield out of range");
            unsafe {
                let fb: *mut u8 = &mut g.field as *mut [[u8; 10]; 20] as *mut u8;
                *poff(fb, (y as usize) * (FIELD_W as usize) + x as usize) = v;
            }
        } else if tok[0] == "act" {
            let action = action_code(tok[1]);
            unsafe {
                game::gmact(&mut g as *mut Game, action);
            }
            emit_dump(&g);
        } else if tok[0] == "key" {
            for t in &tok[1..] {
                let byte = u8::from_str_radix(*t, 16).expect("key needs hex bytes");
                let action = unsafe { keys::decode(&mut key_state, byte) };
                println!("K {:02x} {} {}", byte, action, key_state);
            }
        } else {
            eprintln!("logic_host: unknown directive '{}'", tok[0]);
            std::process::exit(1);
        }
    }
    scene_smoke();
}
