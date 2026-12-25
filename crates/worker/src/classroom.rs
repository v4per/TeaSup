//! Volatile state for one worker IPC connection. Not yet exposed remotely.
use prost::Message;
use teasup_protocol::{action, pb::envelope, ClassroomHelp, ClassroomName, ClassroomStatus, Envelope};

#[derive(Default)]
pub(crate) struct Classroom {
    display_name: String,
    help: Option<String>,
}

fn text(value: &str, max_bytes: usize, allow_empty: bool) -> Result<String, &'static str> {
    if value.chars().any(char::is_control) {
        return Err("invalid text");
    }
    let value = value.trim();
    if (!allow_empty && value.is_empty()) || value.len() > max_bytes {
        return Err("invalid text");
    }
    Ok(value.to_owned())
}

impl Classroom {
    pub(crate) fn dispatch(&mut self, env: &Envelope, payload: &[u8]) -> Envelope {
        let result = if !matches!(env.body, Some(envelope::Body::Request(_))) {
            Err("expected request")
        } else {
            self.execute(&env.action, payload)
        };
        let (code, message, body) = match result {
            Ok(body) => (0, "ok", body),
            Err(message) => (-1, message, Vec::new()),
        };
        let mut reply = teasup_protocol::response(&env.request_id, code, message, body);
        reply.module = env.module.clone();
        reply.action = env.action.clone();
        reply
    }

    fn execute(&mut self, action_name: &str, payload: &[u8]) -> Result<Vec<u8>, &'static str> {
        match action_name {
            action::REGISTER_SUBMIT | action::SET_DISPLAY_NAME => {
                let name = ClassroomName::decode(payload).map_err(|_| "invalid name message")?;
                self.display_name = text(&name.name, 256, false)?;
            }
            action::HELP_REQUEST => {
                let request = ClassroomHelp::decode(payload).map_err(|_| "invalid help message")?;
                self.help = Some(text(&request.text, 1024, true)?);
            }
            action::HELP_CLEAR if payload.is_empty() => self.help = None,
            action::STATUS if payload.is_empty() => {}
            _ => return Err("unsupported classroom action or payload"),
        }
        Ok(ClassroomStatus {
            display_name: self.display_name.clone(),
            help_pending: self.help.is_some(),
            help_text: self.help.clone().unwrap_or_default(),
        }
        .encode_to_vec())
    }
}
