use acloud::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Labeled {
    pub label: String,
    pub value: String,
}

impl Labeled {
    pub fn new(label: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Address {
    pub label: String,
    pub street: String,
    pub extended: String,
    pub city: String,
    pub region: String,
    pub code: String,
    pub country: String,
}

impl Address {
    pub fn parts(&self) -> [&str; 6] {
        [
            &self.street,
            &self.extended,
            &self.city,
            &self.region,
            &self.code,
            &self.country,
        ]
    }
}

macro_rules! contact {
    ($($name:ident: $type:ty),+ $(,)?) => {
        #[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(default)]
        pub struct Fields {
            $(pub $name: $type,)+
        }

        #[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(default, deny_unknown_fields)]
        pub struct Patch {
            $(#[serde(skip_serializing_if = "Option::is_none")]
            pub $name: Option<$type>,)+
        }

        impl From<Fields> for Patch {
            fn from(fields: Fields) -> Self {
                Self { $($name: Some(fields.$name),)+ }
            }
        }

        impl Patch {
            pub fn fresh(&self, before: &Fields) -> Fields {
                let mut fresh = Fields::default();
                $(if let Some(value) = self.$name.as_ref().filter(|one| **one != before.$name) {
                    fresh.$name.clone_from(value);
                })+
                fresh.labels.retain(|label| !before.labels.contains(label));
                fresh
            }

            pub fn onto(self, mut fields: Fields) -> Fields {
                $(if let Some(value) = self.$name {
                    fields.$name = value;
                })+
                fields
            }
        }
    };
}

contact! {
    name: String,
    prefix: String,
    given: String,
    middle: String,
    family: String,
    suffix: String,
    phonetic_given: String,
    phonetic_family: String,
    nickname: String,
    file_as: String,
    company: String,
    department: String,
    job: String,
    emails: Vec<Labeled>,
    phones: Vec<Labeled>,
    addresses: Vec<Address>,
    sites: Vec<Labeled>,
    chats: Vec<Labeled>,
    birthday: String,
    dates: Vec<Labeled>,
    relations: Vec<Labeled>,
    custom: Vec<Labeled>,
    notes: String,
    labels: Vec<String>,
    starred: bool,
}

const MOST_LINE: usize = 2_000;
const MOST_NOTES: usize = 20_000;
const MOST_VALUES: usize = 100;
const MOST_LABEL: usize = 100;

fn is_longer(text: &str, most: usize) -> bool {
    text.len() > most && text.chars().nth(most).is_some()
}

fn line(value: &str) -> Result<()> {
    if is_longer(value, MOST_LINE) || value.contains(['\r', '\n', '\0']) {
        return Err(Error::invalid(
            "use a single line of at most 2000 characters",
        ));
    }
    Ok(())
}

pub fn is_label(name: &str) -> bool {
    !is_longer(name, MOST_LABEL)
}

pub fn check_label(name: &str) -> Result<()> {
    let is_reserved = name.eq_ignore_ascii_case(super::read::STAR);
    if name.trim().is_empty() || !is_label(name) || is_reserved || name.contains(['\r', '\n', '\0'])
    {
        return Err(Error::invalid("a label has 1 to 100 characters"));
    }
    Ok(())
}

impl Fields {
    pub fn check(&self) -> Result<()> {
        for text in [
            &self.name,
            &self.prefix,
            &self.given,
            &self.middle,
            &self.family,
            &self.suffix,
            &self.phonetic_given,
            &self.phonetic_family,
            &self.nickname,
            &self.file_as,
            &self.company,
            &self.department,
            &self.job,
        ] {
            line(text)?;
        }
        if is_longer(&self.notes, MOST_NOTES) || self.notes.contains('\0') {
            return Err(Error::invalid("the notes are too long"));
        }
        for list in self.lists() {
            if list.len() > MOST_VALUES {
                return Err(Error::invalid("at most 100 values of one kind"));
            }
            for entry in list {
                line(&entry.value)?;
                line(&entry.label)?;
            }
        }
        if self.addresses.len() > MOST_VALUES || self.labels.len() > MOST_VALUES {
            return Err(Error::invalid("at most 100 values of one kind"));
        }
        for entry in &self.addresses {
            line(&entry.label)?;
            entry.parts().into_iter().try_for_each(line)?;
        }
        self.labels.iter().try_for_each(|name| check_label(name))
    }

    pub fn lists(&self) -> [&Vec<Labeled>; 7] {
        [
            &self.emails,
            &self.phones,
            &self.sites,
            &self.chats,
            &self.dates,
            &self.relations,
            &self.custom,
        ]
    }

    pub fn tidy(mut self) -> Self {
        for list in [
            &mut self.emails,
            &mut self.phones,
            &mut self.sites,
            &mut self.chats,
            &mut self.dates,
            &mut self.relations,
            &mut self.custom,
        ] {
            for entry in list.iter_mut() {
                entry.value = entry.value.trim().to_owned();
                entry.label = entry.label.trim().to_owned();
            }
            list.retain(|entry| !entry.value.is_empty());
        }
        self.addresses
            .retain(|entry| entry.parts().iter().any(|part| !part.trim().is_empty()));
        let mut labels: Vec<String> = Vec::new();
        for name in self.labels {
            let name = name.trim().to_owned();
            if !name.is_empty() && !labels.contains(&name) {
                labels.push(name);
            }
        }
        self.labels = labels;
        self
    }
}
