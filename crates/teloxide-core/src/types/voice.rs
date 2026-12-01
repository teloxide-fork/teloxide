use mime::Mime;
use serde::{Deserialize, Serialize};

use crate::types::{FileMeta, Seconds};

/// This object represents a voice note.
///
/// [The official docs](https://core.telegram.org/bots/api#voice).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct Voice {
    /// Metadata of the voice file.
    #[serde(flatten)]
    pub file: FileMeta,

    /// Duration of the audio in seconds as defined by sender.
    pub duration: Seconds,

    /// MIME type of the file as defined by sender.
    #[serde(default, with = "crate::types::non_telegram_types::mime::opt_deser")]
    #[cfg_attr(test, schemars(with = "Option<String>"))]
    pub mime_type: Option<Mime>,
}

#[cfg(test)]
mod missing_mime_type_tests {
    #[test]
    fn deserialize_without_mime_type() {
        let media: super::Voice =
            serde_json::from_str(r#"{"file_id":"id","file_unique_id":"unique","duration":1}"#)
                .unwrap();
        assert!(media.mime_type.is_none());
    }
}
