# Utils for protocol

Those are struct and enum used by the protocol to communicate with the UI and the GameEngine <br>

## Enums

```rust
enum EventType {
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
};

enum ObjectType {
    Quest,
    Item,
    Npc,
    Room,
    Chatscope,
    Group,
    Player,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u16)]
enum ErrorCode {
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
```

## Structs

```rust
use serde_json::Value;

struct Object {
    object_type: ObjectType,
    name: String,
    id: u32,
};

struct ServerEvent {
    event_type: EventType,
    player: String,
    object: Option<Object>,
    content: Option<Value>,
};

struct ClientEvent {
    event_type: EventType,
    object: Option<Object>,
    content: Option<Value>,
};

struct Error {
    err: ErrorCode,
    message: Option<String>,
}
```


___

# All Commands

here will be defined all command from the communication for the protocol. <br>


## Core commands

### CONNECT

__client -> server -> client__

client send     ->  ClientEvent{ event_type: EventType::Connect, object: None, content: {"name": <player_name>} }
server receive  ->  ServerEvent { event_type: EventType::Connect, player: <player_name>, object: None, content: None}
server send     ->  **if error** Error { err: ErrorCode::NameInUse, message: "NAME_IN_USE"}
                    **else**     Error { err: ErrorCode::Ok, message: None}
client receive  ->  **if error** Error { err: ErrorCode::NameInUse, message: "NAME_IN_USE"}
                    **else**     Error { err: ErrorCode::Ok, message: None}

### LOOK

__client -> server -> client__

client send     ->   ClientEvent { event_type: EventType::Look, object: None, content: None}
server receive  ->   ServerEvent { event_type: EventType::Look, player: <player_name>, object: None, content: None}
server send     ->   ServerEvent { event_type: EventType::Look, player: <player_name>, object: None, content: <room_infos> }
client receive  ->   ClientEvent { event_type: EventType::Look, object: None, content: <room_infos> }

### MOVE

__client -> server -> client__

client send     ->   ClientEvent {  event_type: EventType::Move, object: Object {object_type: ObjectType::Room, name: <new_room_name>, id: <new_room_id>} }
server receive  ->   ServerEvent {  event_type: EventType::Move, player: <player_name>, object: Object{object_type: ObjectType::Room, name: <new_room_name>, id: <new_room_id>}}
server send     ->   **if error**   Error { err: ErrorCode::NoExit, message: "NO_EXIT"}
                     **else**       Error { err: ErrorCode::Ok, message: None}
client receive  ->   **if error**   Error { err: ErrorCode::NoExit, message: "NO_EXIT"}
                     **else**       Error { err: ErrorCode::Ok, message: None}

### QUIT
__client -> server -> client__

client send     ->   ClientEvent { event_type: EventType::Quit, object: None, content: None}
server receive  ->   ServerEvent { event_type: EventType::Quit, player: <player_name>, object: None, content: None}
server send     ->   Error { err: ErrorCode::Ok, message: None}
client receive  ->   Error { err: ErrorCode::Ok, message: None}


## Communication Commands

### CHAT

__client -> server -> client__

client send     ->   ClientEvent { event_type: EventType::Chat, object: Object{ object_type: ObjectType::Chatscope, name: <scope_name>, id: <scope_id> }, content: { "message": <message_content>}}
server receive  ->   ServerEvent { event_type: EventType::Chat, player: <player_name>, object: Object{ object_type: ObjectType::Chatscope, name: <scope_name>, id: <scope_id> }, content: { "message": <message_content>}}
server send     ->   Error { err: ErrorCode::Ok, message: None}
client receive  ->   Error { err: ErrorCode::Ok, message: None}

### WHO

__client -> server -> client__

client send     ->   ClientEvent { event_type: EventType::Who, object: None, content: None}
server receive  ->   ServerEvent { event_type: EventType::Who, player: <player_name>, object: None, content: None}
server send     ->   ServerEvent { event_type: EventType::Who, player: <player_name>, object: None, content: { "players": <player_count> } }
client receive  ->   ClientEvent { event_type: EventType::Who, object: None, content: { "players": <player_count> } }


## Group Management Commands

### GROUP_CREATE

__client -> server -> client__

client send     ->   ClientEvent { event_type: EventType::GroupCreate, object: None, content: None}
server receive  ->   ServerEvent { event_type: EventType::GroupCreate, player: <player_name>, object: None, content: None}
server send     ->   ServerEvent { event_type: EventType::GroupCreate, player: <player_name>, object: Object{object_type: ObjectType::Group, name: <leader_name>, id: <group_id>}, content: None}
client receive  ->   ClientEvent { event_type: EventType::GroupCreate, object: Object{object_type: ObjectType::Group, name: <leader_name>, id: <group_id>}, content: None}

### GROUP_INVITE

__client -> server -> client__

client send     ->   ClientEvent { event_type: EventType::GroupInvite, object: Object{ object_type: ObjectType::Player, name: <inv_player_name>, id: 0}, content: None}
server receive  ->   ServerEvent { event_type: EventType::GroupInvite, player: <player_name>, object: Object{ object_type: ObjectType::Player, name: <inv_player_name>, id: 0}, content: None}
server send     ->   **if error**   Error { err: ErrorCode::NotFound, message: "PLAYER_NOT_FOUND"}
                     **else**       Error { err: ErrorCode::Ok, message: None}
client receive  ->   **if error**   Error { err: ErrorCode::NotFound, message: "PLAYER_NOT_FOUND"}
                     **else**       Error { err: ErrorCode::Ok, message: None}

### GROUP_JOIN

__client -> server -> client__

client send     ->   ClientEvent { event_type: EventType::GroupJoin, object: Object{ object_type: ObjectType::Player, name: <leader_name>, id: 0}, content: None}
server receive  ->   ServerEvent { event_type: EventType::GroupJoin, player: <player_name>, object: Object{ object_type: ObjectType::Player, name: <leader_name>, id: 0}, content: None}
server send     ->   **if error**   Error { err: ErrorCode::NotFound, message: "GROUP_NOT_FOUND"}
                     **else**       ServerEvent { event_type: EventType::GroupJoin, player: <player_name>, object: Object{object_type: ObjectType::Group, name: <leader_name>, id: <group_id>}, content: None}
client receive  ->   **if error**   Error { err: ErrorCode::NotFound, message: "GROUP_NOT_FOUND"}
                     **else**       ClientEvent { event_type: EventType::GroupJoin, object: Object{object_type: ObjectType::Group, name: <leader_name>, id: <group_id>}, content: None}

### GROUP_LEAVE

__client -> server -> client__

client send     ->   ClientEvent { event_type: EventType::GroupLeave, object: None, content: None}
server receive  ->   ServerEvent { event_type: EventType::GroupLeave, player: <player_name>, object: None, content: None}
server send     ->   Error { err: ErrorCode::Ok, message: None}
client receive  ->   Error { err: ErrorCode::Ok, message: None}


## Resource Interaction Commands

### TAKE

__client -> server -> client__

client send     ->   ClientEvent { event_type: EventType::Take, object: Object{ object_type: ObjectType::Item, name: <object_name>, id: <object_id>}, content: None}
server receive  ->   ServerEvent { event_type: EventType::Take, player: <player_name>, object: Object{ object_type: ObjectType::Item, name: <object_name>, id: <object_id>}, content: None}
server send     ->   **if error**   Error { err: ErrorCode::NotFound, message: "ITEM_NOT_FOUND"}
                     **else**       ServerEvent { event_type: EventType::Take, player: <player_name>, object: Object{ object_type: ObjectType::Item, name: <object_name>, id: <object_id>}, content: None}
client receive  ->   **if error**   Error { err: ErrorCode::NotFound, message: "ITEM_NOT_FOUND" }
                     **else**       ClientEvent { event_type: EventType::Take, object: Object{ object_type: ObjectType::Item, name: <object_name>, id: <object_id>}, content: None}

### DROP

__client -> server -> client__

client send     ->   ClientEvent { event_type: EventType::Drop, object: Object{ object_type: ObjectType::Item, name: <object_name>, id: <object_id>}, content: None}
server receive  ->   ServerEvent { event_type: EventType::Drop, player: <player_name>, object: Object{ object_type: ObjectType::Item, name: <object_name>, id: <object_id>}, content: None}
server send     ->   **if error**   Error { err: ErrorCode::NotFound, message: "ITEM_NOT_IN_INVENTORY"}
                     **else**       ServerEvent { event_type: EventType::Drop, player: <player_name>, object: Object{ object_type: ObjectType::Item, name: <object_name>, id: <object_id>}, content: None}
client receive  ->   **if error**   Error { err: ErrorCode::NotFound, message: "ITEM_NOT_IN_INVENTORY" }
                     **else**       ClientEvent { event_type: EventType::Drop, object: Object{ object_type: ObjectType::Item, name: <object_name>, id: <object_id>}, content: None}

### INVENTORY

__client -> server -> client__

client send     ->   ClientEvent { event_type: EventType::Inventory, object: None, content: None}
server receive  ->   ServerEvent { event_type: EventType::Inventory, player: <player_name>, object: None, content: None}
server send     ->   ServerEvent { event_type: EventType::Inventory, player: <player_name>, object: None, content: <inventory_content> }
client receive  ->   ClientEvent { event_type: EventType::Inventory, object: None, content: <inventory_content> }

### TALK

__client -> server -> client__

client send     ->   ClientEvent { event_type: EventType::Talk, object: Object{ object_type: ObjectType::Npc, name: <npc_name>, id: <npc_id>}, content: None}
server receive  ->   ServerEvent { event_type: EventType::Talk, player: <player_name>, object: Object{ object_type: ObjectType::Npc, name: <npc_name>, id: <npc_id>}, content: None}
server send     ->   **if error**   Error { err: ErrorCode::NotFound, message: "NPC_NOT_FOUND"}
                     **else**       ServerEvent { event_type: EventType::Talk, player: <player_name>, object: None, content: {<dialogue>}}
client receive  ->   **if error**   Error { err: ErrorCode::NotFound, message: "NPC_NOT_FOUND" }
                     **else**       ClientEvent { event_type: EventType::Talk, object: None, content: {<dialogue>}}

### ATTACK

__client -> server -> client__

client send     ->   ClientEvent { event_type: EventType::Attack, object: Object{ object_type: ObjectType::Npc, name: <npc_name>, id: <npc_id>}, content: None}
server receive  ->   ServerEvent { event_type: EventType::Attack, player: <player_name>, object: Object{ object_type: ObjectType::Npc, name: <npc_name>, id: <npc_id>}, content: None}
server send     ->   **if error**   Error { err: ErrorCode::__NotFound/NpcNotHostile__, message: __"NPC_NOT_FOUND"/"NPC_NOT_HOSTILE"__}
                     **else**       ServerEvent { event_type: EventType::Attack, player: <player_name>, object: None, content: {<exchange_result>}}
client receive  ->   **if error**   Error { err: ErrorCode::__NotFound/NpcNotHostile__, message: __"NPC_NOT_FOUND"/"NPC_NOT_HOSTILE"__}
                     **else**       ClientEvent { event_type: EventType::Attack, object: None, content: {<exchange_result>}}

### STATUS

__client -> server -> client__

client send     ->   ClientEvent { event_type: EventType::Status, object: None, content: None}
server receive  ->   ServerEvent { event_type: EventType::Status, player: <player_name>, object: None, content: None}
server send     ->   ServerEvent { event_type: EventType::Status, player: <player_name>, object: None, content: <player_status> }
client receive  ->   ClientEvent { event_type: EventType::Status, object: None, content: <player_status> }

### QUEST

__client -> server -> client__

client send     ->   ClientEvent { event_type: EventType::Quest, object: Object{ object_type: ObjectType::Quest, name: <npc_name>, id: <quest_id>}, content: None}
server receive  ->   ServerEvent { event_type: EventType::Quest, player: <player_name>, object: Object{ object_type: ObjectType::Quest, name: <npc_name>, id: <quest_id>}, content: None}
server send     ->   **if error**   Error { err: ErrorCode::__NotFound/NoQuestAvailable__, message: __"NPC_NOT_FOUND"/"NO_QUEST_AVAILABLE"__}
                     **else**       ServerEvent { event_type: EventType::Quest, player: <player_name>, object: None, content: {<quest_info>}}
client receive  ->   **if error**   Error { err: ErrorCode::__NotFound/NoQuestAvailable__, message: __"NPC_NOT_FOUND"/"NO_QUEST_AVAILABLE"__}
                     **else**       ClientEvent { event_type: EventType::Quest, object: None, content: {<quest_info>}}

### QUESTS

__client -> server -> client__

client send     ->   ClientEvent { event_type: EventType::Quests, object: None, content: None}
server receive  ->   ServerEvent { event_type: EventType::Quests, player: <player_name>, object: None, content: None}
server send     ->   ServerEvent { event_type: EventType::Quests, player: <player_name>, object: None, content: <player_quests> }
client receive  ->   ClientEvent { event_type: EventType::Quests, object: None, content: <player_quests> }


___

# All System Events


## ROOM Events

### PRESENCE_ENTER

__server -> client__

server send     ->   ServerEvent { event_type: EventType::PresenceEnter, player: <player_name>, object: Object{ object_type: ObjectType::Player, name: <player_name>, id: <player_id> }, content: None }
client receive  ->   ClientEvent { event_type: EventType::PresenceEnter, object: Object{ object_type: ObjectType::Player, name: <player_name>, id: <player_id> }, content: None }

### PRESENCE_LEAVE

__server -> client__

server send     ->   ServerEvent { event_type: EventType::PresenceLeave, player: <player_name>, object: Object{ object_type: ObjectType::Player, name: <player_name>, id: <player_id> }, content: None }
client receive  ->   ClientEvent { event_type: EventType::PresenceLeave, object: Object{ object_type: ObjectType::Player, name: <player_name>, id: <player_id> }, content: None }

### ROOM_CHAT

__server -> client__

server send     ->   ServerEvent { event_type: EventType::RoomChat, player: <player_name>, object: Object{ object_type: ObjectType::Player, name: <player_name>, id: <player_id> }, content: { "message": <message_content>} }
client receive  ->   ClientEvent { event_type: EventType::RoomChat, object: Object{ object_type: ObjectType::Player, name: <player_name>, id: <player_id> }, content: { "message": <message_content>} }


## GLOBAL Events

### GLOBAL_CHAT

__server -> client__

server send     ->   ServerEvent { event_type: EventType::GlobalChat, player: <player_name>, object: Object{ object_type: ObjectType::Player, name: <player_name>, id: <player_id> }, content: { "message": <message_content>} }
client receive  ->   ClientEvent { event_type: EventType::GlobalChat, object: Object{ object_type: ObjectType::Player, name: <player_name>, id: <player_id> }, content: { "message": <message_content>} }


## GROUP Events

### GROUP_INVITE

__server -> client__

server send     ->  ServerEvent { event_type: EventType::GroupInvite, player: <player_name>, object: Object{ object_type: ObjectType::Group, name: <leader_name>, id: <group_id>}, content: None}
client receive  ->  ClientEvent { event_type: EventType::GroupInvite, object: Object{ object_type: ObjectType::Group, name: <leader_name>, id: <group_id>}, content: None}

### GROUP_JOIN

__server -> client__

server send     ->   ServerEvent { event_type: EventType::GroupJoin, player: <player_name>, object: Object{ object_type: ObjectType::Player, name: <player_name>, id: <player_id> }, content: None }
client receive  ->   ClientEvent { event_type: EventType::GroupJoin, object: Object{ object_type: ObjectType::Player, name: <player_name>, id: <player_id> }, content: None }

### GROUP_LEAVE

__server -> client__

server send     ->   ServerEvent { event_type: EventType::GroupLeave, player: <player_name>, object: Object{ object_type: ObjectType::Player, name: <player_name>, id: <player_id> }, content: None }
client receive  ->   ClientEvent { event_type: EventType::GroupLeave, object: Object{ object_type: ObjectType::Player, name: <player_name>, id: <player_id> }, content: None }

### GROUP_CHAT

__server -> client__

server send     ->   ServerEvent { event_type: EventType::GroupChat, player: <player_name>, object: Object{ object_type: ObjectType::Player, name: <player_name>, id: <player_id> }, content: { "message": <message_content>} }
client receive  ->   ClientEvent { event_type: EventType::GroupChat, object: Object{ object_type: ObjectType::Player, name: <player_name>, id: <player_id> }, content: { "message": <message_content>} }


## STATS Events

### PLAYERS
 
__server -> client__

server send     ->   ServerEvent { event_type: EventType::Players, player: <player_name>, object: None, content: { "players": <player_count> } }
client receive  ->   ClientEvent { event_type: EventType::Players, object: None, content: { "players": <player_count> } }
