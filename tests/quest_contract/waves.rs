#[test]
fn bosses_use_frozen_slots_even_when_their_enemy_type_is_a_box() {
    use game_logic::quest::{
        drops::Drops,
        placement::{Drop, Enemy, EnemyObjectType, FixedEnemy, Placement, prepare},
    };
    let fixed = |id: u32, bosstype: u8, weight| FixedEnemy {
        enemy: Enemy {
            id,
            bosstype,
            drop: [(
                1,
                Drop {
                    probability: weight,
                    count: 1,
                },
            )]
            .into(),
        },
        slot: id as u8,
        multi: vec![],
    };
    let mut plan = prepare(
        &[Placement::Fixed(vec![fixed(1, 0, 1.0), fixed(2, 1, 0.01)])],
        0,
        1,
    )
    .unwrap();
    let mut drops = Drops::new(&plan.waves);
    let mut expected_random = plan.random.clone();
    for (index, kind) in [EnemyObjectType::Normal, EnemyObjectType::PoorBox]
        .into_iter()
        .enumerate()
    {
        expected_random.next_bounded(10_000);
        drops
            .first_zero_hp(1, 1, &plan.waves[0][index], kind, &mut plan.random)
            .unwrap();
        assert_eq!(plan.random.state(), expected_random.state());
    }
    assert_eq!(
        drops
            .results()
            .iter()
            .map(|award| award.enemy_position)
            .collect::<Vec<_>>(),
        [1, 2]
    );
    assert_eq!(drops.evaluation_order(), [(1, 1), (1, 2)]);
}

#[test]
fn wave_plan_retains_original_candidate_indices_without_additional_draws() {
    use game_logic::{
        pseudorandom::Random,
        quest::{
            PANEL_COUNT, Panel,
            placement::{Enemy, FixedEnemy, Placement, prepare},
        },
    };

    let enemy = Enemy {
        bosstype: 0,
        id: 9,
        drop: Default::default(),
    };
    let waves = [
        Placement::Fixed(vec![FixedEnemy {
            enemy: enemy.clone(),
            slot: 5,
            multi: vec![7, 1],
        }]),
        Placement::Auto {
            min_count: 3,
            max_count: 3,
            candidates: vec![enemy; 5],
        },
    ];
    let seed = 346;
    let mut expected = Random::new(seed);
    expected.next_bounded(1);
    let indices: Vec<_> = (0..3).map(|_| Some(expected.next_bounded(5))).collect();
    for remaining in [9, 8, 7] {
        expected.next_bounded(remaining);
    }
    for _ in 0..PANEL_COUNT {
        Panel::draw(&mut expected);
    }
    let plan = prepare(&waves, seed, 11).unwrap();
    assert_eq!(plan.waves[0][0].source_candidate_index, None);
    assert_eq!(plan.waves[0][0].occupied_slots, [1, 5, 7]);
    assert_eq!(
        plan.waves[1]
            .iter()
            .map(|enemy| enemy.source_candidate_index)
            .collect::<Vec<_>>(),
        indices
    );
    assert_eq!(plan.random.state(), expected.state());
}

#[test]
fn quest_wave_entry_uses_order_draws_before_initial_zero_hp_rewards() {
    use game_logic::quest::{
        drops::Drops,
        placement::{Drop, Enemy, EnemyObjectType, PlannedEnemy},
        wave_entry::{Actor, Enemy as EntryEnemy, finalize},
    };
    let plan = |slot, drop| PlannedEnemy {
        instance_id: u32::from(slot) + 1,
        enemy: Enemy {
            id: 1,
            bosstype: 0,
            drop,
        },
        slot,
        occupied_slots: vec![slot],
        source_candidate_index: None,
    };
    let alive = plan(1, Default::default());
    let defeated = plan(
        2,
        [(
            2,
            Drop {
                probability: 0.3,
                count: 1,
            },
        )]
        .into(),
    );
    let actor = |formation_slot, hp| Actor {
        formation_slot,
        hp,
        attack: 100.,
        defense: 100.,
        base_attack: 100.,
        speed_base: 3,
        speed_current: 3,
    };
    let wave = [
        EntryEnemy {
            plan: &defeated,
            object_type: EnemyObjectType::Normal,
            actor: actor(2, 0.),
        },
        EntryEnemy {
            plan: &alive,
            object_type: EnemyObjectType::Normal,
            actor: actor(1, 100.),
        },
    ];
    let mut random = game_logic::pseudorandom::Random::from_state(42);
    let mut expected = random.clone();
    expected.next_bounded(4);
    expected.next_bounded(4);
    assert!(!expected.probability(0.3));
    let mut drops = Drops::new(&[]);
    let entry = finalize(1, 2, &[actor(1, 100.)], &wave, &mut drops, &mut random).unwrap();
    assert_eq!(entry.ally_timing[0].remaining, 0.);
    assert_eq!(entry.enemy_timing[0].score, 0.);
    assert_eq!(entry.enemy_timing[1].remaining, 1.);
    assert!(drops.results().is_empty());
    assert!(drops.evaluated().contains(&(1, 2)));
    assert_eq!(random.state(), expected.state());
}

#[test]
fn poor_boxes_freeze_the_queue_until_a_revived_enemy_resumes_battle() {
    use game_logic::{
        pseudorandom::Random,
        quest::{
            PANEL_COUNT, Panel,
            placement::EnemyObjectType,
            queue::{Candidate, Queues, Side},
            wave_end::*,
        },
    };
    let poor_box = Enemy {
        instance_id: 2,
        object_type: EnemyObjectType::PoorBox,
        alive: true,
        poor_box_processed: false,
    };
    let live_enemy = Enemy {
        instance_id: 3,
        object_type: EnemyObjectType::Normal,
        alive: true,
        poor_box_processed: false,
    };
    let mut state = WaveEnd::default();
    let mut queues = Queues::new([Panel::DamageDouble; PANEL_COUNT]);
    let mut random = Random::from_state(42);
    let candidates = [Candidate {
        instance_id: 1,
        side: Side::Ally,
        slot: 1,
        ready: true,
        actable: true,
        manually_requested: true,
        speed_current: 0,
        base_attack: 100.,
    }];
    assert_eq!(
        queues
            .enqueue_ready(&candidates, false, &mut random)
            .unwrap(),
        Some(1)
    );
    let mut boundary = Boundary {
        last_wave: false,
        ally_alive: false,
        enemies: &[poor_box],
        turn_update_pending: true,
        reactions_pending: false,
        action_idle: true,
        effects_idle: true,
        living_units_idle: true,
    };
    assert_eq!(state.advance(&boundary, &mut queues).0, Decision::Wait);
    boundary.turn_update_pending = false;
    let (decision, cancelled) = state.advance(&boundary, &mut queues);
    assert_eq!(decision, Decision::BeginPreparation);
    assert_eq!(
        cancelled,
        [(1, Side::Ally)]
            .into_iter()
            .collect::<std::collections::VecDeque<_>>()
    );
    assert_eq!(
        queues
            .enqueue_ready(&candidates, false, &mut random)
            .unwrap(),
        None
    );
    assert!(
        queues
            .request_skill(1, &Default::default(), true, 100, |_| Ok(true))
            .is_err()
    );
    assert_eq!(random.state(), 42);
    assert_eq!(
        state.advance(&boundary, &mut queues).0,
        Decision::BreakPoorBoxes(vec![2])
    );
    let revived = [live_enemy];
    boundary.enemies = &revived;
    let (decision, resumable) = state.advance(&boundary, &mut queues);
    assert_eq!(decision, Decision::ResumeBattle);
    assert_eq!(resumable, cancelled);
    assert_eq!(
        queues
            .enqueue_ready(&candidates, false, &mut random)
            .unwrap(),
        Some(1)
    );
    assert_eq!(queues.panels(), &[Panel::DamageDouble; PANEL_COUNT]);
    assert_eq!(state.advance(&boundary, &mut queues).0, Decision::Defeat);
}

#[test]
fn wave_completion_resolves_mutual_defeat_and_allows_only_one_transition() {
    use game_logic::quest::{PANEL_COUNT, Panel, queue::Queues, wave_end::*};
    for (last_wave, ally_alive, expected) in [
        (false, false, Decision::Defeat),
        (true, false, Decision::QuestClear),
        (false, true, Decision::NextWave),
    ] {
        let boundary = Boundary {
            last_wave,
            ally_alive,
            enemies: &[],
            turn_update_pending: false,
            reactions_pending: false,
            action_idle: true,
            effects_idle: true,
            living_units_idle: true,
        };
        let mut queues = Queues::new([Panel::DamageDouble; PANEL_COUNT]);
        let mut state = WaveEnd::default();
        assert_eq!(
            state.advance(&boundary, &mut queues).0,
            Decision::BeginPreparation
        );
        assert_eq!(
            state.advance(&boundary, &mut queues).0,
            expected,
            "last={last_wave} ally_alive={ally_alive}"
        );
        assert_eq!(state.advance(&boundary, &mut queues).0, Decision::Wait);
        if expected == Decision::NextWave {
            state.begin_next_wave(&mut queues).unwrap();
            assert_eq!(queues.panels(), &[Panel::DamageDouble; PANEL_COUNT]);
            assert_eq!(queues.enemy_registration_remaining(), 1.5);
        }
        assert!(state.begin_next_wave(&mut queues).is_err());
    }
}
