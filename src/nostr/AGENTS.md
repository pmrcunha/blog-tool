# Nostr Module Agent Guidelines

## Nostr Long Form Content Events (NIP-23)

### Overview
The blog-tool generates nostr long form content events following NIP-23 specification for `kind:30023` (published articles) and `kind:30024` (drafts). These are addressable events that can be updated and linked.

### Event Template Structure
The tool generates unsigned event templates that follow NIP-01 structure:
```json
{
  "id": "<32-bytes lowercase hex sha256 of serialized event data>",
  "pubkey": "<32-bytes lowercase hex public key from provided npub>",
  "created_at": "<unix timestamp in seconds>",
  "kind": "<30023 for published, 30024 for drafts>",
  "tags": [["tag_name", "value", "optional_relay"], ...],
  "content": "<markdown content>"
}
```

Note: `sig` field is omitted as this tool only generates templates for later signing.

### Required Tags for Long Form Content
- `["d", "<unique_identifier>"]` - Makes the event addressable and editable
- `["title", "<article_title>"]` - Article title (optional but recommended)
- `["published_at", "<unix_timestamp>"]` - First publication time (optional)
- `["summary", "<article_summary>"]` - Brief description (optional)
- `["image", "<image_url>"]` - Featured image URL (optional)
- `["t", "<tag>"]` - Topic tags/hashtags for categorization (multiple allowed)

### Content Format Requirements
- Content MUST be valid Markdown
- MUST NOT include arbitrary line breaks at column boundaries
- MUST NOT support HTML in Markdown
- References to other nostr content use NIP-21 `nostr:...` links
- References should include corresponding `e`, `p`, or `a` tags

### Implementation Guidelines
1. **Pubkey Conversion**: Convert provided npub to 32-byte hex pubkey
2. **Event ID Generation**: SHA256 of serialized array `[0, pubkey, created_at, kind, tags, content]`
3. **Template Generation**: Create unsigned event templates with valid pubkey
4. **Timestamp**: Use current Unix timestamp for `created_at`
5. **Addressability**: Use `d` tag for unique identification within author's events
6. **Editability**: New versions replace old ones with same `d` tag value
7. **Linking**: Events can be referenced using NIP-19 `naddr` format (after signing)

### Example Event Template Generation
```rust
// Key components for mod.rs implementation:
// 1. Convert npub parameter to hex pubkey
// 2. Parse markdown and extract metadata (title, summary, tags)
// 3. Generate unique identifier for `d` tag
// 4. Create tags array with required and optional metadata
// 5. Set content to markdown string
// 6. Set current timestamp for created_at
// 7. Calculate event ID from serialized data with valid pubkey
// 8. Return JSON event template structure
```

### Error Handling
- Invalid markdown should return descriptive error
- Missing required metadata should use sensible defaults
- Invalid tag formats should be caught and reported

### Dependencies Needed
- `sha256` for event ID generation
- `serde_json` for JSON serialization
- `chrono` for timestamp handling
- NIP-19 decoding for npub to hex conversion (or custom bech32 implementation)