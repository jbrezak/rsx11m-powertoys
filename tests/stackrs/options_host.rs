// options_host.rs - the Rust side of the options differential
// (Phase 4).  It compiles the native options port
// (src/stackrs/src/options.rs, the mirror of src/stackpp/options.cpp)
// natively on the host by pulling it in with #[path] (plus ptr.rs, its
// only dependency), replays tests/stackrs/options_vectors.txt exactly
// as options_oracle.cpp replays it through the C++ oracle, and prints
// the same trace.  run.sh diffs the two: the port must be
// behaviourally identical to the C++ original on every vector, with
// the one documented deviation (R6b, /X11 parsed for parity but
// refused by choose in this task) - which the port itself implements,
// so no encoding lives here (see options_oracle.cpp).
//
// The port is host-compilable by construction (the subset discipline
// binds options.rs, not this harness): the pointer-walk idioms and the
// i16 codes compile natively unchanged.  This file is host-only (plain
// rustc), so Vec/String are fine.
//
// Build: rustc -Coverflow-checks=off - run.sh carries the command.

#[path = "../../src/stackrs/src/options.rs"]
mod options;
#[path = "../../src/stackrs/src/ptr.rs"]
mod ptr;

use options::{choose, parse_options, Options};
use std::fs;

/// Decode the vector's line field: \t (backslash t) is a literal TAB;
/// a backslash before anything else (or at the end) stays a backslash
/// (options_oracle.cpp's decode_line, character for character).
fn decode_line(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out: Vec<u8> = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\\' && i + 1 < bytes.len() && bytes[i + 1] == b't' {
            out.push(b'\t');
            i += 2;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).expect("decoded line is not UTF-8")
}

/// The NUL-walk print idiom the port uses for its statics: a string
/// to its terminator, or "-" when the pointer is null.  Host code, so
/// the slice/Vec world is fine here (the subset binds the port, not
/// the harness).
fn put_str(p: *const u8) {
    if (p as usize) == 0 {
        print!("-");
        return;
    }
    let mut n = 0usize;
    unsafe {
        while *((p as usize + n) as *const u8) != 0 {
            n += 1;
        }
    }
    let slice = unsafe { std::slice::from_raw_parts(p, n) };
    print!("{}", String::from_utf8_lossy(slice));
}

/// A byte field that is never null: the port's bad buffer.  Empty
/// prints as "-" (options_oracle.cpp's rule).
fn put_bad(b: &[u8; 12]) {
    let mut n = 0;
    while n < 12 && b[n] != 0 {
        n += 1;
    }
    if n == 0 {
        print!("-");
    } else {
        print!("{}", String::from_utf8_lossy(&b[..n]));
    }
}

fn fail(msg: &str) -> ! {
    eprintln!("options_host: {}", msg);
    std::process::exit(1);
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("usage: options_host VECTORFILE");
        std::process::exit(2);
    }
    let text = match fs::read_to_string(&args[1]) {
        Ok(t) => t,
        Err(_) => fail("cannot open the vector file"),
    };
    for line in text.lines() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let fields: Vec<&str> = line.split('\t').collect();
        if fields.len() < 3 {
            fail("bad vector");
        }
        let line_f = fields[0];
        let ansi: i32 = fields[1].parse().unwrap_or_else(|_| fail("bad ansi field"));
        let regis: i32 = fields[2].parse().unwrap_or_else(|_| fail("bad regis field"));

        // the command line: the NULL token is the null pointer, the
        // empty field is the empty string, anything else is decoded
        // and NUL-terminated for the port
        let decoded = if line_f == "NULL" {
            String::new()
        } else {
            decode_line(line_f)
        };
        let is_null = line_f == "NULL";
        let mut buf: Vec<u8> = decoded.as_bytes().to_vec();
        buf.push(0);

        let mut o = Options::defaults();
        let linep = if is_null {
            0 as *const u8
        } else {
            buf.as_ptr()
        };
        parse_options(linep, &mut o);

        let mut reason: *const u8 = 0 as *const u8;
        let choice = choose(&o, ansi != 0, regis != 0, &mut reason);

        // the echo: the token the oracle prints for the null and empty
        // lines, else the decoded line verbatim (spaces and tabs included)
        if is_null {
            print!("V (null) {} {}\n", ansi, regis);
        } else if decoded.is_empty() {
            print!("V (empty) {} {}\n", ansi, regis);
        } else {
            print!("V {} {} {}\n", decoded, ansi, regis);
        }
        print!("P {} ", o.backend);
        put_str(o.error);
        print!(" ");
        put_bad(&o.bad);
        print!("\nC {} ", choice);
        put_str(reason);
        print!("\n");
    }
}
