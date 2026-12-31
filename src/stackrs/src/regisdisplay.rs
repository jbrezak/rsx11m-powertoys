// regisdisplay.rs - RegisDisplay: the ReGIS graphics writer ported from
// src/stackpp/regisdisplay.cpp, the second Display backend (R6).  It
// wraps the orphaned regis.rs writer (Regis<S>, the native port of
// src/tetris/regis.c) and implements the Display trait over it, the
// same way vt100.rs's Vt100Display wraps a Sink.  A ReGIS terminal
// (VT240/VT340, or RSXTERM's regis profile) draws the board as filled
// rectangles in ReGIS escape sequences rather than ANSI cursor moves.
//
// The C++ RegisDisplay holds a `Sink &sink_` (the session's sink) and a
// `struct regis r_` initialised with that same sink; the Rust port
// keeps the writer's sink inside Regis and gives RegisDisplay its own
// stateless sink for the raw escape writes the C++ does directly
// (begin's screen-clear, the cursor restore).  Both forward to the same
// leased terminal LUN (rsx11m-tty's tty_put), so the two sinks are
// interchangeable zero-sized values.
//
// Subset discipline (vt100.rs/options.rs): the geometry and label runs
// are statics reached by pointer, coordinates are u32 (the ReGIS
// writer's surface), i16 codes for the status, no Index/fmt/inherent
// pointer methods - offsets go through ptr::poff or the usize cast.

use crate::display::{Display, Sink, ST_OVER, ST_RUNNING};
use crate::game::{FIELD_H, FIELD_W};
use crate::ptr::poff;
use crate::regis::{Regis, RegisSink};
use crate::vt100::TtySink;
use rsx11m_tty as tty;

// regisdisplay.cpp's geometry (ReGIS pixel coordinates).
const BOARD_X: u32 = 291;
const BOARD_Y: u32 = 40;
const CELL_W: u32 = 22;
const CELL_H: u32 = 19;
const NEXT_X: u32 = 557;
const NEXT_Y: u32 = 82;
static VALUE_Y: [u32; 3] = [138, 218, 298]; // Score, Level, Rows

// begin(true) also clears the text plane and hides the cursor (it would
// blink over the picture); the C++ writes these directly to the sink.
// 17 bytes: ESC[0m ESC[2J ESC[H ESC[?25l.
static CLEAR: [u8; 17] = *b"\x1b[0m\x1b[2J\x1b[H\x1b[?25l";
// the cursor restore the C++ destructor writes when the display goes
// away (show the cursor, move to the last line); 13 bytes:
// ESC[?25h ESC[24;1H.  panic=abort gives no drop guarantee, so main.rs
// calls restore() on the normal-exit path.
static RESTORE: [u8; 13] = *b"\x1b[?25h\x1b[24;1H";

// the frame's label runs (regisdisplay.cpp frame(), verbatim text and
// spacing; the lengths are the C++ string lengths).
static L_STACKLIGHT: [u8; 10] = *b"STACKLIGHT";
static L_SCORE: [u8; 5] = *b"SCORE";
static L_LEVEL: [u8; 5] = *b"LEVEL";
static L_ROWS: [u8; 4] = *b"ROWS";
static L_INCOMING: [u8; 8] = *b"INCOMING";
static L_ARROWS: [u8; 20] = *b"ARROWS   MOVE / TURN";
static L_SPACE: [u8; 13] = *b"SPACE    DROP";
static L_PAUSE: [u8; 22] = *b"P / R    PAUSE / RESET";
static L_CTRL: [u8; 16] = *b"CTRL-L   REFRESH";
static L_QUIT: [u8; 16] = *b"Q / CTRL-C  QUIT";
static L_FULL: [u8; 10] = *b"FIELD FULL";
static L_PAUSED: [u8; 6] = *b"PAUSED";

/// The ReGIS sink: bytes go to the leased terminal LUN; false = the
/// write was refused.  Mirrors vt100's TtySink over the same service.
struct RegisTtySink;

impl RegisSink for RegisTtySink {
    fn write(&mut self, bytes: *const u8, count: i16) -> bool {
        tty::tty_put(bytes, count) == 0
    }
}

pub struct RegisDisplay {
    direct: TtySink, // the raw escape writes (begin's clear, restore)
    r: Regis<RegisTtySink>,
}

impl RegisDisplay {
    pub fn new() -> RegisDisplay {
        RegisDisplay { direct: TtySink, r: Regis::new(RegisTtySink) }
    }

    /// The cursor restore the C++ destructor performs; main.rs calls it
    /// on the normal-exit path (no drop guarantee under panic=abort).
    pub fn restore(&mut self) {
        if !self.r.failed() {
            let _ = self.direct.write(&RESTORE as *const [u8; 13] as *const u8, 13);
        }
    }
}

impl Display for RegisDisplay {
    // begin: on a reset, clear the text plane and hide the cursor
    // (written directly to the sink), then start the ReGIS frame.
    fn begin(&mut self, reset: bool) {
        if reset {
            let _ = self.direct.write(&CLEAR as *const [u8; 17] as *const u8, 17);
        }
        let _ = self.r.begin(reset);
    }

    fn end(&mut self) {
        let _ = self.r.end();
    }

    fn frame(&mut self) {
        self.r.pal();
        self.r.txt(42, 48, &L_STACKLIGHT as *const [u8; 10] as *const u8, 10);
        self.r.txt(42, 112, &L_SCORE as *const [u8; 5] as *const u8, 5);
        self.r.txt(42, 192, &L_LEVEL as *const [u8; 5] as *const u8, 5);
        self.r.txt(42, 272, &L_ROWS as *const [u8; 4] as *const u8, 4);
        self.r.txt(557, 52, &L_INCOMING as *const [u8; 8] as *const u8, 8);
        self.r.txt(557, 217, &L_ARROWS as *const [u8; 20] as *const u8, 20);
        self.r.txt(557, 243, &L_SPACE as *const [u8; 13] as *const u8, 13);
        self.r.txt(557, 269, &L_PAUSE as *const [u8; 22] as *const u8, 22);
        self.r.txt(557, 295, &L_CTRL as *const [u8; 16] as *const u8, 16);
        self.r.txt(557, 321, &L_QUIT as *const [u8; 16] as *const u8, 16);
        // the border (colour 9) then the board field (colour 0)
        let bw = FIELD_W as u32 * CELL_W;
        let bh = FIELD_H as u32 * CELL_H;
        self.r.fill(BOARD_X - 1, BOARD_Y - 1, bw + 2, bh + 2, 9);
        self.r.fill(BOARD_X, BOARD_Y, bw, bh, 0);
    }

    fn cell(&mut self, x: i16, y: i16, color: i16) {
        self.r.fill(
            BOARD_X + (x as u32) * CELL_W,
            BOARD_Y + (y as u32) * CELL_H,
            CELL_W - 1,
            CELL_H - 1,
            color as u32,
        );
    }

    fn clear_next(&mut self) {
        self.r.fill(NEXT_X, NEXT_Y, 88, 76, 0);
    }

    fn next_cell(&mut self, x: i16, y: i16, color: i16) {
        self.r.fill(
            NEXT_X + (x as u32) * CELL_W,
            NEXT_Y + (y as u32) * CELL_H,
            CELL_W - 1,
            CELL_H - 1,
            color as u32,
        );
    }

    fn value(&mut self, slot: i16, n: u32) {
        let row = unsafe {
            let vp: *mut u32 = &VALUE_Y as *const [u32; 3] as *const u32 as *mut u32;
            *poff(vp, slot as usize)
        };
        // clear the value field, then draw the number as a text run
        // (the C++ formats digits into char digits[11] and passes them
        // to rgtxt; the subset has no fmt, so the digits are built here).
        self.r.fill(42, row, 230, 23, 0);
        let mut digits: [u8; 11] = [0; 11];
        let mut pos: usize = 11;
        let mut v = n;
        loop {
            pos -= 1;
            let d = (v % 10) as u8 + b'0';
            unsafe {
                let b: *mut u8 = &mut digits as *mut [u8; 11] as *mut u8;
                *poff(b, pos) = d;
            }
            v = v / 10;
            if v == 0 || pos == 0 {
                break;
            }
        }
        let len = (11 - pos) as i16;
        let start: *const u8 =
            (&digits as *const [u8; 11] as *const u8 as usize + pos) as *const u8;
        self.r.txt(42, row, start, len);
    }

    fn status(&mut self, s: i16) {
        self.r.fill(557, 375, 230, 24, 0);
        if s != ST_RUNNING {
            if s == ST_OVER {
                self.r.txt(557, 375, &L_FULL as *const [u8; 10] as *const u8, 10);
            } else {
                self.r.txt(557, 375, &L_PAUSED as *const [u8; 6] as *const u8, 6);
            }
        }
    }

    fn failed(&self) -> bool {
        self.r.failed()
    }
}
