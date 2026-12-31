// ptr.rs - the logic tier's pointer helper (the R3/R4 qualified
// pattern, moved out of sys.rs for M3: the game/keys/scene tier must
// compile on the host for the differential tests, so it may not
// depend on the RSX system module for anything).

/// Pointer + n elements via usize arithmetic (no inherent pointer
/// methods on this subset, E0390; no Index-trait element access -
/// arrays are reached by pointer).
pub unsafe fn poff<T>(p: *mut T, n: usize) -> *mut T {
    (p as usize + n * (const { core::mem::size_of::<T>() })) as *mut T
}
