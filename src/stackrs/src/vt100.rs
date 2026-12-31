// vt100.rs - Vt100Display: the ANSI writer ported from
// src/stackpp/vt100display.cpp (layout constants and byte sequences
// kept as-is; the subset's qualified style replaces Index sugar and
// inherent primitive methods).  Any ANSI terminal: a board cell is
// two blanks in a background colour.  The M1 task assumes VT100
// characteristics (the test harness sets /vt100=ti:); the terminal
// probe and the unsupported-terminal rejection land with ReGIS (R6).

use crate::display::{Display, Sink, ST_OVER, ST_RUNNING};
use crate::ptr::poff;
use rsx11m_tty as tty;

// Board geometry (vt100display.cpp): 1-based screen positions.
const BOARD_ROW: i16 = 2;
const BOARD_COL: i16 = 30;
const NEXT_ROW: i16 = 4;
const NEXT_COL: i16 = 58;
const VALUE_ROW: [i16; 3] = [6, 9, 12]; // Score, Level, Rows

// ReGIS colors 1..8 as ANSI background colors 41..47.
static ANSI: [i16; 10] = [0, 1, 2, 3, 4, 5, 6, 0, 7, 0];

static ESC_BRACKET: [u8; 2] = *b"\x1b[";
static ESC4: [u8; 3] = *b"\x1b[4";
static ESC_0M: [u8; 4] = *b"\x1b[0m";
static SPACES2: [u8; 2] = *b"  ";
static SPACES8: [u8; 8] = *b"        ";
static SPACES10: [u8; 10] = *b"          ";

static L_STACKLIGHT: [u8; 10] = *b"STACKLIGHT";
static L_SCORE: [u8; 5] = *b"SCORE";
static L_LEVEL: [u8; 5] = *b"LEVEL";
static L_ROWS: [u8; 4] = *b"ROWS";
static L_INCOMING: [u8; 8] = *b"INCOMING";
static L_ARROWS: [u8; 19] = *b"ARROWS  MOVE / TURN";
static L_SPACE: [u8; 12] = *b"SPACE   DROP";
static L_PAUSE: [u8; 21] = *b"P / R   PAUSE / RESET";
static L_CTRL: [u8; 15] = *b"CTRL-L  REFRESH";
static L_QUIT: [u8; 12] = *b"Q       QUIT";
static L_FULL: [u8; 10] = *b"FIELD FULL";
static L_PAUSED: [u8; 6] = *b"PAUSED";
// begin(true): reset SGR, clear the screen, hide the cursor.
static RESET_SEQ: [u8; 14] = *b"\x1b[0m\x1b[2J\x1b[?25l";

/// The terminal Sink (stackpp.cpp's TtySink shape): bytes go to the
/// leased terminal LUN; false = the write was refused.
pub struct TtySink;

impl Sink for TtySink {
    fn write(&mut self, bytes: *const u8, count: i16) -> bool {
        tty::tty_put(bytes, count) == 0
    }
}

pub struct Vt100Display {
    sink: TtySink,
    buf: [u8; 160],
    used: i16,
    failed: bool,
}

impl Vt100Display {
    pub fn new() -> Vt100Display {
        Vt100Display { sink: TtySink, buf: [0; 160], used: 0, failed: false }
    }

    fn put(&mut self, c: u8) {
        if self.used == 160 {
            self.flush();
        }
        unsafe {
            let b: *mut u8 = &mut self.buf as *mut [u8; 160] as *mut u8;
            *poff(b, self.used as usize) = c;
        }
        self.used += 1;
    }

    fn text(&mut self, s: *const u8, n: i16) {
        let mut i: i16 = 0;
        while i < n {
            let c = unsafe { *((s as usize + i as usize) as *const u8) };
            self.put(c);
            i += 1;
        }
    }

    fn number(&mut self, n: u32) {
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
        while pos < 11 {
            let c = unsafe {
                let b: *mut u8 = &mut digits as *mut [u8; 11] as *mut u8;
                *poff(b, pos)
            };
            self.put(c);
            pos += 1;
        }
    }

    fn flush(&mut self) {
        if self.used != 0 && !self.failed {
            if !self.sink.write(&self.buf as *const [u8; 160] as *const u8, self.used) {
                self.failed = true;
            }
        }
        self.used = 0;
    }

    fn at(&mut self, row: i16, col: i16) {
        self.text(&ESC_BRACKET as *const [u8; 2] as *const u8, 2);
        self.number(row as u32);
        self.put(b';');
        self.number(col as u32);
        self.put(b'H');
    }

    fn paint(&mut self, row: i16, col: i16, color: i16) {
        self.at(row, col);
        if color != 0 {
            self.text(&ESC4 as *const [u8; 3] as *const u8, 3);
            let a = unsafe {
                let ap: *mut i16 = &ANSI as *const [i16; 10] as *const i16 as *mut i16;
                *poff(ap, color as usize)
            };
            self.number(a as u32);
            self.put(b'm');
            self.text(&SPACES2 as *const [u8; 2] as *const u8, 2);
            self.text(&ESC_0M as *const [u8; 4] as *const u8, 4);
        } else {
            self.text(&SPACES2 as *const [u8; 2] as *const u8, 2);
        }
    }
}

impl Display for Vt100Display {
    fn begin(&mut self, reset: bool) {
        if reset {
            self.failed = false;
            self.used = 0;
            self.text(&RESET_SEQ as *const [u8; 14] as *const u8, 14);
        }
    }

    fn end(&mut self) {
        self.at(24, 1);
        self.flush();
    }

    fn frame(&mut self) {
        self.at(2, 4);
        self.text(&L_STACKLIGHT as *const [u8; 10] as *const u8, 10);
        self.at(5, 4);
        self.text(&L_SCORE as *const [u8; 5] as *const u8, 5);
        self.at(8, 4);
        self.text(&L_LEVEL as *const [u8; 5] as *const u8, 5);
        self.at(11, 4);
        self.text(&L_ROWS as *const [u8; 4] as *const u8, 4);
        self.at(2, NEXT_COL);
        self.text(&L_INCOMING as *const [u8; 8] as *const u8, 8);
        self.at(10, NEXT_COL);
        self.text(&L_ARROWS as *const [u8; 19] as *const u8, 19);
        self.at(11, NEXT_COL);
        self.text(&L_SPACE as *const [u8; 12] as *const u8, 12);
        self.at(12, NEXT_COL);
        self.text(&L_PAUSE as *const [u8; 21] as *const u8, 21);
        self.at(13, NEXT_COL);
        self.text(&L_CTRL as *const [u8; 15] as *const u8, 15);
        self.at(14, NEXT_COL);
        self.text(&L_QUIT as *const [u8; 12] as *const u8, 12);
        // the outline: a column of bars at each side, a floor
        let mut y: i16 = 0;
        while y <= 20 {
            self.at(BOARD_ROW + y, BOARD_COL - 1);
            self.put(b'|');
            self.at(BOARD_ROW + y, BOARD_COL + 20);
            self.put(b'|');
            y += 1;
        }
        self.at(BOARD_ROW + 20, BOARD_COL - 1);
        self.put(b'+');
        let mut x: i16 = 0;
        while x < 20 {
            self.put(b'-');
            x += 1;
        }
        self.put(b'+');
    }

    fn cell(&mut self, x: i16, y: i16, color: i16) {
        self.paint(BOARD_ROW + y, BOARD_COL + 2 * x, color);
    }

    fn clear_next(&mut self) {
        let mut y: i16 = 0;
        while y < 4 {
            self.at(NEXT_ROW + y, NEXT_COL);
            self.text(&SPACES8 as *const [u8; 8] as *const u8, 8);
            y += 1;
        }
    }

    fn next_cell(&mut self, x: i16, y: i16, color: i16) {
        self.paint(NEXT_ROW + y, NEXT_COL + 2 * x, color);
    }

    fn value(&mut self, slot: i16, n: u32) {
        let row = unsafe {
            let vp: *mut i16 = &VALUE_ROW as *const [i16; 3] as *const i16 as *mut i16;
            *poff(vp, slot as usize)
        };
        self.at(row, 4);
        self.text(&SPACES10 as *const [u8; 10] as *const u8, 10);
        self.at(row, 4);
        self.number(n);
    }

    fn status(&mut self, s: i16) {
        self.at(23, NEXT_COL);
        self.text(&SPACES10 as *const [u8; 10] as *const u8, 10);
        if s != ST_RUNNING {
            self.at(23, NEXT_COL);
            if s == ST_OVER {
                self.text(&L_FULL as *const [u8; 10] as *const u8, 10);
            } else {
                self.text(&L_PAUSED as *const [u8; 6] as *const u8, 6);
            }
        }
    }

    fn failed(&self) -> bool {
        self.failed
    }
}
