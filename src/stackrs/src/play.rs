// play.rs - the Stacklight loop, ported from src/stackpp/play.cpp
// (shared by the terminal and X11 tasks there; here the VT100 task):
// wait for a key, a tick or both; update the game (the native rules,
// ported from the shared C modules); redraw the difference.  The C++ `events &= ~Input::Tick`
// suppression becomes an explicit flag (the subset's proven shape).
// Dynamic over the Input/Display traits (R6): the backend is chosen at
// runtime (main.rs's options -> probe -> choose), so the loop takes
// `&mut dyn Input` / `&mut dyn Display` - the R7a-qualified trait-object
// shape (two 16-bit words, vtable dispatch; rust/README.md "R7a").  The
// C++ original holds a `Display*`/`Input&` the same way (termsession.cpp).

use crate::display::Display;
use crate::game::{self, Game};
use crate::input::{Input, EVT_KEY, EVT_TICK};
use crate::keys;
use crate::scene::Scene;

// play.cpp's `struct game theGame;` global: the loop's single game
// instance, in D space (the task stack stays small).
static mut THE_GAME: Game = Game {
    field: [[0; 10]; 20],
    bag: [0; 7],
    remaining: 0,
    random: 0,
    score: 0,
    lines: 0,
    piece: 0,
    next: 0,
    rotation: 0,
    x: 0,
    y: 0,
    paused: 0,
    over: 0,
};

pub fn play_game(input: &mut dyn Input, display: &mut dyn Display, seed: u32) -> i16 {
    unsafe {
        game::gmstrt(&mut THE_GAME as *mut Game, seed);
    }
    let gp: *mut Game = unsafe { &mut THE_GAME as *mut Game };
    play(input, display, gp)
}

fn play(input: &mut dyn Input, display: &mut dyn Display, gp: *mut Game) -> i16 {
    let mut scene = Scene::new();
    let mut keys_state: i16 = 0;
    let mut byte: u8 = 0;

    if !scene.draw(gp, display) {
        return -1;
    }
    if !input.post() {
        return -1;
    }
    if !input.arm(unsafe { game::gmper(gp) }) {
        return -1;
    }
    loop {
        let events = input.wait();
        if events < 0 {
            return -1;
        }
        let mut redraw = false;
        let key_bit = events & EVT_KEY != 0;
        let tick_bit = events & EVT_TICK != 0;
        let mut suppress_tick = false;
        if key_bit {
            if !input.key(&mut byte) {
                return -1;
            }
            let action = unsafe { keys::decode(&mut keys_state, byte) };
            redraw = action != game::ACT_NONE;
            if action == game::ACT_QUIT {
                return 0;
            }
            if action == game::ACT_PAUSE || action == game::ACT_RESTART {
                if !input.stop() {
                    return -1;
                }
                suppress_tick = true; // the C `events &= ~Input::Tick`
                unsafe {
                    game::gmact(gp, action);
                }
                let over = unsafe { (*gp).over };
                let paused = unsafe { (*gp).paused };
                if over == 0 && paused == 0 {
                    if !input.arm(unsafe { game::gmper(gp) }) {
                        return -1;
                    }
                }
            } else if action == game::ACT_REFRESH {
                scene.invalidate();
            } else {
                unsafe {
                    game::gmact(gp, action);
                }
            }
            let over = unsafe { (*gp).over };
            if over != 0 {
                if !input.stop() {
                    return -1;
                }
                suppress_tick = true;
            }
            if !input.post() {
                return -1;
            }
        }
        if tick_bit && !suppress_tick {
            redraw = true;
            if !input.stop() {
                return -1;
            }
            unsafe {
                game::gmact(gp, game::ACT_TICK);
            }
            let over = unsafe { (*gp).over };
            let paused = unsafe { (*gp).paused };
            if over == 0 && paused == 0 {
                if !input.arm(unsafe { game::gmper(gp) }) {
                    return -1;
                }
            }
        }
        if redraw && !scene.draw(gp, display) {
            return -1;
        }
    }
}