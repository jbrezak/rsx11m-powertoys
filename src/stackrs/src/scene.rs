// scene.rs - the dirty-diff scene, ported from src/stackpp/scene.cpp
// (the RSXTL-transformation target shape: everything that touches the
// system is behind the Display/Input traits, so the same loop runs on
// the host against a recording Sink in the differential tests).  The
// diff discipline is the C++ original's: redraw only the cells whose
// value changed, the incoming piece when it changed, and the labels
// whose values changed; a full redraw only when the screen is not
// known (first frame, or after a refused write invalidated the cache).

use crate::display::{Display, ST_OVER, ST_PAUSED, ST_RUNNING, SLOT_LEVEL, SLOT_ROWS, SLOT_SCORE};
use crate::game::{self, Game, FIELD_H, FIELD_W};
use crate::ptr::poff;

// scene.cpp's colors[]: board value (piece + 1, 0 = empty) -> colour.
static COLORS: [i16; 8] = [0, 1, 2, 3, 4, 5, 6, 8];

pub struct Scene {
    field: [[u8; 10]; 20], // gmview's output: the board as it is now
    cache: [[u8; 10]; 20], // what the screen already shows
    score: u32,
    lines: u32,
    next: i16,
    status: i16,
    valid: bool,
}

impl Scene {
    pub fn new() -> Scene {
        Scene {
            field: [[0; 10]; 20],
            cache: [[0; 10]; 20],
            score: 0,
            lines: 0,
            next: -1,
            status: ST_RUNNING,
            valid: false,
        }
    }

    pub fn invalidate(&mut self) {
        self.valid = false;
    }

    pub fn draw(&mut self, g: *const Game, d: &mut dyn Display) -> bool {
        let fp: *mut u8 = &mut self.field as *mut [[u8; 10]; 20] as *mut u8;
        unsafe {
            game::gmview(g, fp);
        }
        let over = unsafe { (*g).over };
        let paused = unsafe { (*g).paused };
        let mut status = ST_RUNNING;
        if over != 0 {
            status = ST_OVER;
        } else if paused != 0 {
            status = ST_PAUSED;
        }
        let score = unsafe { (*g).score };
        let lines = unsafe { (*g).lines };
        let next = unsafe { (*g).next };

        // unchanged since the last frame?  (scene.cpp's `same`)
        let mut same = self.valid
            && lines == self.lines
            && score == self.score
            && next == self.next
            && status == self.status;
        let cb: *mut u8 = &mut self.cache as *mut [[u8; 10]; 20] as *mut u8;
        if same {
            let mut y: i16 = 0;
            while same && y < FIELD_H {
                let mut x: i16 = 0;
                while same && x < FIELD_W {
                    let idx = (y * FIELD_W + x) as usize;
                    unsafe {
                        if *poff(fp, idx) != *poff(cb, idx) {
                            same = false;
                        }
                    }
                    x += 1;
                }
                y += 1;
            }
        }
        if same {
            return true;
        }

        let valid = self.valid;
        d.begin(!valid);
        if !valid {
            d.frame();
        }
        let mut y: i16 = 0;
        while y < FIELD_H {
            let mut x: i16 = 0;
            while x < FIELD_W {
                let idx = (y * FIELD_W + x) as usize;
                let c = unsafe { *poff(fp, idx) };
                let cache_c = unsafe { *poff(cb, idx) };
                let mut changed = c != 0;
                if valid {
                    changed = c != cache_c;
                }
                if changed {
                    let color = color_of(c);
                    d.cell(x, y, color);
                }
                x += 1;
            }
            y += 1;
        }
        if !valid || next != self.next {
            d.clear_next();
            let mut ny: i16 = 0;
            while ny < 4 {
                let mut nx: i16 = 0;
                while nx < 4 {
                    if unsafe { game::gmshap(next, 0, nx, ny) } != 0 {
                        let color = color_of((next + 1) as u8);
                        d.next_cell(nx, ny, color);
                    }
                    nx += 1;
                }
                ny += 1;
            }
        }
        if !valid || score != self.score {
            d.value(SLOT_SCORE, score);
        }
        if !valid || lines != self.lines {
            d.value(SLOT_LEVEL, unsafe { game::gmlvl(g) });
            d.value(SLOT_ROWS, lines);
        }
        if !valid || status != self.status {
            d.status(status);
        }
        d.end();
        if d.failed() {
            self.valid = false;
            return false;
        }

        // the screen now shows this frame: refresh the cache
        let mut i: usize = 0;
        while i < 200 {
            unsafe {
                *poff(cb, i) = *poff(fp, i);
            }
            i += 1;
        }
        self.score = score;
        self.lines = lines;
        self.next = next;
        self.status = status;
        self.valid = true;
        true
    }
}

fn color_of(c: u8) -> i16 {
    unsafe {
        let cp: *mut i16 = &COLORS as *const [i16; 8] as *const i16 as *mut i16;
        *poff(cp, c as usize)
    }
}
