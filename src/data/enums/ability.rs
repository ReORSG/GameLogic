wire_enum! {
    AbilityAvoidanceType {
        NormalAttack = 0,
        StatusAbnormality = 1,
    }
}

wire_enum! {
    AbilityEffectID {
        Buff = 0,
        Debuff = 1,
        Avoidance = 2,
        Counter = 3,
        AvoidanceDisable = 4,
        CounterDisable = 5,
        StatusAbnormalityAttack = 6,
        DamageIncrease = 7,
        FixedDamageIncrease = 8,
        Heal = 9,
        Cover = 10,
        DrawAggro = 11,
        Pursuit = 12,
        DefenseIgnore = 13,
        TargetHpLowPriority = 14,
        TargetDefenseDownPriority = 15,
        DrawAggroIgnore = 16,
        AvoidanceCounter = 17,
        SurviveAtOneHp = 18,
        IncapacitatedAllyCountStatCorrection = 19,
        CastleBreakDamageIncrease = 20,
    }
}

wire_enum! {
    AbilityTarget {
        None = 0,
        SelfTarget = 1,
        AllySingle = 2,
        AllyAll = 3,
        EnemySingle = 4,
        EnemyAll = 5,
    }
}

wire_enum! {
    AbilityConditionID {
        BattleStart = 0,
        Incapacitated = 1,
        NormalAttack = 2,
        EveryNTurns = 3,
        Attacked = 4,
        HpAtOrBelowThreshold = 5,
        CastleBreak = 6,
        HpFullNormalAttack = 7,
        SingleTargetNormalAttack = 8,
        SkillAttack = 9,
        AllyAttack = 10,
        AllyHpAtOrBelowThresholdAttacked = 11,
        EnemyNormalAttackTargeting = 12,
        LethalDamage = 13,
        StatusAbnormalityApplication = 14,
        TargetHpAtOrBelowThresholdNormalAttack = 15,
        AllyIncapacitated = 16,
    }
}

wire_enum! {
    AbilityTurnTiming {
        TurnStart = 0,
        BeforeAction = 1,
        AfterAction = 2,
        TurnEnd = 3,
    }
}
