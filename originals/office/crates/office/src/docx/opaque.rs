#[derive(Clone, Debug, Default)]
pub struct Opaques {
    items: Vec<String>,
}

impl Opaques {
    pub fn add(&mut self, xml: String) -> String {
        self.items.push(xml);
        format!("x{}", self.items.len())
    }

    pub fn get(&self, reference: &str) -> Option<&str> {
        let number: usize = reference.strip_prefix('x')?.parse().ok()?;
        self.items.get(number.checked_sub(1)?).map(String::as_str)
    }
}
