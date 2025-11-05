use crate::model::{DiceThrow, Modifier};


enum Property {
    Finesse,
    Light,
    Heavy,
    TwoHanded,
    Versatile,
    Reach,
    Ammunition,
    Loading,
    Special,
}

enum ItemType{
    Ammunition,
    Gear,
    LightArmor,
    MediumArmor,
    Melee,
    Potion,
    Ranged,
    Scroll,
    Tool,
    Misc,
}


pub struct Item{
    name: String,
    detail: String,
    item_type: ItemType, //A
    weight: f32, //0.05
    value: f32, //0.05
    property: Option<Vec<Property>>, 
    text: String,
    dmg1: Option<DiceThrow>,
    dmg2: Option<DiceThrow>,
    dmg_type: Option<String>,
    range: Option<ItemRange>,
    roll: Option<Vec<DiceThrow>>,
    modifier: Option<Vec<Modifier>>
}

struct ItemRange{
    short_range: u16,
    long_range: u16,
}

