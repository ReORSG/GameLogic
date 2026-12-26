use game_logic::pseudorandom::Random;
#[test]
fn skill_selection_random_contract() {
    use game_logic::{master_data::MasterData, model::*, skill::selection};
    let master = MasterData::new(ProcessedMasterData {
        skills: [1, 2]
            .into_iter()
            .map(|id| SkillMasterData {
                id,
                effect_id: SkillEffectID::Attack,
                correction_value: 1.0,
                target_range: SkillTargetRange::Single,
                max_activation_count: u32::MAX,
                ..Default::default()
            })
            .collect(),
        ..Default::default()
    })
    .unwrap();
    let mut character = CharacterBattle {
        skill_state: SkillBattleState {
            skill_id: 1,
            activation_count: 0,
        },
        uf_skill_state: Some(SkillBattleState {
            skill_id: 2,
            activation_count: 0,
        }),
        ..Default::default()
    };
    // Fixed PCG vectors: state 42 rejects a zero word before selecting the main Skill.
    for (state, uf, after) in [
        (42, false, 4_159_066_171_780_167_020),
        (4_159_066_171_780_167_020, true, 7_615_522_811_268_512_075),
    ] {
        let mut actual = Random::from_state(state);
        assert_eq!(
            selection::select(&master, &character, &mut actual).unwrap(),
            Some(uf)
        );
        assert_eq!(actual.state(), after);
    }
    character.skill_state.skill_id = 0;
    let mut random = Random::new(42);
    let original = random.state();
    assert_eq!(
        selection::select(&master, &character, &mut random).unwrap(),
        Some(true)
    );
    assert_eq!(random.state(), original);
}

#[test]
fn quest_enemy_skill_prefers_eligible_uf_and_charges_only_on_activation() {
    use game_logic::{
        model::{CharacterBattle, SkillBattleState},
        quest::{Combo, Panel, gauge::*},
    };
    for (ids, before, allowed, selected, after) in [
        ((1, 2), 150, [true, true], Some(Skill::Uf(2)), 0),
        ((1, 2), 150, [true, false], Some(Skill::Normal(1)), 100),
        ((1, 2), 100, [false, true], None, 150),
        ((0, 2), 50, [false, true], Some(Skill::Uf(2)), 0),
        ((0, 0), 0, [false, false], None, 0),
    ] {
        let slot = |skill_id| SkillBattleState {
            skill_id,
            activation_count: 0,
        };
        let mut actor = CharacterBattle {
            skill_state: slot(ids.0),
            uf_skill_state: (ids.1 != 0).then(|| slot(ids.1)),
            ..Default::default()
        };
        let mut combo = Combo::default();
        combo.normal_ally_hit();
        let mut gauge = before;
        let candidate =
            begin_enemy_action(&actor, Panel::SkillGaugeUp, &mut gauge, &mut combo, |id| {
                Ok(allowed[(id - 1) as usize])
            })
            .unwrap();
        assert_eq!(candidate, selected);
        assert_eq!(combo.value(), 0);
        assert_eq!(gauge, add(before, 50, limit(&actor)));
        if let Some(skill) = candidate {
            assert_eq!(actor.skill_state.activation_count, 0);
            commit_enemy_skill(&mut actor, &mut gauge, skill).unwrap();
            let activated = match skill {
                Skill::Normal(_) => &actor.skill_state,
                Skill::Uf(_) => actor.uf_skill_state.as_ref().unwrap(),
            };
            assert_eq!(activated.activation_count, 1);
        }
        assert_eq!(gauge, after);
    }
}

#[test]
fn quest_ally_skill_keeps_frozen_slot_through_gauge_changes() {
    use game_logic::{
        model::*,
        quest::{PANEL_COUNT, Panel, gauge::Skill, queue::Queues},
    };
    let mut actor = CharacterBattle {
        hp: HitPoints {
            max_hp: 100.,
            current_hp: 100.,
        },
        skill_state: SkillBattleState {
            skill_id: 1,
            activation_count: 0,
        },
        uf_skill_state: Some(SkillBattleState {
            skill_id: 2,
            activation_count: 0,
        }),
        ..Default::default()
    };
    let mut queues = Queues::new([Panel::None; PANEL_COUNT]);
    for (at_request, at_start, slot, remaining) in [
        (180, 200, Skill::Normal(1), 100),
        (200, 150, Skill::Uf(2), 0),
        (200, 90, Skill::Uf(2), 90),
    ] {
        let reserved = queues
            .request_skill(10, &actor, true, at_request, |_| Ok(true))
            .unwrap()
            .unwrap();
        assert_eq!(reserved.skill, slot);
        let mut gauge = at_start;
        let activated = queues
            .start_skill(10, &mut actor, true, &mut gauge, |id| {
                Ok(id == if slot == Skill::Normal(1) { 1 } else { 2 })
            })
            .unwrap();
        assert_eq!(activated, (at_start >= 100).then_some(reserved));
        assert_eq!(gauge, remaining);
        queues.finish_skill();
    }
    assert_eq!(actor.skill_state.activation_count, 1);
    assert_eq!(actor.uf_skill_state.unwrap().activation_count, 1);
}

#[test]
fn quest_next_attack_buff_combines_increments_and_consumes_only_captured_sources() {
    use game_logic::{
        model::{CharacterBattle, SkillBattleState},
        quest::next_attack::NextAttackBuffs,
    };
    let slot = |id| SkillBattleState {
        skill_id: id,
        activation_count: 0,
    };
    let actor = CharacterBattle {
        skill_state: slot(3),
        uf_skill_state: Some(slot(1)),
        ..Default::default()
    };
    let mut buffs = NextAttackBuffs::default();
    assert!(buffs.apply(&actor, 3, 2, 0.).unwrap());
    let first = buffs.begin_action();
    assert!(!buffs.apply(&actor, 3, 7, 0.5).unwrap());
    assert!(buffs.apply(&actor, 1, 3, 0.).unwrap());
    assert!((buffs.begin_action().multiplier() - 2.05).abs() < 0.000001);
    let mut states: Vec<_> = buffs.states().collect();
    let sources = |id| match id {
        1 => Some((3, 0.)),
        3 => Some((2, 0.)),
        _ => None,
    };
    let restored = NextAttackBuffs::restore(&actor, &states, sources).unwrap();
    assert_eq!(restored.states().collect::<Vec<_>>(), states);
    states[0].damage_multiplier = f32::from_bits(states[0].damage_multiplier.to_bits() + 1);
    assert!(NextAttackBuffs::restore(&actor, &states, sources).is_err());
    assert!((first.multiplier() - 1.35).abs() < 0.000001);
    buffs.complete_action(first);
    assert!((buffs.begin_action().multiplier() - 1.7).abs() < 0.000001);
    let old = buffs.begin_action();
    buffs.clear_on_defeat();
    assert!(buffs.apply(&actor, 1, 1, 0.).unwrap());
    buffs.complete_action(old);
    assert!(!buffs.can_apply(&actor, 1));
    let neutral = buffs.begin_action();
    assert_eq!(neutral.multiplier(), 1.);
    buffs.complete_action(neutral);
    assert!(buffs.can_apply(&actor, 1));
}

#[test]
fn quest_composite_skill_requires_an_independent_effect_candidate() {
    use game_logic::{
        model::*,
        quest::{
            skill_targets::{EffectCandidates::*, can_activate},
            status,
        },
    };
    let mut actor = CharacterBattle {
        hp: HitPoints {
            max_hp: 100.,
            current_hp: 100.,
        },
        skill_state: SkillBattleState {
            skill_id: 3,
            activation_count: 0,
        },
        ..Default::default()
    };
    let full = [actor.hp.clone()];
    assert!(!can_activate(&actor, true, 3, 1, &[Heal(&full), DamageX2]));
    assert!(can_activate(
        &actor,
        true,
        3,
        1,
        &[
            Heal(&full),
            RemoveEffect {
                any_effect_to_remove: true
            }
        ]
    ));
    let injured = [HitPoints {
        max_hp: 100.,
        current_hp: 50.,
    }];
    assert!(can_activate(&actor, true, 3, 1, &[Heal(&injured)]));
    actor.skill_state.activation_count = 1;
    assert!(!can_activate(&actor, true, 3, 1, &[Heal(&injured)]));
    actor.skill_state.activation_count = 0;
    status::apply(&mut actor, StatusAbnormalityID::Silence);
    assert!(!can_activate(&actor, true, 3, 1, &[Heal(&injured)]));
}
