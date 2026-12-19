wire_enum! {
    StatusAbnormalityID {
        Poison = 0,
        Blindness = 1,
        Silence = 2,
        RangeAttackDisabled = 3,
        Coma = 4,
    }
}

wire_enum! {
    BuffDebuffState {
        None = 0,
        Buff = 1,
        Debuff = 2,
        BuffDebuff = 3,
    }
}
