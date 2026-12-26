#[acloud::pages(part)]
pub mod handlers {
    use acloud::pages::{Answer, files, redirect};
    use acloud::prelude::*;

    use crate::access::{Access, Role};
    use crate::inputs::ExportInput;
    use crate::language::refuse;
    use crate::transfer::{self, shown};
    use crate::{details, frame, import};

    fn to_transfer(id: Id) -> Result<Answer> {
        Ok(redirect(format!("/transfers/{id}")))
    }

    #[post("/spaces/{key}/import")]
    fn import_pages(key: String) -> Result<Answer> {
        let access = Access::load()?;
        let space = frame::by_key(&access, &key)?.id;
        let files = files();
        match files.as_slice() {
            [one] if transfer::is_archive(one) => {
                to_transfer(transfer::bring_in(&access, space, one)?)
            }
            all if all.iter().any(transfer::is_archive) => Err(refuse(
                "Import one zip archive at a time",
                "Importiere immer nur ein Zip-Archiv auf einmal",
            )),
            all => {
                import::files(&access, space, all)?;
                Ok(redirect(format!("/spaces/{key}/pages")))
            }
        }
    }

    #[get("/spaces/{key}/export", read_only)]
    fn space_export(key: String) -> Result<Answer> {
        details::space_export(&key)
    }

    #[get("/spaces/{key}/export/{part}")]
    fn space_files(key: String, part: i64) -> Result<Answer> {
        details::space_files(&key, part)
    }

    #[post("/spaces/{key}/export")]
    fn export_space(key: String, input: Json<ExportInput>) -> Result<Answer> {
        let access = Access::load()?;
        let space = frame::by_key(&access, &key)?.id;
        to_transfer(transfer::send_out(&access, space, None, &input.form)?)
    }

    #[post("/pages/{id}/export")]
    fn export_pages(id: Id, input: Json<ExportInput>) -> Result<Answer> {
        let access = Access::load()?;
        let space = access.page(id, Role::View)?.page.space;
        to_transfer(transfer::send_out(&access, space, Some(id), &input.form)?)
    }

    #[get("/transfers/{id}", read_only)]
    fn shown(id: Id) -> Result<Answer> {
        shown::view(&Access::load()?, id)
    }

    #[delete("/transfers/{id}/pages")]
    fn take_back(id: Id) -> Result<Answer> {
        transfer::take_back(&Access::load()?, id)?;
        to_transfer(id)
    }
}
