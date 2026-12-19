//! Quest rules independent of browser storage, rendering and wall clocks.
pub mod drops;

pub const ALLY_PLAYER_ID: u32 = 0;
pub const ENEMY_PLAYER_ID: u32 = u32::MAX;
pub const INITIAL_SEED: u64 = 20_150_422;
pub const PANEL_COUNT: usize = 5;
pub const MAX_DROP_AMOUNT: u64 = 9_007_199_254_740_991;
pub use actions::combo::{COMBO_LIMIT, Combo};
pub use timeline::panel::Panel;

pub fn initial_seed(epoch_microseconds: u64) -> u64 {
    // Quest seed = 20150422 XOR UNIX epoch microseconds; no clock is read here.
    INITIAL_SEED ^ epoch_microseconds
}

fn nonnegative(value: f32, name: &'static str) -> Result<(), crate::Error> {
    if value.is_finite() && value >= 0.0 {
        Ok(())
    } else {
        Err(crate::Error::InvalidValue(name))
    }
}

fn rate(value: f32) -> Result<(), crate::Error> {
    if value.is_finite() && (0.0..=1.0).contains(&value) {
        Ok(())
    } else {
        Err(crate::Error::InvalidValue("probability"))
    }
}

mod actions;
pub use actions::{healing, next_attack, normal_attack, skill_targets, status, targets};

mod timeline;
pub use timeline::{gauge, order, queue, turn};

mod wave;
pub use wave::{placement, wave_end, wave_entry};
