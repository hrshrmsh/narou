use std::io::Read;

use crate::{
    enums::{Encoding, LibType, UserOrder, UserOutput},
    error::NarouError,
    models::users::UsersRequest,
};

#[derive(Clone, Debug, Default)]
pub struct UsersBuilder<'a> {
    pub request: UsersRequest<'a>,
}

impl<'a> UsersBuilder<'a> {
    pub fn new() -> Self {
        UsersBuilder {
            request: UsersRequest {
                gzip: Some(5),
                encoding: Some(Encoding::JSON),
                libtype: Some(LibType::New),
                ..Default::default()
            },
        }
    }

    pub fn gzip(&mut self, level: Option<u64>) -> &mut Self {
        self.request.gzip = level;
        self
    }

    pub fn encoding(&mut self, encoding: Option<Encoding>) -> &mut Self {
        self.request.encoding = encoding;
        self
    }

    pub fn add_output(&mut self, output: UserOutput) -> &mut Self {
        self.request.output_format.insert(output);
        self
    }

    pub fn add_outputs(&mut self, outputs: impl IntoIterator<Item = UserOutput>) -> &mut Self {
        self.request.output_format.extend(outputs);
        self
    }

    pub fn clear_outputs(&mut self) -> &mut Self {
        self.request.output_format.clear();
        self
    }

    pub fn limit(&mut self, limit: Option<u64>) -> &mut Self {
        self.request.limit = limit;
        self
    }

    pub fn start(&mut self, start: Option<u64>) -> &mut Self {
        self.request.start = start;
        self
    }

    pub fn order(&mut self, order: Option<UserOrder>) -> &mut Self {
        self.request.order = order;
        self
    }

    pub fn libtype(&mut self, libtype: Option<LibType>) -> &mut Self {
        self.request.libtype = libtype;
        self
    }

    pub fn add_word(&mut self, word: &'a str) -> &mut Self {
        self.request.words.insert(word);
        self
    }

    pub fn add_words(&mut self, words: impl IntoIterator<Item = &'a str>) -> &mut Self {
        self.request.words.extend(words);
        self
    }

    pub fn clear_words(&mut self) -> &mut Self {
        self.request.words.clear();
        self
    }

    pub fn add_not_word(&mut self, word: &'a str) -> &mut Self {
        self.request.not_words.insert(word);
        self
    }

    pub fn add_not_words(&mut self, words: impl IntoIterator<Item = &'a str>) -> &mut Self {
        self.request.not_words.extend(words);
        self
    }

    pub fn clear_not_words(&mut self) -> &mut Self {
        self.request.not_words.clear();
        self
    }

    pub fn user_id(&mut self, user_id: Option<u64>) -> &mut Self {
        self.request.user_id = user_id;
        self
    }

    pub fn first_character(&mut self, c: Option<&'a str>) -> &mut Self {
        self.request.first_character = c;
        self
    }

    pub fn min_novels(&mut self, n: Option<u64>) -> &mut Self {
        self.request.min_novels = n;
        self
    }

    pub fn max_novels(&mut self, n: Option<u64>) -> &mut Self {
        self.request.max_novels = n;
        self
    }

    pub fn min_reviews(&mut self, n: Option<u64>) -> &mut Self {
        self.request.min_reviews = n;
        self
    }

    pub fn max_reviews(&mut self, n: Option<u64>) -> &mut Self {
        self.request.max_reviews = n;
        self
    }

    #[cfg(feature = "reqwest")]
    pub async fn execute(&self, client: &reqwest::Client) -> Result<String, NarouError> {
        let response = client
            .get(crate::USER_API_URL)
            .query(&self.request)
            .send()
            .await?;

        let b = response.bytes().await?;
        let mut decoder = flate2::bufread::GzDecoder::new(&*b);
        let mut text = String::new();
        decoder.read_to_string(&mut text)?;
        Ok(text)
    }

    #[cfg(feature = "reqwest")]
    pub fn execute_blocking(
        &self,
        client: &reqwest::blocking::Client,
    ) -> Result<String, NarouError> {
        let response = client
            .get(crate::USER_API_URL)
            .query(&self.request)
            .send()?;

        let b = response.bytes()?;
        let mut decoder = flate2::bufread::GzDecoder::new(&*b);
        let mut text = String::new();
        decoder.read_to_string(&mut text)?;
        Ok(text)
    }
}
