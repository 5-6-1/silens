//! The caret's beat, shared by every configuration that draws one.

/// Half a second lit, half a second dark — the beat Windows itself uses.
pub(crate) const BEAT: f64 = 0.53;

/// Whether the caret is lit `since` seconds after it was last woken, and how long until the next
/// change. A caret dark at the moment a key is pressed makes the reader think the key was lost.
pub(crate) fn blink(since: f64) -> (bool, f64) {
    let phase = since.rem_euclid(BEAT * 2.0);
    if phase < BEAT { (true, BEAT - phase) } else { (false, BEAT * 2.0 - phase) }
}
