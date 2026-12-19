use laravel::http::middleware::{LimitBody, Throttle};
use laravel::prelude::*;

use crate::http::handlers::{
    wiki_browse, wiki_comments, wiki_exports, wiki_files, wiki_json, wiki_page_actions, wiki_pages,
    wiki_spaces,
};

pub fn routes(route: &mut Router) {
    browsing(route);
    spaces(route);
    pages(route);
    page_state(route);
    comments(route);
    files(route);
}

fn browsing(route: &mut Router) {
    route.get("/wiki", wiki_browse::home);
    route.get("/wiki/spaces", wiki_browse::spaces);
    route.get("/wiki/search", wiki_browse::search);
    route.get("/wiki/find", wiki_json::find);
    route.post("/wiki/personal", wiki_browse::personal);
}

fn spaces(route: &mut Router) {
    route.post("/wiki/spaces", wiki_spaces::store);
    route.get("/wiki/spaces/{id}", wiki_browse::space);
    route.put("/wiki/spaces/{id}", wiki_spaces::update);
    route.get("/wiki/spaces/{id}/settings", wiki_pages::settings);
    route.get("/wiki/spaces/{id}/trash", wiki_pages::trash);
    route.get("/wiki/spaces/{id}/tree", wiki_json::tree);
    route.get("/wiki/spaces/{id}/templates", wiki_json::templates);
    route.post("/wiki/spaces/{id}/archive", wiki_spaces::archive);
    route.put("/wiki/spaces/{id}/star", wiki_spaces::star);
    route.put("/wiki/spaces/{id}/watch", wiki_spaces::watch);
    route
        .get("/wiki/spaces/{id}/export.pdf", wiki_exports::space_pdf)
        .middleware(Throttle::per_minute(10).bucket("wiki-export"));
    route.put("/wiki/spaces/{id}/grants", wiki_spaces::grant);
    route.put("/wiki/spaces/{id}/home", wiki_spaces::home);
    route.post("/wiki/spaces/{id}/pages", wiki_page_actions::create);
    route.put(
        "/wiki/spaces/{id}/templates/{template}",
        wiki_page_actions::update_template,
    );
    route.delete(
        "/wiki/spaces/{id}/templates/{template}",
        wiki_page_actions::delete_template,
    );
}

fn pages(route: &mut Router) {
    route.get("/wiki/pages/{id}", wiki_pages::show);
    route.delete("/wiki/pages/{id}", wiki_page_actions::purge);
    route.get("/wiki/pages/{id}/edit", wiki_pages::edit);
    route.get("/wiki/pages/{id}/history", wiki_pages::history);
    route
        .put("/wiki/pages/{id}/draft", wiki_json::save_draft)
        .middleware(Throttle::per_minute(240).bucket("wiki-draft"));
    route.delete("/wiki/pages/{id}/draft", wiki_page_actions::discard);
    route.post("/wiki/pages/{id}/publish", wiki_json::publish);
    route.get("/wiki/pages/{id}/versions/{number}", wiki_json::version);
    route.post(
        "/wiki/pages/{id}/versions/{number}/restore",
        wiki_page_actions::restore_version,
    );
    route.get("/wiki/pages/{id}/restrictions", wiki_json::restrictions);
    route.put("/wiki/pages/{id}/restrictions", wiki_page_actions::restrict);
}

fn page_state(route: &mut Router) {
    route.put("/wiki/pages/{id}/look", wiki_page_actions::look);
    route.post("/wiki/pages/{id}/move", wiki_page_actions::relocate);
    route.post("/wiki/pages/{id}/copy", wiki_page_actions::copy);
    route.put("/wiki/pages/{id}/state", wiki_page_actions::state);
    route.put("/wiki/pages/{id}/labels", wiki_page_actions::labels);
    route.put("/wiki/pages/{id}/watch", wiki_page_actions::watch);
    route.put("/wiki/pages/{id}/star", wiki_page_actions::star);
    route.put("/wiki/pages/{id}/reactions", wiki_page_actions::react);
    route.post(
        "/wiki/pages/{id}/template",
        wiki_page_actions::save_template,
    );
}

fn comments(route: &mut Router) {
    route
        .post("/wiki/pages/{id}/comments", wiki_comments::store)
        .middleware(Throttle::per_minute(60).bucket("wiki-comment"));
    route.put("/wiki/comments/{id}", wiki_comments::update);
    route.delete("/wiki/comments/{id}", wiki_comments::destroy);
}

fn files(route: &mut Router) {
    route.get("/wiki/pages/{id}/attachments", wiki_files::index);
    route
        .post("/wiki/pages/{id}/attachments", wiki_files::store)
        .middleware((
            LimitBody::megabytes(26),
            Throttle::per_minute(60).bucket("wiki-attachment"),
        ));
    route.get("/wiki/attachments/{id}", wiki_files::show);
    route.delete("/wiki/attachments/{id}", wiki_files::destroy);
    route
        .get("/wiki/pages/{id}/export.docx", wiki_exports::docx)
        .middleware(Throttle::per_minute(30).bucket("wiki-export"));
    route
        .get("/wiki/pages/{id}/export.pdf", wiki_exports::pdf)
        .middleware(Throttle::per_minute(30).bucket("wiki-export"));
}
