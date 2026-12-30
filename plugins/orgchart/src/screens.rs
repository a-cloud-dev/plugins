#[acloud::pages]
mod handlers {
    use acloud::pages::{Answer, Presentation, data, done, invalid, redirect, show, wants};
    use acloud::prelude::*;

    use crate::access::{self, Reach};
    use crate::charts::{self, AccessInput, NameInput, SettingsInput};
    use crate::columns::{self, Columns};
    use crate::edit::{self, Done, Input, OwnInput};
    use crate::filed::{self, FileInput};
    use crate::history;
    use crate::import;
    use crate::views::{self, Frame};
    use crate::{card, day, names, offered, planned, seekers, state};

    #[data]
    struct ChartQuery {
        #[serde(default)]
        show: String,
        at: Option<i64>,
    }

    #[data]
    struct ExportQuery {
        from: Option<i64>,
    }

    #[data]
    struct ColumnsQuery {
        from: usize,
    }

    #[data]
    struct WordsQuery {
        #[serde(default)]
        q: String,
    }

    #[data]
    struct HistoryQuery {
        before: Option<i64>,
    }

    #[data]
    struct StepInput {
        step: String,
    }

    #[get("/")]
    fn start() -> Result<Answer> {
        match access::visible()?.first() {
            Some(chart) => Ok(redirect(format!("/c/{}", chart.id))),
            None => show(&views::Start {
                is_administrator: access::is_administrator()?,
            }),
        }
    }

    #[post("/charts")]
    fn create_chart(input: Json<NameInput>) -> Result<Answer> {
        Ok(redirect(format!("/c/{}", charts::create(&input)?)))
    }

    #[get("/c/{id}")]
    fn chart(id: Id, query: Query<ChartQuery>) -> Result<Answer> {
        let reach = access::open(id)?;
        let columns = if wants("columns") {
            names::refresh(&reach.chart, &day::today(&reach.chart.zone)?)?;
            columns::of(&reach, &state::all(id)?, 0)?
        } else {
            Columns::default()
        };
        let shown = match query.show.as_str() {
            "departments" => "departments",
            "people" => "people",
            _ => "chart",
        };
        let answer = show(&views::Board {
            frame: Frame::of(&reach)?,
            show: shown.to_owned(),
            at: query.at,
            columns,
            card: opened(&reach, query.at)?,
        })?;
        Ok(answer.watch(&reach.chart, &["frame", "columns", "card"]))
    }

    #[get("/c/{id}/columns")]
    fn more_columns(id: Id, query: Query<ColumnsQuery>) -> Result<Answer> {
        let reach = access::open(id)?;
        data(&columns::of(&reach, &state::all(id)?, query.from)?)
    }

    fn opened(reach: &Reach, at: Option<i64>) -> Result<Option<card::Card>> {
        let Some(seat) = at.filter(|_| wants("card")) else {
            return Ok(None);
        };
        match card::of(reach, seat) {
            Err(error) if error.kind() == acloud::ErrorKind::NotFound => Ok(None),
            found => found.map(Some),
        }
    }

    #[get("/c/{id}/seats/{seat}")]
    fn one_seat(id: Id, seat: i64) -> Result<Answer> {
        data(&card::of(&access::open(id)?, seat)?)
    }

    fn told(done: Done) -> Result<Answer> {
        data(&done)
    }

    #[post("/c/{id}/seats")]
    fn add_seat(id: Id, input: Json<Input>) -> Result<Answer> {
        told(edit::create(&access::locked(id)?, &input)?)
    }

    #[put("/c/{id}/seats/{seat}")]
    fn change_seat(id: Id, seat: i64, input: Json<Input>) -> Result<Answer> {
        told(edit::change(&access::locked(id)?, seat, &input)?)
    }

    #[delete("/c/{id}/seats/{seat}")]
    fn remove_seat(id: Id, seat: i64) -> Result<Answer> {
        told(edit::remove(&access::locked(id)?, seat)?)
    }

    #[put("/c/{id}/me")]
    fn my_details(id: Id, input: Json<OwnInput>) -> Result<Answer> {
        told(edit::own_details(&access::locked(id)?, &input)?)
    }

    #[post("/c/{id}/undo")]
    fn undo(id: Id, input: Json<StepInput>) -> Result<Answer> {
        history::undo(&access::locked(id)?, &input.step)?;
        Ok(done())
    }

    #[get("/c/{id}/people")]
    fn people(id: Id, query: Query<WordsQuery>) -> Result<Answer> {
        data(&seekers::find(&access::open(id)?, &query.q)?)
    }

    #[get("/c/{id}/changes")]
    fn changes(id: Id) -> Result<Answer> {
        let reach = access::open(id)?;
        let answer = show(&views::Changes {
            steps: history::read(&reach, None)?,
            ahead: planned::ahead(&reach)?,
            frame: Frame::of(&reach)?,
        })?;
        Ok(answer.watch(&reach.chart, &["frame", "steps", "ahead"]))
    }

    #[get("/c/{id}/changes/earlier")]
    fn earlier(id: Id, query: Query<HistoryQuery>) -> Result<Answer> {
        data(&history::read(&access::open(id)?, query.before)?)
    }

    #[delete("/c/{id}/planned/{row}")]
    fn cancel(id: Id, row: Id) -> Result<Answer> {
        planned::cancel(&access::locked(id)?, row)?;
        Ok(done())
    }

    fn exported(reach: &Reach, from: Option<i64>, made: bool) -> Result<Answer> {
        let columns = if wants("columns") {
            columns::of(reach, &state::all(reach.chart.id)?, 0)?
        } else {
            Columns::default()
        };
        show(&views::Export {
            frame: Frame::of(reach)?,
            from,
            columns,
            kept: filed::all(reach)?,
            made,
        })
    }

    #[get("/c/{id}/export")]
    fn export(id: Id, query: Query<ExportQuery>) -> Result<Answer> {
        let reach = access::open(id)?;
        let answer = exported(&reach, query.from, false)?;
        Ok(answer.watch(&reach.chart, &["frame", "columns"]))
    }

    #[post("/c/{id}/export")]
    fn hand_over(id: Id, input: Json<FileInput>) -> Result<Answer> {
        let reach = access::open(id)?;
        let blob = filed::content(&reach, input.kind)?;
        offered::keep(&reach, &blob)?;
        let answer = exported(&reach, None, true)?;
        Ok(answer.file("made", &blob, Presentation::Download))
    }

    #[post("/c/{id}/export/files")]
    fn keep_in_files(id: Id, input: Json<FileInput>) -> Result<Answer> {
        if filed::keep(&access::open(id)?, &input)? {
            Ok(done())
        } else {
            Ok(invalid("folder", "where"))
        }
    }

    #[get("/c/{id}/import")]
    fn exchange(id: Id) -> Result<Answer> {
        let reach = access::open(id)?;
        reach.require_edit()?;
        show(&views::Exchange {
            frame: Frame::of(&reach)?,
            preview: None,
        })
    }

    #[post("/c/{id}/import")]
    fn bring(id: Id) -> Result<Answer> {
        let made = import::take(&access::open(id)?)?;
        Ok(redirect(format!("/c/{id}/import/{}", made.id)))
    }

    #[get("/c/{id}/import/{row}")]
    fn preview(id: Id, row: Id) -> Result<Answer> {
        let reach = access::open(id)?;
        let answer = show(&views::Exchange {
            preview: Some(import::preview(&reach, row)?),
            frame: Frame::of(&reach)?,
        })?;
        Ok(answer.watch(&reach.chart, &["preview"]))
    }

    #[post("/c/{id}/import/{row}")]
    fn take_over(id: Id, row: Id) -> Result<Answer> {
        import::take_over(&access::locked(id)?, row)?;
        Ok(redirect(format!("/c/{id}/import/{row}")))
    }

    #[put("/c/{id}/import/{row}/same")]
    fn same_person(id: Id, row: Id, input: Json<import::SameInput>) -> Result<Answer> {
        import::same(&access::locked(id)?, row, &input.0)?;
        Ok(redirect(format!("/c/{id}/import/{row}")))
    }

    #[delete("/c/{id}/import/{row}")]
    fn drop_import(id: Id, row: Id) -> Result<Answer> {
        import::drop_mine(&access::locked(id)?, row)?;
        Ok(redirect(format!("/c/{id}/import")))
    }

    #[get("/c/{id}/settings")]
    fn settings(id: Id) -> Result<Answer> {
        let reach = access::open(id)?;
        let access = charts::access(&reach)?;
        let answer = show(&views::Settings {
            frame: Frame::of(&reach)?,
            leads_edit: reach.chart.leads_edit,
            own_details: reach.chart.own_details,
            hidden: reach.chart.hidden.0.clone(),
            access,
        })?;
        Ok(answer.watch(&reach.chart, &["frame", "access"]))
    }

    #[put("/c/{id}/settings")]
    fn set(id: Id, input: Json<SettingsInput>) -> Result<Answer> {
        charts::set(access::locked(id)?, &input)?;
        Ok(done())
    }

    #[delete("/c/{id}")]
    fn delete_chart(id: Id, input: Json<NameInput>) -> Result<Answer> {
        charts::delete(&access::locked(id)?, &input)?;
        Ok(redirect("/"))
    }

    #[get("/c/{id}/access")]
    fn parties(id: Id, query: Query<WordsQuery>) -> Result<Answer> {
        data(&charts::parties(&access::open(id)?, &query.q)?)
    }

    #[put("/c/{id}/access")]
    fn let_in(id: Id, input: Json<AccessInput>) -> Result<Answer> {
        charts::let_in(&access::locked(id)?, &input)?;
        Ok(done())
    }
}
