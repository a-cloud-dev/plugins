#[derive(Default)]
pub struct Lists {
    open: Vec<&'static str>,
    pub out: String,
}

impl Lists {
    pub fn close_to(&mut self, depth: usize) {
        while self.open.len() > depth {
            let end = self.open.pop().unwrap_or_default();
            self.out.push_str(&format!("</li></{end}>"));
        }
    }

    pub fn item(&mut self, level: usize, is_numbered: bool, is_task: bool, inside: &str) {
        let kind = if is_numbered { "ol" } else { "ul" };
        self.close_to(level + 1);
        if self.open.len() == level + 1 && self.open.last() != Some(&kind) {
            self.close_to(level);
        } else if self.open.len() == level + 1 {
            self.out.push_str("</li>");
        }
        while self.open.len() <= level {
            let kind = if self.open.len() == level { kind } else { "ul" };
            let class = if is_task { " class=\"tasks\"" } else { "" };
            let missing = if self.open.len() == level { "" } else { "<li>" };
            self.out.push_str(&format!("<{kind}{class}>{missing}"));
            self.open.push(kind);
        }
        self.out.push_str(&format!("<li>{inside}"));
    }

    pub fn block(&mut self, text: &str) {
        self.close_to(0);
        self.out.push_str(text);
    }

    pub fn finish(mut self) -> String {
        self.close_to(0);
        self.out
    }
}
