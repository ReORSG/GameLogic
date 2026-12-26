mod damage;
mod drops;
mod normal_attack;
mod queue;
mod skills;
mod status;
mod targeting;
mod waves;

use game_logic::{pseudorandom::Random, quest::Combo};

#[test]
fn fixed_state_random_matches_pcg_transition() {
    let mut random = Random::from_state(42);
    // PCG's independently specified transition from state 42, modulo 2^64.
    assert_eq!(random.next_u32(), 0);
    assert_eq!(random.state(), 10_481_999_410_520_546_993);
}

#[test]
fn combo_caps_and_resets_on_wave_change_or_enemy_action() {
    let mut combo = Combo::default();
    for expected in [
        1.0_f32, 1.1, 1.2, 1.3, 1.4, 1.5, 1.6, 1.7, 1.8, 1.9, 2.1, 2.2, 2.3, 2.4, 2.5, 2.6, 2.7,
        2.8, 2.9, 3.0, 3.0,
    ] {
        assert_eq!(combo.normal_ally_hit().to_bits(), expected.to_bits());
    }
    assert_eq!(combo.value(), 20);
    combo.next_wave();
    assert_eq!(combo.value(), 0);
    combo.normal_ally_hit();
    combo.enemy_action_started();
    assert_eq!(combo.multiplier().to_bits(), 1.0_f32.to_bits());
}

#[test]
fn packed_reference_boundaries() {
    use game_logic::tactics::packed::Reference;
    let reference = Reference {
        tactics_id: 1000,
        effect_index: 2,
        stage: 5,
        side: 1,
        consumed: true,
    };
    assert_eq!(reference.encode().unwrap(), 0x550203e8);
    assert_eq!(Reference::decode(0x550203e8).unwrap(), reference);
    for invalid in [0, 0x80000001, 0x06000001, 0x21000001] {
        assert!(Reference::decode(invalid).is_err());
    }
}

#[test]
fn character_id_validates_the_decimal_components_and_groups_party_variants() {
    use game_logic::data::character_id::{
        CharacterFlag, CharacterId, validate_distinct_characters,
    };
    for id in [1_234, 11_234, 21_234, 1_301_234, 901_234, 9_929_999] {
        let parsed = CharacterId::try_from(id).unwrap();
        assert_eq!(parsed.value(), id);
    }
    for id in [999, 31_234, 9_930_000, 10_001_234, u32::MAX] {
        assert!(CharacterId::try_from(id).is_err());
    }
    let variant = CharacterId::compose(13, CharacterFlag::Shingi, 1_234).unwrap();
    assert_eq!(variant.value(), 1_311_234);
    assert_eq!(variant.base(), 1_234);
    assert!(variant.validate_bp(13).is_ok());
    assert!(variant.validate_bp(12).is_err());
    assert!(
        CharacterId::try_from(1_234)
            .unwrap()
            .validate_bp(42)
            .is_ok()
    );
    assert!(validate_distinct_characters([1_234, 11_234]).is_err());
    assert!(validate_distinct_characters([1_234, 11_235]).is_ok());
}
