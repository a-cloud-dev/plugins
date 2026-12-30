use acloud::serde_json::json;

use crate::closed::{DEVICE, asks, news, permitted, sealed};
use crate::kit::{refused, value};

#[test]
fn a_sealed_file_is_offered_with_its_message_and_without_its_name() {
    let mut office = permitted();
    let way = sealed(&mut office, "ben");
    let room = office.props(&way)["head"]["sealed"]["room"].clone();
    let room = room.as_str().expect("a room").to_owned();
    let device = json!({ "device": DEVICE });
    assert_eq!(
        refused(&office.post("/sealed/file", device.clone())),
        422,
        "no device yet"
    );
    news(&mut office, DEVICE, &json!({}));
    let octets = "application/octet-stream";
    office.app.stand_ins().attach("sealed", octets, &[7, 7, 7]);
    let url = value(office.post("/sealed/file", device))["url"].clone();
    let url = url.as_str().expect("an address");
    let id = url
        .strip_prefix("mxc://cloud.example.com/")
        .expect("our address");

    let line = format!("PUT rooms/{room}/send/m.room.encrypted/one");
    let content = json!({"algorithm": "m.megolm.v1.aes-sha2", "ciphertext": "AwgAEn"});
    asks(&mut office, DEVICE, &line, &content);
    let shown = office.be("ben").props(&way);
    let last = shown["messages"].as_array().expect("messages").last();
    let last = last.expect("a message").clone();
    let file = json!({
        "address": id, "name": "sealed", "media_type": octets, "size": 3, "ready": true,
        "hidden": false, "node": null, "way": "",
    });
    assert_eq!(last["file"], file);
    assert_eq!(last["kind"], "encrypted");

    let event = json!({"event": last["id"], "key": "r"});
    let gone = office.be("ada").post(&format!("{way}/remove"), event);
    assert_eq!(refused(&gone), 200);
    let shown = office.props(&way);
    assert!(!shown["messages"].to_string().contains(id));
}
