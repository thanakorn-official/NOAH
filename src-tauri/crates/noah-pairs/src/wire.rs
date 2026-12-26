//! What the PCs ask each other, as JSON on the encrypted link. There is one question for each connection.
use noah_files::Refusal;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Ask {
    /// Who is there? `port` is where the one who asks can be reached itself.
    Hello { id: String, name: String, port: u16 },
    Call {
        who: String,
        tool: String,
        args: Value,
    },
    /// The answer is `Ready` and then a parcel.
    Get { who: String, path: String },
    /// After `Ready` the one who asks sends a parcel.
    Put {
        who: String,
        to: String,
        replace_hash: Option<String>,
    },
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Say {
    Hello {
        id: String,
        name: String,
    },
    /// Still at it.
    Wait,
    Ready,
    Done(Value),
    Refused(Refusal),
}
