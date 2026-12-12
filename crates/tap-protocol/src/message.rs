use serde_json::Value;

// ENUMS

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
    GroupChaT,
    Players,
}

pub enum ObjectType {
    Quest,
    Item,
    Npc,
    Room,
    ChatsCOPE,
    Group,
    PlayeR,
}

// STRUCTS

pub struct Object {
    pub object_type: ObjectType,
    pub name: String,
    pub id: u32,
}

pub struct ServerEvent {
    pub event_type: EventType,
    pub player: String,
    pub object: Option<Object>,
    pub content: Option<Value>,
}

pub struct ClientEvent {
    pub event_type: EventType,
    pub object: Option<Object>,
    pub content: Option<Value>,
}
