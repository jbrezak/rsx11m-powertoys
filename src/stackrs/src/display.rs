// display.rs - the Rust traits mapped from src/stackpp/display.hpp
// (handoff section 6: "Map C++ interfaces Sink, Display, Input,
// Canvas to Rust traits"; the RSXTL-transformation target shape, RAII
// guide 10.1).  Pure Rust - no ABI surface.  M1 dispatch is generic
// (one backend, monomorphized); `&dyn` verification (two 16-bit
// pointers) waits for the second backend (R6).  Canvas (the X11
// pixel interface) lands with the X11 port, not in M1.
//
// Slot and Status are i16 constants rather than enums: the subset's
// proven codegen surface is Option and plain integers, and the C++
// originals are trivially mappable (display.hpp: Display::Slot
// {Score, Level, Rows}, Display::Status {Running, Paused, Over}).

pub const SLOT_SCORE: i16 = 0;
pub const SLOT_LEVEL: i16 = 1;
pub const SLOT_ROWS: i16 = 2;

pub const ST_RUNNING: i16 = 0;
pub const ST_PAUSED: i16 = 1;
pub const ST_OVER: i16 = 2;

/// Where bytes go: the terminal, or a buffer in the host tests (the
/// recording Sink of guide 10.1).  false = the write was refused.
pub trait Sink {
    fn write(&mut self, bytes: *const u8, count: i16) -> bool;
}

/// What the game draws.  begin(true) starts a frame the screen does
/// not know yet; end() sends it; failed() reports a refused write.
pub trait Display {
    fn begin(&mut self, reset: bool);
    fn end(&mut self);
    fn frame(&mut self);
    fn cell(&mut self, x: i16, y: i16, color: i16);
    fn clear_next(&mut self);
    fn next_cell(&mut self, x: i16, y: i16, color: i16);
    fn value(&mut self, slot: i16, n: u32);
    fn status(&mut self, s: i16);
    fn failed(&self) -> bool;
}
