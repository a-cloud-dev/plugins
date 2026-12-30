use acloud::serde_json::json;

use super::kit::Post;

#[test]
fn folders_are_made_filled_renamed_and_deleted() {
    let mut post = Post::start();
    let id = post.arrive("lena@example.com", "Boat", "Text");
    let folder = post.ask("/folders", json!({"name": "Harbour"}));
    let folder = folder["id"].as_str().unwrap().to_owned();

    post.deed("move", &[&id], "inbox", &folder);
    assert_eq!(post.subjects(&format!("/?in=folder:{folder}")), ["Boat"]);
    assert!(post.subjects("/").is_empty());
    post.put(&format!("/folders/{folder}"), json!({"name": "Port"}));
    assert!(
        post.page("/")["frame"]["folders"]
            .to_string()
            .contains("Port")
    );
    post.delete(&format!("/folders/{folder}"));

    assert_eq!(
        post.page(&format!("/?in=folder:{folder}"))["place"],
        "inbox"
    );
}
