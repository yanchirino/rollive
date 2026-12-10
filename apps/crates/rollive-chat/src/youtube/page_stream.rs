use std::io::Read;

use reqwest::blocking::Response;

use super::payload::MessagePage;
use crate::error::ChatError;

/// Bytes kept between pages: array brackets, separators and whitespace.
const FILLER: &[u8] = b"[], \n\r\t";
const CHUNK: usize = 8192;

/// One `streamList` response: a JSON array whose pages arrive as YouTube produces them.
#[derive(Debug)]
pub struct PageStream {
    response: Response,
    buffer: Vec<u8>,
}

impl PageStream {
    pub fn new(response: Response) -> Self {
        Self {
            response,
            buffer: Vec::new(),
        }
    }

    /// The next page, or `None` once the server closes the array.
    pub fn next_page(&mut self) -> Result<Option<MessagePage>, ChatError> {
        loop {
            let start = self.buffer.iter().position(|b| !FILLER.contains(b));
            if let Some(start) = start {
                let mut pages = serde_json::Deserializer::from_slice(&self.buffer[start..])
                    .into_iter::<MessagePage>();
                match pages.next() {
                    Some(Ok(page)) => {
                        let end = start + pages.byte_offset();
                        self.buffer.drain(..end);
                        return Ok(Some(page));
                    }
                    Some(Err(error)) if !error.is_eof() => return Err(error.into()),
                    _ => {}
                }
            }
            let mut chunk = [0; CHUNK];
            let read = self.response.read(&mut chunk)?;
            if read == 0 {
                return Ok(None);
            }
            self.buffer.extend_from_slice(&chunk[..read]);
        }
    }
}
