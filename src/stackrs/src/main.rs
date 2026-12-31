// stackrs - Stacklight in Rust for RSX-11M-Plus: the handoff R5, the
// native-rules half.  The game rules and key decoder (game.rs,
// keys.rs) are native Rust ports of the shared C modules powertoys
// src/tetris carries (game.c, keys.c - the C files stay as the oracle
// the host differential in tests/stackrs replays the two against);
// the terminal (rsx11m-tty's safe services over rsx11m-sys's raw
// adapters), the display backends (vt100.rs's ANSI writer, regisdisplay.rs's
// ReGIS writer over regis.rs), the dirty-diff scene (scene.rs) and the
// play loop (play.rs) are Rust, mapped from the stackpp architecture
// (RAII guide 10.1's program shape: main -> terminal -> display choice
// -> playGame loop; the RSXTL transformation's target shape, not the
// in-flux stackpp internals).
//
// The backend is chosen at runtime (R6): the MCR command line
// ("STACKRS /REGIS") is read through the service tier's GMCR$ wrapper,
// parsed by options.rs, paired with the terminal's probed
// characteristics (rsx11m-tty's SF_GMC probe), and options.rs's choose()
// names a backend or refuses with a reason - termsession.cpp's shape.
// The chosen display is then driven through a `&mut dyn Display` (the
// R7a-qualified trait object), so one play loop serves both backends.
//
// The build is the mkcross multi-crate path: the app's rust node
// declares the platform tiers it consumes (rsx11m-rt, rsx11m-tty),
// mkcross builds their transitive closure beside the core subset,
// threads each tier's --extern and one -Ldependency, and links each
// tier's object beside RSTCORE.OBJ - the cguprobe pattern,
// productized into the build model.
//
// Entry: START.OBJ does JSR PC,MAIN; rsxcc uppercases `main`.  The
// task returns through the executive's normal exit (EMT 377); the
// terminal is restored on every exit path (tty_close before the
// return, guide 10.4's discipline without the C++ SEH frame -
// panic=abort makes unwinding moot; the panic diagnosis is
// rsx11m-rt's, not the app's).

#![no_std]
#![no_main]

mod display;
mod game;
mod input;
mod keys;
mod options;
mod play;
mod ptr;
mod regis;
mod regisdisplay;
mod scene;
mod vt100;

use crate::display::Display;
use crate::input::Input;
use rsx11m_rt::putline;
use rsx11m_tty as tty;

static SETUP_FAILED: [u8; 32] = *b"STACKRS: Terminal setup failed\r\n";
static OP_FAILED: [u8; 45] = *b"STACKRS: Terminal or timer operation failed\r\n";
static CRLF: [u8; 2] = *b"\r\n";

/// Write a NUL-terminated string (options.rs's refusal reasons) to the
/// console followed by CRLF.  putline takes an explicit length, so the
/// string is walked to its terminator first (the subset has no strlen).
fn put_crlf(s: *const u8) {
    let mut n: i16 = 0;
    unsafe {
        while *((s as usize + n as usize) as *const u8) != 0 {
            n += 1;
        }
    }
    putline(s, n);
    putline(&CRLF as *const [u8; 2] as *const u8, 2);
}

// "NAME terminals are not supported (WHY)" (termsession.cpp's
// refusal): the freestanding subset has no fmt, so the parts are
// copied by pointer into a static that outlives the call (the
// oracle's shape; play.rs's THE_GAME is the tree's static-mut
// precedent).  The longest composition fits: a name (<= 7) + the
// fixed part (30) + a reason (<= 78) + ")" + NUL = 117 <= 120.
static mut REFUSAL_TEXT: [u8; 120] = [0; 120];
static SUP_PART: [u8; 31] = *b" terminals are not supported (\0";
static RPAREN: [u8; 2] = *b")\0";

/// Copy the NUL-terminated string at `s` into the buffer at `d`,
/// stopping at `end`; returns the write position (the put_crlf
/// usize-walk idiom).
fn append_nul(mut d: usize, end: usize, s: *const u8) -> usize {
    unsafe {
        let mut src = s as usize;
        while *((src as usize) as *const u8) != 0 && d < end {
            *((d as usize) as *mut u8) = *((src as usize) as *const u8);
            d += 1;
            src += 1;
        }
    }
    d
}

/// Compose name + " terminals are not supported (" + why + ")" into
/// REFUSAL_TEXT and return it, NUL-terminated for put_crlf.  The copy
/// is bounded as the oracle's is (never past the buffer's last
/// writable byte).
fn refusal(name: *const u8, why: *const u8) -> *const u8 {
    unsafe {
        let base = &raw const REFUSAL_TEXT as usize;
        let end = base + 119;
        let mut d = base;
        d = append_nul(d, end, name);
        d = append_nul(d, end, &SUP_PART as *const [u8; 31] as *const u8);
        d = append_nul(d, end, why);
        d = append_nul(d, end, &RPAREN as *const [u8; 2] as *const u8);
        if d < end {
            *((d as usize) as *mut u8) = 0;
        }
        &raw const REFUSAL_TEXT as *const u8
    }
}

#[no_mangle]
pub extern "C" fn main() -> i16 {
    // the command line (GMCR$): "STACKRS /REGIS" or empty when the task
    // was run without one (a RUN from DCL).  Read before the terminal is
    // opened - the directive needs no terminal.  The buffer lives for
    // the whole of main (args.cpp fills 82; GMCR$ writes 80).
    let mut cmdline: [u8; 82] = [0; 82];
    unsafe {
        let buf: *mut u8 = &mut cmdline as *mut [u8; 82] as *mut u8;
        let _ = tty::command_line(buf, 82);
    }
    let mut opts = options::Options::defaults();
    options::parse_options(&cmdline as *const [u8; 82] as *const u8, &mut opts as *mut options::Options);

    if tty::tty_open() != 0 {
        putline(&SETUP_FAILED as *const [u8; 32] as *const u8, 32);
        return 1;
    }

    // probe the terminal's characteristics (SF_GMC).  A terminal that
    // does not expose them (a plain telnet line) leaves the probe
    // failed; fall back to the VT100-class default rather than refusing
    // the common case - ReGIS still requires positive confirmation.
    let mut info = tty::TerminalInfo::unknown();
    if tty::probe(&mut info) != 0 {
        info.ansi = true;
    }

    let mut reason: *const u8 = 0 as *const u8;
    let choice = options::choose(&opts, info.ansi, info.regis, &mut reason);
    if choice == options::REFUSE {
        if (reason as usize) != 0 {
            put_crlf(refusal(info.name(), reason));
        }
        tty::tty_close();
        return 1;
    }

    let seed = tty::seed();
    let mut inp = input::TtyInput;
    let failed = if choice == options::USE_REGIS {
        let mut disp = regisdisplay::RegisDisplay::new();
        let d: &mut dyn Display = &mut disp;
        let i: &mut dyn Input = &mut inp;
        let r = play::play_game(i, d, seed);
        // the C++ RegisDisplay destructor restores the cursor on the
        // way out; panic=abort gives no drop, so do it here on the
        // normal-exit path.
        disp.restore();
        r
    } else {
        let mut disp = vt100::Vt100Display::new();
        let d: &mut dyn Display = &mut disp;
        let i: &mut dyn Input = &mut inp;
        play::play_game(i, d, seed)
    };

    // every exit path puts the terminal back (tty_close cancels a
    // pending read, stops the timer, detaches)
    tty::tty_close();
    if failed != 0 {
        putline(&OP_FAILED as *const [u8; 45] as *const u8, 45);
        return 1;
    }
    0
}
