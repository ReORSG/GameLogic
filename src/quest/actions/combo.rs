pub const COMBO_LIMIT: u8 = 20;
const COMBO_MULTIPLIERS: [f32; COMBO_LIMIT as usize] = [
    1.0, 1.1, 1.2, 1.3, 1.4, 1.5, 1.6, 1.7, 1.8, 1.9, 2.1, 2.2, 2.3, 2.4, 2.5, 2.6, 2.7, 2.8, 2.9,
    3.0,
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Combo(u8);

impl Combo {
    pub fn value(self) -> u8 {
        self.0
    }
    pub fn multiplier(self) -> f32 {
        // After HIT increment: C=1+0.1*(n-1) for n<=10, otherwise 1+0.1*n.
        // The literal f32 table avoids arithmetic rounding before MinimumAdjust.
        COMBO_MULTIPLIERS[usize::from(self.0.saturating_sub(1))]
    }
    pub fn normal_ally_hit(&mut self) -> f32 {
        // Confirmed ally normal HIT: combo' = min(20, combo + 1), before damage.
        self.0 = self.0.saturating_add(1).min(COMBO_LIMIT);
        self.multiplier()
    }
    pub fn enemy_action_started(&mut self) {
        self.0 = 0;
    }
    pub fn next_wave(&mut self) {
        self.0 = 0;
    }
}
