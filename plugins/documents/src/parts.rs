#[acloud::service]
mod service {
    use std::future::IntoFuture as _;
    use std::time::Duration;

    use acloud::ErrorKind;
    use acloud::prelude::*;
    use acloud::service::News;
    use base64::Engine as _;
    use base64::engine::general_purpose::STANDARD;
    use documents_engine::Reader;

    use crate::languages;
    use crate::nudge::nudged;
    use crate::order;
    use crate::pdf::Unfolding;
    use crate::queue::{self, Drawn, Said, Task, Work};
    use crate::reading::{self, Picture, Sheet};
    use crate::recital::{Recital, Trial, tried};
    use crate::rules;
    use crate::source;

    type Readers = Vec<(String, Reader)>;

    const LONGEST: Duration = Duration::from_secs(60);
    const SHORT: Duration = Duration::from_secs(2);

    #[step]
    fn next_folder() -> Result<Option<i64>> {
        source::next()
    }

    #[step]
    fn walk_folder(source: i64) -> Result<()> {
        source::walk(source)
    }

    #[step]
    fn tidy_up() -> Result<()> {
        source::tidy()
    }

    #[step]
    fn put_folder_off(source: i64) -> Result<()> {
        source::put_off(source)
    }

    #[step]
    fn take_paper() -> Result<Option<Task>> {
        queue::take()
    }

    #[step]
    fn resume_papers() -> Result<()> {
        queue::resume()
    }

    #[step]
    fn has_paper_soon() -> Result<bool> {
        queue::is_due_soon(SHORT * 5)
    }

    #[step]
    fn open_paper(paper: i64) -> Result<()> {
        queue::open(paper)
    }

    #[step]
    fn look_at_pages(paper: i64, version: String, from: i64, many: i64) -> Result<()> {
        queue::words(paper, &version, (from, many))
    }

    #[step]
    fn draw_page(paper: i64, at: (String, i64), is_photo: bool) -> Result<Option<Drawn>> {
        let (version, page) = at;
        let draw = if is_photo {
            queue::photo
        } else {
            queue::picture
        };
        draw(paper, &version, page)
    }

    #[step]
    fn fetch_piece(picture: String, number: u64) -> Result<String> {
        queue::piece(&picture, number)
    }

    #[step]
    fn keep_page(paper: i64, version: String, page: i64, said: Said) -> Result<()> {
        queue::read(paper, &version, page, said)
    }

    #[step]
    fn chosen_languages() -> Result<Vec<String>> {
        languages::chosen()
    }

    #[step]
    fn piece_of_model(language: String, from: u64) -> Result<String> {
        languages::piece(&language, from)
    }

    #[step]
    fn skip_page(paper: i64, page: i64) -> Result<()> {
        queue::skip(paper, page)
    }

    #[step]
    fn is_out(paper: i64) -> Result<bool> {
        queue::is_out(paper)
    }

    #[step]
    fn try_again(paper: i64, is_out: bool) -> Result<()> {
        queue::try_again(paper, is_out)
    }

    #[step]
    fn close_paper(paper: i64) -> Result<()> {
        queue::close(paper)
    }

    #[step]
    fn take_done() -> Result<Option<i64>> {
        order::take()
    }

    #[step]
    fn find_facts(paper: i64) -> Result<()> {
        order::read(paper)
    }

    #[step]
    fn spread_lessons() -> Result<bool> {
        order::spread()
    }

    #[step]
    fn guess_some() -> Result<bool> {
        order::guess()
    }

    #[step]
    fn has_lessons() -> Result<bool> {
        Ok(order::is_waiting()? || rules::is_waiting()?)
    }

    #[step]
    fn wake_rules() -> Result<bool> {
        rules::wake()
    }

    #[step]
    fn tell_some() -> Result<bool> {
        rules::tell_some()
    }

    #[step]
    fn breathe() -> Result<()> {
        Ok(())
    }

    async fn awake(news: &mut News, rest: Duration) -> Result<bool> {
        nudged(news.next(rest), breathe().into_future()).await
    }

    #[step]
    fn has_folder_soon() -> Result<bool> {
        source::soon()
    }

    #[worker]
    async fn walking(mut news: News) -> Result<()> {
        news.listen(source::FOLDERS)?;
        if let Err(error) = tidy_up().await {
            acloud::log::warn!("old papers are cleared later: {:?}", error.kind());
        }
        let mut rest = LONGEST;
        while awake(&mut news, rest).await? {
            while let Some(source) = next_folder().await? {
                if let Err(error) = walk_folder(source).await {
                    acloud::log::warn!("a folder is looked at again later: {:?}", error.kind());
                    put_folder_off(source).await?;
                }
                if news.is_ending() {
                    return Ok(());
                }
            }
            let is_soon = has_folder_soon().await?;
            rest = if is_soon { SHORT } else { LONGEST };
        }
        Ok(())
    }

    #[worker]
    async fn reading(mut news: News) -> Result<()> {
        news.listen(source::PAPERS)?;
        resume_papers().await?;
        let (mut readers, mut rest) = (Readers::new(), SHORT);
        while awake(&mut news, rest).await? {
            while let Some(task) = take_paper().await? {
                let paper = task.paper;
                if let Err(error) = work_on(task, &mut readers).await {
                    acloud::log::warn!("a page is tried again: {:?}", error.kind());
                    let is_out = is_out(paper).await.unwrap_or(true);
                    try_again(paper, is_out).await?;
                }
                if news.is_ending() {
                    return Ok(());
                }
            }
            let is_soon = has_paper_soon().await?;
            rest = if is_soon { SHORT } else { LONGEST / 6 };
        }
        Ok(())
    }

    #[worker]
    async fn ordering(mut news: News) -> Result<()> {
        news.listen(order::ORDER)?;
        let mut rest = LONGEST;
        while awake(&mut news, rest).await? {
            while order_some().await.unwrap_or_else(put_off) {
                if news.is_ending() {
                    return Ok(());
                }
            }
            let is_soon = has_lessons().await?;
            rest = if is_soon { SHORT } else { LONGEST };
        }
        Ok(())
    }

    fn put_off(error: Error) -> bool {
        acloud::log::warn!(
            "a part of the order is made again later: {:?}",
            error.kind()
        );
        false
    }

    async fn order_some() -> Result<bool> {
        while let Some(paper) = take_done().await? {
            find_facts(paper).await.map_or_else(put_off, |()| true);
        }
        Ok(spread_lessons().await?
            | wake_rules().await?
            | guess_some().await?
            | tell_some().await?)
    }

    async fn work_on(task: Task, readers: &mut Readers) -> Result<()> {
        let (paper, version) = (task.paper, task.version);
        match task.work {
            Work::Open => open_paper(paper).await,
            Work::Words { from, many } => look_at_pages(paper, version, from, many).await,
            Work::Scan { page } => scan(paper, &version, page, readers).await,
            Work::Mark { page } => mark(paper, &version, page).await,
            Work::Close => close_paper(paper).await,
        }
    }

    async fn seen(paper: i64, version: &str, page: i64) -> Result<Option<Picture>> {
        let mut drawn = draw_page(paper, (version.to_owned(), page), false).await;
        if matches!(&drawn, Err(error) if error.kind() == ErrorKind::Unavailable) {
            drawn = draw_page(paper, (version.to_owned(), page), true).await;
        }
        let Some(drawn) = drawn? else {
            return Ok(None);
        };
        let picture = pictured(drawn).await?;
        if picture.is_none() {
            skip_page(paper, page).await?;
        }
        Ok(picture)
    }

    async fn mark(paper: i64, version: &str, page: i64) -> Result<()> {
        let Some(picture) = seen(paper, version, page).await? else {
            return Ok(());
        };
        breathe().await?;
        let said = Said {
            codes: reading::labels(&picture),
            ..Said::default()
        };
        keep_page(paper, version.to_owned(), page, said).await
    }

    async fn scan(paper: i64, version: &str, page: i64, readers: &mut Readers) -> Result<()> {
        let Some(picture) = seen(paper, version, page).await? else {
            return Ok(());
        };
        breathe().await?;
        let codes = reading::labels(&picture);
        let (picture, pieces) = prepared(picture).await?;
        let languages = chosen_languages().await?;
        load(readers, &languages).await?;
        let mut trial = Trial::new(&pieces, readers.len());
        while let Some((language, piece)) = trial.following() {
            if let Some((_, reader)) = readers.get_mut(language) {
                trial.note(language, piece, tried(reader, &picture, piece));
            }
            breathe().await?;
        }
        let (language, known) = trial.finished();
        let Some((_, reader)) = readers.get_mut(language) else {
            return Err(Error::internal("the reader does not start"));
        };
        let mut recital = Recital::new(reader, &picture, known);
        for piece in &pieces {
            recital.read(piece);
            breathe().await?;
        }
        let said = Said {
            text: recital.text,
            sure: recital.sure,
            languages,
            codes,
        };
        keep_page(paper, version.to_owned(), page, said).await
    }

    fn unwrapped(piece: &str, to: &mut Vec<u8>) -> Result<()> {
        let done = STANDARD.decode_vec(piece, to);
        done.map_err(|_| Error::internal("a piece is broken"))
    }

    async fn load(readers: &mut Readers, languages: &[String]) -> Result<()> {
        if readers.iter().map(|(language, _)| language).eq(languages) {
            return Ok(());
        }
        readers.clear();
        for language in languages {
            let mut model = Vec::new();
            loop {
                let piece = piece_of_model(language.clone(), model.len() as u64).await?;
                if piece.is_empty() {
                    break;
                }
                unwrapped(&piece, &mut model)?;
            }
            let reader = Reader::start(&model);
            let reader = reader.ok_or_else(|| Error::internal("the reader does not start"))?;
            readers.push((language.clone(), reader));
            breathe().await?;
        }
        Ok(())
    }

    async fn pictured(drawn: Drawn) -> Result<Option<Picture>> {
        let bytes = fetched(&drawn).await?;
        let Some(place) = drawn.photo else {
            return Ok(Picture::new(bytes, drawn.width, drawn.height));
        };
        let Some(mut unfolding) = Unfolding::new(&bytes, place) else {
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

    async fn fetched(drawn: &Drawn) -> Result<Vec<u8>> {
        let mut bytes = Vec::with_capacity(drawn.size);
        for number in 0.. {
            let piece = fetch_piece(drawn.picture.clone(), number).await?;
            let before = bytes.len();
            unwrapped(&piece, &mut bytes)?;
            if bytes.len() >= drawn.size || bytes.len() == before {
                break;
            }
        }
        Ok(bytes)
    }

    async fn prepared(mut picture: Picture) -> Result<(Picture, Vec<reading::Piece>)> {
        breathe().await?;
        if let Some(soft) = reading::soft(&mut picture) {
            breathe().await?;
            picture = reading::lit(picture, soft);
        }
        breathe().await?;
        picture = reading::straight(picture);
        breathe().await?;
        let sheet = Sheet::of(picture);
        breathe().await?;
        let sheet = sheet.without_rules();
        breathe().await?;
        let read = sheet.pieces();
        breathe().await?;
        Ok(read)
    }
}

pub(crate) use service::tell;
