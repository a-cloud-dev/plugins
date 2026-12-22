use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const CHILD_BINARY: &str = "acloud-editor";
pub const CHECKPOINT: &str = "checkpoint";
pub const CONVERT: &str = "convert";
pub const PROBE: &str = "probe";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Op {
    pub seq: i64,
    pub base_seq: i64,
    pub author: String,
    #[serde(default)]
    pub name: String,
    pub command: String,
    pub params: Value,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Probe {
    pub kind: String,
    pub pages: usize,
    pub words: u64,
    pub commands: usize,
}

pub fn checkpoint_prefix(ops: &[Op]) -> Result<Vec<u8>, serde_json::Error> {
    let log = serde_json::to_vec(ops)?;
    let mut out = (log.len() as u64).to_be_bytes().to_vec();
    out.extend_from_slice(&log);
    Ok(out)
}

pub fn encode_checkpoint_input(ops: &[Op], original: &[u8]) -> Result<Vec<u8>, serde_json::Error> {
    let mut out = checkpoint_prefix(ops)?;
    out.extend_from_slice(original);
    Ok(out)
}

pub fn decode_checkpoint_input(input: &[u8]) -> Result<(Vec<Op>, &[u8]), String> {
    let (head, rest) = input.split_at_checked(8).ok_or("no header")?;
    let length = u64::from_be_bytes(head.try_into().map_err(|_| "header")?);
    let length = usize::try_from(length).map_err(|_| "length")?;
    let (log, original) = rest.split_at_checked(length).ok_or("short input")?;
    let ops = serde_json::from_slice(log).map_err(|e| e.to_string())?;
    Ok((ops, original))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_checkpoint_input_round_trips() -> Result<(), String> {
        let ops = vec![Op {
            seq: 1,
            base_seq: 0,
            author: "a".into(),
            name: "Ada".into(),
            command: "text.insert".into(),
            params: serde_json::json!({"text": "x"}),
        }];
        let encoded = encode_checkpoint_input(&ops, b"file").map_err(|e| e.to_string())?;
        let (decoded, original) = decode_checkpoint_input(&encoded)?;
        assert_eq!(decoded, ops);
        assert_eq!(original, b"file");
        assert!(decode_checkpoint_input(b"short").is_err());
        Ok(())
    }
}
