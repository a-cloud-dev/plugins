use std::collections::HashMap;

use super::kinds::{Kinds, LOWEST};
use super::sheet::Sheet;
use super::stages::plain_name;

const MOST_NAMES: usize = 50;
const MOST_STEPS: usize = 4;

#[acloud::data]
#[derive(Clone)]
pub struct TypeChoice {
    pub name: String,
    pub level: i32,
}

struct Tree {
    above: Vec<Option<usize>>,
    height: Vec<usize>,
}

impl Tree {
    fn of(kinds: &Kinds, sheet: &Sheet) -> Self {
        let rows = 0..sheet.rows.len();
        let above: Vec<Option<usize>> = rows
            .map(|row| kinds.row_of(sheet, row).filter(|above| *above != row))
            .collect();
        let mut height = vec![0; above.len()];
        for row in 0..above.len() {
            for (step, over) in steps(&above, row).enumerate() {
                height[over] = height[over].max(step + 1);
            }
        }
        Self { above, height }
    }
}

fn steps(above: &[Option<usize>], row: usize) -> impl Iterator<Item = usize> {
    std::iter::successors(above[row], |over| above[*over]).take(MOST_STEPS)
}

fn guessed(kinds: &Kinds, sheet: &Sheet, tree: &Tree, name: &str) -> i32 {
    let is_named = |row: &usize| plain_name(sheet.read(*row, "type")) == name;
    let level = |row: usize| kinds.level_named(sheet.read(row, "type"));
    let rows: Vec<usize> = (0..sheet.rows.len()).filter(is_named).collect();
    let below = (0..sheet.rows.len()).filter(|row| tree.above[*row].is_some_and(|r| is_named(&r)));
    if let Some(level) = below.filter_map(level).filter(|level| *level > 0).min() {
        return level - 1;
    }
    let mut over = rows.iter().filter_map(|row| tree.above[*row]);
    if let Some(level) = over.find_map(level) {
        return (level + 1).min(LOWEST);
    }
    let depth = |row: &usize| steps(&tree.above, *row).count();
    let depth = rows.iter().map(depth).max().unwrap_or(0);
    let height = rows.iter().map(|row| tree.height[*row]).max().unwrap_or(0);
    match (depth, depth + height) {
        (depth, 2..) => i32::try_from(depth).unwrap_or(LOWEST).min(LOWEST),
        (1, _) => LOWEST,
        _ => 1,
    }
}

pub fn unknown(kinds: &Kinds, sheet: &Sheet, chosen: &[TypeChoice]) -> Vec<TypeChoice> {
    let mut names: Vec<&str> = Vec::new();
    let mut seen: HashMap<String, ()> = HashMap::new();
    for row in 0..sheet.rows.len() {
        let name = sheet.read(row, "type");
        if names.len() < MOST_NAMES
            && !kinds.is_known(name)
            && seen.insert(plain_name(name), ()).is_none()
        {
            names.push(name);
        }
    }
    if names.is_empty() || !sheet.is_lenient() {
        return Vec::new();
    }
    let tree = Tree::of(kinds, sheet);
    let level = |name: &str| {
        let choice = chosen.iter().find(|choice| choice.name == name);
        choice.map(|choice| choice.level.clamp(0, LOWEST))
    };
    let choice = |name: &str| TypeChoice {
        name: name.to_owned(),
        level: level(name).unwrap_or_else(|| guessed(kinds, sheet, &tree, &plain_name(name))),
    };
    names.into_iter().map(choice).collect()
}
