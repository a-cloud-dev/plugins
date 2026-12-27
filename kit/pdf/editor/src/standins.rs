use hayro_interpret::font::StandardFont;
use pdfcraft_cos::{Dict, Document, ObjRef, Object, SaveOptions, Stream, write_full};
use pdfcraft_fonts::{Std14, Std14Match, win_ansi_byte};
use read_fonts::ps::agl::name_to_char;
use read_fonts::ps::cff::CffFontRef;
use read_fonts::ps::encoding::PredefinedEncoding;
use read_fonts::types::GlyphId;
use std::collections::HashMap;
use std::sync::Arc;

const SLIGHT: f64 = 1.0;
const UNDEFINED: [u8; 6] = [127, 129, 141, 143, 144, 157];
const OWN_WIDTH: &[&str] = &[
    "Euro",
    "at",
    "guillemotleft",
    "guillemotright",
    "guilsinglleft",
    "guilsinglright",
];
const LOW: [u8; 94] = [
    1, 2, 202, 3, 4, 5, 119, 118, 117, 11, 12, 13, 14, 15, 16, 105, 17, 18, 19, 20, 21, 22, 23, 24,
    25, 26, 27, 28, 6, 7, 8, 9, 10, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44,
    45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68,
    69, 70, 71, 72, 73, 74, 203, 75, 204, 76, 77, 78, 79, 81, 82, 83, 84, 97, 98, 99, 100,
];
const HIGH: [u8; 94] = [
    101, 102, 103, 104, 106, 107, 108, 112, 111, 110, 109, 120, 121, 122, 123, 124, 125, 126, 127,
    128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143, 144, 145, 146,
    147, 148, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159, 160, 161, 163, 164, 196, 165,
    192, 166, 167, 168, 169, 170, 171, 172, 173, 162, 174, 175, 176, 177, 178, 179, 193, 180, 199,
    181, 200, 182, 0, 201, 183, 184, 197, 185, 194, 198, 186, 195, 187, 188, 189, 190, 191,
];

struct Glyph {
    name: String,
    wide: f64,
}

struct StandIn {
    face: Std14,
    bytes: Vec<u8>,
    glyphs: Vec<Glyph>,
}

fn program(face: Std14) -> Option<StandardFont> {
    Some(match face {
        Std14::Helvetica => StandardFont::Helvetica,
        Std14::HelveticaBold => StandardFont::HelveticaBold,
        Std14::HelveticaOblique => StandardFont::HelveticaOblique,
        Std14::HelveticaBoldOblique => StandardFont::HelveticaBoldOblique,
        Std14::TimesRoman => StandardFont::TimesRoman,
        Std14::TimesBold => StandardFont::TimesBold,
        Std14::TimesItalic => StandardFont::TimesItalic,
        Std14::TimesBoldItalic => StandardFont::TimesBoldItalic,
        Std14::Courier => StandardFont::Courier,
        Std14::CourierBold => StandardFont::CourierBold,
        Std14::CourierOblique => StandardFont::CourierOblique,
        Std14::CourierBoldOblique => StandardFont::CourierBoldOblique,
        Std14::ZapfDingbats => StandardFont::ZapfDingBats,
        Std14::Symbol => return None,
    })
}

fn glyphs(bytes: &[u8]) -> Option<Vec<Glyph>> {
    let font = CffFontRef::new_cff(bytes, 0, None).ok()?;
    let part = font.subfont(0, &[]).ok()?;
    let all = font.charset()?.iter().filter_map(|(at, name)| {
        let name = std::str::from_utf8(font.string(name)?).ok()?.to_owned();
        let wide = font.draw(&part, at, &[], None, &mut Nowhere).ok()??;
        (at != GlyphId::NOTDEF).then(|| Glyph {
            name,
            wide: f64::from(wide).round(),
        })
    });
    Some(all.collect())
}

struct Nowhere;

impl read_fonts::model::pen::OutlinePen for Nowhere {
    fn move_to(&mut self, _: f32, _: f32) {}
    fn line_to(&mut self, _: f32, _: f32) {}
    fn quad_to(&mut self, _: f32, _: f32, _: f32, _: f32) {}
    fn curve_to(&mut self, _: f32, _: f32, _: f32, _: f32, _: f32, _: f32) {}
    fn close(&mut self) {}
}

impl StandIn {
    fn of(face: Std14) -> Option<Self> {
        let (data, _) = program(face)?.get_font_data();
        let bytes = (*data).as_ref().to_vec();
        let glyphs = glyphs(&bytes)?;
        Some(Self {
            face,
            bytes,
            glyphs,
        })
    }

    fn named(&self, name: &str) -> Option<&Glyph> {
        let same = |held: &&Glyph| held.name == name;
        self.glyphs.iter().find(same).or_else(|| {
            let letter = name_to_char(name)?;
            self.glyphs
                .iter()
                .find(|held| name_to_char(&held.name) == Some(letter))
        })
    }

    fn western(&self, code: u8) -> Option<&Glyph> {
        let code = match code {
            0..32 => return None,
            code if UNDEFINED.contains(&code) => 149,
            160 => 32,
            173 => 45,
            code => code,
        };
        self.glyphs
            .iter()
            .find(|held| name_to_char(&held.name).and_then(win_ansi_byte) == Some(code))
    }

    fn built_in(&self, code: u8) -> Option<&Glyph> {
        if self.face != Std14::ZapfDingbats {
            return self.named(PredefinedEncoding::Standard.name(code));
        }
        let number = match code {
            32 => return self.named("space"),
            33..=126 => LOW.get(usize::from(code) - 33),
            161..=254 => HIGH.get(usize::from(code) - 161),
            _ => None,
        };
        self.named(&format!("a{}", number?))
    }
}

struct Letter<'font> {
    glyph: &'font Glyph,
    known: bool,
}

type Letters<'font> = Vec<Letter<'font>>;

fn letters<'font>(
    document: &Document,
    font: &Dict,
    stand_in: &'font StandIn,
) -> Option<Letters<'font>> {
    let space = stand_in.named("space")?;
    let all = |western: bool| -> Letters<'font> {
        let one = |code| {
            let found = match western {
                true => stand_in.western(code),
                false => stand_in.built_in(code),
            };
            Letter {
                glyph: found.unwrap_or(space),
                known: found.is_some() && !UNDEFINED.contains(&code),
            }
        };
        (0..=u8::MAX).map(one).collect()
    };
    let own = stand_in.face == Std14::ZapfDingbats;
    let Some(encoding) = font.get(b"Encoding").filter(|_| !own) else {
        let plain = own || font.name(b"Subtype") != Some(b"TrueType");
        return plain.then(|| all(false));
    };
    let encoding = document.resolve(encoding);
    let base = match encoding.as_name() {
        Some(name) => Some(name),
        None => encoding.as_dict()?.name(b"BaseEncoding"),
    };
    let mut letters = match base {
        Some(b"WinAnsiEncoding") => all(true),
        None | Some(b"StandardEncoding") => all(false),
        Some(_) => return None,
    };
    let changes = encoding
        .as_dict()
        .and_then(|held| held.get(b"Differences"))
        .map(|held| document.resolve(held));
    let mut at = 0;
    for part in changes.iter().filter_map(|held| held.as_array()).flatten() {
        if let Some(code) = part.as_int() {
            at = usize::try_from(code).ok()?;
        } else if let Some(name) = part.as_name() {
            *letters.get_mut(at)? = Letter {
                glyph: stand_in.named(std::str::from_utf8(name).ok()?)?,
                known: true,
            };
            at += 1;
        }
    }
    Some(letters)
}

fn widths(document: &Document, font: &Dict) -> Option<(usize, Vec<f64>)> {
    let first = usize::try_from(font.int(b"FirstChar").unwrap_or(0)).ok()?;
    let held = document.resolve(font.get(b"Widths")?);
    let wide = |one: &Object| document.resolve(one).as_f64().unwrap_or_default();
    Some((first, held.as_array()?.iter().map(wide).collect()))
}

fn fits(letters: &Letters, first: usize, widths: &[f64]) -> bool {
    let held = letters.iter().skip(first).zip(widths);
    let known = held.filter(|(letter, wide)| letter.known && **wide != 0.0);
    known.into_iter().all(|(Letter { glyph, .. }, wide)| {
        (glyph.wide - wide).abs() <= SLIGHT || OWN_WIDTH.contains(&&*glyph.name)
    })
}

fn descriptor(name: &str, face: Std14) -> Dict {
    let slanted = name.contains("Italic") || name.contains("Oblique");
    let flags = match face {
        Std14::ZapfDingbats => 4,
        _ => 32 + i64::from(face.is_fixed_pitch()) + if slanted { 64 } else { 0 },
    };
    let mut dict = Dict::new();
    dict.set("Type", Object::name("FontDescriptor"));
    dict.set("FontName", Object::name(name));
    dict.set("Flags", Object::Int(flags));
    let bounds = [-200, -300, 1120, 1010].map(Object::Int);
    dict.set("FontBBox", Object::Array(bounds.to_vec()));
    dict.set("ItalicAngle", Object::Int(if slanted { -12 } else { 0 }));
    dict.set("Ascent", Object::Int(750));
    dict.set("Descent", Object::Int(-250));
    dict.set("CapHeight", Object::Int(700));
    let bold = name.contains("Bold");
    dict.set("StemV", Object::Int(if bold { 140 } else { 80 }));
    dict
}

fn is_missing(document: &Document, font: &Dict) -> bool {
    let simple = matches!(font.name(b"Subtype"), Some(b"Type1" | b"TrueType"));
    let held = font
        .get(b"FontDescriptor")
        .and_then(|held| document.dict(held));
    let files: [&[u8]; 3] = [b"FontFile", b"FontFile2", b"FontFile3"];
    font.name(b"Type") == Some(b"Font")
        && simple
        && !held.is_some_and(|held| files.iter().any(|file| held.contains(file)))
}

#[derive(Default)]
struct Filling {
    ready: HashMap<&'static str, Option<(StandIn, ObjRef)>>,
}

impl Filling {
    fn fill(&mut self, document: &mut Document, font: &Dict) -> Option<Dict> {
        let name = String::from_utf8(font.name(b"BaseFont")?.to_vec()).ok()?;
        let (face, how) = Std14::recognise(&name)?;
        if how == Std14Match::FamilyHint {
            return None;
        }
        let ready = self.ready.entry(face.base_font()).or_insert_with(|| {
            let stand_in = StandIn::of(face)?;
            let mut dict = Dict::new();
            dict.set("Subtype", Object::name("Type1C"));
            let file = document.add(Object::Stream(Stream::flate(dict, &stand_in.bytes)));
            Some((stand_in, file))
        });
        let (stand_in, file) = ready.as_ref()?;
        let letters = letters(document, font, stand_in)?;
        if let Some((first, widths)) = widths(document, font)
            && !fits(&letters, first, &widths)
        {
            return None;
        }
        let mut told = descriptor(&name, face);
        told.set("FontFile3", Object::Ref(*file));
        let told = document.add(Object::Dict(told));
        Some(whole(font, &letters, told))
    }
}

fn whole(font: &Dict, letters: &Letters, told: ObjRef) -> Dict {
    let names = letters
        .iter()
        .map(|letter| Object::name(&letter.glyph.name));
    let names = std::iter::once(Object::Int(0)).chain(names).collect();
    let widths = letters.iter().map(|letter| Object::Real(letter.glyph.wide));
    let mut encoding = Dict::new();
    encoding.set("Type", Object::name("Encoding"));
    encoding.set("Differences", Object::Array(names));
    let mut dict = font.clone();
    dict.set("Subtype", Object::name("Type1"));
    dict.set("Encoding", Object::Dict(encoding));
    dict.set("FirstChar", Object::Int(0));
    dict.set("LastChar", Object::Int(255));
    dict.set("Widths", Object::Array(widths.collect()));
    dict.set("FontDescriptor", Object::Ref(told));
    dict
}

pub(crate) fn with_stand_ins(bytes: Vec<u8>) -> Vec<u8> {
    let bytes = Arc::new(bytes);
    filled(bytes.clone()).unwrap_or_else(|| Arc::unwrap_or_clone(bytes))
}

fn filled(bytes: Arc<Vec<u8>>) -> Option<Vec<u8>> {
    let mut document = Document::open(bytes).ok()?;
    if document.security().is_some() {
        return None;
    }
    let missing: Vec<(ObjRef, Dict)> = document
        .scan_objects()
        .filter_map(|(at, held)| Some((at, held.as_dict()?.clone())))
        .filter(|(_, font)| is_missing(&document, font))
        .collect();
    let mut filling = Filling::default();
    let mut any = false;
    for (at, font) in missing {
        if let Some(font) = filling.fill(&mut document, &font) {
            document.set(at, Object::Dict(font));
            any = true;
        }
    }
    any.then(|| write_full(&document, &SaveOptions::default()).ok())?
}
