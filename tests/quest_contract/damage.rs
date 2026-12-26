use game_logic::pseudorandom::Random;
#[test]
fn supplied_damage_equations() {
    use game_logic::{
        Error,
        damage::{self, Normal, Rate, Samples},
        model::HitPoints,
    };
    struct Supplied {
        units: usize,
        minimums: usize,
        offset: f32,
    }
    impl Samples for Supplied {
        fn unit(&mut self) -> Result<f32, Error> {
            self.units += 1;
            Ok(0.5)
        }
        fn minimum_offset(&mut self) -> Result<f32, Error> {
            self.minimums += 1;
            Ok(self.offset)
        }
    }
    let mut samples = Supplied {
        units: 0,
        minimums: 0,
        offset: 25.0,
    };
    // Published synthetic example: (18000-6000/3)*1.4*2*1.5*0.8=53760.
    let normal = Normal {
        attack: 18000.0,
        defense: 6000.0,
        hp_bonus: 0.0,
        multipliers: [1.4, 1.0, 1.0, 2.0, 1.0, 1.0],
        tray: 1.5,
        reduction: 0.2,
    };
    assert_eq!(
        damage::normal(normal, &mut samples).unwrap().to_bits(),
        53760.0_f32.to_bits()
    );
    assert_eq!((samples.units, samples.minimums), (1, 0));
    assert_eq!(damage::minimum_adjust(300.0, &mut samples).unwrap(), 300.0);
    assert_eq!(samples.minimums, 0);
    assert_eq!(damage::minimum_adjust(299.0, &mut samples).unwrap(), 299.0);
    assert_eq!(damage::minimum_adjust(-100.0, &mut samples).unwrap(), 275.0);
    assert_eq!(samples.minimums, 2);
    // Combo precedes MinimumAdjust, tray follows it; final reduction can fall below 250.
    let low = Normal {
        attack: 100.0,
        defense: 0.0,
        multipliers: [2.0, 1.0, 1.0, 1.0, 1.0, 1.0],
        tray: 2.0,
        reduction: 0.8,
        ..normal
    };
    assert!((damage::normal(low, &mut samples).unwrap() - 110.0).abs() < 0.0001);
    let rate = Rate {
        attack: 12000.0,
        defense: 6000.0,
        sequence: 1.0,
        skill: 2.5,
        affinity: 1.5,
        hit_modifier: 1.0,
        extra: 0.0,
        critical: 1.0,
        reduction: 0.2,
    };
    assert_eq!(
        damage::rate(rate, &mut samples).unwrap().to_bits(),
        30000.0_f32.to_bits()
    );
    let capped = Rate {
        attack: 100000.0,
        defense: 0.0,
        extra: 100.0,
        critical: 2.0,
        reduction: 0.5,
        ..rate
    };
    assert_eq!(damage::rate(capped, &mut samples).unwrap(), 100099.0);
    let before = (samples.units, samples.minimums);
    assert_eq!(damage::fixed(99999.0, 2.0, 190, 0.0).unwrap(), 199998.0);
    assert_eq!(
        damage::fixed(1500.0, 2.0, 191, 0.9).unwrap(),
        1500.0 * (1.0 - 0.9)
    );
    assert_eq!(damage::fixed(1500.0, 2.0, 190, 1.0).unwrap(), 0.0);
    let mut hp = HitPoints {
        current_hp: 100.5,
        max_hp: 200.0,
    };
    hp.damage(0.75);
    assert_eq!(hp.current_hp, 99.75);
    assert_eq!(
        damage::counter(1000.0, 9999.0, hp.clone(), 136, 123.5, 0.0, &mut samples).unwrap(),
        123.5
    );
    assert_eq!((samples.units, samples.minimums), before);
}

#[test]
fn weapon_affinity_and_defense_exemptions() {
    use game_logic::damage;
    assert_eq!(damage::weapon_affinity(108, 1).unwrap(), 1.5);
    assert_eq!(damage::weapon_affinity(108, 2).unwrap(), 0.7);
    assert_eq!(damage::weapon_affinity(108, 3).unwrap(), 1.0);
    assert!(damage::ignores_defense(233));
    assert!(!damage::ignores_defense(238));
}

#[test]
fn damage_random_contract() {
    use game_logic::damage::{self, Normal};
    // Independent PCG vectors include the rejected zero word at initial state 42.
    let mut random = Random::from_state(42);
    for (attack, bits, state) in [
        (1000.0, 0x447dc2af, 4_159_066_171_780_167_020),
        (100.0, 0x43858000, 11_628_791_489_956_661_374),
        (1000.0, 0x447d82f1, 12_546_512_532_490_043_765),
        (100.0, 0x43810000, 401_415_969_518_064_047),
    ] {
        let input = Normal {
            attack,
            defense: 0.0,
            hp_bonus: 0.0,
            multipliers: [1.0; 6],
            tray: 1.0,
            reduction: 0.0,
        };
        assert_eq!(damage::normal(input, &mut random).unwrap().to_bits(), bits);
        assert_eq!(random.state(), state);
    }
    // Fixed seeds select the discrete 0, 5000 and 9999 endpoints of n/10000.
    for (seed, u, state) in [
        (3287, 0.0_f32, 13_720_005_451_587_025_864),
        (12789, 0.5_f32, 14_603_640_297_586_788_886),
        (25008, 0.9999_f32, 10_773_958_424_583_428_681),
    ] {
        let mut random = Random::new(seed);
        let expected = 1.03_f32 - 0.06_f32 * u;
        assert_eq!(
            damage::multiplier(&mut random).unwrap().to_bits(),
            expected.to_bits()
        );
        assert_eq!(random.state(), state);
    }
    for (seed, expected, state) in [
        (11, 250.0_f32, 1_662_399_013_181_127_196),
        (91, 300.0_f32, 13_038_406_599_302_271_724),
    ] {
        let mut random = Random::new(seed);
        let before = random.state();
        assert_eq!(damage::minimum_adjust(300.0, &mut random).unwrap(), 300.0);
        assert_eq!(random.state(), before);
        assert_eq!(
            damage::minimum_adjust(199.0, &mut random).unwrap(),
            expected
        );
        assert_eq!(random.state(), state);
    }
    let mut random = Random::new(91);
    assert_eq!(damage::minimum_adjust(299.999, &mut random).unwrap(), 300.0);
    assert_eq!(random.state(), 13_038_406_599_302_271_724);
}

#[test]
fn poison_contract() {
    use game_logic::{damage, model::HitPoints};
    for (max_hp, expected) in [
        (20_000.0, 2_000.0_f32),
        (49_990.0, 4_999.0),
        (50_000.0, 5_000.0),
        (50_010.0, 5_000.0),
        (100_000.0, 5_000.0),
    ] {
        assert_eq!(
            damage::poison(max_hp).unwrap().to_bits(),
            expected.to_bits()
        );
    }
    let mut hp = HitPoints {
        max_hp: 2000.0,
        current_hp: 600.5,
    };
    hp.damage(damage::poison(hp.max_hp).unwrap());
    assert_eq!(hp.current_hp, 400.5);
    for _ in 0..3 {
        hp.damage(damage::poison(hp.max_hp).unwrap());
    }
    assert_eq!(hp.current_hp, 0.0);
    for invalid in [f32::NAN, f32::INFINITY, -1.0] {
        assert!(damage::poison(invalid).is_err());
    }
}
#[test]
fn quest_skill_hit_uses_confirmed_flags_for_defender_gauge() {
    use game_logic::{
        master_data::MasterData,
        model::{CharacterBattle, HitPoints, ProcessedMasterData, SkillBattleState},
        pseudorandom::Random,
        quest::{
            drops::Drops,
            gauge::DAMAGE_RECEIVED_FLAG,
            normal_attack::{Defender, apply_skill_hit},
        },
    };
    let mut target = CharacterBattle {
        hp: HitPoints {
            max_hp: 10.0,
            current_hp: 10.0,
        },
        skill_state: SkillBattleState {
            skill_id: 1,
            activation_count: 0,
        },
        ..Default::default()
    };
    let mut gauge = 0;
    let mut random = Random::from_state(42);
    let mut drops = Drops::default();
    let master = MasterData::new(ProcessedMasterData::default()).unwrap();
    for (flags, gained) in [(0, 0), (DAMAGE_RECEIVED_FLAG, 20)] {
        let hit = apply_skill_hit(
            Defender {
                character: &mut target,
                gauge: &mut gauge,
                enemy: None,
            },
            0.5,
            flags,
            &master,
            &mut drops,
            &mut random,
        )
        .unwrap();
        assert_eq!(hit.hp_loss, 0.5);
        assert_eq!(hit.defender_gauge_gain, gained);
    }
    assert_eq!(target.hp.current_hp, 9.0);
    assert_eq!(gauge, 20);
    assert_eq!(random.state(), 42);
}

#[test]
fn quest_rate_hit_doubles_the_capped_damage_and_extra_before_reduction() {
    use game_logic::{
        damage::{Rate, rate_before_cap},
        pseudorandom::Random,
    };
    let input = Rate {
        attack: 180_000.0,
        defense: 0.0,
        sequence: 1.0,
        skill: 1.0,
        affinity: 1.0,
        hit_modifier: 1.0,
        extra: 123.0,
        critical: 1.0,
        reduction: 0.5,
    };
    let mut random = Random::from_state(42);
    let mut saw_double = false;
    for _ in 0..16 {
        let pending = rate_before_cap(input, &mut random).unwrap();
        let mut expected = random.clone();
        let doubled = expected.probability(0.5);
        let damage = pending.resolve_quest(Some(0.5), &mut random).unwrap();
        assert_eq!(random.state(), expected.state());
        if doubled {
            assert_eq!(damage, 100_122.0);
            saw_double = true;
        } else {
            assert_eq!(damage, 50_061.0);
        }
    }
    assert!(saw_double);
}

#[test]
fn quest_fixed_hit_doubles_before_reduction_and_consumes_only_the_hit_check() {
    use game_logic::{damage::quest_fixed_hit, pseudorandom::Random};
    let mut random = Random::from_state(42);
    assert_eq!(
        quest_fixed_hit(160_000.0, 1.5, None, 0.25, &mut random),
        Ok(180_000.0)
    );
    assert_eq!(random.state(), 42);
    let mut expected = random.clone();
    let mut outcomes = [false; 2];
    for _ in 0..16 {
        let doubled = expected.probability(0.5);
        outcomes[usize::from(doubled)] = true;
        let damage = if doubled { 360_000.0 } else { 180_000.0 };
        assert_eq!(
            quest_fixed_hit(160_000.0, 1.5, Some(0.5), 0.25, &mut random),
            Ok(damage)
        );
        assert_eq!(random.state(), expected.state());
    }
    assert_eq!(outcomes, [true, true]);
}
