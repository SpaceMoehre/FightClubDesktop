use crate::model::{background::Background, class::Class, feat::Feat, item::Item, monster::Monster, spell::Spell};

struct Compendium {
    backgrounds: Vec<Background>,
    classes: Vec<Class>,
    feats: Vec<Feat>,
    items: Vec<Item>,
    monsters: Vec<Monster>,
    spells: Vec<Spell>,
}