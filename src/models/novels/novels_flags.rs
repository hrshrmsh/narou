use std::fmt;

use serde::{Deserialize, Serialize, de};

use crate::models::flags::{BL, Flag, GL, R15, TT, Tenni, Tensei, Zankoku};

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize)]
#[serde(default)]
pub struct NovelsFlags {
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub r15: Option<Flag<R15>>,
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub bl: Option<Flag<BL>>,
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub gl: Option<Flag<GL>>,
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub zankoku: Option<Flag<Zankoku>>,
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub tensei: Option<Flag<Tensei>>,
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub tenni: Option<Flag<Tenni>>,
    // undocumented api behavior: "nottt" (not tensei/tenni) works
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub tt: Option<Flag<TT>>,
}

struct FlagVisitor;

impl FlagVisitor {
    fn validate_key(flag: &Option<bool>, input: &str, name: &str) -> Result<(), String> {
        let value: u64 = input.parse().map_err(|_| "can't parse flag value")?;
        if value != 1 {
            return Err(format!("{name} flag value must be 1"));
        } else if flag.is_some() {
            return Err(format!("duplicate/conflicting {name} flag"));
        }

        Ok(())
    }
}

impl<'de> de::Visitor<'de> for FlagVisitor {
    type Value = NovelsFlags;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        write!(formatter, "valid filter flag entries")
    }

    fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
    where
        A: de::MapAccess<'de>,
    {
        let mut r15 = None;
        let mut bl = None;
        let mut gl = None;
        let mut zankoku = None;
        let mut tensei = None;
        let mut tenni = None;
        let mut tt = None;

        while let Some(key) = map.next_key::<&str>()? {
            match key {
                "isr15" => {
                    Self::validate_key(&r15, map.next_value()?, "r15")
                        .map_err(|s| de::Error::custom(s))?;
                    r15 = Some(true);
                }
                "notr15" => {
                    Self::validate_key(&r15, map.next_value()?, "r15")
                        .map_err(|s| de::Error::custom(s))?;
                    r15 = Some(false);
                }
                "isbl" => {
                    Self::validate_key(&bl, map.next_value()?, "bl")
                        .map_err(|s| de::Error::custom(s))?;
                    bl = Some(true);
                }
                "notbl" => {
                    Self::validate_key(&bl, map.next_value()?, "bl")
                        .map_err(|s| de::Error::custom(s))?;
                    bl = Some(false);
                }
                "isgl" => {
                    Self::validate_key(&gl, map.next_value()?, "gl")
                        .map_err(|s| de::Error::custom(s))?;
                    gl = Some(true);
                }
                "notgl" => {
                    Self::validate_key(&gl, map.next_value()?, "gl")
                        .map_err(|s| de::Error::custom(s))?;
                    gl = Some(false);
                }
                "iszankoku" => {
                    Self::validate_key(&zankoku, map.next_value()?, "zankoku")
                        .map_err(|s| de::Error::custom(s))?;
                    zankoku = Some(true);
                }
                "notzankoku" => {
                    Self::validate_key(&zankoku, map.next_value()?, "zankoku")
                        .map_err(|s| de::Error::custom(s))?;
                    zankoku = Some(false);
                }
                "istensei" => {
                    Self::validate_key(&tensei, map.next_value()?, "tensei")
                        .map_err(|s| de::Error::custom(s))?;
                    tensei = Some(true);
                }
                "nottensei" => {
                    Self::validate_key(&tensei, map.next_value()?, "tensei")
                        .map_err(|s| de::Error::custom(s))?;
                    tensei = Some(false);
                }
                "istenni" => {
                    Self::validate_key(&tenni, map.next_value()?, "tenni")
                        .map_err(|s| de::Error::custom(s))?;
                    tenni = Some(true);
                }
                "nottenni" => {
                    Self::validate_key(&tenni, map.next_value()?, "tenni")
                        .map_err(|s| de::Error::custom(s))?;
                    tenni = Some(false);
                }
                "istt" => {
                    Self::validate_key(&tt, map.next_value()?, "tt")
                        .map_err(|s| de::Error::custom(s))?;
                    tt = Some(true);
                }
                "nottt" => {
                    Self::validate_key(&tt, map.next_value()?, "tt")
                        .map_err(|s| de::Error::custom(s))?;
                    tt = Some(false);
                }
                _ => (),
            }
        }

        Ok(NovelsFlags {
            r15: r15.map(Flag::from),
            bl: bl.map(Flag::from),
            gl: gl.map(Flag::from),
            zankoku: zankoku.map(Flag::from),
            tensei: tensei.map(Flag::from),
            tenni: tenni.map(Flag::from),
            tt: tt.map(Flag::from),
        })
    }
}

impl<'de> Deserialize<'de> for NovelsFlags {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        deserializer.deserialize_map(FlagVisitor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::{Deserialize, Serialize};
    use serde_urlencoded;

    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    struct MockRequest<'a> {
        #[serde(flatten)]
        flags: NovelsFlags,
        text: &'a str,
    }

    fn round_trip(req: &MockRequest<'static>) -> NovelsFlags {
        let encoded = serde_urlencoded::to_string(req).unwrap();
        let decoded: MockRequest = serde_urlencoded::from_str(&encoded).unwrap();
        decoded.flags
    }

    #[test]
    fn empty_flags() {
        let req = MockRequest {
            flags: NovelsFlags::default(),
            text: "hello",
        };
        let flags = round_trip(&req);
        assert_eq!(flags, NovelsFlags::default());
    }

    #[test]
    fn single_bl_true() {
        let mut flags = NovelsFlags::default();
        flags.bl = Some(Flag::from(true));
        let req = MockRequest {
            flags,
            text: "test",
        };
        let flags_back = round_trip(&req);
        assert_eq!(flags_back.bl, Some(Flag::from(true)));
        assert!(flags_back.gl.is_none());
    }

    #[test]
    fn single_bl_false() {
        let mut flags = NovelsFlags::default();
        flags.bl = Some(Flag::from(false));
        let req = MockRequest {
            flags,
            text: "test",
        };
        let flags_back = round_trip(&req);
        assert_eq!(flags_back.bl, Some(Flag::from(false)));
    }

    #[test]
    fn single_tt_false_via_nottt() {
        let mut flags = NovelsFlags::default();
        flags.tt = Some(Flag::from(false));
        let req = MockRequest {
            flags,
            text: "test",
        };
        let flags_back = round_trip(&req);
        assert_eq!(flags_back.tt, Some(Flag::from(false)));
    }

    #[test]
    fn all_true() {
        let mut flags = NovelsFlags::default();
        flags.bl = Some(true.into());
        flags.gl = Some(true.into());
        flags.zankoku = Some(true.into());
        flags.tensei = Some(true.into());
        flags.tenni = Some(true.into());
        flags.tt = Some(true.into());
        flags.r15 = Some(true.into());
        let req = MockRequest {
            flags,
            text: "alltrue",
        };
        let flags_back = round_trip(&req);
        assert_eq!(flags_back, req.flags);
    }

    #[test]
    fn all_false() {
        let mut flags = NovelsFlags::default();
        flags.bl = Some(false.into());
        flags.gl = Some(false.into());
        flags.zankoku = Some(false.into());
        flags.tensei = Some(false.into());
        flags.tenni = Some(false.into());
        flags.tt = Some(false.into());
        flags.r15 = Some(false.into());
        let req = MockRequest {
            flags,
            text: "allfalse",
        };
        let flags_back = round_trip(&req);
        assert_eq!(flags_back, req.flags);
    }

    #[test]
    fn mixed_flags() {
        let mut flags = NovelsFlags::default();
        flags.bl = Some(true.into());
        flags.gl = Some(false.into());
        flags.zankoku = Some(true.into());
        flags.tensei = Some(false.into());
        flags.tenni = Some(true.into());
        flags.tt = Some(false.into());
        flags.r15 = Some(true.into());
        let req = MockRequest {
            flags,
            text: "mixed",
        };
        let flags_back = round_trip(&req);
        assert_eq!(flags_back, req.flags);
    }

    #[test]
    fn ignores_unknown_keys() {
        let input = "text=ignore&isbl=1&junk=foo&unknown=42&notgl=1";
        let decoded: MockRequest = serde_urlencoded::from_str(input).unwrap();
        assert_eq!(decoded.text, "ignore");
        assert_eq!(decoded.flags.bl, Some(true.into()));
        assert_eq!(decoded.flags.gl, Some(false.into()));
        assert!(decoded.flags.zankoku.is_none());
    }

    #[test]
    fn ignores_nott_alias() {
        let input = "text=test&nott=1";
        let decoded: MockRequest = serde_urlencoded::from_str(input).unwrap();
        assert!(decoded.flags.tt.is_none());
    }

    #[test]
    fn errors_on_conflict() {
        let input = "text=test&isbl=1&notbl=1";
        let err = serde_urlencoded::from_str::<MockRequest>(input).unwrap_err();
        assert!(err.to_string().contains("conflicting bl flag"));
    }

    #[test]
    fn errors_on_duplicate() {
        let input = "text=test&isbl=1&isbl=1";
        let err = serde_urlencoded::from_str::<MockRequest>(input).unwrap_err();
        assert!(err.to_string().contains("duplicate/conflicting bl flag"));
    }

    #[test]
    fn errors_on_wrong_value() {
        let input = "text=test&isgl=999";
        let err = serde_urlencoded::from_str::<MockRequest>(input).unwrap_err();
        assert!(err.to_string().contains("flag value must be 1"));
    }

    #[test]
    fn errors_on_tt_conflict() {
        let input = "text=test&istt=1&nottt=1";
        let err = serde_urlencoded::from_str::<MockRequest>(input).unwrap_err();
        assert!(err.to_string().contains("conflicting tt flag"));
    }
}
