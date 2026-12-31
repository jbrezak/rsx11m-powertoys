// regis_host.rs - the Rust side of the ReGIS writer differential (R6a,
// the stackrs host-differential extension).  It compiles the native
// ReGIS port (src/stackrs/src/regis.rs) natively on the host by
// pulling it in with #[path], replays a fixed draw script through it,
// and prints every byte the sink receives (hex, one write per line)
// plus the rgbeg/rgend return codes and the largest single write.
// regis_oracle.c replays the same script through src/tetris/regis.c
// and prints the same trace; run.sh diffs the two.  Pass = the native
// writer is byte-identical to the C oracle on every operation.
//
// The script mirrors tests/tetris/portable.c's test_regis: the fixture
// sequence (rgbeg/reset, two fills, a text run with a quote and a
// control byte, rgend) and the buffer-flush / failed-latch behaviour
// (a refused write latches the writer; a reset clears it).
//
// The sink's fail flag and largest-write counter live in statics: the
// writer owns its sink privately (the C splits sink + context into the
// struct; the Rust port folds them), so the test drives the sink
// through these globals rather than through the writer's API.  This
// file is host-only (plain rustc), so statics and Vec are fine - the
// subset discipline binds regis.rs, not this harness.
//
// Build: rustc -Coverflow-checks=off (the writer's u32 coordinate
// arithmetic wraps like C's unsigned) - run.sh carries the command.

#[path = "../../src/stackrs/src/ptr.rs"]
mod ptr;
#[path = "../../src/stackrs/src/regis.rs"]
mod regis;

use regis::{Regis, RegisSink};

// The sink's observable state, driven by the test (see the header).
static mut SINK_FAIL: bool = false;
static mut SINK_LARGEST: usize = 0;

struct Capture;

impl RegisSink for Capture {
    fn write(&mut self, bytes: *const u8, count: i16) -> bool {
        if unsafe { SINK_FAIL } {
            return false;
        }
        let n = count as usize;
        unsafe {
            if n > SINK_LARGEST {
                SINK_LARGEST = n;
            }
        }
        // W <n>: <hex bytes>
        print!("W {}:", n);
        let mut i: usize = 0;
        while i < n {
            let c = unsafe { *((bytes as usize + i) as *const u8) };
            print!(" {:02x}", c);
            i += 1;
        }
        println!();
        true
    }
}

fn main() {
    // --- script 1: the fixture (portable.c test_regis case 1) ---
    // rgbeg(1), rgfill(1,2,3,4,3), rgfill(2,3,3,4,3),
    // rgtxt(4,6,"it's\033"), rgend
    let mut r: Regis<Capture> = Regis::new(Capture);
    let b0 = r.begin(true);
    println!("beg {}", b0);
    r.fill(1, 2, 3, 4, 3);
    r.fill(2, 3, 3, 4, 3);
    let txt = *b"it's\x1b";
    r.txt(4, 6, txt.as_ptr(), 5);
    let e0 = r.end();
    println!("end {}", e0);
    println!("largest {}", unsafe { SINK_LARGEST });

    // --- script 2: the buffer flush + failed latch (case 2) ---
    // A 599-byte text run overflows the 512-byte buffer; with the
    // sink refusing, the first flush fails and latches the writer.
    unsafe {
        SINK_FAIL = true;
        SINK_LARGEST = 0;
    }
    let mut r2: Regis<Capture> = Regis::new(Capture);
    let b1 = r2.begin(false);
    println!("beg2 {}", b1);
    let long = [b'x'; 599];
    r2.txt(0, 0, long.as_ptr(), 599);
    let e1 = r2.end();
    println!("end2 {}", e1);
    let b2 = r2.begin(false);
    println!("beg3 {}", b2);
    // clear the refusal, reset, and run again: the writer recovers.
    unsafe {
        SINK_FAIL = false;
    }
    let b3 = r2.begin(true);
    println!("beg4 {}", b3);
    r2.txt(0, 0, long.as_ptr(), 599);
    let e2 = r2.end();
    println!("end3 {}", e2);
    println!("largest2 {}", unsafe { SINK_LARGEST });
}