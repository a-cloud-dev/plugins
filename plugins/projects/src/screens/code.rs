#[acloud::data]
pub struct SourceBody {
    pub kind: String,
}

#[acloud::pages(part)]
pub mod pages {
    use acloud::pages::{Answer, data};
    use acloud::prelude::*;

    use super::SourceBody;
    use crate::code::branch::{self, BranchInput};
    use crate::code::sources;
    use crate::project::directory::resolve;
    use crate::screens::bodies::Back;
    use crate::screens::return_to;

    #[post("/{project}/sources")]
    fn open_source(project: String, input: Json<SourceBody>) -> Result<Answer> {
        data(&sources::open(resolve(&project)?, &input.kind)?)
    }

    #[post("/issues/{id}/branch")]
    fn create_branch(id: i64, input: Json<BranchInput>) -> Result<Answer> {
        branch::create(id, &input)?;
        return_to(&input.back)
    }

    #[post("/rules/{id}/address")]
    fn open_rule(id: i64) -> Result<Answer> {
        data(&crate::rules::called::open(id)?)
    }

    #[delete("/{project}/sources/{kind}")]
    fn close_source(project: String, kind: String, input: Json<Back>) -> Result<Answer> {
        sources::close(resolve(&project)?, &kind)?;
        return_to(&input.back)
    }
}
