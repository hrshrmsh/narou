use std::io::Read;

use crate::{
    enums::{Encoding, LibType},
    error::NarouError,
    models::rankings::RankingsRequest,
};

#[derive(Clone, Debug)]
pub struct RankingsBuilder<'a> {
    request: RankingsRequest<'a>,
}

impl<'a> RankingsBuilder<'a> {
    pub fn new(ncode: &'a str) -> Self {
        RankingsBuilder {
            request: RankingsRequest {
                gzip: Some(5),
                encoding: Some(Encoding::JSON),
                ncode,
                libtype: Some(LibType::New),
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

    pub fn ncode(&mut self, ncode: &'a str) -> &mut Self {
        self.request.ncode = ncode;
        self
    }

    pub fn libtype(&mut self, libtype: Option<LibType>) -> &mut Self {
        self.request.libtype = libtype;
        self
    }

    #[cfg(feature = "reqwest")]
    pub async fn execute(&self, client: &reqwest::Client) -> Result<String, NarouError> {
        let response = client
            .get(crate::RANKING_API_URL)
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
            .get(crate::RANKING_API_URL)
            .query(&self.request)
            .send()?;

        let b = response.bytes()?;
        let mut decoder = flate2::bufread::GzDecoder::new(&*b);
        let mut text = String::new();
        decoder.read_to_string(&mut text)?;
        Ok(text)
    }
}
