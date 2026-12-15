use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u16)]
pub enum ErrorCode {
    Ok = 200,
    NameInUse = 201,
    NoExit = 301,
    NotInGroup = 401,
    AlreadyInGroup = 402,
    NotFound = 404,
    NpcNotHostile = 405,
    NoQuestAvailable = 406,
    ConnectionFailed = 900,
    SendFailed = 901,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Error {
    pub err: ErrorCode,
    pub message: Option<String>,
}
