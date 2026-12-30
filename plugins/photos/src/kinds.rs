use acloud::files::Entry;

const PICTURES: &[(&str, &str)] = &[
    ("jpg", "image/jpeg"),
    ("jpeg", "image/jpeg"),
    ("png", "image/png"),
    ("webp", "image/webp"),
    ("gif", "image/gif"),
    ("avif", "image/avif"),
    ("heic", "image/heic"),
    ("heif", "image/heic"),
    ("hif", "image/heic"),
];
const VIDEOS: &[(&str, &str)] = &[
    ("mp4", "video/mp4"),
    ("m4v", "video/mp4"),
    ("mov", "video/quicktime"),
];

pub fn media_type(entry: &Entry) -> Option<&'static str> {
    if entry.is_folder() {
        return None;
    }
    of_name(&entry.name)
}

pub fn of_name(name: &str) -> Option<&'static str> {
    let ending = name.rsplit_once('.')?.1.to_ascii_lowercase();
    PICTURES
        .iter()
        .chain(VIDEOS)
        .find(|(known, _)| *known == ending)
        .map(|(_, media_type)| *media_type)
}

pub fn is_video(media_type: &str) -> bool {
    media_type.starts_with("video/")
}
