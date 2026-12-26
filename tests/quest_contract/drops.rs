#[test]
fn restored_drop_ledger_skips_previously_evaluated_instances() {
    use game_logic::{
        pseudorandom::Random,
        quest::{
            drops::{Award, Drops},
            placement::{Drop, Enemy, EnemyObjectType, PlannedEnemy},
        },
    };

    let count = 4_294_967_296;
    let award = Award {
        wave_index: 1,
        enemy_position: 3,
        item_id: 2,
        count,
    };
    let mut random = Random::from_state(u64::MAX);
    let mut enemy = PlannedEnemy {
        instance_id: 8,
        enemy: Enemy {
            bosstype: 0,
            id: 9,
            drop: [(
                2,
                Drop {
                    probability: 1.0,
                    count,
                },
            )]
            .into(),
        },
        slot: 3,
        occupied_slots: vec![3],
        source_candidate_index: None,
    };
    let wave = (3..=7)
        .map(|slot| PlannedEnemy {
            slot,
            ..enemy.clone()
        })
        .collect();
    let waves = [wave];
    let mut ledger =
        Drops::from_checkpoint(&waves, vec![award.clone()], vec![(1, 3), (1, 4)]).unwrap();
    ledger
        .first_zero_hp(1, 2, &enemy, EnemyObjectType::Normal, &mut random)
        .unwrap();
    enemy.slot = 4;
    ledger
        .first_zero_hp(1, 2, &enemy, EnemyObjectType::Normal, &mut random)
        .unwrap();
    assert_eq!(random.state(), u64::MAX);
    assert_eq!(ledger.results(), std::slice::from_ref(&award));

    enemy.slot = 5;
    ledger
        .first_zero_hp(1, 2, &enemy, EnemyObjectType::Normal, &mut random)
        .unwrap();
    assert_ne!(random.state(), u64::MAX);
    assert_eq!(ledger.results()[1].enemy_position, 5);
    assert_eq!(ledger.results()[1].count, count);
    let mut later = enemy.clone();
    later.slot = 7;
    let mut earlier = enemy.clone();
    earlier.slot = 6;
    let starting = [(0.0, &later), (1.0, &enemy), (0.0, &earlier)].map(|(hp, plan)| {
        game_logic::quest::drops::StartingEnemy {
            plan,
            object_type: EnemyObjectType::Normal,
            hp,
        }
    });
    ledger
        .initialize_wave(1, 2, &starting, &mut random)
        .unwrap();
    assert_eq!(
        ledger.results()[2..]
            .iter()
            .map(|award| award.enemy_position)
            .collect::<Vec<_>>(),
        [6, 7]
    );
    let settled = random.state();
    ledger
        .initialize_wave(1, 2, &starting, &mut random)
        .unwrap();
    assert_eq!(random.state(), settled);
    assert!(Drops::from_checkpoint(&waves, vec![award], vec![(1, 4)]).is_err());
}

#[test]
fn quest_poor_box_rewards_and_rich_box_retirement_keep_distinct_ledgers() {
    use game_logic::{
        model::HitPoints,
        pseudorandom::Random,
        quest::{
            drops::Drops,
            placement::{Drop, Enemy, EnemyObjectType, PlannedEnemy},
            wave_end::*,
        },
    };
    let plan = |slot| PlannedEnemy {
        instance_id: u32::from(slot),
        slot,
        occupied_slots: vec![slot],
        source_candidate_index: None,
        enemy: Enemy {
            bosstype: 0,
            id: 1,
            drop: [(
                2,
                Drop {
                    probability: 1.,
                    count: 1,
                },
            )]
            .into(),
        },
    };
    let rich = plan(1);
    let poor = plan(2);
    let original_hp = HitPoints {
        max_hp: 1.,
        current_hp: 1.,
    };
    let mut rich_hp = original_hp.clone();
    let mut poor_hp = original_hp;
    let mut rich_retired = false;
    let mut poor_retired = false;
    let mut objects = [
        EnemyObject {
            plan: &rich,
            object_type: EnemyObjectType::RichBox,
            hp: &mut rich_hp,
            retired_without_reward: &mut rich_retired,
        },
        EnemyObject {
            plan: &poor,
            object_type: EnemyObjectType::PoorBox,
            hp: &mut poor_hp,
            retired_without_reward: &mut poor_retired,
        },
    ];
    let mut ledger = Drops::new(&[]);
    let mut random = Random::from_state(42);
    assert!(break_poor_boxes(1, 1, &[2, 1], &mut objects, &mut ledger, &mut random).is_err());
    assert_eq!(random.state(), 42);
    assert!(ledger.results().is_empty());
    assert_eq!(objects[1].hp.current_hp, 1.);
    break_poor_boxes(1, 1, &[2], &mut objects, &mut ledger, &mut random).unwrap();
    assert_eq!(objects[1].hp.current_hp, 0.);
    assert_eq!(ledger.results()[0].enemy_position, 2);
    let settled = random.state();
    assert_eq!(retire_after_clear(&mut objects), [1]);
    assert!(rich_retired);
    assert!(!poor_retired);
    assert_eq!(random.state(), settled);
    assert_eq!(ledger.evaluated(), &[(1, 2)].into());
}

fn reward_plan() -> game_logic::quest::placement::PlannedEnemy {
    use game_logic::quest::placement::{Drop, Enemy, PlannedEnemy};
    PlannedEnemy {
        instance_id: 2,
        slot: 1,
        occupied_slots: vec![1],
        source_candidate_index: None,
        enemy: Enemy {
            bosstype: 0,
            id: 1,
            drop: [(
                2,
                Drop {
                    probability: 1.,
                    count: 3,
                },
            )]
            .into(),
        },
    }
}

#[test]
fn quest_poison_ko_records_rewards_once() {
    use game_logic::{
        model::{CharacterBattle, HitPoints, StatusAbnormalityID},
        pseudorandom::Random,
        quest::{
            drops::{Drops, RewardTarget},
            placement::EnemyObjectType,
            status::{self, TurnUpdate},
        },
    };
    let plan = reward_plan();
    let mut character = CharacterBattle {
        hp: HitPoints {
            max_hp: 100.,
            current_hp: 1.,
        },
        ..Default::default()
    };
    status::apply(&mut character, StatusAbnormalityID::Poison);
    let mut ledger = Drops::new(&[]);
    let mut random = Random::from_state(42);
    let target = RewardTarget {
        wave: 1,
        final_wave: 1,
        plan: &plan,
        object_type: EnemyObjectType::Normal,
    };
    let tick = TurnUpdate {
        actor: 0,
        released: false,
        woke: false,
        poison_damage: 10.,
    };
    let hit = ledger
        .resolve_enemy_poison(
            &mut character,
            &mut tick.clone(),
            false,
            &target,
            &mut random,
        )
        .unwrap()
        .unwrap();
    assert!(hit.knocked_out);
    assert_eq!(ledger.results()[0].count, 3);
    use game_logic::quest::turn::{PoisonTarget, resolve_poison_phase};
    let mut both = [character.clone(), character.clone()];
    for actor in &mut both {
        actor.hp.current_hp = 1.;
    }
    let mut simultaneous = [
        tick.clone(),
        TurnUpdate {
            actor: 1,
            ..tick.clone()
        },
    ];
    let mut wave_drops = Drops::new(&[]);
    let mut wave_random = Random::from_state(42);
    let hits = resolve_poison_phase(
        &mut both,
        &[
            PoisonTarget::Ally { retired: false },
            PoisonTarget::Enemy {
                retired: false,
                reward: RewardTarget { ..target },
            },
        ],
        &mut simultaneous,
        &mut wave_drops,
        &mut wave_random,
    )
    .unwrap();
    assert_eq!(
        hits.iter()
            .map(|(actor, hit)| (*actor, hit.knocked_out))
            .collect::<Vec<_>>(),
        [(0, true), (1, true)]
    );
    assert_eq!(wave_drops.results(), ledger.results());
    assert_eq!(wave_random.state(), random.state());

    let settled = random.state();
    character.hp.current_hp = 1.;
    let hit = ledger
        .resolve_enemy_poison(
            &mut character,
            &mut tick.clone(),
            false,
            &target,
            &mut random,
        )
        .unwrap()
        .unwrap();
    assert!(hit.knocked_out);
    assert_eq!(ledger.results().len(), 1);
    assert_eq!(random.state(), settled);
}
