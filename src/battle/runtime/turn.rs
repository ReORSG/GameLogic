use super::Battle;
use crate::battle::{ATTACKING_SIDE, DEFENDING_SIDE, Event, Turn, status_abnormality};
use crate::{
    Error,
    model::{AbilityConditionID, AbilityTurnTiming},
};

impl Battle<'_> {
    pub fn step(&mut self) -> Result<Option<Turn>, Error> {
        // Missing damage inputs must not commit a partial turn, including PRNG consumption.
        let mut next = self.clone();
        let result = next.step_inner()?;
        *self = next;
        Ok(result)
    }

    fn step_inner(&mut self) -> Result<Option<Turn>, Error> {
        if self.annihilated(ATTACKING_SIDE) || self.annihilated(DEFENDING_SIDE) {
            return Ok(None);
        }
        let next_turn = self.turn.checked_add(1).ok_or(Error::ArithmeticOverflow)?;
        // Defer next-turn scheduling until the caller has evaluated victory and turn limits.
        if self.turn > 0 && (0..self.combatants.len()).any(|i| self.actable(i)) {
            self.update_wait();
            self.refill();
        }
        self.counter_used = false;
        for used in &mut self.skill_reaction_used_effects {
            used.clear();
        }
        for c in &mut self.combatants {
            for state in &mut c.character.ability_states {
                state.activated_this_turn = false;
            }
        }
        self.filter_queues();
        let actor = if (0..self.combatants.len()).any(|i| self.actable(i)) {
            while self.attack_queue.is_empty() {
                self.update_wait();
                self.refill();
            }
            self.attack_queue.pop_front()
        } else {
            None
        };
        if let Some(actor) = actor {
            self.events.push(Event::Action { actor });
            self.evaluate_timing(
                AbilityConditionID::EveryNTurns,
                Some(AbilityTurnTiming::TurnStart),
            );
            self.evaluate_timing(
                AbilityConditionID::EveryNTurns,
                Some(AbilityTurnTiming::BeforeAction),
            );
            self.action(actor)?;
            self.evaluate_timing(
                AbilityConditionID::EveryNTurns,
                Some(AbilityTurnTiming::AfterAction),
            );
        } else {
            self.events.push(Event::ForcedTurn);
        }
        self.end_statuses()?;
        self.evaluate_timing(
            AbilityConditionID::EveryNTurns,
            Some(AbilityTurnTiming::TurnEnd),
        );
        if let Some(actor) = actor {
            self.after_action_wait(actor);
        }
        self.turn = next_turn;
        let result = Turn {
            number: next_turn,
            actor,
            events: std::mem::take(&mut self.events),
        };
        Ok(Some(result))
    }

    fn end_statuses(&mut self) -> Result<(), Error> {
        let mut order: Vec<_> = (0..self.combatants.len()).collect();
        order.sort_by_key(|&i| {
            let c = &self.combatants[i];
            (c.position, c.character.owner_player_id, c.side)
        });
        for i in order {
            if !self.alive(i) {
                continue;
            }
            let hp_before = self.combatants[i].character.hp.current_hp;
            if status_abnormality::end_turn(&mut self.combatants[i].character, &mut self.random)? {
                self.wait[i] += self.speed(i);
            }
            if let Some(side) = self.poison_source_side[i]
                && side != self.combatants[i].side
            {
                self.record_hp_loss(side, hp_before, self.combatants[i].character.hp.current_hp);
            }
            // Poison deaths do not activate incapacitation abilities.
            if !self.alive(i) {
                self.death_processed[i] = true;
                self.clear_special_skills(i);
            } else {
                self.tick_special_skills(i);
            }
        }
        Ok(())
    }
}
