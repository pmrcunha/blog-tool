use bech32::decode;
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Serialize, Deserialize, Debug)]
struct NostrEventTemplate {
    id: String,
    pubkey: String,
    created_at: u64,
    kind: u32,
    tags: Vec<Vec<String>>,
    content: String,
}

pub fn npub_to_pubkey(npub: &str) -> Result<String, String> {
    if !npub.starts_with("npub1") {
        return Err("Invalid npub format".to_string());
    }

    let (prefix, data) = decode(npub).map_err(|e| format!("Failed to decode bech32: {}", e))?;

    if prefix.as_str() != "npub" {
        return Err("Invalid npub prefix".to_string());
    }

    if data.len() != 32 {
        return Err("Invalid npub data length".to_string());
    }

    let hex_string = data
        .iter()
        .map(|byte| format!("{:02x}", byte))
        .collect::<String>();

    Ok(hex_string)
}

pub fn generate_nostr(markdown_src: &String, npub: &String) -> Result<String, String> {
    // Convert npub to pubkey if provided, otherwise use placeholder
    let pubkey = if npub.is_empty() {
        return Err("No npub provided. Cannot generate nostr event.".to_string());
    } else {
        npub_to_pubkey(npub)?
    };

    // Get current timestamp
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| "Failed to get timestamp")?
        .as_secs();

    let validated_content = markdown_src.clone();

    // Create Nostr event (kind 1 is for text notes)
    let event = NostrEventTemplate {
        id: "0000000000000000000000000000000000000000000000000000000000000000".to_string(), // Placeholder
        pubkey,
        created_at: timestamp,
        kind: 30023,  // Long-form content
        tags: vec![], // Empty tags for now
        content: validated_content,
    };

    // Serialize to JSON
    serde_json::to_string_pretty(&event).map_err(|e| format!("Failed to serialize event: {}", e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_npub_to_pubkey() {
        // Test valid npub conversion
        let npub = "npub1sg6plzptd64u62a878hep2kev88swjh3tw00gjsfl8f237lmu63q0uf63m";
        let result = npub_to_pubkey(npub);
        assert!(result.is_ok());

        // Test invalid npub format
        let invalid_npub = "invalid";
        let result = npub_to_pubkey(invalid_npub);
        assert!(result.is_err());

        // Test npub with wrong prefix
        let wrong_prefix = "nsec1sg6plzptd64u62a878hep2kev88swjh3tw00gjsfl8f237lmu63q0uf63m";
        let result = npub_to_pubkey(wrong_prefix);
        assert!(result.is_err());
    }

    #[test]
    fn test_generate_nostr_with_npub() {
        let markdown = "# Test".to_string();
        let npub = "npub1sg6plzptd64u62a878hep2kev88swjh3tw00gjsfl8f237lmu63q0uf63m".to_string();

        let result = generate_nostr(&markdown, &npub);
        assert!(result.is_ok());

        let json_str = result.unwrap();
        assert!(
            json_str.contains("82341f882b6eabcd2ba7f1ef90aad961cf074af15b9ef44a09f9d2a8fbfbe6a2")
        );
    }
}
