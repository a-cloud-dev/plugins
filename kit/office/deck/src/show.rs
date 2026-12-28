use deckcraft_anim::{
    Click, HitShape, ShowAction, ShowState, Timeline, looping, show_order, transition_frame,
    uses_slide_parts,
};
use deckcraft_engine::geom::Point;
use deckcraft_engine::model::text::Action;
use deckcraft_engine::model::{Presentation, ShapeId, SlideId};
use deckcraft_engine::render::{
    Image, ParaState, Placed, RenderOpts, ShapeState, SlideParts, composite_transition,
    place_slide, render_slide, render_transition,
};
use serde_json::{Value, json};

use crate::Editor;
use crate::clock::today;
use crate::paint::whole;

struct Change {
    from: Option<usize>,
    to: usize,
    start: f64,
    length: f64,
    pictures: Option<(Option<Image>, Image, Option<SlideParts>)>,
}

pub struct Show {
    state: ShowState,
    timeline: Timeline,
    before: Option<usize>,
    begun: f64,
    entered: f64,
    change: Option<Change>,
    by_hand: bool,
    order: Vec<SlideId>,
    revision: u64,
}

fn order(document: &Presentation) -> Vec<SlideId> {
    document.slides.iter().map(|slide| slide.id).collect()
}

fn options(document: &Presentation, size: [u32; 2]) -> RenderOpts<'static> {
    let [width, height] = size;
    let page = document.slide_size;
    let scale = (f64::from(width) / page.width).min(f64::from(height) / page.height);
    RenderOpts {
        scale,
        size: Some((whole(page.width * scale), whole(page.height * scale))),
        ..today()
    }
}

fn follow(link: &Action) -> bool {
    !matches!(link, Action::Program { .. } | Action::PlayMedia)
}

fn hits(placed: &Placed, at: Point) -> Vec<HitShape> {
    placed
        .shapes
        .iter()
        .map(|shape| {
            let written = placed
                .links
                .iter()
                .find(|link| link.text && link.shape == shape.id && link.rect.contains(at));
            HitShape {
                id: shape.id,
                parent: shape.parent,
                is_group: shape.is_group,
                link: written
                    .map(|link| link.link.action.clone())
                    .or_else(|| shape.link.as_ref().map(|link| link.action.clone())),
                under_pointer: shape.rect.contains(at),
            }
        })
        .collect()
}

impl Show {
    fn new(document: &Presentation, revision: u64, from: Option<usize>, by_hand: bool) -> Self {
        let state = from.map_or_else(
            || ShowState::new(document),
            |slide| ShowState::start_at(document, slide),
        );
        Self {
            timeline: ShowState::timeline(document, state.slide),
            state,
            before: None,
            begun: 0.0,
            entered: 0.0,
            change: None,
            by_hand,
            order: order(document),
            revision,
        }
    }

    fn keep_up(&mut self, document: &Presentation, revision: u64) {
        if self.revision == revision {
            return;
        }
        self.revision = revision;
        let was = std::mem::replace(&mut self.order, order(document));
        let now = |slide: usize| {
            let id = was.get(slide)?;
            self.order.iter().position(|other| other == id)
        };
        let last = self.order.len().saturating_sub(1);
        let slide = now(self.state.slide);
        self.before = self.before.and_then(now);
        self.change = self.change.take().and_then(|change| {
            Some(Change {
                from: change.from.and_then(now),
                to: now(change.to)?,
                pictures: None,
                ..change
            })
        });
        if slide.is_none() {
            self.state.step = 0;
            self.state.playing = false;
        }
        self.state.slide = slide.unwrap_or(self.state.slide.min(last));
        let steps = ShowState::steps(document, self.state.slide);
        self.state.step = self.state.step.min(steps);
        self.timeline = ShowState::timeline(document, self.state.slide);
    }

    fn enter(&mut self, document: &Presentation, from: Option<usize>, now: f64) {
        let to = self.state.slide;
        self.timeline = ShowState::timeline(document, to);
        self.before = from.filter(|slide| *slide != to).or(self.before);
        let moves = document
            .slides
            .get(to)
            .and_then(|slide| slide.transition.as_ref())
            .filter(|change| change.kind != "none" && !self.state.backward);
        let length = moves.map_or(0.0, |change| f64::from(change.duration_ms) / 1000.0);
        self.change = (length > 0.0).then_some(Change {
            from,
            to,
            start: now,
            length,
            pictures: None,
        });
        self.begun = now + length;
        self.entered = now + length;
    }

    fn apply(&mut self, document: &Presentation, action: ShowAction, from: usize, now: f64) {
        match action {
            ShowAction::Slide(_) => self.enter(document, Some(from), now),
            ShowAction::PlayStep(_) => self.begun = now,
            _ => {}
        }
    }

    fn time(&self, now: f64) -> f64 {
        if self.state.playing {
            (now - self.begun).max(0.0)
        } else {
            0.0
        }
    }

    fn tick(&mut self, document: &Presentation, now: f64) {
        self.state.tick(&self.timeline, now);
        if self
            .change
            .as_ref()
            .is_some_and(|change| now >= change.start + change.length)
        {
            self.change = None;
        }
        let length = self.timeline.step_duration(self.state.step);
        if self.state.playing && self.change.is_none() && now - self.begun >= length {
            self.state.step_done(document);
        }
        if !self.by_hand
            && self.change.is_none()
            && self.state.auto_advance_due(document, now - self.entered)
        {
            let from = self.state.slide;
            let action = self.state.next(document);
            self.apply(document, action, from, now);
        }
    }

    fn shown(&self, id: ShapeId, now: f64) -> ShapeState {
        let step = self.state.step;
        let time = self.time(now);
        let plays = self.state.trigger_plays();
        let stamps = self.state.trigger_stamps();
        let whole = self
            .timeline
            .state_ordered(id, None, step, time, &plays, &stamps);
        ShapeState {
            paras: self
                .timeline
                .paragraph_targets(id)
                .into_iter()
                .map(|paragraph| {
                    let state = self.timeline.state_ordered(
                        id,
                        Some(paragraph),
                        step,
                        time,
                        &plays,
                        &stamps,
                    );
                    (paragraph, ParaState::from(state))
                })
                .collect(),
            ..ShapeState::from(whole)
        }
    }

    fn told(&self, document: &Presentation) -> Value {
        let order = show_order(document);
        let slide = self.state.slide;
        json!({
            "slide": slide,
            "id": document.slides.get(slide).map(|slide| slide.id),
            "step": self.state.step,
            "steps": ShowState::steps(document, slide),
            "ended": self.state.ended,
            "busy": self.change.is_some() || self.state.playing || self.state.trigger_playing(),
            "timed": !self.by_hand && self.state.advance_after(document).is_some(),
            "next": self.state.peek_next(document),
            "order": order,
            "loops": looping(document),
        })
    }

    fn transition(&mut self, document: &Presentation, now: f64, size: [u32; 2]) -> Option<Image> {
        let options = options(document, size);
        let hidden = |id: ShapeId| self.shown(id, now);
        let entering = RenderOpts {
            state: Some(&hidden),
            ..self::options(document, size)
        };
        let change = self.change.as_ref()?;
        let progress = ((now - change.start) / change.length).clamp(0.0, 1.0);
        let motion = document.slides.get(change.to)?.transition.as_ref()?;
        if motion.kind == "morph" {
            return Some(render_transition(document, change.to, progress, &options));
        }
        let (width, _) = options.size?;
        let fresh = change
            .pictures
            .as_ref()
            .is_none_or(|(_, new, _)| new.width != width);
        let pictures = fresh.then(|| {
            let parts = uses_slide_parts(&motion.kind, &motion.option)
                .then(|| SlideParts::render(document, change.from, change.to, &options));
            (
                change
                    .from
                    .map(|slide| render_slide(document, slide, &options)),
                render_slide(document, change.to, &entering),
                parts,
            )
        });
        let aspect = document.slide_size.width / document.slide_size.height;
        let layers = transition_frame(&motion.kind, &motion.option, progress, aspect);
        let change = self.change.as_mut()?;
        if pictures.is_some() {
            change.pictures = pictures;
        }
        let (old, new, parts) = change.pictures.as_ref()?;
        Some(composite_transition(
            old.as_ref(),
            new,
            parts.as_ref(),
            &layers,
        ))
    }

    fn frame(&mut self, document: &Presentation, now: f64, size: [u32; 2]) -> Option<Image> {
        if self.state.ended {
            return None;
        }
        if self.change.is_some() {
            return self.transition(document, now, size);
        }
        let shown = |id: ShapeId| self.shown(id, now);
        let options = RenderOpts {
            state: Some(&shown),
            ..options(document, size)
        };
        Some(render_slide(document, self.state.slide, &options))
    }

    fn click(&mut self, document: &Presentation, at: Point, now: f64) -> Value {
        let placed = place_slide(document, self.state.slide);
        let hits = hits(&placed, at);
        let timeline = std::mem::take(&mut self.timeline);
        let from = self.state.slide;
        let seen = |_: ShapeId| true;
        let click = self
            .state
            .click(document, &timeline, &hits, &seen, now, self.before);
        self.timeline = timeline;
        match click {
            Click::Show(action) => {
                self.apply(document, action, from, now);
                json!({ "left": action == ShowAction::Exit })
            }
            Click::Open(address) => json!({ "open": address }),
            Click::Exit => json!({ "left": true }),
            Click::None | Click::Animated => json!({}),
        }
    }
}

impl Editor {
    pub fn present(&mut self, from: Option<usize>, by_hand: bool) -> Value {
        let Some(state) = self.session.active() else {
            return Value::Null;
        };
        let mut show = Show::new(&state.doc, state.revision, from, by_hand);
        show.enter(&state.doc, None, 0.0);
        let told = show.told(&state.doc);
        self.show = Some(show);
        told
    }

    pub fn advance(&mut self, step: &str, value: f64, now: f64) -> Value {
        let (Some(state), Some(show)) = (self.session.active(), self.show.as_mut()) else {
            return Value::Null;
        };
        let document = &state.doc;
        show.keep_up(document, state.revision);
        let from = show.state.slide;
        let action = match step {
            "next" => show.state.next(document),
            "back" => show.state.prev(document),
            "to" => show.state.goto(document, value.max(0.0) as usize),
            "start" => {
                show.enter(document, None, now);
                ShowAction::None
            }
            _ => {
                show.tick(document, now);
                ShowAction::None
            }
        };
        if action == ShowAction::Exit {
            self.show = None;
            return Value::Null;
        }
        show.apply(document, action, from, now);
        show.told(document)
    }

    pub fn touched(&mut self, x: f64, y: f64, now: f64) -> Value {
        let (Some(state), Some(show)) = (self.session.active(), self.show.as_mut()) else {
            return Value::Null;
        };
        show.keep_up(&state.doc, state.revision);
        let mut told = show.click(&state.doc, Point::new(x, y), now);
        told["show"] = show.told(&state.doc);
        told
    }

    pub fn links(&self, x: f64, y: f64) -> bool {
        let (Some(state), Some(show)) = (self.session.active(), self.show.as_ref()) else {
            return false;
        };
        let placed = place_slide(&state.doc, show.state.slide);
        let at = Point::new(x, y);
        placed
            .links
            .iter()
            .any(|link| link.rect.contains(at) && follow(&link.link.action))
    }

    pub fn frame(&mut self, now: f64, size: [u32; 2]) -> Option<Vec<u8>> {
        let state = self.session.active()?;
        let show = self.show.as_mut()?;
        show.keep_up(&state.doc, state.revision);
        show.frame(&state.doc, now, size)
            .map(|image| image.to_straight())
    }
}
