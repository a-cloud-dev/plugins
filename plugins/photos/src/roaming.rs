use std::f64::consts::PI;

use acloud::pages::{Answer, Presentation, show};
use acloud::prelude::*;

use crate::albums::{self, AlbumRow};
use crate::asking::Asked;
use crate::atlas::{self, Town};
use crate::narrowing::{self, Extent, View};
use crate::sources::{self, Place, Reach};
use crate::timeline::Lens;
use crate::walking;
use crate::{marks, ruling, sight};

const FARTHEST: f64 = 85.0;
const LARGEST_ZOOM: f64 = 18.0;
const STEEPEST: f64 = 60.0;
const MOST_SPOTS: usize = 400;
const AROUND: f64 = 0.15;
const REGION: f64 = 1.5;
const TILE: f64 = 256.0;
const BESIDE: f64 = 60.0;
const TOWNS_FROM: f64 = 5.0;

#[data]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub south: f64,
    pub west: f64,
    pub north: f64,
    pub east: f64,
    pub zoom: f64,
}

#[data]
#[derive(Clone, Debug, PartialEq)]
pub struct Spot {
    pub photo: i64,
    pub file: String,
    pub version: String,
    pub count: i64,
    pub latitude: f64,
    pub longitude: f64,
    pub south: f64,
    pub west: f64,
    pub north: f64,
    pub east: f64,
}

#[acloud::view]
pub struct Map {
    pub frame: Option<Frame>,
    pub all: Option<Frame>,
    pub spots: Vec<Spot>,
    pub towns: Vec<Town>,
    pub here: i64,
    pub unplaced: i64,
    pub sources: Vec<Place>,
    pub albums: Vec<AlbumRow>,
    pub faces: bool,
    pub view: String,
}

impl Frame {
    pub fn sane(self) -> Option<Self> {
        let Self {
            south,
            west,
            north,
            east,
            zoom,
        } = self;
        let all = [south, west, north, east, zoom];
        let is_sane = all.iter().all(|one| one.is_finite()) && south <= north && west <= east;
        is_sane.then(|| Self {
            south: south.clamp(-90.0, 90.0),
            west: west.clamp(-180.0, 180.0),
            north: north.clamp(-90.0, 90.0),
            east: east.clamp(-180.0, 180.0),
            zoom: zoom.clamp(0.0, LARGEST_ZOOM),
        })
    }

    pub fn sides(self) -> [f64; 4] {
        [self.south, self.west, self.north, self.east]
    }

    pub fn world(self) -> f64 {
        TILE * self.zoom.exp2()
    }

    fn wider(self) -> Self {
        let up = (self.north - self.south) * AROUND;
        let across = (self.east - self.west) * AROUND;
        let wider = Self {
            south: self.south - up,
            west: self.west - across,
            north: self.north + up,
            east: self.east + across,
            zoom: self.zoom,
        };
        wider.sane().unwrap_or(self)
    }

    pub fn steepness(self) -> f64 {
        let farthest = self.south.abs().max(self.north.abs()).min(STEEPEST);
        1.0 / farthest.to_radians().cos()
    }

    fn around(latitude: f64, longitude: f64) -> Self {
        Self {
            south: latitude,
            west: longitude,
            north: latitude,
            east: longitude,
            zoom: 0.0,
        }
    }
}

pub fn on_plane(latitude: f64, longitude: f64) -> (f64, f64) {
    let latitude = latitude.clamp(-FARTHEST, FARTHEST).to_radians();
    let down = 0.5 - (PI / 4.0 + latitude / 2.0).tan().ln() / (2.0 * PI);
    (longitude / 360.0 + 0.5, down)
}

fn joined(mut spots: Vec<Spot>, world: f64) -> Vec<Spot> {
    spots.sort_by_key(|spot| (-spot.count, spot.photo));
    let mut kept: Vec<((f64, f64), Spot)> = Vec::new();
    for spot in spots {
        let (across, down) = on_plane(spot.latitude, spot.longitude);
        let near = kept
            .iter_mut()
            .find(|((left, top), _)| (left - across).hypot(top - down) * world < BESIDE);
        match near {
            Some((_, other)) => {
                other.count += spot.count;
                other.south = other.south.min(spot.south);
                other.west = other.west.min(spot.west);
                other.north = other.north.max(spot.north);
                other.east = other.east.max(spot.east);
            }
            None => kept.push(((across, down), spot)),
        }
    }
    kept.truncate(MOST_SPOTS);
    kept.into_iter().map(|(_, spot)| spot).collect()
}

pub fn is_one_region([south, west, north, east]: [f64; 4]) -> bool {
    north - south <= REGION && east - west <= 2.0 * REGION
}

fn everything() -> View {
    View {
        lens: Lens::All,
        one: None,
        asked: Asked::default(),
    }
}

fn frame_of(photo: i64) -> Result<Option<Frame>> {
    match marks::own(photo) {
        Ok(photo) => {
            let place = photo.latitude.zip(photo.longitude);
            Ok(place.map(|(latitude, longitude)| Frame::around(latitude, longitude)))
        }
        Err(error) if walking::is_gone(&error) => Ok(None),
        Err(error) => Err(error),
    }
}

fn spots(reach: &Reach, frame: Frame) -> Result<Vec<Spot>> {
    let found = narrowing::spots(&everything(), &reach.lost, frame.wider(), BESIDE)?;
    Ok(joined(found, frame.world()))
}

struct Found {
    extent: Extent,
    spots: Vec<Spot>,
    here: i64,
}

fn found(frame: Option<Frame>, reach: &Reach) -> Result<(Found, Vec<String>)> {
    let extent = narrowing::extent(&everything(), &reach.lost)?;
    let (spots, here) = match frame {
        Some(frame) => {
            let mut view = everything();
            view.asked.area = frame.sides().to_vec();
            let here = narrowing::extent(&view, &reach.lost)?.placed;
            (spots(reach, frame)?, here)
        }
        None => (Vec::new(), 0),
    };
    let files = spots.iter().map(|spot| spot.file.clone()).collect();
    let found = Found {
        extent,
        spots,
        here,
    };
    Ok((found, files))
}

pub fn screen(photo: Option<i64>, seen: &str) -> Result<Answer> {
    let frame = sight::frame(seen)?;
    let (found, reach) = sources::checked(|reach| found(frame, reach))?;
    let Found {
        extent,
        spots,
        here,
    } = found;
    let wanted = match (photo, frame) {
        (Some(photo), None) => frame_of(photo)?,
        _ => None,
    };
    let towns = match frame.filter(|frame| frame.zoom >= TOWNS_FROM) {
        Some(frame) => atlas::towns(frame.sides(), frame.world()),
        None => Vec::new(),
    };
    let files: Vec<(i64, String)> = spots
        .iter()
        .map(|spot| (spot.photo, spot.file.clone()))
        .collect();
    let answer = show(&Map {
        frame,
        all: wanted.or(extent.frame),
        spots,
        towns,
        here,
        unplaced: extent.unplaced,
        sources: reach.open,
        albums: albums::all()?,
        faces: ruling::has_faces()?,
        view: seen.to_owned(),
    })?;
    let answer = files.iter().fold(answer, |answer, (photo, file)| {
        answer.drive_file(&photo.to_string(), file, Presentation::Thumbnail)
    });
    Ok(answer.watch(sources::subject(&me()?.id), &[]))
}

pub fn area_of(words: &str) -> Option<[f64; 4]> {
    let sides: Vec<f64> = words
        .split(',')
        .map(str::parse)
        .collect::<std::result::Result<_, _>>()
        .ok()?;
    let [south, west, north, east] = sides.try_into().ok()?;
    let frame = Frame {
        south,
        west,
        north,
        east,
        zoom: 0.0,
    };
    frame.sane().map(Frame::sides)
}

pub fn address(area: [f64; 4]) -> String {
    format!("/map/pictures?area={}", written(area))
}

pub fn written(area: [f64; 4]) -> String {
    area.map(|side| side.to_string()).join(",")
}

#[acloud::pages(part)]
pub mod handlers {
    use acloud::pages::{Answer, redirect};
    use acloud::prelude::*;

    use super::{Frame, address, area_of, written};
    use crate::sight::{self, Seen};
    use crate::timeline;

    #[data]
    struct Opened {
        photo: Option<i64>,
        w: Option<String>,
    }

    #[data]
    struct Moved {
        frame: Frame,
        w: Option<String>,
    }

    #[data]
    struct Area {
        area: String,
        w: Option<String>,
    }

    #[get("/map", read_only)]
    fn map(opened: Query<Opened>) -> Result<Answer> {
        let Opened { photo, w } = opened.0;
        let address = photo.map_or("/map".to_owned(), |photo| format!("/map?photo={photo}"));
        Seen { w }.on(address, |view| super::screen(photo, view))
    }

    #[post("/map")]
    fn moved(moved: Json<Moved>) -> Result<Answer> {
        let Moved { frame, w } = moved.0;
        let seen = Seen { w };
        let frame = frame
            .sane()
            .ok_or_else(|| Error::invalid("this is no part of the map"))?;
        sight::roam(seen.view(), frame)?;
        Ok(redirect(seen.added_to("/map".to_owned())))
    }

    #[get("/map/pictures", read_only)]
    fn pictures(area: Query<Area>) -> Result<Answer> {
        let Area { area, w } = area.0;
        let sides = area_of(&area).ok_or_else(Error::not_found)?;
        Seen { w }.on(address(sides), |view| timeline::area(&written(sides), view))
    }
}
