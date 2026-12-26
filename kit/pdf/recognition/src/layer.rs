use pdfcraft_fonts::{TextPlan, helvetica_width, literal, win_ansi};

use crate::PlacedWord;

const HELVETICA: &str = "PCHelv";
const BOX_EM: f64 = 0.93;
const DESCENT: f64 = 0.21;
const CAP_HEIGHT: f64 = 0.718;
const X_HEIGHT: f64 = 0.523;

struct Run {
    font: String,
    codes: Vec<u8>,
    start: f64,
}

struct Runs {
    each: Vec<Run>,
    width: f64,
    planned: bool,
}

impl Runs {
    fn of(plan: &TextPlan, word: usize, text: &str) -> Self {
        Self::planned(plan, word).unwrap_or_else(|| Self {
            each: vec![Run {
                font: HELVETICA.into(),
                codes: win_ansi(text),
                start: 0.0,
            }],
            width: helvetica_width(text, 1.0),
            planned: false,
        })
    }

    fn planned(plan: &TextPlan, word: usize) -> Option<Self> {
        let encoding = plan.encoding(word);
        if encoding.is_empty() || !plan.registered(encoding) {
            return None;
        }
        let mut each: Vec<Run> = Vec::new();
        let mut width = 0.0;
        for &(at, code) in encoding {
            let font = plan.fonts.get(at)?.name.as_str();
            match each.last_mut() {
                Some(last) if last.font == font => last.codes.push(code),
                _ => each.push(Run {
                    font: font.into(),
                    codes: vec![code],
                    start: width,
                }),
            }
            width += plan.advance(at, code);
        }
        (width.is_finite() && width > 0.0).then_some(Self {
            each,
            width,
            planned: true,
        })
    }
}

struct Pen {
    out: Vec<u8>,
    font: String,
    size: f64,
}

impl Pen {
    fn down(mode: u8) -> Self {
        Self {
            out: format!("/OCR BMC\nq\nBT\n{mode} Tr\n/{HELVETICA} 1 Tf\n").into_bytes(),
            font: HELVETICA.into(),
            size: 1.0,
        }
    }

    fn say(&mut self, words: &str) {
        self.out.extend_from_slice(words.as_bytes());
    }

    fn write(&mut self, runs: &Runs, size: f64, axes: [f64; 4], from: [f64; 2], across: [f64; 2]) {
        for run in &runs.each {
            if self.font != run.font || self.size != size {
                self.say(&format!("/{} {} Tf ", run.font, num(size)));
                self.font.clone_from(&run.font);
                self.size = size;
            }
            let share = run.start / runs.width;
            let at = [from[0] + across[0] * share, from[1] + across[1] * share];
            let matrix: Vec<String> = axes.iter().chain(&at).map(|value| num(*value)).collect();
            self.say(&matrix.join(" "));
            self.say(" Tm ");
            self.out.extend(literal(&run.codes));
            self.say(" Tj\n");
        }
    }

    fn up(mut self) -> Vec<u8> {
        self.say("ET\nQ\nEMC\n");
        self.out
    }
}

fn num(value: f64) -> String {
    let written = format!("{:.4}", if value.abs() < 1e-9 { 0.0 } else { value });
    let short = written.trim_end_matches('0').trim_end_matches('.');
    if short == "-0" {
        "0".into()
    } else {
        short.into()
    }
}

fn ink(text: &str) -> (f64, f64) {
    if !text.chars().any(char::is_alphanumeric) {
        return (BOX_EM - DESCENT, -DESCENT);
    }
    let tall = text.chars().any(|c| {
        c.is_uppercase()
            || c.is_ascii_digit()
            || "bdfhijklt!?/\\()[]{}|'\"#$%&@".contains(c)
            || (c.is_alphabetic() && !c.is_ascii())
    });
    let low = text.chars().any(|c| "gjpqy()[]{}|_".contains(c));
    (
        if tall { CAP_HEIGHT } else { X_HEIGHT },
        if low { -DESCENT } else { 0.0 },
    )
}

fn sides(word: &PlacedWord) -> Option<(f64, f64)> {
    let across = word.across[0].hypot(word.across[1]);
    let height = word.up[0].hypot(word.up[1]);
    let fits = |side: f64| side.is_finite() && side > 0.0;
    let placed = word.origin.iter().all(|value| value.is_finite());
    (fits(across) && fits(height) && placed).then_some((across, height))
}

pub fn visible_text_layer(words: &[PlacedWord], plan: &TextPlan) -> Vec<u8> {
    visible_text_layer_at(words, plan, 0)
}

pub fn visible_text_layer_at(words: &[PlacedWord], plan: &TextPlan, offset: usize) -> Vec<u8> {
    let mut pen = Pen::down(0);
    for (at, word) in words.iter().enumerate() {
        let Some((across, height)) = sides(word) else {
            continue;
        };
        let size = height / BOX_EM;
        let runs = Runs::of(plan, offset.saturating_add(at), &word.text);
        let natural = runs.width * size;
        if natural.is_nan() || natural <= 0.0 {
            continue;
        }
        let along = [word.across[0] / across, word.across[1] / across];
        let up = [word.up[0] / height, word.up[1] / height];
        let from = [
            word.origin[0] + up[0] * DESCENT * size,
            word.origin[1] + up[1] * DESCENT * size,
        ];
        pen.say(&format!("{} Tz ", num((across / natural * 100.0).max(1.0))));
        let axes = [along[0], along[1], up[0], up[1]];
        pen.write(&runs, size, axes, from, word.across);
    }
    pen.up()
}

pub fn text_layer(words: &[PlacedWord], plan: &TextPlan) -> Vec<u8> {
    let mut pen = Pen::down(3);
    for (at, word) in words.iter().enumerate() {
        let runs = Runs::of(plan, at, &word.text);
        if sides(word).is_none() || runs.width <= 0.0 {
            continue;
        }
        let (top, bottom) = if runs.planned {
            (BOX_EM - DESCENT, -DESCENT)
        } else {
            ink(&word.text)
        };
        let em = [word.up[0] / (top - bottom), word.up[1] / (top - bottom)];
        let from = [
            word.origin[0] - em[0] * bottom,
            word.origin[1] - em[1] * bottom,
        ];
        let axes = [
            word.across[0] / runs.width,
            word.across[1] / runs.width,
            em[0],
            em[1],
        ];
        pen.write(&runs, 1.0, axes, from, word.across);
    }
    pen.up()
}
