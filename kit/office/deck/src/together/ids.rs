use deckcraft_engine::media_refs::visit_mut;
use deckcraft_engine::model::text::{Action, Hyperlink, ListStyle};
use deckcraft_engine::model::{
    Comment, Master, MediaId, Presentation, RunProps, Shape, ShapeKind, Slide, TextBody,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Kind {
    Slide,
    Layout,
    Master,
    Shape,
    Media,
}

pub type Each<'a> = dyn FnMut(Kind, &mut u32) + 'a;

fn link(held: &mut Option<Hyperlink>, each: &mut Each) {
    let Some(held) = held else { return };
    if let Action::Slide { slide } = &mut held.action {
        each(Kind::Slide, &mut slide.0);
    }
    if let Some(slide) = &mut held.zoom_return {
        each(Kind::Slide, &mut slide.0);
    }
}

fn run(props: &mut RunProps, each: &mut Each) {
    link(&mut props.link, each);
    link(&mut props.hover, each);
}

fn list(style: &mut ListStyle, each: &mut Each) {
    for level in style.levels.iter_mut().flatten() {
        run(&mut level.run, each);
    }
}

fn text(body: &mut TextBody, each: &mut Each) {
    list(&mut body.list_style, each);
    for paragraph in &mut body.paragraphs {
        run(&mut paragraph.def_props, each);
        run(&mut paragraph.end_props, each);
        for one in &mut paragraph.runs {
            run(&mut one.props, each);
        }
    }
}

pub fn shapes(all: &mut [Shape], each: &mut Each) {
    for shape in all {
        each(Kind::Shape, &mut shape.id.0);
        link(&mut shape.click, each);
        link(&mut shape.hover, each);
        if let Some(body) = &mut shape.text {
            text(body, each);
        }
        match &mut shape.kind {
            ShapeKind::Connector { start, end } => {
                for (id, _) in [start, end].into_iter().flatten() {
                    each(Kind::Shape, &mut id.0);
                }
            }
            ShapeKind::Table(table) => {
                for cell in table.rows.iter_mut().flat_map(|row| row.cells.iter_mut()) {
                    text(&mut cell.text, each);
                }
            }
            ShapeKind::Group { children, .. } => shapes(children, each),
            _ => {}
        }
    }
}

fn comments(all: &mut [Comment], each: &mut Each) {
    for comment in all {
        if let Some(shape) = &mut comment.shape {
            each(Kind::Shape, &mut shape.0);
        }
        comments(&mut comment.replies, each);
    }
}

pub fn slide(slide: &mut Slide, each: &mut Each) {
    each(Kind::Slide, &mut slide.id.0);
    each(Kind::Layout, &mut slide.layout.0);
    shapes(&mut slide.shapes, each);
    for motion in &mut slide.animations {
        each(Kind::Shape, &mut motion.shape.0);
        if let Some(trigger) = &mut motion.trigger {
            each(Kind::Shape, &mut trigger.0);
        }
    }
    text(&mut slide.notes, each);
    comments(&mut slide.comments, each);
    visit_mut::slide(slide, &mut |id| each(Kind::Media, &mut id.0));
}

pub fn master(master: &mut Master, each: &mut Each) {
    each(Kind::Master, &mut master.id.0);
    shapes(&mut master.shapes, each);
    for style in [
        &mut master.title_style,
        &mut master.body_style,
        &mut master.other_style,
    ] {
        list(style, each);
    }
    for layout in &mut master.layouts {
        each(Kind::Layout, &mut layout.id.0);
        shapes(&mut layout.shapes, each);
    }
    visit_mut::master(master, &mut |id| each(Kind::Media, &mut id.0));
}

pub fn head(document: &mut Presentation, each: &mut Each) {
    let sections = document.sections.iter_mut().map(|one| &mut one.slides);
    let shows = document.custom_shows.iter_mut().map(|one| &mut one.slides);
    for id in sections.chain(shows).flatten() {
        each(Kind::Slide, &mut id.0);
    }
    for held in [&mut document.notes_master, &mut document.handout_master]
        .into_iter()
        .flatten()
    {
        master(std::sync::Arc::make_mut(held), each);
    }
    list(&mut document.default_text_style, each);
    let mut media = |id: &mut MediaId| each(Kind::Media, &mut id.0);
    visit_mut::list(&mut document.default_text_style, &mut media);
    for style in &mut document.table_styles {
        visit_mut::table_style(style, &mut media);
    }
    for font in &mut document.embedded_fonts {
        visit_mut::font(font, &mut media);
    }
}

pub fn head_of(document: &Presentation) -> Presentation {
    let mut head = document.clone();
    head.slides.clear();
    head.masters.clear();
    head.media.clear();
    head.next_id = 0;
    head
}

pub fn with_head(head: Presentation, from: &Presentation) -> Presentation {
    Presentation {
        slides: from.slides.clone(),
        masters: from.masters.clone(),
        media: from.media.clone(),
        next_id: from.next_id,
        ..head
    }
}
