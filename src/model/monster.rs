use crate::model::{Alignment, Condition, DamageType, EntitySize, HP, SkillBonus, Trait};

pub struct Monster {
    name: String,
    size: EntitySize,
    monster_type: String,
    alignment: Alignment,
    ac: u8,
    hp: HP,
    speed: String,
    initiative: i8,
    str: u8,
    dex: u8,
    con: u8,
    int: u8,
    wis: u8,
    cha: u8,
    saving_throws: Vec<SkillBonus>,
    skills: Vec<SkillBonus>,
    resistances: Vec<DamageType>,
    immunities: Vec<DamageType>,
    condition_immunities: Vec<Condition>,
    senses: String,
    passive_perception: u8,
    languages: String,
    cr: String,
    traits: Vec<Trait>,
    actions: Vec<MonsterAction>,
    reactions: Vec<MonsterReaction>,
    environment: String,
}

struct MonsterAction{
    name: String,
    text: Vec<String>,
    attack: String,
}

struct MonsterReaction{
    name: String,
    text: Vec<String>,
}