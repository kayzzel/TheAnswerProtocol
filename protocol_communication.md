# Utils for protocol

Those are struct and enum used by the protocol to communicate with the UI and the GameEngine <br>

## Enums

```rust
enum EventType {
    CONNECT,
    LOOK,
    MOVE,
    QUIT,
    CHAT,
    WHO,
    GROUP_CREATE,
    GROUP_INVITE,
    GROUP_JOIN,
    GROUP_LEAVE,
    TAKE,
    DROP,
    INVENTORY,
    TALK,
    ATTACK,
    STATUS,
    QUEST,
    QUESTS,
    PRESENCE_ENTER,
    PRESENCE_LEAVE,
    ROOM_CHAT,
    GLOBAL_CHAT,
    GROUP_CHAT,
    PLAYERS,
};

enum ObjectType {
    QUEST,
    ITEM,
    NPC,
    ROOM,
    CHATSCOPE,
    GROUP,
    PLAYER,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u16)]
enum ErrorCode {
    Ok = 200,
    NAME_IN_USE = 201,
    NO_EXIT = 301,
    NOT_IN_GROUP = 401,
    ALREADY_IN_GROUP = 402,
    NOT_FOUND = 404,
    NPC_NOT_HOSTILE = 405,
    NO_QUEST_AVAILABLE = 406,
    CONNECTION_FAILED = 900,
    SEND_FAILED = 901,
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

client send     ->  ClientEvent{ event_type: EventType::CONNECT, object: None, content: {"name": <player_name>} }
server receive  ->  ServerEvent { event_type: EventType::CONNECT, player: <player_name>, object: None, content: None}
server send     ->  **if error** Error { err: ErrorCode::NAME_IN_USE, message: "NAME_IN_USE"}
                    **else**     Error { err: ErrorCode::Ok, message: None}
client receive  ->  **if error** Error { err: ErrorCode::NAME_IN_USE, message: "NAME_IN_USE"}
                    **else**     Error { err: ErrorCode::Ok, message: None}

### LOOK

__client -> server -> client__

client send     ->   ClientEvent { event_type: EventType::LOOK, object: None, content: None}
server receive  ->   ServerEvent { event_type: EventType::LOOK, player: <player_name>, object: None, content: None}
server send     ->   ServerEvent { event_type: EventType::LOOK, player: <player_name>, object: None, content: <room_infos> }
client receive  ->   ClientEvent { event_type: EventType::LOOK, object: None, content: <room_infos> }

### MOVE

__client -> server -> client__

client send     ->   ClientEvent {  event_type: EventType::MOVE, object: Object {object_type: ObjectType::ROOM, name: <new_room_name>, id: <new_room_id>} }
server receive  ->   ServerEvent {  event_type: EventType::MOVE, player: <player_name>, object: Object{object_type: ObjectType::ROOM, name: <new_room_name>, id: <new_room_id>}}
server send     ->   **if error**   Error { err: ErrorCode::NO_EXIT, message: "NO_EXIT"}
                     **else**       Error { err: ErrorCode::Ok, message: None}
client receive  ->   **if error**   Error { err: ErrorCode::NO_EXIT, message: "NO_EXIT"}
                     **else**       Error { err: ErrorCode::Ok, message: None}

### QUIT
__client -> server -> client__

client send     ->   ClientEvent { event_type: EventType::QUIT, object: None, content: None}
server receive  ->   ServerEvent { event_type: EventType::QUIT, player: <player_name>, object: None, content: None}
server send     ->   Error { err: ErrorCode::Ok, message: None}
client receive  ->   Error { err: ErrorCode::Ok, message: None}


## Communication Commands

### CHAT

__client -> server -> client__

client send     ->   ClientEvent { event_type: EventType::CHAT, object: Object{ object_type: ObjectType::CHATSCOPE, name: <scope_name>, id: <scope_id> }, content: { "message": <message_content>}}
server receive  ->   ServerEvent { event_type: EventType::CHAT, player: <player_name>, object: Object{ object_type: ObjectType::CHATSCOPE, name: <scope_name>, id: <scope_id> }, content: { "message": <message_content>}}
server send     ->   Error { err: ErrorCode::Ok, message: None}
client receive  ->   Error { err: ErrorCode::Ok, message: None}

### WHO

__client -> server -> client__

client send     ->   ClientEvent { event_type: EventType::WHO, object: None, content: None}
server receive  ->   ServerEvent { event_type: EventType::WHO, player: <player_name>, object: None, content: None}
server send     ->   ServerEvent { event_type: EventType::WHO, player: <player_name>, object: None, content: { "players": <player_count> } }
client receive  ->   ClientEvent { event_type: EventType::WHO, object: None, content: { "players": <player_count> } }


## Group Management Commands

### GROUP_CREATE

__client -> server -> client__

client send     ->   ClientEvent { event_type: EventType::GROUP_CREATE, object: None, content: None}
server receive  ->   ServerEvent { event_type: EventType::GROUP_CREATE, player: <player_name>, object: None, content: None}
server send     ->   ServerEvent { event_type: EventType::GROUP_CREATE, player: <player_name>, object: Object{object_type: ObjectType::GROUP, name: <leader_name>, id: <group_id>}, content: None}
client receive  ->   ClientEvent { event_type: EventType::GROUP_CREATE, object: Object{object_type: ObjectType::GROUP, name: <leader_name>, id: <group_id>}, content: None}

### GROUP_INVITE

__client -> server -> client__

client send     ->   ClientEvent { event_type: EventType::GROUP_INVITE, object: Object{ object_type: ObjectType::PLAYER, name: <inv_player_name>, id: 0}, content: None}
server receive  ->   ServerEvent { event_type: EventType::GROUP_INVITE, player: <player_name>, object: Object{ object_type: ObjectType::PLAYER, name: <inv_player_name>, id: 0}, content: None}
server send     ->   **if error**   Error { err: ErrorCode::NOT_FOUND, message: "PLAYER_NOT_FOUND"}
                     **else**       Error { err: ErrorCode::Ok, message: None}
client receive  ->   **if error**   Error { err: ErrorCode::NOT_FOUND, message: "PLAYER_NOT_FOUND"}
                     **else**       Error { err: ErrorCode::Ok, message: None}

### GROUP_JOIN

__client -> server -> client__

client send     ->   ClientEvent { event_type: EventType::GROUP_JOIN, object: Object{ object_type: ObjectType::PLAYER, name: <leader_name>, id: 0}, content: None}
server receive  ->   ServerEvent { event_type: EventType::GROUP_JOIN, player: <player_name>, object: Object{ object_type: ObjectType::PLAYER, name: <leader_name>, id: 0}, content: None}
server send     ->   **if error**   Error { err: ErrorCode::NOT_FOUND, message: "GROUP_NOT_FOUND"}
                     **else**       ServerEvent { event_type: EventType::GROUP_JOIN, player: <player_name>, object: Object{object_type: ObjectType::GROUP, name: <leader_name>, id: <group_id>}, content: None}
client receive  ->   **if error**   Error { err: ErrorCode::NOT_FOUND, message: "GROUP_NOT_FOUND"}
                     **else**       ClientEvent { event_type: EventType::GROUP_JOIN, object: Object{object_type: ObjectType::GROUP, name: <leader_name>, id: <group_id>}, content: None}

### GROUP_LEAVE

__client -> server -> client__

client send     ->   ClientEvent { event_type: EventType::GROUP_LEAVE, object: None, content: None}
server receive  ->   ServerEvent { event_type: EventType::GROUP_LEAVE, player: <player_name>, object: None, content: None}
server send     ->   Error { err: ErrorCode::Ok, message: None}
client receive  ->   Error { err: ErrorCode::Ok, message: None}


## Resource Interaction Commands

### TAKE

__client -> server -> client__

client send     ->   ClientEvent { event_type: EventType::TAKE, object: Object{ object_type: ObjectType::ITEM, name: <object_name>, id: <object_id>}, content: None}
server receive  ->   ServerEvent { event_type: EventType::TAKE, player: <player_name>, object: Object{ object_type: ObjectType::ITEM, name: <object_name>, id: <object_id>}, content: None}
server send     ->   **if error**   Error { err: ErrorCode::NOT_FOUND, message: "ITEM_NOT_FOUND"}
                     **else**       ServerEvent { event_type: EventType::TAKE, player: <player_name>, object: Object{ object_type: ObjectType::ITEM, name: <object_name>, id: <object_id>}, content: None}
client receive  ->   **if error**   Error { err: ErrorCode::NOT_FOUND, message: "ITEM_NOT_FOUND" }
                     **else**       ClientEvent { event_type: EventType::TAKE, object: Object{ object_type: ObjectType::ITEM, name: <object_name>, id: <object_id>}, content: None}

### DROP

__client -> server -> client__

client send     ->   ClientEvent { event_type: EventType::DROP, object: Object{ object_type: ObjectType::ITEM, name: <object_name>, id: <object_id>}, content: None}
server receive  ->   ServerEvent { event_type: EventType::DROP, player: <player_name>, object: Object{ object_type: ObjectType::ITEM, name: <object_name>, id: <object_id>}, content: None}
server send     ->   **if error**   Error { err: ErrorCode::NOT_FOUND, message: "ITEM_NOT_IN_INVENTORY"}
                     **else**       ServerEvent { event_type: EventType::DROP, player: <player_name>, object: Object{ object_type: ObjectType::ITEM, name: <object_name>, id: <object_id>}, content: None}
client receive  ->   **if error**   Error { err: ErrorCode::NOT_FOUND, message: "ITEM_NOT_IN_INVENTORY" }
                     **else**       ClientEvent { event_type: EventType::DROP, object: Object{ object_type: ObjectType::ITEM, name: <object_name>, id: <object_id>}, content: None}

### INVENTORY

__client -> server -> client__

client send     ->   ClientEvent { event_type: EventType::INVENTORY, object: None, content: None}
server receive  ->   ServerEvent { event_type: EventType::INVENTORY, player: <player_name>, object: None, content: None}
server send     ->   ServerEvent { event_type: EventType::INVENTORY, player: <player_name>, object: None, content: <inventory_content> }
client receive  ->   ClientEvent { event_type: EventType::INVENTORY, object: None, content: <inventory_content> }

### TALK

__client -> server -> client__

client send     ->   ClientEvent { event_type: EventType::TALK, object: Object{ object_type: ObjectType::NPC, name: <npc_name>, id: <npc_id>}, content: None}
server receive  ->   ServerEvent { event_type: EventType::TALK, player: <player_name>, object: Object{ object_type: ObjectType::NPC, name: <npc_name>, id: <npc_id>}, content: None}
server send     ->   **if error**   Error { err: ErrorCode::NOT_FOUND, message: "NPC_NOT_FOUND"}
                     **else**       ServerEvent { event_type: EventType::TALK, player: <player_name>, object: None, content: {<dialogue>}}
client receive  ->   **if error**   Error { err: ErrorCode::NOT_FOUND, message: "NPC_NOT_FOUND" }
                     **else**       ClientEvent { event_type: EventType::TALK, object: None, content: {<dialogue>}}

### ATTACK

__client -> server -> client__

client send     ->   ClientEvent { event_type: EventType::ATTACK, object: Object{ object_type: ObjectType::NPC, name: <npc_name>, id: <npc_id>}, content: None}
server receive  ->   ServerEvent { event_type: EventType::ATTACK, player: <player_name>, object: Object{ object_type: ObjectType::NPC, name: <npc_name>, id: <npc_id>}, content: None}
server send     ->   **if error**   Error { err: ErrorCode::__NOT_FOUND/NPC_NOT_HOSTILE__, message: __"NPC_NOT_FOUND"/"NPC_NOT_HOSTILE"__}
                     **else**       ServerEvent { event_type: EventType::ATTACK, player: <player_name>, object: None, content: {<exchange_result>}}
client receive  ->   **if error**   Error { err: ErrorCode::__NOT_FOUND/NPC_NOT_HOSTILE__, message: __"NPC_NOT_FOUND"/"NPC_NOT_HOSTILE"__}
                     **else**       ClientEvent { event_type: EventType::ATTACK, object: None, content: {<exchange_result>}}

### STATUS

__client -> server -> client__

client send     ->   ClientEvent { event_type: EventType::STATUS, object: None, content: None}
server receive  ->   ServerEvent { event_type: EventType::STATUS, player: <player_name>, object: None, content: None}
server send     ->   ServerEvent { event_type: EventType::STATUS, player: <player_name>, object: None, content: <player_status> }
client receive  ->   ClientEvent { event_type: EventType::STATUS, object: None, content: <player_status> }

### QUEST

__client -> server -> client__

client send     ->   ClientEvent { event_type: EventType::QUEST, object: Object{ object_type: ObjectType::QUEST, name: <npc_name>, id: <quest_id>}, content: None}
server receive  ->   ServerEvent { event_type: EventType::QUEST, player: <player_name>, object: Object{ object_type: ObjectType::QUEST, name: <npc_name>, id: <quest_id>}, content: None}
server send     ->   **if error**   Error { err: ErrorCode::__NOT_FOUND/NO_QUEST_AVAILABLE__, message: __"NPC_NOT_FOUND"/"NO_QUEST_AVAILABLE"__}
                     **else**       ServerEvent { event_type: EventType::QUEST, player: <player_name>, object: None, content: {<quest_info>}}
client receive  ->   **if error**   Error { err: ErrorCode::__NOT_FOUND/NO_QUEST_AVAILABLE__, message: __"NPC_NOT_FOUND"/"NO_QUEST_AVAILABLE"__}
                     **else**       ClientEvent { event_type: EventType::QUEST, object: None, content: {<quest_info>}}

### QUESTS

__client -> server -> client__

client send     ->   ClientEvent { event_type: EventType::QUESTS, object: None, content: None}
server receive  ->   ServerEvent { event_type: EventType::QUESTS, player: <player_name>, object: None, content: None}
server send     ->   ServerEvent { event_type: EventType::QUESTS, player: <player_name>, object: None, content: <player_quests> }
client receive  ->   ClientEvent { event_type: EventType::QUESTS, object: None, content: <player_quests> }


___

# All System Events


## ROOM Events

### PRESENCE_ENTER

__server -> client__

server send     ->   ServerEvent { event_type: EventType::PRESENCE_ENTER, player: <player_name>, object: Object{ object_type: ObjectType::PLAYER, name: <player_name>, id: <player_id> }, content: None }
client receive  ->   ClientEvent { event_type: EventType::PRESENCE_ENTER, object: Object{ object_type: ObjectType::PLAYER, name: <player_name>, id: <player_id> }, content: None }

### PRESENCE_LEAVE

__server -> client__

server send     ->   ServerEvent { event_type: EventType::PRESENCE_LEAVE, player: <player_name>, object: Object{ object_type: ObjectType::PLAYER, name: <player_name>, id: <player_id> }, content: None }
client receive  ->   ClientEvent { event_type: EventType::PRESENCE_LEAVE, object: Object{ object_type: ObjectType::PLAYER, name: <player_name>, id: <player_id> }, content: None }

### ROOM_CHAT

__server -> client__

server send     ->   ServerEvent { event_type: EventType::ROOM_CHAT, player: <player_name>, object: Object{ object_type: ObjectType::PLAYER, name: <player_name>, id: <player_id> }, content: { "message": <message_content>} }
client receive  ->   ClientEvent { event_type: EventType::ROOM_CHAT, object: Object{ object_type: ObjectType::PLAYER, name: <player_name>, id: <player_id> }, content: { "message": <message_content>} }


## GLOBAL Events

### GLOBAL_CHAT

__server -> client__

server send     ->   ServerEvent { event_type: EventType::GLOBAL_CHAT, player: <player_name>, object: Object{ object_type: ObjectType::PLAYER, name: <player_name>, id: <player_id> }, content: { "message": <message_content>} }
client receive  ->   ClientEvent { event_type: EventType::GLOBAL_CHAT, object: Object{ object_type: ObjectType::PLAYER, name: <player_name>, id: <player_id> }, content: { "message": <message_content>} }


## GROUP Events

### GROUP_INVITE

__server -> client__

server send     ->  ServerEvent { event_type: EventType::GROUP_INVITE, player: <player_name>, object: Object{ object_type: ObjectType::GROUP, name: <leader_name>, id: <group_id>}, content: None}
client receive  ->  ClientEvent { event_type: EventType::GROUP_INVITE, object: Object{ object_type: ObjectType::GROUP, name: <leader_name>, id: <group_id>}, content: None}

### GROUP_JOIN

__server -> client__

server send     ->   ServerEvent { event_type: EventType::GROUP_JOIN, player: <player_name>, object: Object{ object_type: ObjectType::PLAYER, name: <player_name>, id: <player_id> }, content: None }
client receive  ->   ClientEvent { event_type: EventType::GROUP_JOIN, object: Object{ object_type: ObjectType::PLAYER, name: <player_name>, id: <player_id> }, content: None }

### GROUP_LEAVE

__server -> client__

server send     ->   ServerEvent { event_type: EventType::GROUP_LEAVE, player: <player_name>, object: Object{ object_type: ObjectType::PLAYER, name: <player_name>, id: <player_id> }, content: None }
client receive  ->   ClientEvent { event_type: EventType::GROUP_LEAVE, object: Object{ object_type: ObjectType::PLAYER, name: <player_name>, id: <player_id> }, content: None }

### GROUP_CHAT

__server -> client__

server send     ->   ServerEvent { event_type: EventType::GROUP_CHAT, player: <player_name>, object: Object{ object_type: ObjectType::PLAYER, name: <player_name>, id: <player_id> }, content: { "message": <message_content>} }
client receive  ->   ClientEvent { event_type: EventType::GROUP_CHAT, object: Object{ object_type: ObjectType::PLAYER, name: <player_name>, id: <player_id> }, content: { "message": <message_content>} }


## STATS Events

### PLAYERS
 
__server -> client__

server send     ->   ServerEvent { event_type: EventType::PLAYERS, player: <player_name>, object: None, content: { "players": <player_count> } }
client receive  ->   ClientEvent { event_type: EventType::PLAYERS, object: None, content: { "players": <player_count> } }
