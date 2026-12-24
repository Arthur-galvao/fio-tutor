//! Extracting exactly one JSON value from a model reply.
//!
//! Replies come back plain, fenced (```` ```json ````) or buried in prose. The
//! caller gets either the deserialized value or a typed error that is specific
//! enough to be sent back to the model for one repair retry.

use serde::de::DeserializeOwned;
use serde_json::Value;
use thiserror::Error;

/// Why no usable JSON value came out of a reply.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ExtractError {
    /// The reply contains no JSON object or array at all.
    #[error("the reply does not contain a JSON object")]
    NotFound,
    /// JSON was present, but none of it had the requested shape.
    #[error("the JSON in the reply does not match the expected shape: {detail}")]
    NoMatch { detail: String },
}

impl ExtractError {
    /// Short instruction to append to a repair prompt.
    pub fn repair_hint(&self) -> &'static str {
        match self {
            ExtractError::NotFound => "Reply with exactly one JSON object and nothing else.",
            ExtractError::NoMatch { .. } => {
                "Reply with exactly one JSON object using the required fields and types."
            }
        }
    }

    /// The raw detail for logging (empty for [`ExtractError::NotFound`]).
    pub fn detail(&self) -> &str {
        match self {
            ExtractError::NotFound => "",
            ExtractError::NoMatch { detail } => detail,
        }
    }
}

/// Extract the first JSON value in `reply` that deserializes as `T`.
///
/// Candidates are tried in order: the whole trimmed reply, each fenced code
/// block, then every balanced `{..}` / `[..]` span in reading order.
pub fn extract_json<T: DeserializeOwned>(reply: &str) -> Result<T, ExtractError> {
    let trimmed = reply.trim();
    let mut last_detail: Option<String> = None;
    let mut saw_candidate = false;

    for candidate in candidates(trimmed) {
        saw_candidate = true;
        match serde_json::from_str::<T>(candidate) {
            Ok(value) => return Ok(value),
            Err(err) => last_detail = Some(err.to_string()),
        }
    }

    if saw_candidate {
        Err(ExtractError::NoMatch {
            detail: last_detail.unwrap_or_else(|| "no candidate could be parsed".into()),
        })
    } else {
        Err(ExtractError::NotFound)
    }
}

/// Like [`extract_json`], but for an untyped [`Value`].
pub fn extract_json_value(reply: &str) -> Result<Value, ExtractError> {
    extract_json::<Value>(reply)
}

fn candidates(text: &str) -> Vec<&str> {
    let mut out: Vec<&str> = Vec::new();

    // The whole reply only counts as a candidate when it is JSON-shaped.
    if text.starts_with('{') || text.starts_with('[') {
        push_candidate(&mut out, text);
    }
    for block in fenced_blocks(text) {
        push_candidate(&mut out, block);
    }
    for span in balanced_spans(text) {
        push_candidate(&mut out, span);
    }
    out
}

fn push_candidate<'a>(out: &mut Vec<&'a str>, candidate: &'a str) {
    let candidate = candidate.trim();
    if !candidate.is_empty() && !out.contains(&candidate) {
        out.push(candidate);
    }
}

/// Contents of every ``` fenced block (the language tag is dropped).
fn fenced_blocks(text: &str) -> Vec<&str> {
    let mut blocks = Vec::new();
    let mut rest = text;
    while let Some(open) = rest.find("```") {
        let after_open = &rest[open + 3..];
        let Some(first_newline) = after_open.find('\n') else {
            break;
        };
        let body = &after_open[first_newline + 1..];
        let Some(close) = body.find("```") else {
            break;
        };
        blocks.push(&body[..close]);
        rest = &body[close + 3..];
    }
    blocks
}

/// Every balanced `{..}` or `[..]` span, reading left to right.
///
/// An unbalanced opener stops the scan: the reply is truncated or malformed,
/// and a fragment inside it must not be mistaken for the answer (the caller
/// should ask the model for one repair retry instead).
fn balanced_spans(text: &str) -> Vec<&str> {
    let mut spans = Vec::new();
    let mut i = 0;
    while i < text.len() {
        let rest = &text[i..];
        let starts = rest.starts_with('{') || rest.starts_with('[');
        if starts {
            match balanced_end(rest) {
                Some(end) => {
                    spans.push(&rest[..end]);
                    i += end;
                    continue;
                }
                None => break,
            }
        }
        i += rest.chars().next().map_or(1, char::len_utf8);
    }
    spans
}

/// Length of the balanced JSON value starting at `text[0]`, if it is balanced.
fn balanced_end(text: &str) -> Option<usize> {
    let mut stack: Vec<char> = Vec::new();
    let mut in_string = false;
    let mut escaped = false;
    for (offset, ch) in text.char_indices() {
        if in_string {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_string = false;
            }
            continue;
        }
        match ch {
            '"' => in_string = true,
            '{' => stack.push('}'),
            '[' => stack.push(']'),
            '}' | ']' => {
                if stack.pop() != Some(ch) {
                    return None;
                }
                if stack.is_empty() {
                    return Some(offset + ch.len_utf8());
                }
            }
            _ => {}
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;

    #[derive(Debug, Deserialize, PartialEq)]
    struct Answer {
        answer: String,
        correct: bool,
    }

    #[test]
    fn plain_object() {
        let got: Answer = extract_json(r#"{"answer":"Paris","correct":true}"#).unwrap();
        assert_eq!(
            got,
            Answer {
                answer: "Paris".into(),
                correct: true
            }
        );
    }

    #[test]
    fn fenced_object_with_language() {
        let reply =
            "Here you go:\n```json\n{\"answer\":\"4\",\"correct\":false}\n```\nHope it helps.";
        let got: Answer = extract_json(reply).unwrap();
        assert_eq!(got.answer, "4");
    }

    #[test]
    fn fenced_without_language() {
        let reply = "```\n{\"answer\":\"x\",\"correct\":true}\n```";
        let got: Answer = extract_json(reply).unwrap();
        assert!(got.correct);
    }

    #[test]
    fn surrounded_by_text_with_braces() {
        let reply = "Use {curly braces} in prose.\nThe result is {\"answer\":\"ok\",\"correct\":true} done.";
        let got: Answer = extract_json(reply).unwrap();
        assert_eq!(got.answer, "ok");
    }

    #[test]
    fn skips_json_of_the_wrong_shape() {
        let reply = r#"{"unrelated": 1} then {"answer":"second","correct":true}"#;
        let got: Answer = extract_json(reply).unwrap();
        assert_eq!(got.answer, "second");
    }

    #[test]
    fn braces_inside_strings_do_not_confuse_the_scan() {
        let reply = r#"prefix {"answer":"a } b { c","correct":true} suffix"#;
        let got: Answer = extract_json(reply).unwrap();
        assert_eq!(got.answer, "a } b { c");
    }

    #[test]
    fn array_root() {
        let reply = "```json\n[1, 2, 3]\n```";
        let got: Vec<u8> = extract_json(reply).unwrap();
        assert_eq!(got, vec![1, 2, 3]);
    }

    #[test]
    fn missing_json_is_not_found() {
        let err = extract_json::<Answer>("I could not answer that.").unwrap_err();
        assert_eq!(err, ExtractError::NotFound);
        assert!(!err.repair_hint().is_empty());
    }

    #[test]
    fn wrong_shape_is_no_match() {
        let err = extract_json::<Answer>(r#"{"answer": 3}"#).unwrap_err();
        assert!(matches!(err, ExtractError::NoMatch { .. }));
        assert!(!err.detail().is_empty());
    }

    #[test]
    fn unbalanced_object_is_rejected() {
        // Truncated JSON is a repair case, never a partial success.
        let err = extract_json_value(r#"{"a": {"b": 1}"#).unwrap_err();
        assert!(matches!(err, ExtractError::NoMatch { .. }));
        assert!(!err.detail().is_empty());

        // In prose, a fragment nested in an unbalanced object is not returned.
        let err = extract_json_value(r#"oops {"a": {"b": 1}"#).unwrap_err();
        assert_eq!(err, ExtractError::NotFound);
    }

    #[test]
    fn string_escapes_are_respected() {
        let reply = r#"{"text": "quote \" and brace }"}"#;
        let v: Value = extract_json(reply).unwrap();
        assert_eq!(v["text"], "quote \" and brace }");
    }
}
