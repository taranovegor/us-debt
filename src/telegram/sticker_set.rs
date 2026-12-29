use anyhow::{Context, Result};
use serde::Deserialize;
use serde_json::{Value, json};
use ureq::unversioned::multipart::{Form, Part};

use super::Bot;

const SET_TITLE: &str = "🇺🇸 U.S. Debt";
const STICKER_EMOJI: &str = "💸";

#[derive(Deserialize)]
struct StickerSetInfo {
    stickers: Vec<Sticker>,
}

#[derive(Deserialize)]
struct Sticker {
    file_id: String,
}

/// Telegram sticker set that shows the debt in its only sticker.
pub struct StickerSet {
    bot: Bot,
    user_id: String,
    name: String,
}

impl StickerSet {
    pub fn new(bot: Bot, user_id: i64, name: String) -> Self {
        Self {
            bot,
            user_id: user_id.to_string(),
            name,
        }
    }

    pub fn create(&self, png: &[u8]) -> Result<()> {
        let stickers = json!([input_sticker()]).to_string();
        let form = self
            .owned_form()
            .text("title", SET_TITLE)
            .text("stickers", &stickers)
            .part("file", png_part(png)?);
        self.bot.call::<bool>("createNewStickerSet", form)?;
        Ok(())
    }

    pub fn replace_sticker(&self, png: &[u8]) -> Result<()> {
        let info: StickerSetInfo = self
            .bot
            .call("getStickerSet", Form::new().text("name", &self.name))?;
        let old = info.stickers.first().context("the sticker set is empty")?;

        let sticker = input_sticker().to_string();
        let form = self
            .owned_form()
            .text("old_sticker", &old.file_id)
            .text("sticker", &sticker)
            .part("file", png_part(png)?);
        self.bot.call::<bool>("replaceStickerInSet", form)?;
        Ok(())
    }

    fn owned_form(&self) -> Form<'_> {
        Form::new()
            .text("user_id", &self.user_id)
            .text("name", &self.name)
    }
}

fn input_sticker() -> Value {
    json!({
        "sticker": "attach://file",
        "format": "static",
        "emoji_list": [STICKER_EMOJI],
    })
}

fn png_part(png: &[u8]) -> Result<Part<'_>> {
    Ok(Part::bytes(png)
        .file_name("sticker.png")
        .mime_str("image/png")?)
}

#[cfg(test)]
mod tests {
    use std::io::{BufRead, BufReader, Read, Write};
    use std::net::TcpListener;
    use std::thread::{self, JoinHandle};

    use super::*;

    /// Answers one request per response and returns each request as path and body.
    fn serve(responses: Vec<&'static str>) -> (String, JoinHandle<Vec<(String, String)>>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let server = thread::spawn(move || {
            let answer = |response: &str| {
                let (mut stream, _) = listener.accept().unwrap();
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let mut head = Vec::new();
                loop {
                    let mut line = String::new();
                    reader.read_line(&mut line).unwrap();
                    if line == "\r\n" {
                        break;
                    }
                    head.push(line.to_lowercase());
                }
                let length = head
                    .iter()
                    .find_map(|line| line.strip_prefix("content-length:"))
                    .unwrap();
                let mut body = vec![0; length.trim().parse().unwrap()];
                reader.read_exact(&mut body).unwrap();
                write!(
                    stream,
                    "HTTP/1.1 200 OK\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{response}",
                    response.len()
                )
                .unwrap();
                let path = head[0].split(' ').nth(1).unwrap().to_owned();
                (path, String::from_utf8_lossy(&body).into_owned())
            };
            responses.into_iter().map(answer).collect()
        });
        (url, server)
    }

    fn sticker_set(url: &str) -> StickerSet {
        StickerSet::new(Bot::with_api_url(url, "token"), 7, "debt_by_bot".into())
    }

    #[test]
    fn replaces_sticker_in_one_request() {
        let set = r#"{"ok":true,"result":{"stickers":[{"file_id":"old id"}]}}"#;
        let (url, server) = serve(vec![set, r#"{"ok":true,"result":true}"#]);

        sticker_set(&url).replace_sticker(b"png data").unwrap();

        let requests = server.join().unwrap();
        assert_eq!(requests[0].0, "/bottoken/getstickerset");
        let (path, body) = &requests[1];
        assert_eq!(path, "/bottoken/replacestickerinset");
        assert!(body.contains("old id"));
        assert!(body.contains("png data"));
        assert!(body.contains(r#""sticker":"attach://file""#));
    }

    #[test]
    fn reports_telegram_error() {
        let (url, server) = serve(vec![r#"{"ok":false,"description":"name is taken"}"#]);

        let error = sticker_set(&url).create(b"png data").unwrap_err();

        assert!(error.to_string().contains("name is taken"));
        assert!(server.join().unwrap()[0].1.contains(SET_TITLE));
    }
}
