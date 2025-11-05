use crate::model::Skill;

pub struct Class{
    name: String,
    hit_die: u8,
    proficiency: Vec<Skill>,
    spell_ability: Option<Skill>,
    num_skills: u8,
    armor: String,
    weapons: String,
    tools: Option<String>,
    autolevels: Vec<AutoLevel>,
}

struct AutoLevel{
    level: u8,
    features: Vec<String>,
}

struct AutoLevelFeature{
    options: bool,
    name: String,
    text: Vec<String>,
}

