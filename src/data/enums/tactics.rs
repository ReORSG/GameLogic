wire_enum! {
    TacticsEffectID {
        AttackCorrection = 0,
        DefenseCorrection = 1,
        SpeedCorrection = 2,
        ScoreCorrection = 3,
        CastleDefenseCorrection = 4,
        ScoreLimitCorrection = 5,
        MaxTpCorrection = 6,
        BpRecovery = 7,
        HpRecovery = 8,
        AssaultCastleBreakRateCorrection = 9,
        BattleSpecial = 10,
        OpponentSortieSelectionRateCorrection = 11,
    }
}

wire_enum! {
    TacticsHpRecoveryType {
        IncapacitatedFull = 0,
        PositiveHpRate = 1,
    }
}

wire_enum! {
    TacticsBattleSpecialType {
        Accelerator = 0,
        Assault = 1,
        Erase = 2,
        Ace = 3,
        Exterlize = 4,
        ExDrive = 5,
        EdgeNote = 6,
        Elysion = 7,
        EnderBreak = 8,
        Oracle = 9,
        Oratorio = 10,
        Curse = 11,
        Counter = 12,
        CastleWeakness = 13,
        CastleVeil = 14,
        Claustrum = 15,
        GravityAssault = 16,
        CleverNote = 17,
        Juggernaut = 18,
        Shadow = 19,
        Stealth = 20,
        Stream = 21,
        Slasher = 22,
        SlowRate = 23,
        Tarantella = 24,
        DivineActive = 25,
        DivineEtoile = 26,
        DivineThrust = 27,
        DivineRapid = 28,
        Berserk = 29,
        Hide = 30,
        Panzer = 31,
        Heal = 32,
        Phalanx = 33,
        ForceOfWish = 34,
        ForceOfPlay = 35,
        Fortress = 36,
        Blitz = 37,
        Provoke = 38,
        PointRise = 39,
        Menace = 40,
        Rampage = 41,
        Revive = 42,
        Recontract = 43,
        Resurrection = 44,
        RectNote = 45,
        WiseNote = 46,
        AssaultOrder = 47,
        AceOrder = 48,
        ShadowOrder = 49,
    }
}

wire_enum! {
    TacticsBattleSpecialTrigger {
        None = 0,
        Battle = 1,
        EnemyAnnihilated = 2,
        CastleBreak = 3,
        AssaultCastleBreak = 4,
        Interception = 5,
    }
}

wire_enum! {
    TacticsTarget {
        SelfParty = 0,
        OpponentParty = 1,
        AllyGuild = 2,
        EnemyGuild = 3,
        CastleBreak = 4,
    }
}

wire_enum! {
    TacticsUseCondition {
        None = 0,
        AllAnnihilated = 1,
    }
}

wire_enum! {
    TacticsEndType {
        Duration = 0,
        Count = 1,
        OnActivation = 2,
    }
}

wire_enum! {
    TacticsCountConsumeTrigger {
        CastleBreak = 0,
        Annihilation = 1,
        AnnihilationAllEnemies = 2,
        Sortie = 3,
    }
}

wire_enum! {
    TacticsCategory {
        Buff = 0,
        Debuff = 1,
        ScoreUp = 2,
        Heal = 3,
        Special = 4,
    }
}
