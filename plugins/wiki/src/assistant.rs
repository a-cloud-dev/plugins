#[acloud::tools]
pub mod tools {
    use acloud::prelude::*;
    use acloud::serde_json::{Value, json};
    use acloud::tools::Outcome;

    use crate::access::{Access, Role};
    use crate::comments::{self, CommentInput};
    use crate::content;
    use crate::document;
    use crate::inputs::DraftInput;
    use crate::language::refuse;
    use crate::pages::{self, PageInput};
    use crate::part::Turn;
    use crate::search::{self, Filter};
    use crate::tasks::{self, TaskFilter};
    use crate::transfer::alone;
    use crate::{blocks, fills, frame, markdown, reader};

    const MOST: usize = 20;
    const MOST_TASKS: i64 = 50;
    const MOST_TEXT: usize = 60_000;

    fn address(page: Id) -> String {
        format!("{}{page}", document::PAGE_PREFIX)
    }

    fn written(text: &str) -> Value {
        let mut found = reader::read(text);
        alone(&mut found);
        if found.is_empty() {
            return document::blank();
        }
        blocks::document(found)
    }

    #[tool(
        read,
        about(
            en = "List the spaces of the wiki the person can read, with their keys.",
            de = "Nennt die Bereiche des Wikis, die die Person lesen darf, mit ihren Kürzeln."
        )
    )]
    fn list_wiki_spaces() -> Result<Outcome> {
        let found = frame::spaces(&Access::load()?, "", false)?;
        let lines = found
            .iter()
            .map(|space| format!("{}: {}", space.key, space.name));
        let text = lines.collect::<Vec<_>>().join("\n");
        let data = found
            .iter()
            .map(|space| json!({"key": space.key, "name": space.name}));
        Outcome::new(text).data(&data.collect::<Vec<_>>())
    }

    #[tool(
        read,
        about(
            en = "Find wiki pages by words in their title or text, in all spaces or in the space with this key.",
            de = "Findet Seiten im Wiki nach Worten in Titel oder Text, in allen Bereichen oder in dem mit diesem Kürzel."
        )
    )]
    fn find_wiki_pages(words: String, space: Option<String>) -> Result<Outcome> {
        let filter = Filter {
            q: words,
            space: space.unwrap_or_default(),
            ..Filter::default()
        };
        let hits = search::search(&Access::load()?, &filter)?.hits;
        let pages = hits.into_iter().filter(|hit| hit.comment.is_none());
        let pages: Vec<_> = pages.take(MOST).collect();
        let lines = pages.iter().map(|hit| {
            format!(
                "{} ({}, page {}): {}",
                hit.title, hit.space, hit.id, hit.excerpt
            )
        });
        let text = lines.collect::<Vec<_>>().join("\n");
        let data = pages.iter().map(|hit| {
            json!({"page": hit.id, "title": hit.title, "space": hit.space, "link": address(hit.id)})
        });
        Outcome::new(text).data(&data.collect::<Vec<_>>())
    }

    #[tool(
        read,
        about(
            en = "Read a wiki page as Markdown. The number comes from the search or from the link of the page.",
            de = "Liest eine Seite des Wikis als Markdown. Die Nummer kommt aus der Suche oder aus dem Link der Seite."
        )
    )]
    fn read_wiki_page(page: i64) -> Result<Outcome> {
        let access = Access::load()?;
        let found = access.page(Id::from(page), Role::View)?.page;
        let doc = fills::written(&access, &found, content::shown_doc(&access, &found)?)?;
        let text: String = markdown::write(&doc).chars().take(MOST_TEXT).collect();
        let head = json!({"page": page, "title": found.title, "link": address(found.id)});
        Outcome::new(format!("# {}\n\n{text}", found.title)).data(&head)
    }

    #[tool(
        read,
        about(
            en = "List the open tasks the person has on wiki pages, the earliest day first.",
            de = "Nennt die offenen Aufgaben der Person auf Seiten des Wikis, den frühesten Tag zuerst."
        )
    )]
    fn list_wiki_tasks() -> Result<Outcome> {
        let found = tasks::list(
            &Access::load()?,
            &TaskFilter::default(),
            Turn::first(MOST_TASKS),
        )?;
        let lines = found.iter().map(|task| {
            let due = task.due.as_deref().unwrap_or("-");
            format!("{due} {} ({}, page {})", task.text, task.title, task.page)
        });
        let text = lines.collect::<Vec<_>>().join("\n");
        let data = found.iter().map(|task| {
            json!({"task": task.text, "due": task.due, "page": task.page, "title": task.title})
        });
        Outcome::new(text).data(&data.collect::<Vec<_>>())
    }

    #[tool(
        write,
        about(
            en = "Start a new wiki page from Markdown. It stays a draft only the person sees until they publish it.",
            de = "Beginnt eine neue Seite im Wiki aus Markdown. Sie bleibt ein Entwurf, den nur die Person sieht, bis sie ihn veröffentlicht."
        )
    )]
    fn draft_wiki_page(
        space: String,
        title: String,
        text: String,
        below: Option<i64>,
    ) -> Result<Outcome> {
        let access = Access::load()?;
        let input = PageInput {
            space: frame::by_key(&access, &space)?.id,
            parent: below.map(Id::from),
            title: title.clone(),
            template: String::new(),
            post: false,
        };
        let page = pages::create(&access, &input)?;
        let draft = DraftInput {
            title,
            doc: written(&text),
            base: None,
            since: None,
            force: true,
        };
        content::save_draft(&access, page, draft, &[])?;
        let link = format!("{}/edit", address(page));
        Outcome::new(format!("The draft is ready: {link}"))
            .data(&json!({"page": page, "link": link}))
    }

    #[tool(
        write,
        about(
            en = "Comment on a wiki page in the name of the person.",
            de = "Kommentiert eine Seite des Wikis im Namen der Person."
        )
    )]
    fn comment_on_wiki_page(page: i64, text: String) -> Result<String> {
        if text.trim().is_empty() {
            return Err(refuse("Write something first", "Schreib zuerst etwas"));
        }
        let input = CommentInput {
            body: written(&text),
            parent: None,
            quote: None,
            block: None,
        };
        comments::add(&Access::load()?, Id::from(page), input)?;
        Ok("The comment is on the page.".to_owned())
    }
}
