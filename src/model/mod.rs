pub mod background;
pub mod compendium;
pub mod class;
pub mod feat;
pub mod item;
pub mod monster;
pub mod race;
pub mod spell;

struct DiceThrow{
    number_of_dice: u8,
    die_type: u8,
    modifier: i8,
}

enum Skill {
    Strength,
    Dexterity,
    Constitution,
    Intelligence,
    Wisdom,
    Charisma,
    Acrobatics,
    AnimalHandling,
    Arcana,
    Athletics,
    Deception,
    History,
    Insight,
    Intimidation,
    Investigation,
    Medicine,
    Nature,
    Perception,
    Performance,
    Persuasion,
    Religion,
    SleightOfHand,
    Stealth,
    Survival,
}

struct Counter{
    name: String,
    max_value: i32,
    current_value: i32,
}

enum Reset {
    ShortRest,
    LongRest,
}

enum DamageType{
    Slashing,
    Piercing,
    Bludgeoning,
    Fire,
    Cold,
    Lightning,
    Thunder,
    Acid,
    Poison,
    Necrotic,
    Radiant,
    Psychic,
    Force,
}


struct Modifier{
    category: String,
    modifier: String,
}

enum TimeAction{
    Action,
    BonusAction,
    Reaction,
    Special,
}

enum EntitySize{
    Tiny,
    Small,
    Medium,
    Large,
    Huge,
    Gargantuan,
}

enum Alignment{
    LawfulGood,
    NeutralGood,
    ChaoticGood,
    LawfulNeutral,
    TrueNeutral,
    ChaoticNeutral,
    LawfulEvil,
    NeutralEvil,
    ChaoticEvil,
}

enum Condition{
    Blinded,
    Charmed,
    Deafened,
    Frightened,
    Grappled,
    Incapacitated,
    Invisible,
    Paralyzed,
    Petrified,
    Poisoned,
    Prone,
    Restrained,
    Stunned,
    Unconscious,
}

struct HP{
    average: u16,
    dice_throw: DiceThrow,
}

struct SkillBonus{
    skill: Skill,
    modifier: i8,
}

struct Trait{
    name: String,
    text: Vec<String>,
}