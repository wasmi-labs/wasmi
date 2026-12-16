/// Indicates that the condition is likely `true`.
#[inline]
pub fn likely(condition: bool) -> bool {
    if !condition {
        core::hint::cold_path()
    }
    condition
}

/// Indicates that the condition is unlikely `true`.
#[inline]
pub fn unlikely(condition: bool) -> bool {
    if condition {
        core::hint::cold_path()
    }
    condition
}
