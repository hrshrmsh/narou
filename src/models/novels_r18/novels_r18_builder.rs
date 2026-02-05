use std::{io::Read, ops::RangeBounds};

use serde::Serialize;

use crate::{
    enums::{
        Buntai, DateRange, Encoding, IntRange, LibType, NocGenre, NovelOrder, R18Output,
        SeriesType, UpdateType,
    },
    error::NarouError,
    models::novels_r18::NovelsR18Request,
};

#[derive(Clone, Debug, Default, Serialize)]
pub struct NovelsR18Builder<'a> {
    request: NovelsR18Request<'a>,
}

impl<'a> NovelsR18Builder<'a> {
    pub fn new() -> Self {
        NovelsR18Builder {
            request: NovelsR18Request {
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

    pub fn add_output(&mut self, output: R18Output) -> &mut Self {
        self.request.output_format.insert(output);
        self
    }

    pub fn add_outputs(&mut self, outputs: impl IntoIterator<Item = R18Output>) -> &mut Self {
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

    pub fn order(&mut self, order: Option<NovelOrder>) -> &mut Self {
        self.request.order = order;
        self
    }

    pub fn libtype(&mut self, libtype: Option<LibType>) -> &mut Self {
        self.request.libtype = libtype;
        self
    }

    pub fn update_type(&mut self, update_type: Option<UpdateType>) -> &mut Self {
        self.request.update_type = update_type;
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

    pub fn search_title(&mut self, search: Option<bool>) -> &mut Self {
        self.request.search_title = search;
        self
    }

    pub fn search_synopsis(&mut self, search: Option<bool>) -> &mut Self {
        self.request.search_synopsis = search;
        self
    }

    pub fn search_keyword(&mut self, search: Option<bool>) -> &mut Self {
        self.request.search_keyword = search;
        self
    }

    pub fn search_author(&mut self, search: Option<bool>) -> &mut Self {
        self.request.search_author = search;
        self
    }

    pub fn add_nocgenre(&mut self, genre: NocGenre) -> &mut Self {
        self.request.nocgenres.insert(genre);
        self
    }

    pub fn add_nocgenres(&mut self, genres: impl IntoIterator<Item = NocGenre>) -> &mut Self {
        self.request.nocgenres.extend(genres);
        self
    }

    pub fn clear_nocgenres(&mut self) -> &mut Self {
        self.request.nocgenres.clear();
        self
    }

    pub fn add_not_nocgenre(&mut self, genre: NocGenre) -> &mut Self {
        self.request.notnocgenres.insert(genre);
        self
    }

    pub fn add_not_nocgenres(&mut self, genres: impl IntoIterator<Item = NocGenre>) -> &mut Self {
        self.request.notnocgenres.extend(genres);
        self
    }

    pub fn clear_not_nocgenres(&mut self) -> &mut Self {
        self.request.notnocgenres.clear();
        self
    }

    pub fn add_xid(&mut self, id: u64) -> &mut Self {
        self.request.x_ids.insert(id);
        self
    }

    pub fn add_xids(&mut self, ids: impl IntoIterator<Item = u64>) -> &mut Self {
        self.request.x_ids.extend(ids);
        self
    }

    pub fn clear_xids(&mut self) -> &mut Self {
        self.request.x_ids.clear();
        self
    }

    pub fn bl(&mut self, bl: Option<bool>) -> &mut Self {
        self.request.flags.bl = bl.map(Into::into);
        self
    }

    pub fn gl(&mut self, gl: Option<bool>) -> &mut Self {
        self.request.flags.gl = gl.map(Into::into);
        self
    }

    pub fn zankoku(&mut self, zankoku: Option<bool>) -> &mut Self {
        self.request.flags.zankoku = zankoku.map(Into::into);
        self
    }

    pub fn tensei(&mut self, tensei: Option<bool>) -> &mut Self {
        self.request.flags.tensei = tensei.map(Into::into);
        self
    }

    pub fn tenni(&mut self, tenni: Option<bool>) -> &mut Self {
        self.request.flags.tenni = tenni.map(Into::into);
        self
    }

    pub fn tt(&mut self, tt: Option<bool>) -> &mut Self {
        self.request.flags.tt = tt.map(Into::into);
        self
    }

    pub fn length<T: RangeBounds<u64>>(&mut self, length: Option<T>) -> &mut Self {
        self.request.length = length.map(IntRange::from_bounds);
        self
    }

    pub fn kaiwaritu<T: RangeBounds<u64>>(&mut self, kaiwaritu: Option<T>) -> &mut Self {
        self.request.kaiwaritu = kaiwaritu.map(IntRange::from_bounds);
        self
    }

    pub fn sasie<T: RangeBounds<u64>>(&mut self, sasie: Option<T>) -> &mut Self {
        self.request.sasie = sasie.map(IntRange::from_bounds);
        self
    }

    pub fn time<T: RangeBounds<u64>>(&mut self, time: Option<T>) -> &mut Self {
        self.request.time = time.map(IntRange::from_bounds);
        self
    }

    pub fn add_ncode(&mut self, ncode: &'a str) -> &mut Self {
        self.request.ncodes.insert(ncode);
        self
    }

    pub fn add_ncodes(&mut self, ncodes: impl IntoIterator<Item = &'a str>) -> &mut Self {
        self.request.ncodes.extend(ncodes);
        self
    }

    pub fn clear_ncodes(&mut self) -> &mut Self {
        self.request.ncodes.clear();
        self
    }

    pub fn series_type(&mut self, series_type: Option<SeriesType>) -> &mut Self {
        self.request.series_type = series_type;
        self
    }

    pub fn add_buntai(&mut self, buntai: Buntai) -> &mut Self {
        self.request.buntai.insert(buntai);
        self
    }

    pub fn add_buntais(&mut self, buntais: impl IntoIterator<Item = Buntai>) -> &mut Self {
        self.request.buntai.extend(buntais);
        self
    }

    pub fn clear_buntais(&mut self) -> &mut Self {
        self.request.buntai.clear();
        self
    }

    pub fn stop(&mut self, stop: Option<bool>) -> &mut Self {
        self.request.stop = stop;
        self
    }

    pub fn lastup(&mut self, lastup: Option<DateRange>) -> &mut Self {
        self.request.lastup = lastup;
        self
    }

    pub fn lastupdate(&mut self, lastupdate: Option<DateRange>) -> &mut Self {
        self.request.lastupdate = lastupdate;
        self
    }

    pub fn pickup(&mut self, pickup: Option<bool>) -> &mut Self {
        self.request.ispickup = pickup;
        self
    }

    #[cfg(feature = "reqwest")]
    pub async fn execute(&self, client: &reqwest::Client) -> Result<String, NarouError> {
        use flate2::bufread::GzDecoder;

        let response = client
            .get(crate::SEARCH_R18_API_URL)
            .query(&self.request)
            .send()
            .await?;

        let b = response.bytes().await?;
        let mut decoder = GzDecoder::new(&*b);
        let mut text = String::new();
        decoder.read_to_string(&mut text)?;
        Ok(text)
    }

    #[cfg(feature = "reqwest")]
    pub fn execute_blocking(
        &self,
        client: &reqwest::blocking::Client,
    ) -> Result<String, NarouError> {
        use flate2::bufread::GzDecoder;

        let response = client
            .get(crate::SEARCH_R18_API_URL)
            .query(&self.request)
            .send()?;

        let b = response.bytes()?;
        let mut decoder = GzDecoder::new(&*b);
        let mut text = String::new();
        decoder.read_to_string(&mut text)?;
        Ok(text)
    }
}
