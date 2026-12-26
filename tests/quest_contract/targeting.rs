#[test]
fn quest_target_board_keeps_every_occupied_hit_in_formation_order() {
    use game_logic::{
        formation::Position,
        model::CharacterAttribute,
        quest::targets::{HitTarget, Occupant, TargetBoard},
    };
    let board = TargetBoard::new(&[
        Occupant {
            instance_id: 7,
            occupied_slots: &[1, 2],
        },
        Occupant {
            instance_id: 3,
            occupied_slots: &[3],
        },
    ])
    .unwrap();
    let pos = |slot| Position::new(slot).unwrap();
    let result = board
        .normal_targets(CharacterAttribute::Slash, pos(1), None, false)
        .unwrap();
    assert_eq!(
        result,
        [
            HitTarget {
                slot: pos(3),
                instance_id: 3,
                first_for_instance: true
            },
            HitTarget {
                slot: pos(2),
                instance_id: 7,
                first_for_instance: true
            },
            HitTarget {
                slot: pos(1),
                instance_id: 7,
                first_for_instance: false
            },
        ]
    );
    let repeated = board.resolve_hits([pos(2), pos(2)]).unwrap();
    assert_eq!(repeated.len(), 2);
    assert!(!repeated[1].first_for_instance);
    let mut random = game_logic::pseudorandom::Random::from_state(42);
    let mut expected = random.clone();
    let count = 2 + expected.next_bounded(4);
    let expected_slots: Vec<_> = (0..count)
        .map(|_| {
            let slot = expected.next_bounded(3) + 1;
            expected.next_bounded(10_000);
            slot as u8
        })
        .collect();
    let mut slots = Vec::new();
    board
        .random_skill_hits(2, 5, &mut random, |_, hit, stream| {
            slots.push(hit.slot.value());
            stream.next_bounded(10_000);
            Ok(())
        })
        .unwrap();
    assert_eq!(slots, expected_slots);
    assert_eq!(random.state(), expected.state());
    let _ = expected.next_bounded(3);
    board
        .random_skill_hits(1, 1, &mut random, |_, _, _| Ok(()))
        .unwrap();
    assert_eq!(random.state(), expected.state());
    assert!(board.resolve_hits([pos(4)]).is_err());
}

#[test]
fn strike_target_selection_exposes_the_area_chosen_by_the_battle() {
    use game_logic::{
        formation::{Position, normal_target_selection, normal_targets},
        model::CharacterAttribute::Strike,
    };
    let pos = |slot| Position::new(slot).unwrap();
    let positions = [pos(1), pos(2), pos(4), pos(8)];
    let selection = normal_target_selection(Strike, pos(1), &positions, None, false);
    assert_eq!(selection.strike_origin, Some((1, 0)));
    assert_eq!(selection.indices, [1, 0, 2]);
    assert_eq!(
        normal_targets(Strike, pos(1), &positions, None, false),
        selection.indices
    );
    let single = normal_target_selection(Strike, pos(1), &positions, None, true);
    assert_eq!(single.indices, [0]);
    assert_eq!(single.strike_origin, None);
}
