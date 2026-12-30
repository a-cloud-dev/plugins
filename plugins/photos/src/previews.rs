use acloud::blobs::Blob;
use acloud::files;
use acloud::prelude::*;

use crate::marks;

const DRAWN_BY_THE_CLOUD: [&str; 4] = ["image/jpeg", "image/png", "image/webp", "image/gif"];

pub fn take(id: i64, picture: &Blob) -> Result<()> {
    let photo = marks::own(id)?;
    if DRAWN_BY_THE_CLOUD.contains(&photo.media_type.as_str()) {
        return Err(Error::invalid("the cloud draws this picture itself"));
    }
    let entry = files::get(&photo.file)?;
    if !entry.writable || entry.version != photo.version {
        return Ok(());
    }
    entry.set_preview(picture)?;
    acloud::live::changed(crate::sources::subject(&me()?.id))
}

#[cfg(test)]
mod tests {
    use acloud::blobs;
    use acloud::db::statement;
    use acloud::testing::TestApp;

    use super::take;

    const SMALL: &[u8] = include_bytes!("../tests/pictures/beach.jpg");

    struct Shelf {
        app: TestApp,
        folder: String,
    }

    impl Shelf {
        fn new(writable: bool) -> acloud::Result<Self> {
            let mut app = TestApp::start(env!("CARGO_MANIFEST_DIR"))?;
            app.sign_in("1", "Ada");
            let folder = app.stand_ins().add_folder(None, "Phone");
            app.stand_ins().give_file("1", &folder, writable);
            Ok(Self { app, folder })
        }

        fn photo(
            &mut self,
            name: &'static str,
            media: &'static str,
        ) -> acloud::Result<(i64, String)> {
            let file = self
                .app
                .stand_ins()
                .add_file(Some(&self.folder), name, b"unknown");
            let kept = file.clone();
            let made = self.app.run(|| {
                let version = acloud::files::get(&file)?.version;
                statement(
                    r#"INSERT INTO "photo" ("person", "file", "version", "name", "media_type", "size",
                           "state", "tries", "due", "taken", "width", "height", "seconds", "camera",
                           "lens", "exposure", "glance", "favourite", "archived", "title", "place", "place_de", "words",
                           "single", "shut", "compared", "print", "sum")
                       VALUES ('1', $1, $2, $3, $4, 9, 'read', 0, now(), 0, 9, 9, 0,
                           '', '', '', '', false, false, '', '', '', '', false, false, false, '', '') RETURNING "id""#,
                )
                .bind(file.clone())
                .bind(version)
                .bind(name.to_owned())
                .bind(media.to_owned())
                .one::<(i64,)>()
            })?;
            Ok((made.unwrap_or_default().0, kept))
        }

        fn give(&mut self, id: i64) -> acloud::Result<()> {
            self.app.run(|| {
                let mut upload = blobs::create("preview.jpg", "image/jpeg")?;
                upload.write(SMALL)?;
                take(id, &upload.finish()?)
            })
        }
    }

    #[test]
    fn a_device_that_shows_a_picture_gives_all_others_its_preview() -> acloud::Result<()> {
        let mut shelf = Shelf::new(true)?;
        let (id, file) = shelf.photo("a.heic", "image/heic")?;

        shelf.give(id)?;

        assert_eq!(shelf.app.stand_ins().preview(&file), Some(SMALL));
        Ok(())
    }

    #[test]
    fn who_may_only_read_a_file_gives_it_no_preview() -> acloud::Result<()> {
        let mut shelf = Shelf::new(false)?;
        let (id, file) = shelf.photo("a.heic", "image/heic")?;

        shelf.give(id)?;

        assert_eq!(shelf.app.stand_ins().preview(&file), None);
        Ok(())
    }

    #[test]
    fn nobody_gives_a_preview_to_the_picture_of_somebody_else() -> acloud::Result<()> {
        let mut shelf = Shelf::new(true)?;
        let (id, file) = shelf.photo("a.heic", "image/heic")?;

        shelf.app.sign_in("2", "Ben");

        assert!(shelf.give(id).is_err());
        assert_eq!(shelf.app.stand_ins().preview(&file), None);
        Ok(())
    }

    #[test]
    fn a_changed_file_does_not_get_the_preview_of_its_old_content() -> acloud::Result<()> {
        let mut shelf = Shelf::new(true)?;
        let (id, file) = shelf.photo("a.heic", "image/heic")?;
        shelf.app.stand_ins().write_file(&file, b"something else");

        shelf.give(id)?;

        assert_eq!(shelf.app.stand_ins().preview(&file), None);
        Ok(())
    }

    #[test]
    fn a_picture_the_cloud_draws_itself_takes_none() -> acloud::Result<()> {
        let mut shelf = Shelf::new(true)?;
        let (id, _) = shelf.photo("a.jpg", "image/jpeg")?;

        assert!(shelf.give(id).is_err());
        Ok(())
    }
}
