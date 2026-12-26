use super::{Battle, special_skills};
use crate::battle::{ATTACKING_SIDE, Combatant, DEFENDING_SIDE, Mode, status_abnormality};
use crate::{
    Error,
    master_data::MasterData,
    model::{AbilityConditionID, StatusAbnormalityID, TacticsEffectID},
    pseudorandom::Random,
};
use std::collections::VecDeque;

const BATTLE_SIDES: [u8; 2] = [ATTACKING_SIDE, DEFENDING_SIDE];

impl<'a> Battle<'a> {
    pub fn new(
        master: &'a MasterData,
        mode: Mode,
        combatants: Vec<Combatant>,
        seed: u64,
        effects: Vec<crate::tactics::packed::BattleEffect>,
    ) -> Result<Self, Error> {
        validate_combatants(master, &combatants)?;
        for effect in &effects {
            if effect.side > DEFENDING_SIDE || !effect.effect_value.is_finite() {
                return Err(Error::InvalidValue("resolved tactics effect"));
            }
            let speed = if effect.effect_id == TacticsEffectID::SpeedCorrection {
                effect.effect_value
            } else {
                effect.battle_special.parameters.speed
            };
            if speed.fract() != 0.0 {
                return Err(Error::InvalidValue("tactics speed level"));
            }
        }
        let count = combatants.len();
        let special_skills = combatants
            .iter()
            .map(|actor| special_skills::SpecialSkills::new(actor.character.hp.max_hp))
            .collect();
        let mut battle = Self {
            master,
            mode,
            combatants,
            random: Random::new(seed),
            turn: 0,
            attack_queue: VecDeque::new(),
            wait_queue: VecDeque::new(),
            wait: vec![0; count],
            effects,
            events: Vec::new(),
            counter_used: false,
            skill_reaction_used_effects: vec![Default::default(); count],
            death_processed: vec![false; count],
            special_skills,
            inflicted_hp_loss: [Some(0); 2],
            poison_source_side: vec![None; count],
        };
        for c in &mut battle.combatants {
            c.character.skill_state.activation_count = 0;
            if let Some(state) = &mut c.character.uf_skill_state {
                state.activation_count = 0;
            }
            for state in &mut c.character.ability_states {
                state.activation_count = 0;
                state.activated_this_turn = false;
                state.ally_ko_stack_count = 0;
            }
            status_abnormality::update_buff_state(&mut c.character);
        }
        battle.evaluate_timing(AbilityConditionID::BattleStart, None);
        battle.initial_order();
        Ok(battle)
    }
}

fn validate_combatants(master: &MasterData, combatants: &[Combatant]) -> Result<(), Error> {
    for side in BATTLE_SIDES {
        let members = || combatants.iter().filter(|c| c.side == side);
        let count = members().count();
        if !(1..=crate::formation::MAX_PARTY_SIZE).contains(&count) {
            return Err(Error::InvalidFormation);
        }
        crate::data::character_id::validate_distinct_characters(members().map(|c| c.character.id))?;
    }
    for (i, c) in combatants.iter().enumerate() {
        if c.side > DEFENDING_SIDE
            || combatants[..i]
                .iter()
                .any(|p| p.side == c.side && p.position == c.position)
        {
            return Err(Error::InvalidFormation);
        }
        let ch = &c.character;
        let base = master.character(ch.id)?;
        if ch.owner_player_id == u64::MAX
            || ch.bp > crate::master_data::MAX_CHARACTER_BP
            || ch.attribute != base.attribute
        {
            return Err(Error::InvalidValue("battle character"));
        }
        crate::nonnegative(ch.hp.max_hp, "max_hp")?;
        crate::nonnegative(ch.hp.current_hp, "current_hp")?;
        crate::nonnegative(ch.attack, "attack")?;
        crate::nonnegative(ch.defense, "defense")?;
        if ch.hp.max_hp == 0.0 || ch.hp.current_hp > ch.hp.max_hp {
            return Err(Error::InvalidValue("HP"));
        }
        if ch.skill_state.skill_id != 0 {
            master.fixed_damage_ability(master.skill(ch.skill_state.skill_id)?)?;
        }
        if ch.uf_skill_state.as_ref().map(|s| s.skill_id)
            != (base.skill2_id != 0).then_some(base.skill2_id)
            || (ch.skill_state.skill_id == 0 && ch.skill_state.activation_count != 0)
            || ch
                .uf_skill_state
                .as_ref()
                .is_some_and(|s| s.skill_id == ch.skill_state.skill_id)
        {
            return Err(Error::InvalidValue("battle Skill slots"));
        }
        if let Some(state) = &ch.uf_skill_state {
            master.fixed_damage_ability(master.skill(state.skill_id)?)?;
        }
        let abilities = ch
            .ability_states
            .iter()
            .map(|a| master.ability(a.ability_id))
            .collect::<Result<Vec<_>, _>>()?;
        crate::ability::validate_equipment(base, &abilities)?;
        for value in [
            c.formation.attack,
            c.formation.defense,
            c.formation.speed,
            c.formation.skill_activation_rate,
        ] {
            if !value.is_finite() {
                return Err(Error::InvalidValue("formation correction"));
            }
        }
        if c.formation.speed.fract() != 0.0 {
            return Err(Error::InvalidValue("formation speed"));
        }
        let b = &ch.buff_debuff_effect;
        for value in [
            b.attack_buff,
            b.attack_debuff,
            b.defense_buff,
            b.defense_debuff,
        ] {
            crate::nonnegative(value, "buff/debuff")?;
        }
        let mut ids = std::collections::BTreeSet::new();
        if ch.status_abnormalities.iter().any(|s| {
            s.elapsed_turns < status_abnormality::FIRST_ELAPSED_TURN
                || s.poison_cycle_turns >= status_abnormality::POISON_INTERVAL_TURNS
                || if s.status_id == StatusAbnormalityID::Poison {
                    !matches!(s.poison_strength_permille, 100 | 200)
                } else {
                    s.poison_strength_permille != 0 || s.poison_cycle_turns != 0
                }
                || !ids.insert(s.status_id)
        }) {
            return Err(Error::InvalidValue("status state"));
        }
    }
    Ok(())
}
