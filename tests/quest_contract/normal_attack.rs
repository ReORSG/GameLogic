#[test]
fn quest_normal_hit_uses_new_combo_for_damage_and_prior_combo_for_gauge() {
    use game_logic::{
        damage,
        pseudorandom::Random,
        quest::{Combo, Panel, normal_attack::resolve_hit, queue::Side},
    };
    let mut combo = Combo::default();
    for _ in 0..3 {
        combo.normal_ally_hit();
    }
    let mut random = Random::from_state(42);
    let input = damage::Normal {
        attack: 1000.,
        defense: 100.,
        hp_bonus: 0.,
        multipliers: [1.; 6],
        tray: 1.,
        reduction: 0.,
    };
    assert_eq!(
        resolve_hit(
            Side::Ally,
            false,
            Panel::DamageDouble,
            input,
            &mut combo,
            &mut random
        )
        .unwrap(),
        None
    );
    assert_eq!(combo.value(), 3);
    assert_eq!(random.state(), 42);
    let mut expected = random.clone();
    let mut expected_input = input;
    expected_input.multipliers[0] = 1.3;
    expected_input.tray = 2.;
    let expected_damage = damage::normal(expected_input, &mut expected).unwrap();
    let hit = resolve_hit(
        Side::Ally,
        true,
        Panel::DamageDouble,
        input,
        &mut combo,
        &mut random,
    )
    .unwrap()
    .unwrap();
    assert_eq!(combo.value(), 4);
    assert_eq!(hit.damage.to_bits(), expected_damage.to_bits());
    assert_eq!(hit.attacker_gauge_gain, 10);
    assert_eq!(random.state(), expected.state());
    let next = resolve_hit(
        Side::Ally,
        true,
        Panel::DamageDouble,
        input,
        &mut combo,
        &mut random,
    )
    .unwrap()
    .unwrap();
    assert_eq!(next.attacker_gauge_gain, 12);
}

#[test]
fn quest_normal_damage_uses_survival_adjusted_damage_for_hp_and_gauge() {
    use game_logic::{
        model::HitPoints,
        quest::{
            normal_attack::{Hit, apply_hit},
            queue::Side,
        },
    };
    for (hp, survival, expected_hp, effective, gauge) in [
        (10., true, 1., 9., 20),
        (1., true, 1., 0., 0),
        (0.5, true, 0.5, 0., 0),
        (0.5, false, 0., 20., 20),
        (33_554_432., true, 1., 33_554_432., 20),
    ] {
        let damage = 20_f32.max(hp);
        let mut health = HitPoints {
            max_hp: hp,
            current_hp: hp,
        };
        let result = apply_hit(
            &mut health,
            Side::Ally,
            Hit {
                damage,
                attacker_gauge_gain: 10,
            },
            survival,
        )
        .unwrap();
        assert_eq!(health.current_hp, expected_hp);
        assert_eq!(result.effective_damage, effective);
        assert_eq!(result.defender_gauge_gain, gauge);
        assert_eq!(result.knocked_out, expected_hp == 0.);
    }
}

#[test]
fn quest_survival_ability_consumes_one_roll_and_activation_even_when_hp_loss_is_zero() {
    use game_logic::{
        master_data::MasterData,
        model::*,
        pseudorandom::Random,
        quest::{
            normal_attack::{Hit, apply_character_hit},
            queue::Side,
        },
    };
    let ability = AbilityMasterData {
        id: 1,
        activation_rate: 1.,
        max_activation_count: 1,
        activation_condition: AbilityActivationConditionData {
            condition_id: AbilityConditionID::LethalDamage,
            ..Default::default()
        },
        effect_id: AbilityEffectID::SurviveAtOneHp,
        target: AbilityTarget::SelfTarget,
        effect_data: Some(AbilityMasterDataEffectData::NoParameter(
            AbilityNoParameterData {},
        )),
        ..Default::default()
    };
    let master = MasterData::new(ProcessedMasterData {
        abilities: vec![ability],
        ..Default::default()
    })
    .unwrap();
    let mut actor = CharacterBattle {
        hp: HitPoints {
            max_hp: 1.,
            current_hp: 0.5,
        },
        ability_states: vec![
            AbilityBattleState::default(),
            AbilityBattleState {
                ability_id: 1,
                ..Default::default()
            },
        ],
        ..Default::default()
    };
    let hit = Hit {
        damage: 6.,
        attacker_gauge_gain: 10,
    };
    let mut random = Random::from_state(42);
    let mut expected = random.clone();
    assert!(expected.probability(1.));
    let landed = apply_character_hit(&mut actor, Side::Ally, hit, &master, &mut random).unwrap();
    assert!(landed.survived_at_one_hp);
    assert_eq!(landed.hp_loss, 0.);
    assert_eq!(landed.defender_gauge_gain, 0);
    assert_eq!(actor.ability_states[0].activation_count, 0);
    assert_eq!(actor.ability_states[1].activation_count, 1);
    assert_eq!(random.state(), expected.state());
    actor.ability_states[1].activated_this_turn = false;
    assert!(
        apply_character_hit(&mut actor, Side::Ally, hit, &master, &mut random)
            .unwrap()
            .knocked_out
    );
    assert_eq!(random.state(), expected.state());
}

#[test]
fn quest_normal_hit_commits_gauge_hp_and_first_defeat_together() {
    use game_logic::{
        damage::Normal,
        master_data::MasterData,
        model::*,
        pseudorandom::Random,
        quest::{
            Combo, Panel,
            drops::{Drops, RewardTarget},
            normal_attack::*,
            placement::{Drop, Enemy, EnemyObjectType, PlannedEnemy},
            queue::Side,
        },
    };
    let attacker = CharacterBattle {
        skill_state: SkillBattleState {
            skill_id: 1,
            activation_count: 0,
        },
        ..Default::default()
    };
    let mut target = CharacterBattle {
        hp: HitPoints {
            max_hp: 10.,
            current_hp: 10.,
        },
        ..Default::default()
    };
    let (mut attacker_gauge, mut target_gauge) = (95, 0);
    let plan = PlannedEnemy {
        instance_id: 2,
        slot: 1,
        occupied_slots: vec![1],
        source_candidate_index: None,
        enemy: Enemy {
            bosstype: 0,
            id: 7,
            drop: [(
                2,
                Drop {
                    probability: 1.,
                    count: 2,
                },
            )]
            .into(),
        },
    };
    let input = Normal {
        attack: 1000.,
        defense: 0.,
        hp_bonus: 0.,
        multipliers: [1.; 6],
        tray: 1.,
        reduction: 0.,
    };
    let mut combo = Combo::default();
    let mut rng = Random::from_state(42);
    let mut drops = Drops::new(&[]);
    let master = MasterData::new(ProcessedMasterData::default()).unwrap();
    let result = execute_hit(
        Attacker {
            side: Side::Ally,
            panel: Panel::None,
            character: &attacker,
            gauge: &mut attacker_gauge,
        },
        Defender {
            character: &mut target,
            gauge: &mut target_gauge,
            enemy: Some(RewardTarget {
                wave: 1,
                final_wave: 1,
                plan: &plan,
                object_type: EnemyObjectType::Normal,
            }),
        },
        Some(input),
        &master,
        HitSequence {
            combo: &mut combo,
            random: &mut rng,
            drops: &mut drops,
        },
    )
    .unwrap()
    .unwrap();
    assert!(result.knocked_out);
    assert_eq!(target.hp.current_hp, 0.);
    assert_eq!((attacker_gauge, target_gauge, combo.value()), (100, 0, 1));
    assert_eq!(drops.results()[0].count, 2);
}
