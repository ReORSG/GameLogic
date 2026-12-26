use game_logic::{
    pseudorandom::Random,
    quest::{
        PANEL_COUNT, Panel,
        order::{self, InitialActor, Timing, WaveActor},
        queue::{Candidate, NormalReadiness, NormalStart, Queues, Side, advance_wait},
    },
};
fn candidate(instance_id: u32, side: Side, slot: u8) -> Candidate {
    Candidate {
        instance_id,
        side,
        slot,
        ready: true,
        actable: true,
        manually_requested: true,
        speed_current: 3,
        base_attack: 100.,
    }
}

#[test]
fn quest_queue_boundaries() {
    let mut queues = Queues::new([Panel::DamageDouble; PANEL_COUNT]);
    let candidates = [
        candidate(3, Side::Ally, 9),
        candidate(2, Side::Enemy, 1),
        candidate(1, Side::Ally, 1),
    ];
    let mut random = Random::from_state(42);
    queues
        .enqueue_ready(&candidates, true, &mut random)
        .unwrap();
    queues
        .enqueue_ready(&candidates, true, &mut random)
        .unwrap();
    assert_eq!(queues.normal().len(), 2);
    queues.advance_registration(1.5, 1, true).unwrap();
    queues
        .enqueue_ready(&candidates, true, &mut random)
        .unwrap();
    assert_eq!(
        queues.normal().iter().copied().collect::<Vec<_>>(),
        vec![(3, Side::Ally), (1, Side::Ally), (2, Side::Enemy)]
    );
    let before = queues.normal().clone();
    assert!(
        queues
            .enqueue_ready(&[candidate(4, Side::Ally, 0)], true, &mut random)
            .is_err()
    );
    assert_eq!(*queues.normal(), before);
    let mut user = game_logic::model::CharacterBattle {
        hp: game_logic::model::HitPoints {
            max_hp: 100.,
            current_hp: 100.,
        },
        skill_state: game_logic::model::SkillBattleState {
            skill_id: 7,
            activation_count: 0,
        },
        ..Default::default()
    };
    let mut gauge = 100;
    let reservation = queues
        .request_skill(1, &user, true, gauge, |_| Ok(true))
        .unwrap();
    let mut random = Random::from_state(42);
    assert!(queues.pop_normal(&mut random).is_err());
    assert_eq!(random.state(), 42);
    assert_eq!(
        queues
            .start_skill(1, &mut user, true, &mut gauge, |_| Ok(true))
            .unwrap(),
        reservation
    );
    queues
        .request_skill(3, &user, true, 100, |_| Ok(true))
        .unwrap();
    let timer = queues.enemy_registration_remaining();
    assert_eq!(queues.cancel_unstarted(), before);
    assert!(queues.skills().is_empty());
    assert_eq!(queues.enemy_registration_remaining(), timer);
    assert_eq!(queues.panels(), &[Panel::DamageDouble; PANEL_COUNT]);
    assert!(queues.pop_normal(&mut random).is_err());
    assert_eq!(random.state(), 42);
    queues.finish_skill();
    queues.next_wave();
    assert!(queues.normal().is_empty());
    assert!(queues.skills().is_empty());
    assert_eq!(queues.panels(), &[Panel::DamageDouble; PANEL_COUNT]);
    queues
        .enqueue_ready(&candidates, true, &mut random)
        .unwrap();
    assert_eq!(
        queues
            .start_normal(NormalReadiness::Waiting, &mut random)
            .unwrap(),
        NormalStart::Waiting
    );
    assert_eq!(queues.next_normal(), Some((3, Side::Ally)));
    assert_eq!(random.state(), 42);
    assert_eq!(
        queues
            .start_normal(NormalReadiness::Incapacitated, &mut random)
            .unwrap(),
        NormalStart::Discarded { instance_id: 3 }
    );
    assert_eq!(queues.next_normal(), None);
    let mut expected = Random::from_state(42);
    assert_eq!(queues.panels()[4], Panel::draw(&mut expected));
    assert_eq!(random.state(), expected.state());
    assert_eq!(
        advance_wait(2.0, 0.25, 4).unwrap().to_bits(),
        1.0_f32.to_bits()
    );
}

#[test]
fn tied_initial_scores_and_rewait_follow_the_queue_clock() {
    let mut random = Random::from_state(42);
    let mut first = Timing::new(3, 3).unwrap();
    let mut second = Timing::new(3, 3).unwrap();
    order::initialize(
        &mut [
            InitialActor {
                timing: &mut first,
                attack: 100.,
                defense: 100.,
                base_attack: 100.,
            },
            InitialActor {
                timing: &mut second,
                attack: 100.,
                defense: 100.,
                base_attack: 100.,
            },
        ],
        false,
        &mut random,
    )
    .unwrap();
    assert_eq!(first.score, second.score);
    assert_eq!((first.remaining, second.remaining), (0., 1.));
    let mut random = Random::from_state(42);
    assert_eq!(
        order::rewait(3, 8, 100., &mut random).unwrap().to_bits(),
        8.4_f32.to_bits()
    );
    assert_eq!(random.state(), 10_481_999_410_520_546_993);
    second.advance(0.25, 4, true, true, false, 100.).unwrap();
    assert_eq!(second.remaining, 1.);
    second.advance(0.25, 4, true, false, false, 100.).unwrap();
    assert_eq!((second.remaining, second.maximum), (0., 0.));
}

#[test]
fn wave_initialization_draws_in_slot_order_for_living_actors() {
    fn actor(slot: u8, hp: f32, timing: &mut Timing) -> WaveActor<'_> {
        WaveActor {
            formation_slot: slot,
            hp,
            input: InitialActor {
                timing,
                attack: 100.,
                defense: 100.,
                base_attack: 100.,
            },
        }
    }
    let mut lower_slot = Timing::new(3, 3).unwrap();
    let mut higher_slot = Timing::new(3, 3).unwrap();
    let mut defeated = Timing::new(3, 3).unwrap();
    let mut actual = Random::from_state(42);
    let mut expected = actual.clone();
    expected.next_bounded(4);
    expected.next_bounded(4);
    order::initialize_wave(
        &mut [],
        &mut [
            actor(5, 10., &mut higher_slot),
            actor(2, 0., &mut defeated),
            actor(1, 10., &mut lower_slot),
        ],
        true,
        &mut actual,
    )
    .unwrap();
    assert_eq!(actual.state(), expected.state());
    assert_eq!(
        (lower_slot.remaining, higher_slot.remaining, defeated.score),
        (1., 2., 0.)
    );
}

#[test]
fn quest_normal_turn_rewaits_before_natural_release_and_skips_interrupts() {
    use game_logic::{
        model::*,
        pseudorandom::Random,
        quest::{
            order::{self, Timing},
            turn::{self, ActionEnd},
        },
    };
    let mut random = Random::from_state(42);
    let mut actors = [CharacterBattle {
        hp: HitPoints {
            max_hp: 100.,
            current_hp: 100.,
        },
        status_abnormalities: vec![StatusAbnormalityState {
            status_id: StatusAbnormalityID::Blindness,
            elapsed_turns: 6,
            poison_cycle_turns: 0,
            poison_strength_permille: 0,
        }],
        ..Default::default()
    }];
    let mut timing = [Timing::new(3, 3).unwrap()];
    let mut turns = [0];
    assert!(
        turn::begin_update(
            ActionEnd::Interrupt,
            false,
            &mut actors,
            &mut timing,
            &mut turns,
            &mut random
        )
        .unwrap()
        .is_none()
    );
    let end = ActionEnd::Normal {
        actor: 0,
        base_attack: 100.,
    };
    assert!(
        turn::begin_update(end, true, &mut actors, &mut timing, &mut turns, &mut random)
            .unwrap()
            .is_none()
    );
    assert_eq!(random.state(), 42);
    assert_eq!(turns, [0]);
    let mut expected = random.clone();
    let wait = order::rewait(3, 1, 100., &mut expected).unwrap();
    let releases = expected.next_bounded(100) < 40;
    let updates = turn::begin_update(
        end,
        false,
        &mut actors,
        &mut timing,
        &mut turns,
        &mut random,
    )
    .unwrap()
    .unwrap();
    assert_eq!(timing[0].remaining.to_bits(), wait.to_bits());
    assert_eq!(updates[0].released, releases);
    assert_eq!(random.state(), expected.state());
    assert_eq!(turns, [1]);
}
