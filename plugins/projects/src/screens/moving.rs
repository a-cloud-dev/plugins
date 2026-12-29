#[acloud::pages(part)]
pub mod pages {
    use acloud::pages::{Answer, data};
    use acloud::prelude::*;

    use crate::project::directory::resolve;
    use crate::screens::bodies::ImportBody;
    use crate::screens::return_to;
    use crate::transfer::import::{self, ImportPart};
    use crate::transfer::run;

    #[post("/{project}/import/columns")]
    fn import_columns(project: String, part: Json<ImportPart>) -> Result<Answer> {
        let file = acloud::pages::files().into_iter().next();
        data(&import::columns_of(resolve(&project)?, file, &part)?)
    }

    #[post("/{project}/import")]
    fn import_file(project: String, part: Json<ImportPart>) -> Result<Answer> {
        let file = acloud::pages::files().into_iter().next();
        data(&run::begin(resolve(&project)?, file, &part)?)
    }

    #[post("/{project}/import/{id}")]
    fn change_import(project: String, id: i64, input: Json<ImportBody>) -> Result<Answer> {
        run::change(resolve(&project)?, id, &input.word)?;
        return_to(&input.back)
    }
}
