use acloud::serve::Served;

const NAMES: usize = 2_500;
const WHOLE_CARDS: usize = 500;

fn with_limit(question: &str) -> Option<String> {
    let is_sync = question.trim_end().ends_with("sync-collection>");
    if !is_sync || question.contains("nresults") {
        return None;
    }
    let most = match question.contains("address-data") {
        true => WHOLE_CARDS,
        false => NAMES,
    };
    let (asked, end) = question.split_at(question.rfind("</")?);
    Some(format!(
        "{asked}<limit xmlns=\"DAV:\"><nresults>{most}</nresults></limit>{end}"
    ))
}

pub fn in_parts(mut request: Served) -> Served {
    if request.method == "REPORT" {
        let question = std::str::from_utf8(&request.body).ok();
        if let Some(limited) = question.and_then(with_limit) {
            request.body = limited.into_bytes();
        }
    }
    request
}
