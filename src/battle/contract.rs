use crate::{
    formation::{Correction, Position},
    model::{CharacterBattle, StatusAbnormalityID},
};

pub const ATTACKING_SIDE: u8 = 0;
pub const DEFENDING_SIDE: u8 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Arena,
    GuildBattle,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Combatant {
    pub character: CharacterBattle,
    /// 0: requesting/attacking party, 1: defending party.
    pub side: u8,
    pub guild_id: u64,
    pub position: Position,
    pub formation: Correction,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    Action {
        actor: usize,
    },
    Skill {
        actor: usize,
        skill_id: u32,
    },
    Ability {
        actor: usize,
        ability_id: u32,
    },
    Damage {
        actor: usize,
        target: usize,
        amount: f32,
    },
    Heal {
        actor: usize,
        target: usize,
        amount: f32,
    },
    Status {
        actor: usize,
        target: usize,
        status: StatusAbnormalityID,
    },
    Avoided {
        actor: usize,
        target: usize,
    },
    ForcedTurn,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Turn {
    pub number: u32,
    pub actor: Option<usize>,
    pub events: Vec<Event>,
}
