// regis.rs - the ReGIS byte-sequence writer, a native port of
// src/tetris/regis.c (the differential oracle: tests/stackrs replays
// the two against each other).  Pure byte-sequence logic, no RSX
// calls: builds ReGIS escape sequences into a 512-byte buffer and
// calls a sink callback.  Host-compilable by construction (the M3
// discipline, like game.rs/keys.rs/ptr.rs: this tier may not touch
// sys.rs), and subset-clean so the same source compiles for the target
// behind regisdisplay.rs.
//
// The C `struct regis` splits the sink into a function pointer plus a
// `void *context`; the Rust port folds them into one sink value
// (generic over S: RegisSink) - the same separation the Display/Sink
// traits already carry, and the reason this file needs no self-
// reference.  The buffered byte logic (flush/put/string/number/point/
// ink) is a line-for-line port of regis.c; the host differential is
// the proof it stays faithful.

use crate::ptr::poff;

/// The sink the writer calls: true = the write was accepted, false =
/// refused (the C rg_sink returns 0 on success, nonzero on failure).
pub trait RegisSink {
    fn write(&mut self, bytes: *const u8, count: i16) -> bool;
}

pub struct Regis<S> {
    sink: S,
    used: i16,
    failed: bool,
    color: i16,
    bytes: [u8; 512],
}

impl<S: RegisSink> Regis<S> {
    /// rginit: the writer starts clean, no colour selected (color = -1
    /// so the first ink() always emits).
    pub fn new(sink: S) -> Regis<S> {
        Regis { sink: sink, used: 0, failed: false, color: -1, bytes: [0; 512] }
    }

    /// True once a write has been refused (the C `failed` flag): the
    /// writer latches, so a refused frame stops emitting.
    pub fn failed(&self) -> bool {
        self.failed
    }

    /// flush: hand the buffered bytes to the sink (unless already
    /// failed or empty); a refused write latches failed.  Returns the
    /// C rgend/flush contract: 0 on success, -1 once failed.
    fn flush(&mut self) -> i16 {
        if !self.failed && self.used != 0 {
            if !self.sink.write(&self.bytes as *const [u8; 512] as *const u8, self.used) {
                self.failed = true;
            }
        }
        self.used = 0;
        if self.failed {
            -1
        } else {
            0
        }
    }

    /// put: append one byte, flushing a full buffer first; a failed
    /// writer drops further bytes (the C `if (!r->failed)`).
    fn put(&mut self, byte: u8) {
        if self.used == 512 {
            self.flush();
        }
        if !self.failed {
            unsafe {
                let b: *mut u8 = &mut self.bytes as *mut [u8; 512] as *mut u8;
                *poff(b, self.used as usize) = byte;
            }
            self.used += 1;
        }
    }

    /// string: append n bytes from a raw pointer (the C walks a
    /// null-terminated char*; the caller carries the length, the
    /// subset has no inherent slice methods).
    fn string(&mut self, s: *const u8, n: i16) {
        let mut i: i16 = 0;
        while i < n {
            let c = unsafe { *((s as usize + i as usize) as *const u8) };
            self.put(c);
            i += 1;
        }
    }

    /// number: emit n in decimal (the C do/while emits at least one
    /// digit, so 0 prints "0"); digits land reversed then walk back.
    fn number(&mut self, n: u32) {
        let mut digits: [u8; 12] = [0; 12];
        let mut count: usize = 0;
        let mut v = n;
        loop {
            let d = (v % 10) as u8 + b'0';
            unsafe {
                let b: *mut u8 = &mut digits as *mut [u8; 12] as *mut u8;
                *poff(b, count) = d;
            }
            count += 1;
            v = v / 10;
            if v == 0 {
                break;
            }
        }
        let mut i = count;
        while i > 0 {
            i -= 1;
            let c = unsafe {
                let b: *const u8 = &digits as *const [u8; 12] as *const u8;
                *((b as usize + i) as *const u8)
            };
            self.put(c);
        }
    }

    /// point: "[x,y]" (the C point()).
    fn point(&mut self, x: u32, y: u32) {
        self.put(b'[');
        self.number(x);
        self.put(b',');
        self.number(y);
        self.put(b']');
    }

    /// ink: select the colour if it changed (the C ink(); color -1 at
    /// init so the first call always emits).
    fn ink(&mut self, color: u32) {
        if self.color == color as i16 {
            return;
        }
        self.string(&L_WI as *const [u8; 3] as *const u8, 3);
        self.number(color);
        self.put(b')');
        self.color = color as i16;
    }

    // --- the public writer surface (the C rg* functions) ---

    /// rgbeg: start a frame.  reset also clears the failed/used state
    /// and emits the RST + screen-establish sequences.  Returns 0 on
    /// success, -1 once failed.
    pub fn begin(&mut self, reset: bool) -> i16 {
        if reset {
            self.failed = false;
            self.used = 0;
            self.string(&BS_SLASH as *const [u8; 2] as *const u8, 2);
        }
        self.color = -1;
        self.string(&ESC_P1PWR as *const [u8; 8] as *const u8, 8);
        if reset {
            self.string(&S_E as *const [u8; 4] as *const u8, 4);
        }
        if self.failed {
            -1
        } else {
            0
        }
    }

    /// rgend: terminate the frame and flush.  Returns 0 on success,
    /// -1 once failed.
    pub fn end(&mut self) -> i16 {
        self.string(&BS_SLASH as *const [u8; 2] as *const u8, 2);
        self.flush()
    }

    /// rgpal: the nine-colour palette (the C rgpal() string, verbatim).
    pub fn pal(&mut self) {
        self.string(&PAL as *const [u8; 127] as *const u8, 127);
    }

    /// rgfill: a filled rectangle (x, y, width, height, color); the
    /// corner deltas are width-1 / height-1 (the C rgfill()).
    pub fn fill(&mut self, x: u32, y: u32, width: u32, height: u32, color: u32) {
        self.ink(color);
        self.put(b'P');
        self.point(x, y);
        self.string(&F_V_PLUS as *const [u8; 5] as *const u8, 5);
        self.number(width - 1);
        self.string(&BR_COMMA_PLUS as *const [u8; 4] as *const u8, 4);
        self.number(height - 1);
        self.string(&BR_MIN as *const [u8; 3] as *const u8, 3);
        self.number(width - 1);
        self.string(&BR_COMMA_MIN as *const [u8; 4] as *const u8, 4);
        self.number(height - 1);
        self.string(&CLOSE_PAREN as *const [u8; 2] as *const u8, 2);
    }

    /// rgtxt: a text run at (x, y) in colour 7; bytes outside printable
    /// ASCII become '?', and a quote is doubled (the C rgtxt() filter).
    pub fn txt(&mut self, x: u32, y: u32, s: *const u8, n: i16) {
        self.ink(7);
        self.put(b'P');
        self.point(x, y);
        self.string(&T_QUOTE as *const [u8; 2] as *const u8, 2);
        let mut i: i16 = 0;
        while i < n {
            let mut ch = unsafe { *((s as usize + i as usize) as *const u8) };
            if ch < 32 || ch > 126 {
                ch = b'?';
            }
            if ch == b'\'' {
                self.put(b'\'');
            }
            self.put(ch);
            i += 1;
        }
        self.put(b'\'');
    }
}

// The ReGIS escape-sequence fragments (the C string literals).  The
// bracket-heavy runs are explicit byte arrays (unambiguous); the rest
// are byte-string literals.  The subset has no fmt, so every emitted
// run is a static the writer walks.
static BS_SLASH: [u8; 2] = *b"\x1b\\";
static ESC_P1PWR: [u8; 8] = *b"\x1bP1pW(R)";
static S_E: [u8; 4] = *b"S(E)";
static L_WI: [u8; 3] = *b"W(I";
static F_V_PLUS: [u8; 5] = [b'F', b'(', b'V', b'[', b'+'];
static BR_COMMA_PLUS: [u8; 4] = [b']', b'[', b',', b'+'];
static BR_MIN: [u8; 3] = [b']', b'[', b'-'];
static BR_COMMA_MIN: [u8; 4] = [b']', b'[', b',', b'-'];
static CLOSE_PAREN: [u8; 2] = [b']', b')'];
static T_QUOTE: [u8; 2] = *b"T'";
// rgpal's palette string (regis.c rgpal, the three concatenated C
// literals joined; 127 bytes).
static PAL: [u8; 127] = *b"S(M0(L0)1(AH190L56S75)2(AH270L56S70)3(AH142L62S80)4(AH173L71S78)5(AH234L62S63)6(AH65L64S70)8(AH105L59S77)7(L92)9(L30))S(I0)S(E)";