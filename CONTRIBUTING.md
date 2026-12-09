# Contributing to TTL ADVANCE

Thank you for contributing! TTL ADVANCE is licensed under the **MIT License** and prioritizes **simplicity, low RAM usage, and main-account safety**.

---

## Code Standards (Rust)

This crate enforces strict compiler and Clippy rules in `Cargo.toml`:
- `#![forbid(unsafe_code)]`
- `clippy::unwrap_used = "deny"` and `clippy::expect_used = "deny"` (always return `Result` or handle `Option` gracefully; tests may use `assert*`)
- `clippy::large_enum_variant = "deny"` (box large payloads in enums)
- Never hold a `Mutex`/`RwLock` guard across `.await` points
- Keep dependencies minimal—avoid adding heavy crates when a small focused module works

### Required Checks Before Opening a PR
```powershell
cargo test
cargo clippy --all-targets -- -D warnings
```

---

## Security & Account Safety Rules

1. **Never commit secrets:** `ttl_advance.toml`, `mod_log.json`, cookies, OBS passwords, and tokens must never be committed or logged.
2. **Keep Read & Write strictly decoupled:** The read-only ingest (`scripts/tiktok_bridge.py`) must never accept or send TikTok session cookies.
3. **Never bypass outbound safety gates:** All outbound TikTok actions must go through `src/moderation.rs` with the `>= 2000 ms` write cooldown floor and circuit breaker intact.
4. **Loopback only:** Local servers (`17845`, `17846`) must always bind strictly to `127.0.0.1`.

---

## Testing Without Going Live

Use the built-in **Simulator** tab (`Simulate Chat`, `Simulate Mod !mute`, `Simulate Gift`, `Simulate Follow`, `Simulate Goal Reached`) to verify UI, Event Bus, and overlay/addon behavior offline.
