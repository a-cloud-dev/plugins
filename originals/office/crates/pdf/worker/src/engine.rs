use std::path::Path;

use pdfcraft_automation::{Automation, Content};
use serde_json::{Value, json};

use acloud_pdf::{ALLOWED_TOOLS, INPUT, PdfError, REPLY, REQUEST, Reply, Request, Result, Step};
use acloud_sandbox::frames;

fn plain_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && !name.starts_with('.')
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
}

fn refused(error: impl std::fmt::Display) -> PdfError {
    PdfError::Refused(error.to_string())
}

fn open_input(tools: &mut Automation, password: Option<&str>) -> Result<u64> {
    let mut args = json!({ "path": INPUT });
    if let Some(password) = password {
        args["password"] = json!(password);
    }
    match tools.call("doc_open", &args) {
        Ok(content) => first_json(&content)
            .and_then(|value| value["doc"].as_u64())
            .ok_or_else(|| PdfError::Child("the document has no id".into())),
        Err(error) if error.to_string().contains("password") && password.is_some() => {
            Err(PdfError::WrongPassword)
        }
        Err(error) if error.to_string().contains("password") => Err(PdfError::PasswordRequired),
        Err(error) => Err(refused(error)),
    }
}

fn first_json(content: &[Content]) -> Option<&Value> {
    content.iter().find_map(|part| match part {
        Content::Json(value) => Some(value),
        Content::Png { .. } => None,
    })
}

fn run_step(
    tools: &mut Automation,
    index: usize,
    step: &Step,
    doc: Option<u64>,
    scratch: &Path,
    pictures: &mut Vec<String>,
) -> Result<Value> {
    if !ALLOWED_TOOLS.contains(&step.tool.as_str()) {
        return Err(PdfError::Refused(format!("{} is not allowed", step.tool)));
    }
    let mut args = if step.args.is_null() {
        json!({})
    } else {
        step.args.clone()
    };
    if let (true, Some(doc), Some(object)) = (step.on_doc, doc, args.as_object_mut()) {
        object.insert("doc".into(), json!(doc));
    }
    let content = tools.call(&step.tool, &args).map_err(refused)?;
    let mut result = first_json(&content).cloned().unwrap_or_else(|| json!({}));
    for part in &content {
        if let Content::Png {
            data,
            width,
            height,
        } = part
        {
            let name = format!("step{index}.png");
            std::fs::write(scratch.join(&name), data)?;
            result["png"] = json!({ "file": name, "width": width, "height": height });
            pictures.push(name);
        }
    }
    Ok(result)
}

fn names_in(folder: &Path) -> Result<Vec<String>> {
    let mut names = Vec::new();
    for entry in std::fs::read_dir(folder)? {
        let entry = entry?;
        if entry.file_type()?.is_file() {
            names.push(entry.file_name().to_string_lossy().into_owned());
        }
    }
    names.sort();
    Ok(names)
}

pub fn execute(input: &[u8], scratch: &Path) -> Result<Vec<u8>> {
    let all =
        frames::decode(input).map_err(|_| PdfError::Child("the request is damaged".into()))?;
    let mut request = None;
    for (name, body) in &all {
        if name == REQUEST {
            request =
                Some(serde_json::from_slice::<Request>(body).map_err(|error| {
                    PdfError::Child(format!("the request is invalid: {error}"))
                })?);
        } else if plain_name(name) {
            std::fs::write(scratch.join(name), body)?;
        } else {
            return Err(PdfError::Refused("a file name is not plain".into()));
        }
    }
    let request = request.ok_or_else(|| PdfError::Child("no request".into()))?;
    let mut tools = Automation::new()
        .with_root(scratch)
        .map_err(|error| PdfError::Child(error.to_string()))?;
    let doc = if scratch.join(INPUT).is_file() {
        Some(open_input(&mut tools, request.password.as_deref())?)
    } else {
        None
    };
    let before = names_in(scratch)?;
    let mut pictures = Vec::new();
    let mut results = Vec::new();
    for (index, step) in request.steps.iter().enumerate() {
        results.push(run_step(
            &mut tools,
            index,
            step,
            doc,
            scratch,
            &mut pictures,
        )?);
    }
    let reply = serde_json::to_vec(&Reply { results })
        .map_err(|error| PdfError::Child(error.to_string()))?;
    let mut wanted: Vec<String> = pictures.iter().chain(&request.collect).cloned().collect();
    if request.collect_new {
        let fresh: Vec<String> = names_in(scratch)?
            .into_iter()
            .filter(|name| !before.contains(name) && !wanted.contains(name))
            .collect();
        wanted.extend(fresh);
    }
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    for name in &wanted {
        if !plain_name(name) {
            return Err(PdfError::Refused("a file name is not plain".into()));
        }
        files.push((name.clone(), std::fs::read(scratch.join(name))?));
    }
    let mut out: Vec<(&str, &[u8])> = vec![(REPLY, &reply)];
    out.extend(
        files
            .iter()
            .map(|(name, body)| (name.as_str(), body.as_slice())),
    );
    Ok(frames::encode(&out))
}
