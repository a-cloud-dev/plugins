use laravel::prelude::*;

use crate::http::handlers::{
    project_dashboard, project_issues, project_pages, project_rules, project_transfer,
    project_work, project_worklogs, projects_pages, projects_write,
};

pub fn routes(route: &mut Router) {
    projects(route);
    project_extras(route);
}

fn project_extras(route: &mut Router) {
    route.post("/projects/issue/{id}/worklogs", project_worklogs::store);
    route.delete("/projects/worklog/{id}", project_worklogs::destroy);
    route.get("/projects/export", project_transfer::export);
    route.get("/projects/dashboard", project_dashboard::show);
    route.post("/projects/dashboard/gadgets", project_dashboard::store);
    route.delete(
        "/projects/dashboard/gadgets/{id}",
        project_dashboard::destroy,
    );
    route.post("/projects/{project}/import", project_transfer::import);
    route.get("/projects/{project}/rules", project_rules::index);
    route.post("/projects/{project}/rules", project_rules::store);
    route.delete("/projects/rule/{id}", project_rules::destroy);
    route.get("/projects/{project}/candidates", projects_write::candidates);
}

fn projects(route: &mut Router) {
    route.get("/projects", projects_pages::work);
    route.post("/projects", projects_write::store);
    route.get("/projects/directory", projects_pages::directory);
    route.get("/projects/search", projects_pages::search);
    route.get("/projects/notifications", projects_pages::notifications);
    route.get("/projects/quick", project_work::quick);
    route.post("/projects/notices/read", project_work::read_notices);
    route.post("/projects/issue/bulk", project_issues::bulk);
    route.patch("/projects/issue/{id}", project_issues::update);
    route.delete("/projects/issue/{id}", project_issues::destroy);
    route.post("/projects/issue/{id}/move", project_issues::move_issue);
    route.post("/projects/issue/{id}/comments", project_issues::comment);
    route.post("/projects/issue/{id}/links", project_issues::link);
    route.put("/projects/issue/{id}/watch", project_issues::watch);
    route.post("/projects/issue/{id}/attachments", project_issues::attach);
    route.put("/projects/comment/{id}", project_issues::edit_comment);
    route.delete("/projects/comment/{id}", project_issues::delete_comment);
    route.delete("/projects/link/{id}", project_issues::unlink);
    route.delete("/projects/attachment/{id}", project_issues::detach);
    route.put("/projects/sprint/{id}", project_work::rename_sprint);
    route.post("/projects/sprint/{id}/start", project_work::start_sprint);
    route.post(
        "/projects/sprint/{id}/complete",
        project_work::complete_sprint,
    );
    route.delete("/projects/sprint/{id}", project_work::delete_sprint);
    route.post("/projects/filter", project_work::create_filter);
    route.put("/projects/filter/{id}", project_work::update_filter);
    route.delete("/projects/filter/{id}", project_work::delete_filter);
    route.get("/projects/filter/{id}/shares", project_work::filter_shares);
    route.post("/projects/filter/{id}/shares", project_work::share_filter);
    route.delete(
        "/projects/filter/{id}/shares/{share}",
        project_work::unshare_filter,
    );
    route.put("/projects/{project}", projects_write::update);
    route.put("/projects/{project}/star", projects_write::star);
    route.put("/projects/{project}/members", projects_write::set_member);
    route.delete(
        "/projects/{project}/members/{member}",
        projects_write::remove_member,
    );
    route.post("/projects/{project}/config", projects_write::configure);
    route.get("/projects/{project}/config", projects_write::config);
    route.get("/projects/{project}/people", projects_write::people);
    route.post("/projects/{project}/issues", project_issues::store);
    route.post("/projects/{project}/sprints", projects_write::create_sprint);
    route.get("/projects/{project}/board", project_pages::board);
    route.get("/projects/{project}/backlog", project_pages::backlog);
    route.get("/projects/{project}/issues", project_pages::list);
    route.get("/projects/{project}/issues/{key}", project_pages::issue);
    route.get("/projects/{project}/roadmap", project_pages::roadmap);
    route.get("/projects/{project}/reports", project_pages::reports);
    route.get("/projects/{project}/releases", project_pages::releases);
    route.get("/projects/{project}/settings", project_pages::settings);
}
