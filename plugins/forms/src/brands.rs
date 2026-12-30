use acloud::ErrorKind;
use acloud::blobs::{self, Blob};
use acloud::db::statement;
use acloud::pages::{self, Answer, Presentation};
use acloud::prelude::*;
use acloud::sharing::{Grantee, accessible};

use crate::editing::{locked, save};
use crate::language::{Speaker, refuse};
use crate::paper::is_colour;
use crate::pictures::{self, sound};
use crate::rights;
use crate::sharing::{Entry, Given, Role, entries, grantee_of, take_away};
use crate::tables::{Brand, Form, NewBrand};

const NO_GROUP: &str = "0";
const MOST: i64 = 50;
const NAME: usize = 100;
const CLOSING: usize = 1000;

#[data]
pub struct BrandInput {
    pub name: String,
    #[serde(default)]
    pub colour: String,
    #[serde(default)]
    pub closing: String,
}

#[data]
pub struct Chosen {
    pub brand: Option<Id>,
}

#[data]
pub struct Standard {
    pub standard: bool,
}

#[derive(Clone, Copy)]
pub enum Part {
    Logo,
    Picture,
}

#[data]
pub struct Dress {
    pub id: Id,
    pub colour: String,
    pub logo: bool,
    pub picture: bool,
    pub closing: String,
}

#[data]
pub struct Named {
    pub id: Id,
    pub name: String,
}

#[data]
pub struct BrandRow {
    pub id: Id,
    pub name: String,
    pub colour: String,
    pub closing: String,
    pub logo: bool,
    pub picture: bool,
    pub edit: bool,
    pub share: bool,
    pub mine: bool,
    pub standard: bool,
}

#[acloud::view]
pub struct Brands {
    pub brands: Vec<BrandRow>,
    pub administrator: bool,
}

#[data]
pub struct Shared {
    pub wide: bool,
    pub team: Vec<Entry>,
}

fn visible() -> Result<Vec<(Brand, Vec<String>)>> {
    let held = accessible("brand", "view")?;
    let ids: Vec<Id> = held.iter().filter_map(|one| one.id.parse().ok()).collect();
    let mut found = Brand::query()
        .filter(Brand::ID.is_in(ids))
        .order_by("name")
        .all()?;
    let mut rows = Vec::new();
    for brand in found.drain(..) {
        let actions = held.iter().find(|one| one.id == brand.id.to_string());
        rows.push((
            brand,
            actions.map_or_else(Vec::new, |one| one.actions.clone()),
        ));
    }
    Ok(rows)
}

pub fn named() -> Result<Vec<Named>> {
    let name = |(brand, _): (Brand, Vec<String>)| Named {
        id: brand.id,
        name: brand.name,
    };
    Ok(visible()?.into_iter().map(name).collect())
}

fn with_files(answer: Answer, brand: &Brand) -> Answer {
    let parts = [("logo", &brand.logo), ("picture", &brand.picture)];
    parts
        .into_iter()
        .fold(answer, |answer, (name, blob)| match blob {
            Some(blob) => {
                let key = format!("brand-{}-{name}", brand.id);
                answer.kept_file(&key, blob, Presentation::Inline)
            }
            None => answer,
        })
}

pub fn page() -> Result<Answer> {
    let me = me()?.id;
    let held = visible()?;
    let row = |(brand, actions): &(Brand, Vec<String>)| BrandRow {
        id: brand.id,
        name: brand.name.clone(),
        colour: brand.colour.clone(),
        closing: brand.closing.clone(),
        logo: brand.logo.is_some(),
        picture: brand.picture.is_some(),
        edit: actions.iter().any(|one| one == "edit"),
        share: actions.iter().any(|one| one == "share"),
        mine: brand.owner == me,
        standard: brand.standard,
    };
    let shown = pages::show(&Brands {
        brands: held.iter().map(row).collect(),
        administrator: is_administrator()?,
    })?;
    Ok(held
        .iter()
        .fold(shown, |shown, (brand, _)| with_files(shown, brand)))
}

pub fn dress(brand: Option<Id>) -> Result<Option<Dress>> {
    let Some(id) = brand else {
        return Ok(None);
    };
    Ok(Brand::find(id)?.map(|brand| Dress {
        id: brand.id,
        colour: brand.colour,
        logo: brand.logo.is_some(),
        picture: brand.picture.is_some(),
        closing: brand.closing,
    }))
}

pub fn dressed(form: Id, answer: Answer) -> Result<Answer> {
    let Some(id) = Form::get(form)?.brand else {
        return Ok(answer);
    };
    let brand = Brand::find(id)?;
    Ok(match brand {
        Some(brand) => with_files(answer, &brand),
        None => answer,
    })
}

pub fn standard() -> Result<Option<Id>> {
    let found = Brand::query().filter(Brand::STANDARD.eq(true)).first()?;
    usable(found.map(|brand| brand.id))
}

fn is_administrator() -> Result<bool> {
    match acloud::directory::members(NO_GROUP, None, 1) {
        Err(error) if error.kind() == ErrorKind::Denied => Ok(false),
        Err(error) if error.kind() != ErrorKind::NotFound => Err(error),
        _ => Ok(true),
    }
}

pub fn set_standard(id: Id, standard: bool) -> Result<()> {
    allowed(id, "share")?;
    if !is_administrator()? {
        return Err(Error::denied());
    }
    statement(
        r#"UPDATE "brand" SET "standard" = ("id" = $1 AND $2) WHERE "standard" OR "id" = $1"#,
    )
    .bind(id)
    .bind(standard)
    .execute()?;
    if standard {
        set_wide(id, true)?;
    }
    Ok(())
}

pub fn usable(brand: Option<Id>) -> Result<Option<Id>> {
    match brand {
        Some(id) if Brand::item(id).can("view")? => Ok(Some(id)),
        _ => Ok(None),
    }
}

fn allowed(id: Id, action: &str) -> Result<Brand> {
    let actions = Brand::item(id).my_actions()?;
    if !actions.iter().any(|one| one == "view") {
        return Err(Error::not_found());
    }
    if !actions.iter().any(|one| one == action) {
        return Err(Error::denied());
    }
    Brand::get(id)
}

pub fn choose(form: Id, brand: Option<Id>) -> Result<()> {
    rights::to_edit(form)?;
    if let Some(id) = brand {
        allowed(id, "view")?;
    }
    save(Form {
        brand,
        ..locked(form)?
    })?;
    Ok(())
}

fn check(input: &BrandInput) -> Result<()> {
    let name = input.name.trim();
    let is_fine = !name.is_empty()
        && name.chars().count() <= NAME
        && input.closing.chars().count() <= CLOSING
        && is_colour(&input.colour);
    if is_fine {
        return Ok(());
    }
    Err(refuse(
        "A brand needs a name of up to 100 characters. Its last line holds 1,000.",
        "Eine Marke braucht einen Namen mit höchstens 100 Zeichen. Ihre Schlusszeile fasst 1.000.",
    ))
}

pub fn add(input: &BrandInput) -> Result<Id> {
    check(input)?;
    let owner = Speaker::me()?.id;
    if Brand::query()
        .filter(Brand::OWNER.eq(owner.clone()))
        .count()?
        >= MOST
    {
        return Err(refuse(
            "You have 50 brands. Delete one first.",
            "Du hast 50 Marken. Lösche zuerst eine.",
        ));
    }
    let brand = Brand::insert(NewBrand {
        owner,
        name: input.name.trim().to_owned(),
        colour: input.colour.clone(),
        logo: None,
        picture: None,
        closing: input.closing.clone(),
        standard: false,
    })?;
    Brand::item(brand.id).register()?;
    Ok(brand.id)
}

pub fn change(id: Id, input: &BrandInput) -> Result<()> {
    let brand = allowed(id, "edit")?;
    check(input)?;
    Brand {
        name: input.name.trim().to_owned(),
        colour: input.colour.clone(),
        closing: input.closing.clone(),
        ..brand
    }
    .update()?;
    Ok(())
}

pub fn set_file(id: Id, part: Part, sent: &[Blob]) -> Result<()> {
    let mut brand = allowed(id, "edit")?;
    let new = if sent.is_empty() {
        None
    } else {
        let file = sound(sent)?;
        file.keep()?;
        Some(file.id.clone())
    };
    let place = match part {
        Part::Logo => &mut brand.logo,
        Part::Picture => &mut brand.picture,
    };
    let old = std::mem::replace(place, new);
    brand.update()?;
    old.map_or(Ok(()), |old| blobs::release(&old))
}

pub fn take_file(id: Id, part: Part, file: &str) -> Result<()> {
    allowed(id, "edit")?;
    set_file(id, part, &[pictures::from_files(file)?])
}

pub fn remove(id: Id) -> Result<()> {
    allowed(id, "share")?;
    Brand::item(id).unregister()?;
    drop_rows(id)
}

pub fn drop_rows(id: Id) -> Result<()> {
    let brand = Brand::get(id)?;
    for blob in [&brand.logo, &brand.picture].into_iter().flatten() {
        blobs::release(blob)?;
    }
    statement(r#"UPDATE "form" SET "brand" = NULL WHERE "brand" = $1"#)
        .bind(id)
        .execute()?;
    Brand::delete(id)
}

pub fn people(id: Id) -> Result<Shared> {
    allowed(id, "share")?;
    let shares = Brand::item(id).shares()?;
    let edits = |who: &Grantee| {
        let mut given = shares.iter().filter(|share| share.grantee == *who);
        given.any(|share| share.actions.iter().any(|one| one == "edit"))
    };
    let role = |who: &Grantee| if edits(who) { Role::Edit } else { Role::View };
    Ok(Shared {
        wide: shares
            .iter()
            .any(|share| share.grantee == Grantee::Everyone),
        team: entries(&shares, role)?,
    })
}

pub fn give(id: Id, given: &Given) -> Result<Shared> {
    allowed(id, "share")?;
    let grantee = grantee_of(&given.id)?;
    let thing = Brand::item(id);
    take_away(&thing, &grantee)?;
    if let Some(role) = given.role {
        if acloud::directory::lookup(std::slice::from_ref(&grantee))?.is_empty() {
            return Err(Error::not_found());
        }
        let actions: &[&str] = if role == Role::Edit {
            &["view", "edit"]
        } else {
            &["view"]
        };
        thing.share(&grantee, actions)?;
    }
    people(id)
}

pub fn set_wide(id: Id, wide: bool) -> Result<Shared> {
    allowed(id, "share")?;
    let thing = Brand::item(id);
    take_away(&thing, &Grantee::Everyone)?;
    if wide {
        thing.share(&Grantee::Everyone, &["view"])?;
    }
    people(id)
}
