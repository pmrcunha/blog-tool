use bech32::decode;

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
    
    let hex_string = data.iter()
        .map(|byte| format!("{:02x}", byte))
        .collect::<String>();
    
    Ok(hex_string)
}

pub fn generate_nostr(_markdown_src: &String, _npub: &String) -> Result<String, String> {
    Ok("todo".into())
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
}
