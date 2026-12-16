use serde::{Deserialize, Serialize};
use serde_json::Value;

// ENUMS

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EventType {
    Connect,
    Look,
    Move,
    Quit,
    Chat,
    Who,
    GroupCreate,
    GroupInvite,
    GroupJoin,
    GroupLeave,
    Take,
    Drop,
    Inventory,
    Talk,
    Attack,
    Status,
    Quest,
    Quests,
    PresenceEnter,
    PresenceLeave,
    RoomChat,
    GlobalChat,
    GroupChat,
    Players,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ObjectType {
    Quest,
    Item,
    Npc,
    Room,
    Chatscope,
    Group,
    Player,
}

// STRUCTS

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Object {
    pub object_type: ObjectType,
    pub name: String,
    pub id: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ServerEvent {
    pub event_type: EventType,
    pub player: String,
    pub object: Option<Object>,
    pub content: Option<Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ClientEvent {
    pub event_type: EventType,
    pub object: Option<Object>,
    pub content: Option<Value>,
}
