use acloud::prelude::*;

use crate::context::Caller;
use crate::messages::MessageView;
use crate::messenger as chat;

const MOST_ANSWERED: usize = 12;
const MOST_NAMED: usize = 5;

#[data]
pub struct AnswersView {
    pub root: String,
    pub names: Vec<String>,
}

pub fn answers(caller: &Caller, room: &str, roots: &[MessageView]) -> Result<Vec<AnswersView>> {
    let answered = roots.iter().rev().filter(|message| message.replies > 0);
    let mut views: Vec<AnswersView> = answered
        .take(MOST_ANSWERED)
        .map(|message| AnswersView {
            root: message.id.clone(),
            names: Vec::new(),
        })
        .collect();
    let ids = views.iter().map(|view| view.root.clone()).collect();
    for (root, name) in chat::answered_by(caller, room, ids)? {
        let view = views.iter_mut().find(|view| view.root == root);
        if let Some(view) = view.filter(|view| view.names.len() < MOST_NAMED) {
            view.names.push(name);
        }
    }
    Ok(views)
}
