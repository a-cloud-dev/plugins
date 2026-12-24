#[acloud::pages(part)]
pub mod handlers {
    use acloud::pages::{Answer, data, done, files};
    use acloud::prelude::*;

    use crate::access::Access;
    use crate::frame;
    use crate::inputs::{On, Spoken};
    use crate::templates::editing::{self, TextInput};
    use crate::templates::{self, TemplateInput, sharing};

    #[get("/spaces/{key}/templates", read_only)]
    fn space_templates(key: String, spoken: Query<Spoken>) -> Result<Answer> {
        let access = Access::load()?.speaking(&spoken.language);
        let space = frame::by_key(&access, &key)?;
        data(&templates::list(&access, space.id)?)
    }

    #[get("/spaces/{key}/templates/{id}", read_only)]
    fn preview_template(key: String, id: String, spoken: Query<Spoken>) -> Result<Answer> {
        let access = Access::load()?.speaking(&spoken.language);
        let space = frame::by_key(&access, &key)?;
        data(&templates::preview(&access, space.id, &id)?)
    }

    #[get("/spaces/{key}/template", read_only)]
    fn new_template(key: String) -> Result<Answer> {
        let access = Access::load()?;
        editing::show_new(&access, &frame::by_key(&access, &key)?)
    }

    #[post("/spaces/{key}/template")]
    fn create_template(key: String, input: Json<TextInput>) -> Result<Answer> {
        let access = Access::load()?;
        editing::create(&access, &frame::by_key(&access, &key)?, input.0, &files())
    }

    #[get("/spaces/{key}/templates/{id}/edit", read_only)]
    fn edit_template(key: String, id: Id) -> Result<Answer> {
        let access = Access::load()?;
        editing::show_one(&access, &frame::by_key(&access, &key)?, id)
    }

    #[put("/spaces/{key}/templates/{id}")]
    fn change_template(key: String, id: Id, input: Json<TextInput>) -> Result<Answer> {
        let access = Access::load()?;
        let space = frame::by_key(&access, &key)?;
        editing::change(&access, (&space, id), input.0, &files())
    }

    #[put("/spaces/{key}/templates/{id}/shared")]
    fn share_template(key: String, id: Id, input: Json<On>) -> Result<Answer> {
        let access = Access::load()?;
        let space = frame::by_key(&access, &key)?;
        sharing::set(&access, (space.id, id), input.on)?;
        Ok(done())
    }

    #[delete("/spaces/{key}/templates/{id}")]
    fn delete_template(key: String, id: Id) -> Result<Answer> {
        let access = Access::load()?;
        templates::delete(&access, frame::by_key(&access, &key)?.id, id)?;
        Ok(done())
    }

    #[post("/pages/{id}/template")]
    fn save_template(id: Id, input: Json<TemplateInput>) -> Result<Answer> {
        templates::save(&Access::load()?, id, &input)?;
        Ok(done())
    }
}
