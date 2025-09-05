use std::io::Write;

use crate::FileBasedRegistryProvider;

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
pub struct UserProfile {
    pub volume: usize,
    pub current_level: usize,
    pub last_open_level: usize,
}

const USER_PROFILE_RAGISTRY: &str = "user_profile.json";

impl<'load, 'save> UserProfile {
    pub fn load(registry: &'load FileBasedRegistryProvider) -> Self {
        return match registry.get_reader(USER_PROFILE_RAGISTRY) {
            Some(reader) => serde_json::from_reader(reader).expect("Failed to parse profile JSON"),
            None => Self::default(),
        };
    }

    pub fn save(&self, registry: &'save FileBasedRegistryProvider) {
        let data = serde_json::to_vec_pretty(self).expect("Failed to serialize profile");
        registry
            .get_writer(USER_PROFILE_RAGISTRY)
            .write_all(&data)
            .expect("Failed to write profile data");
    }
}

impl Default for UserProfile {
    fn default() -> Self {
        UserProfile {
            volume: 0,
            current_level: 0,
            last_open_level: 4,
        }
    }
}
