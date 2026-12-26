//! Pure online guild-battle scoring. The server supplies the selected characters and resolved input.
use crate::{
    model::{CharacterAttribute, TacticsActiveEffectState},
    tactics::{self, EffectContext, Parameter},
};

const SCORE_LIMIT: f32 = 99_999.0;
pub fn normalized_score(value: f32) -> f32 {
    if value.is_finite() && value >= 0.0 {
        value
    } else {
        0.0
    }
}
fn limited_score(value: f32, limit: f32) -> f32 {
    if !value.is_finite() || limit.is_nan() {
        0.0
    } else {
        normalized_score(value.min(limit))
    }
}
pub fn guild_score(value: f32) -> u64 {
    // Saturating, truncated conversion of the normalized f32 score.
    normalized_score(value).trunc() as u64
}
pub fn annihilation_score(
    bp: u32,
    damage: u64,
    knocked_out: u32,
    pierce_count: u32,
    chain: u32,
    active: &[TacticsActiveEffectState],
    context: EffectContext,
) -> f32 {
    // Score = (2 * BP + 0.01 * actual HP loss + 500 * defeated count)
    //     * (1 + chain * 0.0005) * (1 + pierce count * 0.01 + integrated tactics).
    let basic = bp as f32 * 2.0;
    let damage = damage as f32 * 0.01;
    let knockout = knocked_out as f32 * 500.0;
    let correction = tactics::modifiers(
        active,
        &[Parameter::GuildBattleScore, Parameter::BattleScore],
        context,
    );
    let result = (basic + damage + knockout)
        * (1.0 + chain as f32 * 0.0005)
        * (1.0 + pierce_count as f32 * 0.01 + correction);
    limited_score(
        result,
        SCORE_LIMIT + tactics::score_limit_modifier(active, context),
    )
}
#[derive(Clone, Copy)]
pub struct CastleCharacter {
    pub bp: u16,
    pub attack: f32,
    pub attribute: CharacterAttribute,
    pub ability_attack: f32,
    pub ability_damage: f32,
    pub formation_attack: f32,
}
pub struct CastleInput<'a> {
    pub characters: &'a [CastleCharacter],
    pub enemy_average_defense: f32,
    pub enemy_castle_level: u32,
    pub chain: u32,
    pub active: &'a [TacticsActiveEffectState],
    pub own: EffectContext,
    pub enemy: EffectContext,
}
pub fn castle_break_score(input: CastleInput<'_>) -> f32 {
    let mut score = input
        .characters
        .iter()
        .map(|c| u32::from(c.bp))
        .sum::<u32>() as f32
        * 2.0;
    let castle_level = input.enemy_castle_level as f32
        + tactics::modifier(input.active, Parameter::CastleLevel, input.enemy);
    let defense = input.enemy_average_defense
        * (1.0 + tactics::modifier(input.active, Parameter::Defense, input.enemy));
    let attack_correction = tactics::modifier(input.active, Parameter::Attack, input.own);
    for c in input.characters {
        // Per character = max(0, (ATK with ability, formation, tactics - defense - castle Lv * 10)
        //     * (1 + ability damage correction)) * (1 + strike bonus).
        let attack = c.attack
            * (1.0 + c.ability_attack)
            * (1.0 + c.formation_attack)
            * (1.0 + attack_correction);
        let damage =
            ((attack - (defense + castle_level * 10.0)) * (1.0 + c.ability_damage)).max(0.0);
        let strike = if c.attribute == CharacterAttribute::Strike {
            0.375
        } else {
            0.0
        };
        score += damage * (1.0 + strike);
    }
    let parameters = if input.own.assault_castle_break {
        &[
            Parameter::GuildBattleScore,
            Parameter::CastleBreakScore,
            Parameter::AssaultCastleBreakScore,
        ][..]
    } else {
        &[Parameter::GuildBattleScore, Parameter::CastleBreakScore][..]
    };
    let modifier = tactics::modifiers(input.active, parameters, input.own);
    let result = score * (1.0 + input.chain as f32 * 0.0005) * (1.0 + modifier);
    limited_score(
        result,
        SCORE_LIMIT + tactics::score_limit_modifier(input.active, input.own),
    )
}
pub fn assault_probability(
    enemy_unavailable: u32,
    enemy_total: u32,
    ally_unavailable: u32,
    ally_total: u32,
    slash_count: u32,
    tactics_correction: f32,
) -> Result<f32, crate::Error> {
    if enemy_total == 0
        || ally_total == 0
        || enemy_unavailable > enemy_total
        || ally_unavailable > ally_total
    {
        return Err(crate::Error::InvalidValue("guild member count"));
    }
    // Probability = clamp(0.05 + (enemy unavailable ratio - ally unavailable ratio) * 0.2
    //     + slash count * 0.01 + tactics correction, 0, 1).
    let situation = (enemy_unavailable as f32 / enemy_total as f32
        - ally_unavailable as f32 / ally_total as f32)
        * 0.2;
    Ok((0.05 + situation + slash_count as f32 * 0.01 + tactics_correction).clamp(0.0, 1.0))
}
pub fn sortie_wait_micros(count: u32, pierce_count: u32) -> Result<u64, crate::Error> {
    if !(1..=5).contains(&count) || pierce_count > count {
        return Err(crate::Error::InvalidValue("sortie party count"));
    }
    // Wait = (5 + count - 0.5 * pierce count) seconds.
    Ok(5_000_000 + u64::from(count) * 1_000_000 - u64::from(pierce_count) * 500_000)
}
