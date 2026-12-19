//! The vectors of the memory: what the embedder (`embed.rs`) makes of a
//! row's text and of a question, so that the rows that mean the same are
//! found even where they share no word. Asked only of an embedder's server
//! that already runs, and never waited on for long: without one the words
//! are compared instead.

use std::path::Path;
use std::sync::OnceLock;
use std::time::Duration;

use base64::Engine;
use serde_json::{Value, json};

/// How long a question may wait for its vector before a request goes on
/// without it.
pub const QUESTION_WAIT: Duration = Duration::from_millis(150);
/// How long the vectors of a batch of rows may take, in the background.
pub const ROWS_WAIT: Duration = Duration::from_secs(5);

/// A vector as a row keeps it: little-endian `f32`s in base64.
pub fn encode(vector: &[f32]) -> String {
    let bytes: Vec<u8> = vector.iter().flat_map(|x| x.to_le_bytes()).collect();
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

/// None for what is no vector.
pub fn decode(text: &str) -> Option<Vec<f32>> {
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(text.trim())
        .ok()?;
    if bytes.is_empty() || !bytes.len().is_multiple_of(4) {
        return None;
    }
    let vector: Vec<f32> = bytes
        .as_chunks::<4>()
        .0
        .iter()
        .map(|four| f32::from_le_bytes(*four))
        .collect();
    vector.iter().all(|x| x.is_finite()).then_some(vector)
}

/// How a row's `vec` is written and read: a vector that cannot be read is
/// no vector, never an error that loses the row.
pub mod as_text {
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(vector: &[f32], to: S) -> Result<S::Ok, S::Error> {
        to.serialize_str(&super::encode(vector))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<Vec<f32>, D::Error> {
        let text = Option::<String>::deserialize(from)?.unwrap_or_default();
        Ok(super::decode(&text).unwrap_or_default())
    }
}

/// The cosine of two vectors; 0 for those that cannot be compared.
pub fn cosine(one: &[f32], other: &[f32]) -> f32 {
    if one.len() != other.len() || one.is_empty() {
        return 0.0;
    }
    let (mut dot, mut a, mut b) = (0.0f32, 0.0f32, 0.0f32);
    for (x, y) in one.iter().zip(other) {
        dot += x * y;
        a += x * x;
        b += y * y;
    }
    let length = (a * b).sqrt();
    if length.is_normal() {
        dot / length
    } else {
        0.0
    }
}

/// Which model a server runs, from the arguments it was started with: the
/// name of its model file.
pub fn model_of(shape: &[String]) -> Option<String> {
    shape
        .iter()
        .filter(|arg| arg.ends_with(".gguf"))
        .filter_map(|arg| Path::new(arg).file_name())
        .map(|name| name.to_string_lossy().into_owned())
        .find(|name| !name.starts_with("mmproj"))
}

/// What a model is given: EmbeddingGemma is told what a text is for, as
/// its makers ask; CLAP2 takes the text as it is.
pub fn prompt(model: &str, text: &str, question: bool) -> String {
    if !model.to_lowercase().contains("gemma") {
        return text.to_string();
    }
    match question {
        true => format!("task: search result | query: {text}"),
        false => format!("title: none | text: {text}"),
    }
}

/// The vectors of an answer, in the order they were asked for.
pub fn read(reply: &Value, wanted: usize) -> Option<Vec<Vec<f32>>> {
    let data = reply["data"].as_array()?;
    if data.len() != wanted {
        return None;
    }
    let mut found: Vec<(u64, Vec<f32>)> = Vec::with_capacity(data.len());
    for (at, item) in data.iter().enumerate() {
        let index = item["index"].as_u64().unwrap_or(at as u64);
        let vector: Vec<f32> = item["embedding"]
            .as_array()?
            .iter()
            .map(|n| n.as_f64().map(|n| n as f32))
            .collect::<Option<_>>()?;
        if vector.is_empty() {
            return None;
        }
        found.push((index, vector));
    }
    found.sort_by_key(|(index, _)| *index);
    Some(found.into_iter().map(|(_, vector)| vector).collect())
}

/// The embedder's server, where one runs: its address and its model.
fn server() -> Option<(String, String)> {
    let record: crate::sidecar::Record =
        serde_json::from_slice(&std::fs::read(crate::embed::record_path()).ok()?).ok()?;
    let model = model_of(&record.shape)?;
    Some((format!("http://127.0.0.1:{}", record.port), model))
}

fn http() -> Option<&'static reqwest::Client> {
    static CLIENT: OnceLock<Option<reqwest::Client>> = OnceLock::new();
    CLIENT
        .get_or_init(|| crate::providers::http_client().ok())
        .as_ref()
}

/// The vectors of these texts and the model that made them, from the
/// embedder's server when it runs and answers within `within`. None
/// otherwise: the caller goes on without.
pub async fn embed(
    texts: &[String],
    question: bool,
    within: Duration,
) -> Option<(String, Vec<Vec<f32>>)> {
    if texts.is_empty() {
        return None;
    }
    let (base, model) = server()?;
    let input: Vec<String> = texts
        .iter()
        .map(|text| prompt(&model, text, question))
        .collect();
    let body = json!({"input": input, "encoding_format": "float"});
    let asked = async {
        let response = http()?
            .post(format!("{base}/v1/embeddings"))
            .json(&body)
            .send()
            .await
            .ok()?;
        if !response.status().is_success() {
            return None;
        }
        let reply: Value = response.json().await.ok()?;
        read(&reply, texts.len())
    };
    let vectors = tokio::time::timeout(within, asked).await.ok()??;
    Some((model, vectors))
}

/// The vector of a question, if it comes quickly.
pub async fn question(text: &str) -> Option<(String, Vec<f32>)> {
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    let (model, mut vectors) = embed(&[text.to_string()], true, QUESTION_WAIT).await?;
    Some((model, vectors.remove(0)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_vector_reads_back_as_it_was_written() {
        let vector = vec![0.5f32, -1.25, 3.0e-7, 0.0];
        assert_eq!(decode(&encode(&vector)).unwrap(), vector);
        for wrong in ["", "not base64!", "AAA=", "AAAAAAA="] {
            assert_eq!(decode(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn vectors_compare_by_their_direction() {
        assert!((cosine(&[1.0, 0.0], &[2.0, 0.0]) - 1.0).abs() < 1e-6);
        assert!(cosine(&[1.0, 0.0], &[0.0, 3.0]).abs() < 1e-6);
        assert_eq!(cosine(&[1.0], &[1.0, 2.0]), 0.0);
        assert_eq!(cosine(&[0.0, 0.0], &[1.0, 2.0]), 0.0);
    }

    #[test]
    fn the_model_is_its_file_and_gemma_is_told_what_a_text_is() {
        let shape: Vec<String> = [
            "--model",
            "/m/embeddinggemma-2-Q8_0.gguf",
            "--mmproj",
            "/m/mmproj-embeddinggemma-2-Q8_0.gguf",
        ]
        .map(String::from)
        .into();
        let model = model_of(&shape).unwrap();
        assert_eq!(model, "embeddinggemma-2-Q8_0.gguf");
        assert_eq!(model_of(&["--port".into()]), None);
        assert!(prompt(&model, "x", true).starts_with("task: search result"));
        assert!(prompt(&model, "x", false).starts_with("title: none"));
        assert_eq!(prompt("clap2-xs-audioxl-s1B-f16.gguf", "x", true), "x");
    }

    #[test]
    fn an_answer_gives_its_vectors_in_order() {
        let reply = json!({"data": [
            {"index": 1, "embedding": [0.0, 1.0]},
            {"index": 0, "embedding": [1.0, 0.0]},
        ]});
        assert_eq!(
            read(&reply, 2).unwrap(),
            vec![vec![1.0, 0.0], vec![0.0, 1.0]]
        );
        assert_eq!(read(&reply, 3), None);
        assert_eq!(read(&json!({"data": [{"embedding": []}]}), 1), None);
    }
}
