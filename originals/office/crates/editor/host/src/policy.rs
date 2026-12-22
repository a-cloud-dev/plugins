use serde_json::Value;

const FORBIDDEN_PREFIXES: &[&str] = &[
    "file.",
    "macro.",
    "automate.",
    "app.",
    "window.",
    "python.",
    "options.",
    "packs.",
];
const FORBIDDEN_PARAMS: &[&str] = &["path", "url", "uri", "command", "script", "program"];
const MAX_PARAMS_BYTES: usize = 16 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal(pub String);

pub fn refusal(id: &str, params: &Value) -> Option<Refusal> {
    if FORBIDDEN_PREFIXES.iter().any(|p| id.starts_with(p)) {
        return Some(Refusal(format!(
            "`{id}` is not available in the browser host"
        )));
    }
    if let Some(object) = params.as_object()
        && let Some(key) = object
            .keys()
            .find(|k| FORBIDDEN_PARAMS.contains(&k.as_str()))
    {
        return Some(Refusal(format!(
            "parameter `{key}` is not accepted in the browser host"
        )));
    }
    let size = params.to_string().len();
    (size > MAX_PARAMS_BYTES).then(|| {
        Refusal(format!(
            "parameters of {size} bytes are over the {MAX_PARAMS_BYTES} byte limit"
        ))
    })
}
