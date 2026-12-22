use pdfcraft_render::PageText;
use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Selection {
    pub page: usize,
    pub range: Range<usize>,
    pub rects: Vec<[f32; 4]>,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Hit {
    pub page: usize,
    pub rects: Vec<[f32; 4]>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Search {
    pub query: String,
    pub hits: Vec<Hit>,
    pub current: usize,
}

#[derive(Default)]
pub(crate) struct TextState {
    pub selection: Option<Selection>,
    pub search: Option<Search>,
    pages: HashMap<usize, Arc<PageText>>,
}

impl TextState {
    pub fn has_selection(&self) -> bool {
        self.selection.is_some()
    }

    pub fn has_search(&self) -> bool {
        self.search.as_ref().is_some_and(|s| !s.hits.is_empty())
    }

    pub fn selected_text(&self) -> String {
        self.selection
            .as_ref()
            .map(|s| s.text.clone())
            .unwrap_or_default()
    }

    pub fn signature(&self) -> (Option<Selection>, Option<(String, usize)>) {
        (
            self.selection.clone(),
            self.search.as_ref().map(|s| (s.query.clone(), s.current)),
        )
    }

    pub fn forget_pages(&mut self) {
        self.pages.clear();
        self.selection = None;
        self.search = None;
    }

    pub fn page(&self, page: usize) -> Option<Arc<PageText>> {
        self.pages.get(&page).cloned()
    }

    pub fn remember(&mut self, page: usize, text: Arc<PageText>) {
        self.pages.insert(page, text);
    }
}
