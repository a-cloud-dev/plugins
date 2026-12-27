use std::sync::mpsc::Sender;

use crate::{Message, Outcome};

#[derive(Clone, Debug, PartialEq)]
pub struct MenuItem {
    pub name: String,
    pub value: String,
    pub enabled: bool,
    pub marked: bool,
    pub children: Vec<MenuItem>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Prompt {
    Menu(Vec<MenuItem>),
    Text {
        title: String,
        question: String,
        default: String,
        password: bool,
        label: String,
    },
    Alert(Message),
}

pub enum InteractiveEvent {
    Prompt(Prompt, Sender<Option<String>>),
    Complete(Outcome),
}
