use crate::Refusal;
use serde_json::Value;

/// What an AI sent with a call.
pub struct Args<'a>(pub &'a Value);

impl<'a> Args<'a> {
    pub fn maybe_text(&self, name: &str) -> Result<Option<&'a str>, Refusal> {
        match self.0.get(name) {
            None | Some(Value::Null) => Ok(None),
            Some(Value::String(text)) => Ok(Some(text)),
            Some(_) => Err(Refusal::arguments(format!("{name} must be text"))),
        }
    }

    pub fn text(&self, name: &str) -> Result<&'a str, Refusal> {
        let text = self.maybe_text(name)?;
        text.ok_or_else(|| Refusal::arguments(format!("{name} is missing")))
    }

    /// From 1 on. More than `most` is `most`.
    pub fn number(&self, name: &str, or: u64, most: u64) -> Result<u64, Refusal> {
        match self.0.get(name) {
            None | Some(Value::Null) => Ok(or),
            Some(value) => {
                let number = value.as_u64().filter(|number| *number > 0);
                let wrong =
                    || Refusal::arguments(format!("{name} must be a whole number from 1 on"));
                number.map(|number| number.min(most)).ok_or_else(wrong)
            }
        }
    }

    pub fn flag(&self, name: &str) -> Result<bool, Refusal> {
        match self.0.get(name) {
            None | Some(Value::Null) => Ok(false),
            Some(Value::Bool(flag)) => Ok(*flag),
            Some(_) => Err(Refusal::arguments(format!("{name} must be true or false"))),
        }
    }
}
