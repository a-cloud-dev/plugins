#[acloud::service]
mod service {
    use std::time::Duration;

    use acloud::prelude::*;
    use acloud::service::News;
    use base64::Engine as _;
    use base64::engine::general_purpose::STANDARD;

    use crate::eyes::{Face, Finder, Knower, Picture, Unfolding};
    use crate::looking::{self, Seen, Task};
    use crate::{FACES, WORK, comparing, grouping, indexing, knowledge, shutting, walking};

    const ROUNDS_BETWEEN_NEWS: u32 = 10;
    const PAUSE: Duration = Duration::from_secs(5);

    #[step]
    fn walk_on() -> Result<bool> {
        Ok(walking::go_on()? || shutting::go_on()?)
    }

    #[step]
    fn claim() -> Result<Vec<i64>> {
        indexing::claim()
    }

    #[step]
    fn read(id: i64) -> Result<bool> {
        indexing::read(id)
    }

    #[step]
    fn glance(id: i64) -> Result<()> {
        indexing::glance(id)
    }

    #[step]
    fn announce(ids: Vec<i64>) -> Result<()> {
        indexing::tell(ids)?;
        tell(FACES, "")
    }

    #[step]
    fn claim_for_print() -> Result<Vec<i64>> {
        comparing::claim()
    }

    #[step]
    fn print(id: i64) -> Result<()> {
        comparing::print(id)
    }

    #[step]
    fn claim_same_size() -> Result<Option<i64>> {
        comparing::claim_same_size()
    }

    #[step]
    fn add_up(id: i64, part: u64, before: String) -> Result<Option<String>> {
        comparing::add_up(id, part, &before)
    }

    async fn sum_of(id: i64) -> Result<()> {
        let mut sum = String::new();
        let mut part = 0;
        while let Some(more) = add_up(id, part, sum).await? {
            sum = more;
            part += 1;
        }
        Ok(())
    }

    async fn compare() -> Result<Vec<i64>> {
        let ids = claim_for_print().await?;
        for id in ids.clone() {
            match print(id).await {
                Err(error) if walking::is_gone(&error) => hide(id).await?,
                Err(error) => acloud::log::warn!("a picture could not be compared: {error}"),
                Ok(()) => {}
            }
        }
        if !ids.is_empty() {
            return Ok(ids);
        }
        let Some(id) = claim_same_size().await? else {
            return Ok(Vec::new());
        };
        match sum_of(id).await {
            Err(error) if walking::is_gone(&error) => hide(id).await?,
            Err(error) => acloud::log::warn!("a file could not be compared: {error}"),
            Ok(()) => {}
        }
        Ok(vec![id])
    }

    async fn look_at(id: i64) {
        let seen = match read(id).await {
            Ok(true) => glance(id).await,
            Ok(false) => Ok(()),
            Err(error) => Err(error),
        };
        if let Err(error) = seen {
            acloud::log::warn!("a picture could not be read: {error}");
        }
    }

    async fn work(news: &News) -> Result<()> {
        let mut untold = Vec::new();
        for round in 0_u32.. {
            let is_walking = walk_on().await?;
            let ids = claim().await?;
            let compared = if ids.is_empty() && !is_walking && !news.is_ending() {
                compare().await?
            } else {
                Vec::new()
            };
            let is_last =
                (ids.is_empty() && !is_walking && compared.is_empty()) || news.is_ending();
            if !untold.is_empty() && (is_last || round % ROUNDS_BETWEEN_NEWS == 1) {
                announce(std::mem::take(&mut untold)).await?;
            }
            if is_last {
                break;
            }
            for id in ids.clone() {
                look_at(id).await;
            }
            untold.extend(ids);
            untold.extend(compared);
        }
        Ok(())
    }

    #[worker]
    async fn reader(mut news: News) -> Result<()> {
        news.listen(WORK)?;
        while news.next(PAUSE).await? {
            work(&news).await?;
        }
        Ok(())
    }

    struct Eyes {
        finder: Finder,
        knower: Knower,
    }

    #[step]
    fn next_photo() -> Result<Option<Task>> {
        looking::claim()
    }

    #[step]
    fn count_some_again() -> Result<bool> {
        grouping::count_some_again()
    }

    #[step]
    fn fetch_knowledge(name: String, number: u64) -> Result<String> {
        knowledge::piece(&name, number)
    }

    #[step]
    fn fetch_photo(file: String, number: u64) -> Result<String> {
        looking::piece(&file, number)
    }

    #[step]
    fn keep_faces(task: Task, faces: Vec<Seen>) -> Result<()> {
        looking::keep(&task, faces)
    }

    #[step]
    fn put_aside(file: String) -> Result<()> {
        looking::put_aside(&file)
    }

    #[step]
    fn hide(id: i64) -> Result<()> {
        indexing::hide_one(id)
    }

    #[step]
    fn breathe() -> Result<()> {
        Ok(())
    }

    fn added(piece: &str, to: &mut Vec<u8>) -> Result<bool> {
        let before = to.len();
        STANDARD
            .decode_vec(piece, to)
            .map_err(|_| Error::internal("a piece is broken"))?;
        Ok(to.len() > before)
    }

    async fn known(name: &str) -> Result<Vec<u8>> {
        let mut bytes = Vec::new();
        let mut number = 0;
        while added(&fetch_knowledge(name.to_owned(), number).await?, &mut bytes)? {
            number += 1;
        }
        Ok(bytes)
    }

    async fn opened() -> Result<Eyes> {
        let missing = || Error::internal("the knowledge about faces cannot be read");
        let finder = Finder::new(known(knowledge::FINDER).await?).ok_or_else(missing)?;
        breathe().await?;
        let knower = Knower::new(known(knowledge::KNOWER).await?).ok_or_else(missing)?;
        breathe().await?;
        Ok(Eyes { finder, knower })
    }

    async fn unfolded(file: &str) -> Result<Option<Picture>> {
        let mut bytes = Vec::new();
        let mut number = 0;
        while added(&fetch_photo(file.to_owned(), number).await?, &mut bytes)? {
            number += 1;
        }
        let Some(mut unfolding) = Unfolding::new(bytes) else {
            return Ok(None);
        };
        loop {
            breathe().await?;
            match unfolding.goes_on() {
                Some(true) => {}
                Some(false) => return Ok(unfolding.finished()),
                None => return Ok(None),
            }
        }
    }

    async fn faces_in(picture: &Picture, finder: &Finder) -> Result<Option<Vec<Face>>> {
        let Some(mut finding) = finder.begin(picture) else {
            return Ok(None);
        };
        loop {
            breathe().await?;
            match finding.goes_on() {
                Some(true) => {}
                Some(false) => return Ok(finding.faces()),
                None => return Ok(None),
            }
        }
    }

    async fn traits_of(
        picture: &Picture,
        face: &Face,
        knower: &Knower,
    ) -> Result<Option<Vec<f32>>> {
        let Some(mut knowing) = knower.begin(picture, face) else {
            return Ok(None);
        };
        loop {
            breathe().await?;
            match knowing.goes_on() {
                Some(true) => {}
                Some(false) => return Ok(knowing.traits()),
                None => return Ok(None),
            }
        }
    }

    async fn look(task: Task, eyes: &Eyes) -> Result<()> {
        let mut seen = Vec::new();
        if let Some(picture) = unfolded(&task.file).await? {
            let faces = faces_in(&picture, &eyes.finder).await?.unwrap_or_default();
            for face in &faces {
                if let Some(traits) = traits_of(&picture, face, &eyes.knower).await? {
                    seen.push(Seen::new(face, &picture, traits));
                }
            }
        }
        keep_faces(task, seen).await
    }

    #[worker]
    async fn looker(mut news: News) -> Result<()> {
        news.listen(FACES)?;
        while news.next(PAUSE).await? {
            while count_some_again().await? {}
            let mut eyes = None;
            while let Some(task) = next_photo().await? {
                let open = match eyes.take() {
                    Some(open) => open,
                    None => opened().await?,
                };
                let file = task.file.clone();
                match look(task, &open).await {
                    Err(error) if walking::is_gone(&error) => put_aside(file).await?,
                    Err(error) => {
                        acloud::log::warn!("faces are looked for again later: {error}");
                    }
                    Ok(()) => {}
                }
                eyes = Some(open);
                if news.is_ending() {
                    return Ok(());
                }
            }
        }
        Ok(())
    }
}

pub(crate) use service::tell;
