//! Calendar arithmetic. One tick is 0.1 s of play; ten ticks are one game minute.
pub const TICKS_PER_MIN: u32 = 10;
pub const TICKS_PER_HOUR: u32 = 600;
pub const TICKS_PER_DAY: u32 = 14_400;
pub const DAY_NAMES: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
pub const SEASONS: [&str; 4] = ["Spring", "Summer", "Autumn", "Winter"];

pub fn day(tick: u32) -> u32 {
    tick / TICKS_PER_DAY
}
pub fn weekday(tick: u32) -> usize {
    (day(tick) % 7) as usize
}
/// Minutes since midnight.
pub fn minute(tick: u32) -> u32 {
    (tick % TICKS_PER_DAY) / TICKS_PER_MIN
}
/// Hour of day with fraction, 0..24.
pub fn hour(tick: u32) -> f32 {
    (tick % TICKS_PER_DAY) as f32 / TICKS_PER_HOUR as f32
}
pub fn season(tick: u32) -> usize {
    ((day(tick) / 7) % 4) as usize
}
pub fn hhmm(tick: u32) -> String {
    let m = minute(tick);
    format!("{:02}:{:02}", m / 60, m % 60)
}
/// Is `h` inside the span from..to, which may wrap past midnight?
pub fn in_span(h: f32, from: f32, to: f32) -> bool {
    if from <= to {
        h >= from && h < to
    } else {
        h >= from || h < to
    }
}
