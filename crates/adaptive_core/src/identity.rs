use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PlayerSlot {
    P1,
    P2,
    P3,
    P4,
}

impl PlayerSlot {
    pub const fn as_str(self) -> &'static str {
        match self {
            PlayerSlot::P1 => "p1",
            PlayerSlot::P2 => "p2",
            PlayerSlot::P3 => "p3",
            PlayerSlot::P4 => "p4",
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ProfileKeyMode {
    SlotOnly,
    SlotAndCharacter,
    TagOnly,
    TagAndCharacter,
}

impl Default for ProfileKeyMode {
    fn default() -> Self {
        Self::TagAndCharacter
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct OpponentIdentity {
    pub slot: PlayerSlot,
    pub tag: Option<String>,
    pub character: Option<String>,
}

impl OpponentIdentity {
    pub fn profile_key(&self, mode: ProfileKeyMode) -> String {
        let slot = self.slot.as_str();
        let tag = self.tag.as_deref().map(sanitize_identifier);
        let character = self.character.as_deref().map(sanitize_identifier);

        match mode {
            ProfileKeyMode::SlotOnly => slot.to_string(),
            ProfileKeyMode::SlotAndCharacter => {
                format!("{}_{}", slot, character.unwrap_or_else(|| "unknown".to_string()))
            }
            ProfileKeyMode::TagOnly => tag.unwrap_or_else(|| slot.to_string()),
            ProfileKeyMode::TagAndCharacter => format!(
                "{}_{}",
                tag.unwrap_or_else(|| slot.to_string()),
                character.unwrap_or_else(|| "unknown".to_string())
            ),
        }
    }
}

pub fn sanitize_identifier(value: &str) -> String {
    let sanitized = value
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() {
                ch.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect::<String>();
    let trimmed = sanitized.trim_matches('_');

    if trimmed.is_empty() {
        "unknown".to_string()
    } else {
        trimmed.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_generates_slot_scoped_profile_keys() {
        let identity = OpponentIdentity {
            slot: PlayerSlot::P2,
            tag: Some("Main Player".to_string()),
            character: Some("Mario".to_string()),
        };

        assert_eq!(identity.profile_key(ProfileKeyMode::SlotOnly), "p2");
        assert_eq!(
            identity.profile_key(ProfileKeyMode::SlotAndCharacter),
            "p2_mario"
        );
    }

    #[test]
    fn identity_generates_tag_scoped_profile_keys_with_fallbacks() {
        let tagged = OpponentIdentity {
            slot: PlayerSlot::P1,
            tag: Some("10ros".to_string()),
            character: Some("Captain Falcon".to_string()),
        };
        let untagged = OpponentIdentity {
            slot: PlayerSlot::P3,
            tag: None,
            character: None,
        };

        assert_eq!(tagged.profile_key(ProfileKeyMode::TagOnly), "10ros");
        assert_eq!(
            tagged.profile_key(ProfileKeyMode::TagAndCharacter),
            "10ros_captain_falcon"
        );
        assert_eq!(
            untagged.profile_key(ProfileKeyMode::TagAndCharacter),
            "p3_unknown"
        );
    }
}
