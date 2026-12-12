#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

pub struct Error {
    pub err: ErrorCode,
    pub message: Option<String>,
}
