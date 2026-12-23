use std::sync::Arc;

use wordcraft_engine::layout::{DocLayout, Page, Placed};

const MARGIN: f32 = 8.0;

#[derive(Debug, PartialEq)]
pub enum Changed {
    Everything,
    Bands(Vec<Band>),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Band {
    pub page: usize,
    pub top: f32,
    pub bottom: f32,
}

pub fn changes(before: &DocLayout, after: &DocLayout) -> Changed {
    let bands = after
        .pages
        .iter()
        .enumerate()
        .filter_map(|(number, page)| {
            let Some(old) = before.pages.get(number) else {
                return Some(whole(number, page));
            };
            band(number, old, page)
        })
        .collect();
    Changed::Bands(bands)
}

fn whole(number: usize, page: &Page) -> Band {
    Band {
        page: number,
        top: 0.0,
        bottom: page.h,
    }
}

fn band(number: usize, old: &Page, new: &Page) -> Option<Band> {
    if (old.w, old.h, old.number) != (new.w, new.h, new.number) {
        return Some(whole(number, new));
    }
    let parts = [
        (&old.items, &new.items),
        (&old.header, &new.header),
        (&old.footer, &new.footer),
    ];
    let mut span: Option<(f32, f32)> = None;
    for (old, new) in parts {
        for (top, bottom) in differing(old, new) {
            span = Some(span.map_or((top, bottom), |(a, b)| (a.min(top), b.max(bottom))));
        }
    }
    span.map(|(top, bottom)| Band {
        page: number,
        top: (top - MARGIN).max(0.0),
        bottom: (bottom + MARGIN).min(new.h),
    })
}

fn differing<'a>(
    old: &'a [Placed],
    new: &'a [Placed],
) -> impl Iterator<Item = (f32, f32)> + use<'a> {
    let start = old
        .iter()
        .zip(new)
        .take_while(|(old, new)| same(old, new))
        .count();
    let limit = old.len().min(new.len()) - start;
    let end = old
        .iter()
        .rev()
        .zip(new.iter().rev())
        .take(limit)
        .take_while(|(old, new)| same(old, new))
        .count();
    let old = old.get(start..old.len() - end).unwrap_or_default();
    let new = new.get(start..new.len() - end).unwrap_or_default();
    old.iter().chain(new).map(Placed::vertical_span)
}

fn same(old: &Placed, new: &Placed) -> bool {
    match (old, new) {
        (
            Placed::Lines {
                para: old_para,
                l0: old_first,
                l1: old_last,
                x: old_x,
                y: old_y,
                turn: old_turn,
                ..
            },
            Placed::Lines {
                para,
                l0,
                l1,
                x,
                y,
                turn,
                ..
            },
        ) => {
            Arc::ptr_eq(old_para, para)
                && (old_first, old_last, old_x, old_y) == (l0, l1, x, y)
                && old_turn == turn
        }
        (Placed::Lines { .. }, _) | (_, Placed::Lines { .. }) => false,
        _ => format!("{old:?}") == format!("{new:?}"),
    }
}
