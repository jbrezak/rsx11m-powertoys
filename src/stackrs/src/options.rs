// options.rs - the startup switches, a native port of src/stackpp's
// options.hpp/options.cpp (the C++ files stay the oracle: the host
// differential in tests/stackrs replays command lines through both -
// options_oracle.cpp builds the real options.cpp, options_host.rs
// builds this port, run.sh diffs the chosen backend and the refusal
// reason).  The shape is stackpp's: /VT (the default), /REGIS and
// /X11, a switch may be shortened to its first letter; choose() pairs
// the request with what the terminal probe reported (ansi, regis) and
// either names a backend or refuses with a reason.
//
// The terminal-characteristics probe itself (SF.GMC over TC.TTP /
// TC.RGS - RSXTL's rsx::Terminal::probe) is not here: it needs the
// attached terminal and lives in the service tier with the rest of
// the platform services (the M3 discipline - this file is pure logic).
// main.rs wires the two: command line -> parse_options -> tty probe
// -> choose -> backend.
//
// Subset discipline (keys.rs/game.rs/vt100.rs): Backend and Choice are
// i16 constants, not enums (the subset's proven codegen surface); the C
// switches are if/else chains (no match on scalars); the command line
// is walked by pointer (no inherent string methods, no Index - the
// refusal/bad buffers are written through ptr::poff); null is the
// integer cast (no core::ptr item); the refusal strings are static byte
// arrays reached by &STATIC as *const [u8; N] as *const u8 (no fmt, no
// as_ptr).  /X11 is parsed and kept for oracle-parity but X11 is
// deferred (handoff R6b): choose() maps it to a refusal, not a backend.

use crate::ptr::poff;

/// Options::Backend (options.hpp): which display the command line asked for.
pub const BACKEND_VT: i16 = 0;
pub const BACKEND_REGIS: i16 = 1;
pub const BACKEND_X11: i16 = 2;

/// Choice (options.hpp): what to build for the terminal, or Refuse.
pub const USE_VT: i16 = 0;
pub const USE_REGIS: i16 = 1;
pub const USE_X11: i16 = 2;
pub const REFUSE: i16 = 3;

// The refusal reasons (options.cpp choose, verbatim) and the parse
// diagnostics.  stackpp returns these as `const char *`; the subset
// has no fmt, so each is a static the caller walks by pointer.
static ERR_UNKNOWN: [u8; 15] = *b"unknown switch\x00";
static ERR_ONE_OF: [u8; 33] = *b"only one of /VT, /REGIS and /X11\x00";
static REASON_REGIS: [u8; 79] =
    *b"/REGIS needs a ReGIS terminal (SET /REGIS=TI: or a VT125, VT240, VT330, VT340)\x00";
static REASON_ANSI: [u8; 55] = *b"this terminal is not an ANSI (VT100 or later) terminal\x00";
/// The reason choose() gives for /X11 while X11 is deferred (R6b).
static REASON_X11: [u8; 31] = *b"/X11 is not built in this task\x00";

// The switch names matches() compares against, as statics so the
// caller can reach them by pointer (the subset has no array as_ptr).
static SW_VT: [u8; 2] = *b"VT";
static SW_REGIS: [u8; 5] = *b"REGIS";
static SW_X11: [u8; 3] = *b"X11";

/// The parsed command line: the requested backend, plus what is wrong
/// with it.  `error` is a pointer into the statics above (null when the
/// line parsed clean); `bad` holds the switch that was not understood
/// (options.cpp's `char bad[12]`, NUL-terminated).
pub struct Options {
    pub backend: i16,
    pub error: *const u8,
    pub bad: [u8; 12],
}

impl Options {
    /// The M1 default (options.hpp's `Options() : backend(Vt), error(0)`):
    /// no switch asked for VT100, nothing wrong with the line.  main.rs
    /// still constructs this directly; parse_options/choose are the full
    /// path once the terminal probe is wired (Phase 4).
    pub fn defaults() -> Options {
        Options { backend: BACKEND_VT, error: null_ptr(), bad: [0; 12] }
    }
}

/// A null `*const u8` without the core::ptr item (the subset carries
/// Option but the null idiom here is the integer cast, as sys.rs uses
/// for the no-DPB marker).
fn null_ptr() -> *const u8 {
    0 as *const u8
}

/// upper (options.cpp): ASCII case fold for the switch comparison.
fn upper(c: u8) -> u8 {
    if c >= b'a' && c <= b'z' {
        c - b'a' + b'A'
    } else {
        c
    }
}

/// matches (options.cpp): SWITCH (the text after the slash, sw) is a
/// prefix of NAME (a static byte string) over at least MIN letters,
/// case-insensitive, stopping at the first delimiter in sw.  Returns
/// the matched length, or -1 when sw is not a prefix of NAME.
fn matches(sw: *const u8, name: *const u8, name_len: i16, min: i16) -> i16 {
    let mut n: i16 = 0;
    loop {
        let c = unsafe { *((sw as usize + n as usize) as *const u8) };
        if c == 0 || c == b' ' || c == b'/' || c == b'=' || c == b'\t' {
            break;
        }
        if n >= name_len {
            return -1; // sw is longer than NAME: not a prefix
        }
        let nc = unsafe { *((name as usize + n as usize) as *const u8) };
        if upper(c) != nc {
            return -1;
        }
        n += 1;
    }
    if n >= min {
        n
    } else {
        -1
    }
}

/// parseOptions (options.cpp): walk the command line, match each
/// /SWITCH against VT / REGIS / X11, and record the backend plus any
/// diagnostic.  LINE may be null or empty (a task run without a
/// command line): the result is then the VT100 default.
///
/// The result is written to the out-parameter `out` (workaround for the
/// gcc-pdp11 16-byte struct-return codegen bug; the struct-by-value form
/// miscompiles in some build contexts).
pub fn parse_options(line: *const u8, out: *mut Options) {
    unsafe {
        *out = Options::defaults();
    }
    let mut chosen = false;
    if (line as usize) == 0 {
        return;
    }
    let base = line as usize;
    let mut n: usize = 0;
    loop {
        let c = unsafe { *((base + n) as *const u8) };
        if c == 0 {
            break;
        }
        if c == b'/' {
            // the switch text starts after the slash
            let sw = (base + n + 1) as *const u8;
            let b: i16;
            if matches(sw, &SW_VT as *const [u8; 2] as *const u8, 2, 1) >= 0 {
                b = BACKEND_VT;
            } else if matches(sw, &SW_REGIS as *const [u8; 5] as *const u8, 5, 1) >= 0 {
                b = BACKEND_REGIS;
            } else if matches(sw, &SW_X11 as *const [u8; 3] as *const u8, 3, 1) >= 0 {
                b = BACKEND_X11;
            } else {
                // unknown switch: record it once (options.cpp's
                // `if (!o.error)`), then keep scanning
                let o = unsafe { &mut *out };
                if (o.error as usize) == 0 {
                    o.error = &ERR_UNKNOWN as *const [u8; 15] as *const u8;
                    let badp: *mut u8 = &mut o.bad as *mut [u8; 12] as *mut u8;
                    let mut k: usize = 0;
                    unsafe { *poff(badp, k) = b'/' };
                    k += 1;
                    let mut m: i16 = 0;
                    loop {
                        let pc = unsafe { *((sw as usize + m as usize) as *const u8) };
                        if pc == 0 || pc == b' ' || pc == b'/' || k >= 11 {
                            break;
                        }
                        unsafe { *poff(badp, k) = upper(pc) };
                        k += 1;
                        m += 1;
                    }
                    unsafe { *poff(badp, k) = 0 };
                }
                n += 1;
                continue;
            }
            let o = unsafe { &mut *out };
            if chosen && b != o.backend && (o.error as usize) == 0 {
                o.error = &ERR_ONE_OF as *const [u8; 33] as *const u8;
            }
            o.backend = b;
            chosen = true;
        }
        n += 1;
    }
}

/// choose (options.cpp): pair the requested backend with what the
/// terminal probe reported.  ANSI says the terminal understands escape
/// sequences (VT100 or later); REGIS that ReGIS is enabled (TC.RGS).
/// Returns a USE_* code, or REFUSE with *reason set to a static string
/// (null when the choice is a backend).
pub fn choose(o: &Options, ansi: bool, regis: bool, reason: *mut *const u8) -> i16 {
    unsafe {
        *reason = null_ptr();
    }
    if o.backend == BACKEND_X11 {
        // X11 is deferred (handoff R6b): parsed for oracle-parity, but
        // this task does not build it, so refuse rather than dispatch.
        unsafe {
            *reason = &REASON_X11 as *const [u8; 31] as *const u8;
        }
        return REFUSE;
    }
    if o.backend == BACKEND_REGIS {
        if !regis {
            unsafe {
                *reason = &REASON_REGIS as *const [u8; 79] as *const u8;
            }
            return REFUSE;
        }
        return USE_REGIS;
    }
    // default: /VT (and the no-switch default)
    if !ansi {
        unsafe {
            *reason = &REASON_ANSI as *const [u8; 55] as *const u8;
        }
        return REFUSE;
    }
    USE_VT
}