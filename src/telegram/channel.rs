use anyhow::Result;
use serde::de::IgnoredAny;
use ureq::unversioned::multipart::{Form, Part};

use super::Bot;

/// Telegram channel where the bot may post messages.
pub struct Channel {
    bot: Bot,
    chat_id: String,
}

impl Channel {
    /// `chat_id` is `@name` for a public channel or a numeric id for a private one.
    pub fn new(bot: Bot, chat_id: String) -> Self {
        Self { bot, chat_id }
    }

    pub fn post_picture(&self, png: &[u8]) -> Result<()> {
        let photo = Part::bytes(png)
            .file_name("picture.png")
            .mime_str("image/png")?;
        let form = Form::new()
            .text("chat_id", &self.chat_id)
            .part("photo", photo);
        self.bot.call::<IgnoredAny>("sendPhoto", form)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::telegram::test_server::serve;

    #[test]
    fn posts_picture_to_channel() {
        let (url, server) = serve(vec![r#"{"ok":true,"result":{"message_id":1}}"#]);
        let channel = Channel::new(Bot::with_api_url(&url, "token"), "@us_debt".into());

        channel.post_picture(b"png data").unwrap();

        let (path, body) = &server.join().unwrap()[0];
        assert_eq!(path, "/bottoken/sendphoto");
        assert!(body.contains("@us_debt"));
        assert!(body.contains(r#"name="photo""#));
        assert!(body.contains("png data"));
    }
}
