// keys.rs - the key decoder, native (R5 second half): a port of the
// shared C module powertoys src/tetris/keys.c (kybyte), line for
// line.  The C file stays the oracle - the host differential replays
// fragmented arrow-key packets (ESC [ A..D, parameter bytes,
// interrupted escapes) through both - and the M1 FFI binding is gone
// now that the decoder is Rust.
//
// The state is the C `int *` out-parameter (i16 on this target); the
// returned action is an i16 code (game::ACT_*).  Subset discipline:
// no match on scalars (the C switches are if/else chains), no
// inherent methods, while-free by nature (one byte per call, straight
// line).

use crate::game::{
    ACT_DROP, ACT_LEFT, ACT_NONE, ACT_PAUSE, ACT_QUIT, ACT_REFRESH, ACT_RESTART, ACT_RIGHT,
    ACT_SOFT, ACT_TURN,
};

/// enum action kybyte(int *state, unsigned char byte) - keys.c.
/// Feed one byte; get the action it yields (or ACT_NONE while an
/// escape sequence is still being assembled).
pub unsafe fn decode(state: *mut i16, byte: u8) -> i16 {
    if byte == 3 {
        // ctrl-C: drop any half-assembled escape, quit
        *state = 0;
        return ACT_QUIT;
    }
    if byte == 27 {
        // ESC: start an escape sequence
        *state = 1;
        return ACT_NONE;
    }
    if *state == 1 && (byte == b'[' as u8 || byte == b'O' as u8) {
        // ESC [ or ESC O: an ANSI sequence is starting
        *state = 2;
        return ACT_NONE;
    }
    if *state == 2 {
        // between ESC [ and the final byte: parameter/intermediate
        // bytes (0x20..0x3f) extend the sequence, anything else
        // completes it (the C's switch on the final byte)
        if byte >= 0x20 && byte <= 0x3f {
            *state = 3;
            return ACT_NONE;
        }
        *state = 0;
        if byte == b'A' as u8 {
            return ACT_TURN;
        }
        if byte == b'B' as u8 {
            return ACT_SOFT;
        }
        if byte == b'C' as u8 {
            return ACT_RIGHT;
        }
        if byte == b'D' as u8 {
            return ACT_LEFT;
        }
        return ACT_NONE;
    }
    if *state == 3 {
        // after a parameter byte: only more parameter bytes may
        // follow; anything else ends the sequence (no action - the
        // C returns ACT_NONE here whatever the byte)
        if byte < 0x20 || byte > 0x3f {
            *state = 0;
        }
        return ACT_NONE;
    }
    // plain byte (state 0): the single-key map
    *state = 0;
    if byte == b'a' as u8 || byte == b'A' as u8 {
        return ACT_LEFT;
    }
    if byte == b'd' as u8 || byte == b'D' as u8 {
        return ACT_RIGHT;
    }
    if byte == b'w' as u8 || byte == b'W' as u8 {
        return ACT_TURN;
    }
    if byte == b's' as u8 || byte == b'S' as u8 {
        return ACT_SOFT;
    }
    if byte == b'p' as u8 || byte == b'P' as u8 {
        return ACT_PAUSE;
    }
    if byte == b'r' as u8 || byte == b'R' as u8 {
        return ACT_RESTART;
    }
    if byte == b'q' as u8 || byte == b'Q' as u8 {
        return ACT_QUIT;
    }
    if byte == b' ' as u8 {
        return ACT_DROP;
    }
    if byte == 12 {
        // ctrl-L: full redraw
        return ACT_REFRESH;
    }
    ACT_NONE
}
