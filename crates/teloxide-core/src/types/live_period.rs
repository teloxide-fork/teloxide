use serde::{Deserialize, Serialize, Serializer};

use crate::types::Seconds;

/// Period in seconds for which the location can be updated, should be
/// between 60 and 86400, or 0x7FFFFFFF for live locations that can be
/// edited indefinitely.
#[derive(Clone, Copy)]
#[derive(Debug, derive_more::Display)]
#[derive(PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
// Its a wrapper for a wrapper (LivePeriod for Seconds), better to just tell the
// schemars that its a u32
#[cfg_attr(test, schemars(with = "u32"))]
pub enum LivePeriod {
    Timeframe(Seconds),
    Indefinite,
}

impl LivePeriod {
    pub fn timeframe(&self) -> Option<Seconds> {
        self.try_into().ok()
    }

    pub fn is_indefinite(&self) -> bool {
        matches!(self, Self::Indefinite)
    }

    const INDEFINITE_WIRE: u32 = i32::MAX as u32;

    pub fn from_u32(seconds: u32) -> Self {
        if seconds == Self::INDEFINITE_WIRE {
            Self::Indefinite
        } else {
            Self::Timeframe(Seconds::from_seconds(seconds))
        }
    }

    pub fn from_seconds(seconds: Seconds) -> Self {
        Self::from_u32(seconds.seconds())
    }
}

impl TryInto<Seconds> for LivePeriod {
    type Error = &'static str;

    fn try_into(self) -> Result<Seconds, Self::Error> {
        match self {
            LivePeriod::Timeframe(v) => Ok(v),
            LivePeriod::Indefinite => Err("indefinite live period"),
        }
    }
}

impl TryInto<Seconds> for &LivePeriod {
    type Error = &'static str;

    fn try_into(self) -> Result<Seconds, Self::Error> {
        match self {
            LivePeriod::Timeframe(v) => Ok(*v),
            LivePeriod::Indefinite => Err("indefinite live period"),
        }
    }
}

impl From<Seconds> for LivePeriod {
    fn from(seconds: Seconds) -> Self {
        Self::from_seconds(seconds)
    }
}

impl From<u32> for LivePeriod {
    fn from(seconds: u32) -> Self {
        Self::from_u32(seconds)
    }
}

impl Serialize for LivePeriod {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u32(match self {
            Self::Timeframe(value) => value.seconds(),
            Self::Indefinite => Self::INDEFINITE_WIRE,
        })
    }
}

impl<'de> Deserialize<'de> for LivePeriod {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = u32::deserialize(deserializer)?;

        Ok(Self::from_u32(value))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Serialize, Deserialize)]
    struct Struct {
        live_period: Option<LivePeriod>,
    }

    #[test]
    fn deserialize_indefinite() {
        let json = r#"{"live_period": 2147483647}"#; // 0x7FFFFFFF
        let expected = LivePeriod::Indefinite;
        let Struct { live_period } = serde_json::from_str(json).unwrap();
        assert_eq!(live_period, Some(expected));
    }

    #[test]
    fn deserialize_900() {
        let json = r#"{"live_period": 900}"#;
        let expected = LivePeriod::from_u32(900);
        let Struct { live_period } = serde_json::from_str(json).unwrap();
        assert_eq!(live_period, Some(expected));
    }
}
