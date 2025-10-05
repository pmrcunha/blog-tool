use bech32::decode;
use regex::Regex;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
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

pub fn generate_event_id(
    pubkey: &str,
    created_at: u64,
    kind: u32,
    tags: &[Vec<String>],
    content: &str,
) -> Result<String, String> {
    // Create the serialization array as per NIP-01: [0, pubkey, created_at, kind, tags, content]
    let serialization_array = serde_json::json!([0, pubkey, created_at, kind, tags, content]);

    // Serialize to compact JSON (no spaces)
    let serialized = serde_json::to_string(&serialization_array)
        .map_err(|e| format!("Failed to serialize event for ID generation: {}", e))?;

    // Calculate SHA256 hash
    let mut hasher = Sha256::new();
    hasher.update(serialized.as_bytes());
    let hash_result = hasher.finalize();

    // Convert to lowercase hex string
    let event_id = format!("{:x}", hash_result);

    Ok(event_id)
}

fn remove_frontmatter(content: &str) -> String {
    if let Some(stripped) = content.strip_prefix("---\n") {
        if let Some(end_pos) = stripped.find("\n---\n") {
            let content_start = end_pos + 4; // Skip past second "---"
            let remaining_content = &stripped[content_start..];
            // Remove leading newlines after frontmatter
            return remaining_content.trim_start().to_string();
        }
    }
    content.to_string()
}

fn validate_markdown_for_nostr(content: &str) -> Result<(), String> {
    // Check for HTML tags (basic validation)
    if content.contains('<') && content.contains('>') {
        // More sophisticated check for actual HTML tags
        let html_tag_regex = Regex::new(r"<[^>]*>").unwrap();
        if html_tag_regex.is_match(content) {
            return Err(
                "HTML tags are not allowed in nostr long-form content. Use plain Markdown only."
                    .to_string(),
            );
        }
    }

    // Check for hard line breaks at column boundaries (basic heuristic)
    let lines: Vec<&str> = content.lines().collect();
    for (i, line) in lines.iter().enumerate() {
        if line.len() > 80 && line.len() < 85 && i + 1 < lines.len() {
            let next_line = lines[i + 1];
            // If current line ends mid-word and next line continues the sentence
            if !line.ends_with('.')
                && !line.ends_with('!')
                && !line.ends_with('?')
                && !line.ends_with(':')
                && !line.ends_with(';')
                && !next_line.is_empty()
                && !next_line.starts_with('#')
                && !next_line.starts_with('-')
                && !next_line.starts_with('*')
                && !next_line.starts_with('>')
            {
                return Err("Hard line breaks detected in paragraph text. Nostr long-form content must not have arbitrary line breaks at column boundaries.".to_string());
            }
        }
    }

    // Check for empty content
    if content.trim().is_empty() {
        return Err("Content cannot be empty.".to_string());
    }

    Ok(())
}

pub fn generate_nostr(markdown_src: &str, npub: &str) -> Result<String, String> {
    // Convert npub to pubkey if provided, otherwise use placeholder
    let pubkey = if npub.is_empty() {
        return Err("No npub provided. Cannot generate nostr event.".to_string());
    } else {
        npub_to_pubkey(npub)?
    };

    // Remove frontmatter from markdown
    let content_without_frontmatter = remove_frontmatter(markdown_src);

    // Validate markdown for nostr compatibility
    validate_markdown_for_nostr(&content_without_frontmatter)?;

    // Get current timestamp
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| "Failed to get timestamp")?
        .as_secs();

    let validated_content = content_without_frontmatter;
    let tags: Vec<Vec<String>> = vec![]; // Empty tags for now

    // Generate the event ID
    let event_id = generate_event_id(&pubkey, timestamp, 30023, &tags, &validated_content)?;

    // Create Nostr event (kind 30023 is for long-form content)
    let event = NostrEventTemplate {
        id: event_id,
        pubkey,
        created_at: timestamp,
        kind: 30023, // Long-form content
        tags,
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
    fn test_generate_event_id() {
        let pubkey = "82341f882b6eabcd2ba7f1ef90aad961cf074af15b9ef44a09f9d2a8fbfbe6a2";
        let created_at = 1696550400u64; // Fixed timestamp for deterministic testing
        let kind = 30023u32;
        let tags: Vec<Vec<String>> = vec![];
        let content = "# Test";

        let result = generate_event_id(pubkey, created_at, kind, &tags, content);
        assert!(result.is_ok());

        let event_id = result.unwrap();
        // The event ID should be 64 characters (32 bytes in hex)
        assert_eq!(event_id.len(), 64);
        // Should be valid lowercase hex
        assert!(
            event_id
                .chars()
                .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
        );
    }

    #[test]
    fn test_generate_nostr_with_npub() {
        let markdown = "# Test";
        let npub = "npub1sg6plzptd64u62a878hep2kev88swjh3tw00gjsfl8f237lmu63q0uf63m";

        let result = generate_nostr(markdown, npub);
        assert!(result.is_ok());

        let json_str = result.unwrap();
        assert!(
            json_str.contains("82341f882b6eabcd2ba7f1ef90aad961cf074af15b9ef44a09f9d2a8fbfbe6a2")
        );
        // The generated event should have a proper event ID (not all zeros)
        assert!(!json_str.contains(
            "\"id\": \"0000000000000000000000000000000000000000000000000000000000000000\""
        ));
    }

    #[test]
    fn test_remove_frontmatter() {
        let content_with_frontmatter =
            "---\ntags:\n  - philosophy\nstatus: Draft\n---\n\n# Test Article\n\nThis is content.";
        let expected = "# Test Article\n\nThis is content.";
        let result = remove_frontmatter(content_with_frontmatter);
        assert_eq!(result, expected);

        // Test content without frontmatter
        let content_without_frontmatter = "# Test Article\n\nThis is content.";
        let result = remove_frontmatter(content_without_frontmatter);
        assert_eq!(result, content_without_frontmatter);
    }

    #[test]
    fn test_validate_markdown_for_nostr() {
        // Valid markdown should pass
        let valid_markdown = "# Test Article\n\nThis is a test paragraph with proper formatting.\n\nAnother paragraph.";
        assert!(validate_markdown_for_nostr(valid_markdown).is_ok());

        // HTML should be rejected
        let markdown_with_html = "# Test Article\n\n<div>This has HTML</div>";
        assert!(validate_markdown_for_nostr(markdown_with_html).is_err());

        // Empty content should be rejected
        let empty_content = "";
        assert!(validate_markdown_for_nostr(empty_content).is_err());

        // Whitespace-only content should be rejected
        let whitespace_content = "   \n\n  \t  ";
        assert!(validate_markdown_for_nostr(whitespace_content).is_err());
    }

    #[test]
    fn test_generate_nostr_with_frontmatter() {
        let markdown_with_frontmatter =
            "---\ntags:\n  - philosophy\nstatus: Draft\n---\n\n# Test Article\n\nThis is content.";
        let npub = "npub1sg6plzptd64u62a878hep2kev88swjh3tw00gjsfl8f237lmu63q0uf63m";

        let result = generate_nostr(markdown_with_frontmatter, npub);
        assert!(result.is_ok());

        let json_str = result.unwrap();
        // Should not contain frontmatter
        assert!(!json_str.contains("tags:"));
        assert!(!json_str.contains("status: Draft"));
        // Should contain the actual content
        assert!(json_str.contains("# Test Article"));
        assert!(json_str.contains("This is content."));
    }

    #[test]
    fn test_generate_nostr_with_html_content() {
        let markdown_with_html = "# Test Article\n\n<div>This has HTML</div>";
        let npub = "npub1sg6plzptd64u62a878hep2kev88swjh3tw00gjsfl8f237lmu63q0uf63m";

        let result = generate_nostr(markdown_with_html, npub);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("HTML tags are not allowed"));
    }
}
