use laravel::http::middleware::LimitUploads;
use laravel::prelude::*;

use crate::http::handlers::{
    mail_attachments, mail_compose, mail_folders, mail_messages, mail_page, mail_remote,
    mail_rules, mail_settings,
};

pub fn routes(route: &mut Router) {
    route.get("/mail", mail_page::index);
    route.get("/mail/folders/{id}", mail_page::folder);
    route.get("/mail/search", mail_page::search);
    route.put("/mail/settings", mail_settings::update);
    route.post("/mail/rules", mail_rules::store);
    route.put("/mail/rules/{id}", mail_rules::update);
    route.delete("/mail/rules/{id}", mail_rules::destroy);
    route.put("/mail/vacation", mail_rules::vacation);
    route.get("/mail/suggestions", mail_settings::suggestions);
    route.post("/mail/folders", mail_folders::store);
    route.put("/mail/folders/{id}", mail_folders::update);
    route.delete("/mail/folders/{id}", mail_folders::destroy);
    route.post("/mail/messages/flags", mail_messages::flags);
    route.post("/mail/messages/move", mail_messages::relocate);
    route.post("/mail/messages/labels", mail_messages::labels);
    route.get("/mail/messages/{mailbox}/{uid}/remote", mail_remote::remote);
    route.get(
        "/mail/messages/{mailbox}/{uid}/source",
        mail_messages::source,
    );
    route.get("/mail/messages/{mailbox}/{uid}/print", mail_messages::print);
    route.get(
        "/mail/messages/{mailbox}/{uid}/attachments/{index}",
        mail_messages::attachment,
    );
    route.post(
        "/mail/messages/{mailbox}/{uid}/attachments/{index}/save",
        mail_attachments::save,
    );
    route
        .post("/mail/send", mail_compose::send)
        .middleware(LimitUploads::megabytes(32));
    route
        .post("/mail/drafts", mail_compose::draft)
        .middleware(LimitUploads::megabytes(32));
}
