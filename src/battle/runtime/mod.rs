mod abilities;
mod actions;
mod order;
mod setup;
mod skill_actions;
mod special_skills;
mod tactical;
mod turn;

use super::{Combatant, DEFENDING_SIDE, Event, Mode, damage, healing, status_abnormality};
use crate::{
    Error,
    master_data::MasterData,
    model::{AbilityEffectID, AbilityMasterData, StatusAbnormalityID},
    pseudorandom::Random,
};
use std::collections::VecDeque;

/// A step-based simulation. Victory and turn-limit policies belong to the caller.
#[derive(Clone, Debug)]
pub struct Battle<'a> {
    master: &'a MasterData,
    mode: Mode,
    combatants: Vec<Combatant>,
    random: Random,
    turn: u32,
    attack_queue: VecDeque<usize>,
    wait_queue: VecDeque<usize>,
    wait: Vec<u32>,
    effects: Vec<crate::tactics::packed::BattleEffect>,
    events: Vec<Event>,
    counter_used: bool,
    skill_reaction_used_effects: Vec<std::collections::BTreeSet<AbilityEffectID>>,
    death_processed: Vec<bool>,
    special_skills: Vec<special_skills::SpecialSkills>,
    inflicted_hp_loss: [Option<u64>; 2],
    poison_source_side: Vec<Option<u8>>,
}

impl Battle<'_> {
    pub fn inflicted_hp_loss(&self, side: u8) -> Result<u64, Error> {
        self.inflicted_hp_loss
            .get(usize::from(side))
            .ok_or(Error::InvalidValue("battle side"))?
            .ok_or(Error::ArithmeticOverflow)
    }
    fn record_hp_loss(&mut self, side: u8, before: f32, after: f32) {
        // Per-hit score contribution = trunc(max(0, HP_before - HP_after)).
        let loss = (before - after).max(0.0).trunc();
        let total = &mut self.inflicted_hp_loss[usize::from(side)];
        *total = total.and_then(|total| {
            if loss.is_finite() && loss < u64::MAX as f32 {
                total.checked_add(loss as u64)
            } else {
                None
            }
        });
    }
    pub fn combatants(&self) -> &[Combatant] {
        &self.combatants
    }
    pub fn turn_count(&self) -> u32 {
        self.turn
    }
    pub fn random_state(&self) -> u64 {
        self.random.state()
    }
    pub fn tactics_effects(&self) -> &[crate::tactics::packed::BattleEffect] {
        &self.effects
    }
    pub fn pending_events(&self) -> &[Event] {
        &self.events
    }
    pub fn annihilated(&self, side: u8) -> bool {
        !self
            .combatants
            .iter()
            .any(|c| c.side == side && c.character.hp.current_hp > 0.0)
    }

    fn alive(&self, i: usize) -> bool {
        self.combatants[i].character.hp.current_hp > 0.0
    }
    fn actable(&self, i: usize) -> bool {
        self.alive(i)
            && !status_abnormality::contains(
                &self.combatants[i].character,
                StatusAbnormalityID::Coma,
            )
    }
    fn ability(&self, i: usize, slot: usize) -> &AbilityMasterData {
        self.master
            .ability(self.combatants[i].character.ability_states[slot].ability_id)
            .expect("validated ability")
    }
}
