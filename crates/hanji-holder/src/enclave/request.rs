use super::failure::Failure;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum KeyKind {
    Device,
    Approval,
}

impl KeyKind {
    pub(super) const fn byte(self) -> u8 {
        match self {
            Self::Device => 1,
            Self::Approval => 2,
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Question {
    pub reason: String,
    pub message: Vec<u8>,
}

pub(super) struct Request {
    kind: u8,
    fields: Vec<Vec<u8>>,
}

impl Request {
    pub(super) const fn of_a_kind(kind: u8) -> Self {
        Self {
            kind,
            fields: Vec::new(),
        }
    }

    pub(super) fn with(mut self, field: &[u8]) -> Self {
        self.fields.push(field.to_vec());
        self
    }

    pub(super) fn bytes(&self) -> Result<Vec<u8>, Failure> {
        let mut bytes = vec![self.kind];
        for field in &self.fields {
            let length = u32::try_from(field.len()).map_err(Failure::FieldTooLong)?;
            bytes.extend(length.to_be_bytes());
            bytes.extend(field);
        }
        Ok(bytes)
    }
}
