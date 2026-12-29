#[acloud::pages(part)]
pub mod closed {
    use acloud::pages::{Answer, data, done, files};
    use acloud::prelude::*;

    use crate::context::caller;
    use crate::looking_back::{self, After, Asked, Named};
    use crate::sealing::{self, Since, Wanted};
    use crate::stations::{self, StationView};

    #[data]
    struct Listed {
        devices: Vec<StationView>,
    }

    #[data]
    struct Device {
        device: String,
    }

    #[post("/sealed/ask")]
    fn ask(wanted: Json<Wanted>) -> Result<Answer> {
        data(&sealing::ask(&caller()?, wanted.0)?)
    }

    #[post("/sealed/news")]
    fn news(since: Json<Since>) -> Result<Answer> {
        data(&sealing::news(&caller()?, &since.0)?)
    }

    #[post("/sealed/file")]
    fn file(from: Json<Device>) -> Result<Answer> {
        data(&sealing::bring(&caller()?, &from.0.device, &files())?)
    }

    #[post("/sealed/back")]
    fn back(asked: Json<Asked>) -> Result<Answer> {
        data(&looking_back::step(&caller()?, asked.0)?)
    }

    #[post("/sealed/found")]
    fn found(named: Json<Named>) -> Result<Answer> {
        data(&looking_back::named(&caller()?, named.0)?)
    }

    #[post("/sealed/changed")]
    fn changed(since: Json<After>) -> Result<Answer> {
        data(&looking_back::changed(&caller()?, &since.0)?)
    }

    #[post("/sealed/devices")]
    fn devices() -> Result<Answer> {
        let devices = stations::list(&caller()?.id)?;
        data(&Listed { devices })
    }

    #[post("/sealed/devices/end")]
    fn end_device(ended: Json<Device>) -> Result<Answer> {
        stations::end(&caller()?.id, &ended.device)?;
        Ok(done())
    }

    #[post("/sealed/anew")]
    fn begin_anew() -> Result<Answer> {
        stations::begin_anew(&caller()?.id)?;
        Ok(done())
    }
}
