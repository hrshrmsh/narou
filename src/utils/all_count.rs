use serde::{Deserialize, Serialize, ser::SerializeMap};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub struct AllCount {
    #[serde(rename = "allcount")]
    pub all_count: u64,
}

impl Serialize for AllCount {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let mut x = serializer.serialize_map(Some(1))?;
        x.serialize_entry("allcount", &self.all_count)?;
        x.end()
    }
}
