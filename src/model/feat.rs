use crate::model::Modifier;

pub struct Feat {
    name: String,
    prerequisite: String,
    text: Vec<String>,
    modifier: Option<Vec<Modifier>>,
}