use serde_json::json;
use std::collections::HashMap;
use tap_protocol::{Error, ErrorCode, EventType, Object, ObjectType, ServerEvent};

// The direct response sent back to the player who issued the command.
#[derive(Debug, Clone, PartialEq)]
pub enum DirectReply {
    Event(ServerEvent),
    Error(Error),
}

// Who should receive an asynchronous push event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    // Everyone currently in `room_id`, optionally skipping one player name.
    Room(String),
    // Every connected player on the server.
    Global,
    // A single specific player by name.
    Player(String),
}

// An asynchronous event paired with its delivery target.
#[derive(Debug, Clone, PartialEq)]
pub struct Broadcast {
    pub target: Target,
    pub event: ServerEvent,
}

// Everything the network layer needs to send after one command is processed.
#[derive(Debug, Clone, PartialEq)]
pub struct EngineOutput {
    pub reply: DirectReply,
    pub broadcasts: Vec<Broadcast>,
}

impl EngineOutput {
    fn ok() -> Self {
        Self {
            reply: DirectReply::Error(Error {
                err: ErrorCode::Ok,
                message: None,
            }),
            broadcasts: Vec::new(),
        }
    }

    fn err(code: ErrorCode, msg: &str) -> Self {
        Self {
            reply: DirectReply::Error(Error {
                err: code,
                message: Some(msg.to_string()),
            }),
            broadcasts: Vec::new(),
        }
    }

    fn event(evt: ServerEvent) -> Self {
        Self {
            reply: DirectReply::Event(evt),
            broadcasts: Vec::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Room {
    pub id: String,
    pub name: String,
    pub description: String,
    // Maps direction (e.g., "north") -> destination room id.
    pub exits: HashMap<String, String>,
    pub items: Vec<String>,
    pub npcs: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct Player {
    pub id: u32,
    pub name: String,
    pub room_id: String,
    pub hp: i32,
    pub max_hp: i32,
    pub inventory: Vec<String>,
    pub group_id: Option<u32>,
}

#[derive(Debug)]
pub struct GameEngine {
    start_room_id: String,
    rooms: HashMap<String, Room>,
    players: HashMap<String, Player>,
    next_player_id: u32,
}

impl GameEngine {
    // Creates an engine with a single starting room (we will load YAML in a later step).
    pub fn new() -> Self {
        let start_id = "loc.square".to_string();
        let mut rooms = HashMap::new();
        rooms.insert(
            start_id.clone(),
            Room {
                id: start_id.clone(),
                name: "Village Square".to_string(),
                description: "A cobblestone square in the center of town.".to_string(),
                exits: HashMap::new(),
                items: Vec::new(),
                npcs: Vec::new(),
            },
        );

        Self {
            start_room_id: start_id,
            rooms,
            players: HashMap::new(),
            next_player_id: 1,
        }
    }

    // Main entry point called by the network layer whenever a client sends a command.
    pub fn handle_event(&mut self, event: ServerEvent) -> EngineOutput {
        match event.event_type {
            EventType::Connect => self.handle_connect(event.player),
            EventType::Who => self.handle_who(&event.player),
            EventType::Quit => self.handle_quit(&event.player),
            _ => EngineOutput::err(ErrorCode::NotFound, "UNIMPLEMENTED_COMMAND"),
        }
    }

    fn handle_connect(&mut self, player_name: String) -> EngineOutput {
        if self.players.contains_key(&player_name) {
            return EngineOutput::err(ErrorCode::NameInUse, "NAME_IN_USE");
        }

        let id = self.next_player_id;
        self.next_player_id += 1;

        let player = Player {
            id,
            name: player_name.clone(),
            room_id: self.start_room_id.clone(),
            hp: 100,
            max_hp: 100,
            inventory: Vec::new(),
            group_id: None,
        };
        self.players.insert(player_name.clone(), player);

        let mut out = EngineOutput::ok();

        // Notify other players in the starting room that this player entered.
        out.broadcasts.push(Broadcast {
            target: Target::Room(self.start_room_id.clone()),
            event: ServerEvent {
                event_type: EventType::PresenceEnter,
                player: player_name.clone(),
                object: Some(Object {
                    object_type: ObjectType::Player,
                    name: player_name,
                    id,
                }),
                content: None,
            },
        });

        // Notify all connected players of the new total player count.
        out.broadcasts.push(Broadcast {
            target: Target::Global,
            event: ServerEvent {
                event_type: EventType::Players,
                player: String::new(),
                object: None,
                content: Some(json!({ "players": self.players.len() })),
            },
        });

        out
    }

    fn handle_who(&self, player_name: &str) -> EngineOutput {
        let Some(player) = self.players.get(player_name) else {
            return EngineOutput::err(ErrorCode::NotFound, "PLAYER_NOT_FOUND");
        };

        let mut room_players: Vec<&str> = self
            .players
            .values()
            .filter(|p| p.room_id == player.room_id)
            .map(|p| p.name.as_str())
            .collect();
        room_players.sort_unstable();

        EngineOutput::event(ServerEvent {
            event_type: EventType::Who,
            player: player_name.to_string(),
            object: None,
            content: Some(json!({
                "my_room": room_players,
                "server": self.players.len(),
            })),
        })
    }

    // Removes player state FIRST, then emits leave + stats events (per spec).
    pub fn handle_quit(&mut self, player_name: &str) -> EngineOutput {
        let Some(removed) = self.players.remove(player_name) else {
            return EngineOutput::ok();
        };

        let mut out = EngineOutput::ok();

        out.broadcasts.push(Broadcast {
            target: Target::Room(removed.room_id),
            event: ServerEvent {
                event_type: EventType::PresenceLeave,
                player: removed.name.clone(),
                object: Some(Object {
                    object_type: ObjectType::Player,
                    name: removed.name,
                    id: removed.id,
                }),
                content: None,
            },
        });

        out.broadcasts.push(Broadcast {
            target: Target::Global,
            event: ServerEvent {
                event_type: EventType::Players,
                player: String::new(),
                object: None,
                content: Some(json!({ "players": self.players.len() })),
            },
        });

        out
    }
}

impl Default for GameEngine {
    fn default() -> Self {
        Self::new()
    }
}
