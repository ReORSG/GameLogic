use game_logic::{
    model::*,
    pseudorandom::Random,
    quest::{gauge, healing, queue::Side, status},
};

#[test]
fn normal_combo_and_damage_flags_change_gauge_gain() {
    assert_eq!(
        [3, 4, 5, 6, 9, 10].map(|n| gauge::normal_hit(Side::Ally, n)),
        [10, 12, 12, 16, 16, 20]
    );
    assert_eq!(gauge::consume(150, false), 50);
    assert_eq!(gauge::consume(200, true), 0);
    assert_eq!(gauge::damage_received(Side::Ally, 32, 0.5), 20);
    assert_eq!(gauge::damage_received(Side::Ally, 2, 10.), 0);
}

#[test]
fn full_healing_does_not_draw_a_target() {
    let mut random = Random::from_state(42);
    let mut hp = HitPoints {
        max_hp: 100.,
        current_hp: 0.5,
    };
    healing::heal(&mut hp, 98.75).unwrap();
    assert_eq!(hp.current_hp, 99.25);
    healing::heal(&mut hp, 0.25).unwrap();
    assert_eq!(hp.current_hp, 100.);
    let before = random.state();
    assert_eq!(
        healing::most_damaged(&[(1, hp)], &mut random).unwrap(),
        None
    );
    assert_eq!(random.state(), before);
}

#[test]
fn poison_applies_once_and_expires_without_random_draws() {
    let mut random = Random::from_state(42);
    let before = random.state();
    let mut actor = CharacterBattle {
        hp: HitPoints {
            current_hp: 100.,
            max_hp: 100.,
        },
        ..Default::default()
    };
    assert!(status::apply(&mut actor, StatusAbnormalityID::Poison));
    assert!(!status::apply(&mut actor, StatusAbnormalityID::Poison));
    actor.status_abnormalities[0].poison_cycle_turns = 2;
    let update = status::update_turn(std::slice::from_mut(&mut actor), &mut random).unwrap();
    assert_eq!(update[0].poison_damage, 10.);
    let mut weakened = actor.clone();
    let mut pending = update[0].clone();
    weakened.hp.current_hp = 2.5;
    assert_eq!(
        status::resolve_poison(&mut weakened, &mut pending.clone(), true).unwrap(),
        None
    );
    let hit = status::resolve_poison(&mut weakened, &mut pending, false)
        .unwrap()
        .unwrap();
    assert_eq!(hit.damage, 2.5);
    assert!(hit.knocked_out);
    assert_eq!(weakened.hp.current_hp, 0.0);
    assert_eq!(
        status::resolve_poison(&mut weakened, &mut pending, false).unwrap(),
        None
    );
    assert_eq!(actor.hp.current_hp, 100.);
    assert_eq!(random.state(), before);
    actor.status_abnormalities[0].poison_cycle_turns = 11;
    let update = status::update_turn(std::slice::from_mut(&mut actor), &mut random).unwrap();
    assert!(update[0].released);
    assert_eq!(update[0].poison_damage, 0.);
    assert!(actor.status_abnormalities.is_empty());
    assert_eq!(random.state(), before);
}
