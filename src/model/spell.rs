use crate::model::TimeAction;

pub struct Spell{
    name: String,
    level:u8,
    school: SpellSchool,
    time: TimeAction,
    range: SpellRange,
    components: String,
    duration: String,
    concentration: bool,
    classes: String,
    text: Vec<String>,
}

enum SpellSchool{
    Abjuration,
    Conjuration,
    Divination,
    Enchantment,
    Evocation,
    Illusion,
    Necromancy,
    Transmutation,
}

enum SpellRange{
    SelfRange,
    Touch,
    Distance(u16),
}