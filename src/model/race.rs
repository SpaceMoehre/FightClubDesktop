use crate::model::{EntitySize, Skill, SkillBonus, Trait};

pub struct Race{
    name: String,
    size: EntitySize,
    speed: u8,
    abilities: Option<Vec<SkillBonus>>,
    proficiency: Option<Vec<Skill>>,
    spell_ability: Option<Skill>,
    traits: Vec<Trait>,
}