use crate::draw::{Drawer, Region};
use crate::reading::{Spot, Unit};
use serde_json::{Value, json};

fn number(from: &Value, key: &str) -> f32 {
    from[key].as_f64().unwrap_or(0.0) as f32
}

pub fn page_of(from: &Value) -> usize {
    from["page"].as_u64().unwrap_or(0) as usize
}

fn spot(from: &Value) -> Spot {
    Spot {
        page: page_of(from),
        x: number(from, "x"),
        y: number(from, "y"),
    }
}

fn region(from: &Value) -> Option<Region> {
    let part = from.as_array()?;
    let at = |place: usize| part.get(place).and_then(Value::as_u64).unwrap_or(0) as u32;
    Some(Region {
        x: at(0),
        y: at(1),
        width: at(2).max(1),
        height: at(3).max(1),
    })
}

pub fn question(asked: &str) -> Result<Value, String> {
    serde_json::from_str(asked).map_err(|error| error.to_string())
}

impl Drawer {
    pub fn ask(&mut self, asked: &str) -> Result<String, String> {
        let asked = question(asked)?;
        let page = page_of(&asked);
        let flag = |key: &str| asked[key].as_bool().unwrap_or(false);
        let answer = match asked["ask"].as_str().unwrap_or_default() {
            "select" => {
                let unit = Unit::named(asked["unit"].as_str().unwrap_or_default());
                self.select(spot(&asked["from"]), spot(&asked["to"]), unit)?
            }
            "read" => json!(self.read(page)?),
            "over" => json!(self.over_text(spot(&asked))?),
            "find" => {
                let words = asked["words"].as_str().unwrap_or_default();
                self.find(page, words, flag("exact"), flag("whole"))?
            }
            other => return Err(format!("unknown question {other}")),
        };
        Ok(answer.to_string())
    }

    pub fn picture(&mut self, asked: &str) -> Result<Vec<u8>, String> {
        let asked = question(asked)?;
        let scale = asked["scale"].as_f64().unwrap_or(1.0) as f32;
        let quick = asked["quick"].as_bool().unwrap_or(false);
        let drawn = self.draw(page_of(&asked), scale, region(&asked["region"]), quick)?;
        let mut packed = Vec::with_capacity(drawn.pixels.len() + 8);
        packed.extend_from_slice(&drawn.width.to_le_bytes());
        packed.extend_from_slice(&drawn.height.to_le_bytes());
        packed.extend_from_slice(&drawn.pixels);
        Ok(packed)
    }
}
