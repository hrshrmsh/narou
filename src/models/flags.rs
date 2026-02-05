use std::marker::PhantomData;

use serde::{Serialize, ser::SerializeMap};

pub trait FlagName {
    const FLAG: &'static str;
}

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub struct Flag<F: FlagName> {
    val: bool,
    _flag: PhantomData<F>,
}

impl<F: FlagName> From<bool> for Flag<F> {
    fn from(value: bool) -> Self {
        Self {
            val: value,
            _flag: PhantomData,
        }
    }
}

impl<F: FlagName> Serialize for Flag<F> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let mut map = serializer.serialize_map(Some(1))?;
        let key = if self.val {
            format!("is{}", F::FLAG)
        } else {
            format!("not{}", F::FLAG)
        };
        map.serialize_entry(&key, &1u64)?;
        map.end()
    }
}

macro_rules! create_flag_names {
    ($($name:ident = $flag:literal),+ $(,)?) => {
        $(
            #[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
            pub struct $name;

            impl FlagName for $name {
                const FLAG: &'static str = $flag;
            }
        )+
    }
}

create_flag_names! {
    R15 = "r15",
    BL = "bl",
    GL = "gl",
    Zankoku = "zankoku",
    Tensei = "tensei",
    Tenni = "tenni",
    TT = "tt",
}
