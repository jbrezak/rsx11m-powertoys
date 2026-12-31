// input.rs - the Input trait mapped from src/stackpp/input.hpp, with
// the lease-form surface semantics of RAII guide 10.3: post asks for
// the next key, arm sets the game clock, stop cancels it, wait blocks
// for "a key, a tick, or both" (one WFLORS on the two flags in one
// 16-flag group serves either), key collects the byte that finished
// the request.  The C++ original's `key(unsigned char &byte)`
// out-parameter becomes a pointer (the subset's qualified style).

use rsx11m_tty as tty;

pub const EVT_KEY: i16 = 1;
pub const EVT_TICK: i16 = 2;

pub trait Input {
    fn post(&mut self) -> bool;
    fn wait(&mut self) -> i16; // event bits, -1 on failure
    fn key(&mut self, byte: *mut u8) -> bool;
    fn arm(&mut self, ms: i16) -> bool;
    fn stop(&mut self) -> bool;
}

/// The M1 backend: forwards to the tty safe layer (the stackpp.cpp
/// TtyInput shape over rsx::Tty; here over the lifted R4 services).
/// The terminal state lives in the tty module's statics (rsxtty's
/// discipline), so the adapter is a unit struct.
pub struct TtyInput;

impl Input for TtyInput {
    fn post(&mut self) -> bool {
        tty::tty_post() == 0
    }
    fn wait(&mut self) -> i16 {
        tty::tty_wait()
    }
    fn key(&mut self, byte: *mut u8) -> bool {
        tty::tty_get(byte) == 0
    }
    fn arm(&mut self, ms: i16) -> bool {
        tty::tty_arm(ms) == 0
    }
    fn stop(&mut self) -> bool {
        tty::tty_stop() == 0
    }
}
