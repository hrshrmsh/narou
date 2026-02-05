use std::{io::Read, ops::RangeBounds};

use crate::{
    enums::{
        BigGenre, Buntai, DateRange, Encoding, Genre, IntRange, LibType, NovelOrder, NovelOutput,
        SeriesType, UpdateType,
    },
    error::NarouError,
    models::novels::NovelsRequest,
};

#[derive(Clone, Debug, Default)]
pub struct NovelsBuilder<'a> {
    request: NovelsRequest<'a>,
    callback: Option<&'a str>,
}

impl<'a> NovelsBuilder<'a> {
    pub fn new() -> Self {
        NovelsBuilder {
            request: NovelsRequest {
                gzip: Some(5),
                encoding: Some(Encoding::JSON),
                libtype: Some(LibType::New),
                ..Default::default()
            },
            ..Default::default()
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

    pub fn add_output(&mut self, output: NovelOutput) -> &mut Self {
        self.request.output_format.insert(output);
        self
    }

    pub fn add_outputs(&mut self, outputs: impl IntoIterator<Item = NovelOutput>) -> &mut Self {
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

    pub fn add_biggenre(&mut self, genre: BigGenre) -> &mut Self {
        self.request.biggenres.insert(genre);
        self
    }

    pub fn add_biggenres(&mut self, genres: impl IntoIterator<Item = BigGenre>) -> &mut Self {
        self.request.biggenres.extend(genres);
        self
    }

    pub fn clear_biggenres(&mut self) -> &mut Self {
        self.request.biggenres.clear();
        self
    }

    pub fn add_not_biggenre(&mut self, genre: BigGenre) -> &mut Self {
        self.request.notbiggenres.insert(genre);
        self
    }

    pub fn add_not_biggenres(&mut self, genres: impl IntoIterator<Item = BigGenre>) -> &mut Self {
        self.request.notbiggenres.extend(genres);
        self
    }

    pub fn clear_not_biggenres(&mut self) -> &mut Self {
        self.request.notbiggenres.clear();
        self
    }

    pub fn add_genre(&mut self, genre: Genre) -> &mut Self {
        self.request.genres.insert(genre);
        self
    }

    pub fn add_genres(&mut self, genres: impl IntoIterator<Item = Genre>) -> &mut Self {
        self.request.genres.extend(genres);
        self
    }

    pub fn clear_genres(&mut self) -> &mut Self {
        self.request.genres.clear();
        self
    }

    pub fn add_not_genre(&mut self, genre: Genre) -> &mut Self {
        self.request.notgenres.insert(genre);
        self
    }

    pub fn add_not_genres(&mut self, genres: impl IntoIterator<Item = Genre>) -> &mut Self {
        self.request.notgenres.extend(genres);
        self
    }

    pub fn clear_not_genres(&mut self) -> &mut Self {
        self.request.notgenres.clear();
        self
    }

    pub fn add_id(&mut self, id: u64) -> &mut Self {
        self.request.user_ids.insert(id);
        self
    }

    pub fn add_ids(&mut self, ids: impl IntoIterator<Item = u64>) -> &mut Self {
        self.request.user_ids.extend(ids);
        self
    }

    pub fn clear_ids(&mut self) -> &mut Self {
        self.request.user_ids.clear();
        self
    }

    pub fn r15(&mut self, r15: Option<bool>) -> &mut Self {
        match r15 {
            Some(b) => self.request.flags.r15 = Some(b.into()),
            None => self.request.flags.r15 = None,
        };
        self
    }

    pub fn bl(&mut self, bl: Option<bool>) -> &mut Self {
        match bl {
            Some(b) => self.request.flags.bl = Some(b.into()),
            None => self.request.flags.bl = None,
        };
        self
    }

    pub fn gl(&mut self, gl: Option<bool>) -> &mut Self {
        match gl {
            Some(b) => self.request.flags.gl = Some(b.into()),
            None => self.request.flags.gl = None,
        };
        self
    }

    pub fn zankoku(&mut self, zankoku: Option<bool>) -> &mut Self {
        match zankoku {
            Some(b) => self.request.flags.zankoku = Some(b.into()),
            None => self.request.flags.zankoku = None,
        };
        self
    }

    pub fn tensei(&mut self, tensei: Option<bool>) -> &mut Self {
        match tensei {
            Some(b) => self.request.flags.tensei = Some(b.into()),
            None => self.request.flags.tensei = None,
        };
        self
    }

    pub fn tenni(&mut self, tenni: Option<bool>) -> &mut Self {
        match tenni {
            Some(b) => self.request.flags.tenni = Some(b.into()),
            None => self.request.flags.tenni = None,
        };
        self
    }

    pub fn tt(&mut self, tt: Option<bool>) -> &mut Self {
        match tt {
            Some(b) => self.request.flags.tt = Some(b.into()),
            None => self.request.flags.tt = None,
        };
        self
    }

    pub fn length<T: RangeBounds<u64>>(&mut self, length: Option<T>) -> &mut Self {
        match length {
            Some(rb) => self.request.length = Some(IntRange::from_bounds(rb)),
            None => self.request.length = None,
        }
        self
    }

    pub fn kaiwaritu<T: RangeBounds<u64>>(&mut self, kaiwaritu: Option<T>) -> &mut Self {
        match kaiwaritu {
            Some(rb) => self.request.kaiwaritu = Some(IntRange::from_bounds(rb)),
            None => self.request.kaiwaritu = None,
        }
        self
    }

    pub fn sasie<T: RangeBounds<u64>>(&mut self, sasie: Option<T>) -> &mut Self {
        match sasie {
            Some(rb) => self.request.sasie = Some(IntRange::from_bounds(rb)),
            None => self.request.sasie = None,
        }
        self
    }

    pub fn time<T: RangeBounds<u64>>(&mut self, time: Option<T>) -> &mut Self {
        match time {
            Some(rb) => self.request.time = Some(IntRange::from_bounds(rb)),
            None => self.request.time = None,
        }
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

    pub fn pickup(&mut self, pickup: Option<bool>) -> &mut Self {
        self.request.ispickup = pickup;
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

    pub fn callback(&mut self, callback: Option<&'a str>) -> &mut Self {
        self.callback = callback;
        self
    }

    #[cfg(feature = "reqwest")]
    pub async fn execute(&self, client: &reqwest::Client) -> Result<String, NarouError> {
        let response = client
            .get(crate::SEARCH_API_URL)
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
            .get(crate::SEARCH_API_URL)
            .query(&self.request)
            .send()?;

        let b = response.bytes()?;
        let mut decoder = flate2::bufread::GzDecoder::new(&*b);
        let mut text = String::new();
        decoder.read_to_string(&mut text)?;
        Ok(text)
    }
}
