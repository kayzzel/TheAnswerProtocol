use serde::Deserialize;
use std::collections::HashMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Deserialize)]
pub struct WorldData {
    pub start_room: String,
    pub rooms: HashMap<String, Room>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Room {
    /// Filled in automatically from the YAML map key if omitted in the room block.
    #[serde(default)]
    pub id: String,
    pub name: String,
    pub description: String,
    /// Maps direction (e.g., "north") -> destination room id.
    #[serde(default)]
    pub exits: HashMap<String, String>,
    #[serde(default)]
    pub items: Vec<String>,
    #[serde(default)]
    pub npcs: Vec<String>,
}

impl WorldData {
    /// Reads a YAML file from disk, parses it, and validates all room references.
    pub fn load_from_file(path: impl AsRef<Path>) -> Result<Self, String> {
        let content = fs::read_to_string(path.as_ref())
            .map_err(|e| format!("failed to read world file: {e}"))?;
        Self::from_yaml_str(&content)
    }

    /// Parses YAML text into `WorldData` and ensures the graph is valid.
    pub fn from_yaml_str(yaml: &str) -> Result<Self, String> {
        let mut world: WorldData =
            serde_yaml::from_str(yaml).map_err(|e| format!("invalid world YAML: {e}"))?;

        // Copy each room's HashMap key into its `id` field so every Room knows its own ID.
        for (room_id, room) in &mut world.rooms {
            room.id = room_id.clone();
        }

        world.validate()?;
        Ok(world)
    }

    /// Ensures `start_room` exists and no exit leads to a non-existent room.
    fn validate(&self) -> Result<(), String> {
        if !self.rooms.contains_key(&self.start_room) {
            return Err(format!(
                "start_room '{}' does not exist in rooms",
                self.start_room
            ));
        }

        for (room_id, room) in &self.rooms {
            for (direction, target_id) in &room.exits {
                if !self.rooms.contains_key(target_id) {
                    return Err(format!(
                        "room '{room_id}' has exit '{direction}' pointing to unknown room '{target_id}'"
                    ));
                }
            }
        }

        Ok(())
    }
}