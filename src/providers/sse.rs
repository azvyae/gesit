//! Server-sent events: turns a byte stream into the payloads of its `data:`
//! lines, whatever way the bytes were split into chunks.

#[derive(Default)]
pub struct SseParser {
    buf: Vec<u8>,
}

impl SseParser {
    pub fn push(&mut self, chunk: &[u8]) -> Vec<String> {
        self.buf.extend_from_slice(chunk);
        let mut out = Vec::new();
        while let Some(pos) = self.buf.iter().position(|&b| b == b'\n') {
            let line: Vec<u8> = self.buf.drain(..=pos).collect();
            let line = String::from_utf8_lossy(&line);
            let line = line.trim_end_matches(['\n', '\r']);
            if let Some(data) = line.strip_prefix("data:") {
                out.push(data.strip_prefix(' ').unwrap_or(data).to_string());
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::SseParser;

    #[test]
    fn data_lines_are_extracted() {
        let mut p = SseParser::default();
        let got = p.push(b"event: ping\ndata: {\"a\":1}\n\ndata:[DONE]\n\n");
        assert_eq!(got, vec!["{\"a\":1}".to_string(), "[DONE]".to_string()]);
    }

    #[test]
    fn chunks_may_split_anywhere() {
        let mut p = SseParser::default();
        assert!(p.push(b"da").is_empty());
        assert!(p.push(b"ta: {\"text\":\"h\xc3").is_empty());
        assert_eq!(
            p.push(b"\xa9\"}\r\n"),
            vec!["{\"text\":\"h\u{e9}\"}".to_string()]
        );
    }

    #[test]
    fn comments_and_other_fields_are_skipped() {
        let mut p = SseParser::default();
        assert!(p.push(b": keep-alive\nid: 7\nretry: 100\n").is_empty());
    }
}
