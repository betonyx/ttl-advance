//! Spotify Premium Song Requests with real-time Now Playing sync, Spotify queue push,
//! Active Viewer / Still Watching checks, and V1 song rules (unlimited for streamer).

use std::collections::{HashMap, HashSet, VecDeque};
use std::path::PathBuf;
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as B64;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::sync::{broadcast, mpsc, oneshot};
use tokio_util::sync::CancellationToken;
use tracing::{info, warn};
use uuid::Uuid;

use crate::config::SpotifyConfig;
use crate::protocol::{AppEvent, MusicSnapshot, QueuedSong};

const TOKENS_FILE: &str = "spotify_tokens.json";

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct SpotifyTokens {
    access_token: String,
    refresh_token: String,
}

#[derive(Debug, Clone)]
struct ViewerPresence {
    participation: u64,
    has_gifted: bool,
    last_active: Instant,
}

#[derive(Debug, Clone)]
struct TrackMeta {
    song: QueuedSong,
    duration_secs: u64,
    explicit: bool,
}

#[derive(Debug, Clone, Copy)]
pub enum PlaybackAction {
    Next,
    Toggle,
    AdjustVolume(i8),
}

/// Commands sent from UI, OAuth callback, or VR Control API to the Spotify manager.
#[derive(Debug)]
enum SpotifyCommand {
    UpdateConfig(SpotifyConfig),
    ExchangeCode { code: String, redirect_uri: String },
    Playback {
        action: PlaybackAction,
        reply: Option<oneshot::Sender<Result<(), String>>>,
    },
    SkipSong(String),
    BanSong { id: Option<String>, title: String, uri: String },
    ClearQueue,
    ManualRequest { requester: String, query: String },
}

/// Cloneable handle to inspect and control Spotify Song Requests.
#[derive(Clone)]
pub struct SpotifyHandle {
    cmd_tx: mpsc::Sender<SpotifyCommand>,
    snapshot: Arc<RwLock<MusicSnapshot>>,
    redirect_uri: Arc<RwLock<String>>,
}

impl SpotifyHandle {
    pub fn update_config(&self, cfg: SpotifyConfig) {
        if let Ok(mut g) = self.redirect_uri.write() {
            *g = cfg.redirect_uri.clone();
        }
        let _ = self.cmd_tx.try_send(SpotifyCommand::UpdateConfig(cfg));
    }

    #[must_use]
    pub fn redirect_uri(&self) -> String {
        self.redirect_uri
            .read()
            .map(|g| g.clone())
            .unwrap_or_default()
    }

    pub fn exchange_code(&self, code: String, redirect_uri: String) {
        let _ = self
            .cmd_tx
            .try_send(SpotifyCommand::ExchangeCode { code, redirect_uri });
    }

    pub fn next_track(&self) {
        let _ = self.cmd_tx.try_send(SpotifyCommand::Playback {
            action: PlaybackAction::Next,
            reply: None,
        });
    }

    pub fn skip_song(&self, id: String) {
        let _ = self.cmd_tx.try_send(SpotifyCommand::SkipSong(id));
    }

    pub fn ban_song(&self, id: Option<String>, title: String, uri: String) {
        let _ = self
            .cmd_tx
            .try_send(SpotifyCommand::BanSong { id, title, uri });
    }

    pub fn toggle_play_pause(&self) {
        let _ = self.cmd_tx.try_send(SpotifyCommand::Playback {
            action: PlaybackAction::Toggle,
            reply: None,
        });
    }

    pub async fn control_playback(&self, action: PlaybackAction) -> Result<(), String> {
        let (reply, result) = oneshot::channel();
        self.cmd_tx
            .try_send(SpotifyCommand::Playback { action, reply: Some(reply) })
            .map_err(|_| "Spotify worker is busy or unavailable".to_owned())?;
        tokio::time::timeout(Duration::from_secs(30), result)
            .await
            .map_err(|_| "Spotify did not confirm the command in time".to_owned())?
            .map_err(|_| "Spotify worker stopped".to_owned())?
    }

    pub fn clear_queue(&self) {
        let _ = self.cmd_tx.try_send(SpotifyCommand::ClearQueue);
    }

    pub fn manual_request(&self, requester: String, query: String) {
        let _ = self
            .cmd_tx
            .try_send(SpotifyCommand::ManualRequest { requester, query });
    }

    #[must_use]
    pub fn snapshot(&self) -> MusicSnapshot {
        self.snapshot
            .read()
            .map(|g| g.clone())
            .unwrap_or_default()
    }

    /// Builds the Spotify OAuth authorization URL for the user's browser.
    #[must_use]
    pub fn auth_url(client_id: &str, redirect_uri: &str) -> String {
        let scopes = "user-modify-playback-state%20user-read-playback-state%20user-read-currently-playing";
        let encoded_redirect = percent_encode_uri(redirect_uri.trim());
        format!(
            "https://accounts.spotify.com/authorize?response_type=code&client_id={}&scope={scopes}&redirect_uri={encoded_redirect}",
            client_id.trim()
        )
    }
}

/// Spawns the background Spotify Premium Song Request worker with 3s live playback sync.
#[must_use]
pub fn spawn_spotify_worker(
    initial: SpotifyConfig,
    event_tx: broadcast::Sender<AppEvent>,
    cancel: CancellationToken,
) -> SpotifyHandle {
    let (cmd_tx, mut cmd_rx) = mpsc::channel::<SpotifyCommand>(32);
    let tokens = load_tokens();
    let connected = !tokens.refresh_token.is_empty() || !tokens.access_token.is_empty();
    let initial_snap = MusicSnapshot {
        connected,
        ..MusicSnapshot::default()
    };
    let snapshot = Arc::new(RwLock::new(initial_snap));
    let redirect_uri = Arc::new(RwLock::new(initial.redirect_uri.clone()));
    let handle = SpotifyHandle {
        cmd_tx,
        snapshot: Arc::clone(&snapshot),
        redirect_uri,
    };

    let mut event_rx = event_tx.subscribe();
    tokio::spawn(async move {
        let http = Client::builder()
            .timeout(Duration::from_secs(10))
            .build()
            .unwrap_or_else(|_| Client::new());
        let mut cfg = initial;
        let mut tokens = tokens;
        let mut queue: VecDeque<QueuedSong> = VecDeque::new();
        let mut now_playing: Option<QueuedSong> = None;
        let mut playing = false;
        let mut presence: HashMap<String, ViewerPresence> = HashMap::new();
        let mut played_uris: HashSet<String> = HashSet::new();
        let mut requested_by_uri: HashMap<String, (String, String)> = HashMap::new();
        let mut poll_tick = tokio::time::interval(Duration::from_secs(3));
        poll_tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

        loop {
            tokio::select! {
                () = cancel.cancelled() => break,
                _ = poll_tick.tick() => {
                    if (!tokens.access_token.is_empty() || !tokens.refresh_token.is_empty())
                        && let Some((is_playing, track, volume_percent)) = fetch_playback_state(&http, &cfg, &mut tokens, &requested_by_uri).await
                    {
                        playing = is_playing;
                        if let Some(t) = track {
                            if !t.uri.is_empty() {
                                played_uris.insert(t.uri.clone());
                                if let Some(pos) = queue.iter().position(|q| q.uri == t.uri) {
                                    let _ = queue.remove(pos);
                                }
                            }
                            now_playing = Some(t);
                        } else {
                            now_playing = None;
                        }
                        if let Ok(mut snap) = snapshot.write() {
                            snap.volume_percent = volume_percent;
                        }
                        let conn = !tokens.refresh_token.is_empty() || !tokens.access_token.is_empty();
                        publish_music(&snapshot, &event_tx, conn, playing, &now_playing, &queue);
                    }
                }
                Some(cmd) = cmd_rx.recv() => {
                    match cmd {
                        SpotifyCommand::UpdateConfig(next) => cfg = next,
                        SpotifyCommand::ExchangeCode { code, redirect_uri } => {
                            match exchange_auth_code(&http, &cfg, &code, &redirect_uri).await {
                                Ok(tok) => {
                                    tokens = tok;
                                    save_tokens(&tokens);
                                    info!("Spotify Premium OAuth connected");
                                    let _ = event_tx.send(AppEvent::SystemNotice {
                                        level: "info".to_owned(),
                                        message: "Spotify Premium connected!".to_owned(),
                                    });
                                    publish_music(&snapshot, &event_tx, true, playing, &now_playing, &queue);
                                }
                                Err(err) => {
                                    warn!(error = %err, "Spotify OAuth code exchange failed");
                                    let _ = event_tx.send(AppEvent::SystemNotice {
                                        level: "error".to_owned(),
                                        message: format!("Spotify OAuth failed: {err}"),
                                    });
                                }
                            }
                        }
                        SpotifyCommand::Playback { action, reply } => {
                            if reply.as_ref().is_some_and(|reply| reply.is_closed()) {
                                continue;
                            }
                            let volume = snapshot.read().ok().and_then(|snap| snap.volume_percent);
                            let conn = !tokens.refresh_token.is_empty() || !tokens.access_token.is_empty();
                            let result = match action {
                                _ if !conn && reply.is_some() => Err("Connect Spotify first".to_owned()),
                                PlaybackAction::Next => {
                                    // Desktop can also step through requests without Spotify.
                                    let result = if conn {
                                        spotify_player_post(
                                            &http, &cfg, &mut tokens, "https://api.spotify.com/v1/me/player/next",
                                        ).await
                                    } else {
                                        Ok(())
                                    };
                                    if result.is_ok() {
                                        let window = Duration::from_secs(cfg.still_watching_minutes.max(1) * 60);
                                        while queue.front().is_some_and(|song| {
                                            song.requester_id != "streamer"
                                                && !is_still_watching(&presence, &song.requester_id, window)
                                        }) {
                                            if let Some(song) = queue.pop_front() {
                                                let _ = event_tx.send(AppEvent::SystemNotice {
                                                    level: "info".to_owned(),
                                                    message: format!(
                                                        "Removed '{}' from requests because @{} is inactive.",
                                                        song.title, song.requester
                                                    ),
                                                });
                                            }
                                        }
                                        if conn {
                                            // The next poll identifies the track Spotify actually started.
                                            poll_tick.reset_immediately();
                                        } else if let Some(next_song) = queue.pop_front() {
                                            now_playing = Some(next_song);
                                            playing = true;
                                        }
                                    }
                                    result
                                }
                                PlaybackAction::Toggle if !conn => {
                                    playing = !playing;
                                    Ok(())
                                }
                                PlaybackAction::Toggle => {
                                    let endpoint = if playing {
                                        "https://api.spotify.com/v1/me/player/pause"
                                    } else {
                                        "https://api.spotify.com/v1/me/player/play"
                                    };
                                    let result = spotify_player_put(&http, &cfg, &mut tokens, endpoint, None).await;
                                    if result.is_ok() {
                                        playing = !playing;
                                        poll_tick.reset_immediately();
                                    }
                                    result
                                }
                                PlaybackAction::AdjustVolume(step) => {
                                    if let Some(volume) = volume {
                                        let target = (i16::from(volume) + i16::from(step)).clamp(0, 100) as u8;
                                        let result = spotify_player_put(
                                            &http, &cfg, &mut tokens,
                                            "https://api.spotify.com/v1/me/player/volume", Some(target),
                                        ).await;
                                        if result.is_ok() {
                                            if let Ok(mut snap) = snapshot.write() {
                                                snap.volume_percent = Some(target);
                                            }
                                            poll_tick.reset_immediately();
                                        }
                                        result
                                    } else {
                                        Err("Spotify volume is unavailable for the active device".to_owned())
                                    }
                                }
                            };
                            if let Err(error) = &result {
                                let _ = event_tx.send(AppEvent::SystemNotice {
                                    level: "warn".to_owned(),
                                    message: format!("Spotify playback command failed: {error}"),
                                });
                            } else {
                                publish_music(&snapshot, &event_tx, conn, playing, &now_playing, &queue);
                            }
                            if let Some(reply) = reply {
                                let _ = reply.send(result);
                            }
                        }
                        SpotifyCommand::SkipSong(id) => {
                            if now_playing.as_ref().is_some_and(|s| s.id == id) {
                                if !tokens.access_token.is_empty() || !tokens.refresh_token.is_empty() {
                                    let _ = spotify_player_post(&http, &cfg, &mut tokens, "https://api.spotify.com/v1/me/player/next").await;
                                }
                                now_playing = queue.pop_front();
                            } else if let Some(pos) = queue.iter().position(|s| s.id == id) {
                                let _ = queue.remove(pos);
                            }
                            let conn = !tokens.refresh_token.is_empty() || !tokens.access_token.is_empty();
                            publish_music(&snapshot, &event_tx, conn, playing, &now_playing, &queue);
                        }
                        SpotifyCommand::BanSong { id, title, uri } => {
                            let key = if !title.trim().is_empty() { title.trim().to_owned() } else { uri.trim().to_owned() };
                            if !key.is_empty() && !cfg.banned_songs.iter().any(|b| b.eq_ignore_ascii_case(&key)) {
                                cfg.banned_songs.push(key.clone());
                            }
                            if let Some(target_id) = &id {
                                if now_playing.as_ref().is_some_and(|s| &s.id == target_id) {
                                    if !tokens.access_token.is_empty() || !tokens.refresh_token.is_empty() {
                                        let _ = spotify_player_post(&http, &cfg, &mut tokens, "https://api.spotify.com/v1/me/player/next").await;
                                    }
                                    now_playing = queue.pop_front();
                                } else {
                                    queue.retain(|s| &s.id != target_id);
                                }
                            }
                            queue.retain(|s| !is_song_banned(&cfg.banned_songs, &s.title, &s.uri));
                            let _ = event_tx.send(AppEvent::SystemNotice {
                                level: "info".to_owned(),
                                message: format!("Banned song: '{key}'."),
                            });
                            let conn = !tokens.refresh_token.is_empty() || !tokens.access_token.is_empty();
                            publish_music(&snapshot, &event_tx, conn, playing, &now_playing, &queue);
                        }
                        SpotifyCommand::ClearQueue => {
                            queue.clear();
                            let conn = !tokens.refresh_token.is_empty() || !tokens.access_token.is_empty();
                            publish_music(&snapshot, &event_tx, conn, playing, &now_playing, &queue);
                        }
                        SpotifyCommand::ManualRequest { requester, query } => {
                            touch_presence(&mut presence, &requester, 5, true);
                            handle_song_request(
                                &http, &cfg, &mut tokens, &requester, &requester, &query, true,
                                &presence, &mut queue, &mut now_playing, &mut playing,
                                &mut played_uris, &mut requested_by_uri,
                                &snapshot, &event_tx,
                            ).await;
                        }
                    }
                }
                res = event_rx.recv() => {
                    let ev = match res {
                        Ok(ev) => ev,
                        Err(broadcast::error::RecvError::Lagged(_)) => continue,
                        Err(broadcast::error::RecvError::Closed) => break,
                    };
                    if presence.len() > 2000 {
                        let cutoff = Duration::from_secs(3600);
                        presence.retain(|_, p| p.last_active.elapsed() <= cutoff);
                    }
                    match ev {
                        AppEvent::Chat(c) => {
                            let key = presence_key(&c.user_id, &c.username);
                            touch_presence(&mut presence, &key, 1, false);
                            if cfg.enabled
                                && let Some(query) = extract_sr_query(&cfg.command, &c.text)
                            {
                                handle_song_request(
                                    &http, &cfg, &mut tokens, &key, &c.username, query, false,
                                    &presence, &mut queue, &mut now_playing, &mut playing,
                                    &mut played_uris, &mut requested_by_uri,
                                    &snapshot, &event_tx,
                                ).await;
                            }
                        }
                        AppEvent::Like { user_id, username, .. } => {
                            touch_presence(&mut presence, &presence_key(&user_id, &username), 1, false);
                        }
                        AppEvent::Gift(g) => {
                            touch_presence(&mut presence, &presence_key(&g.user_id, &g.username), 5, true);
                        }
                        AppEvent::Follow { user_id, username, .. } => {
                            touch_presence(&mut presence, &presence_key(&user_id, &username), 2, false);
                        }
                        _ => {}
                    }
                }
            }
        }
    });

    handle
}

fn extract_sr_query<'a>(commands_csv: &str, text: &'a str) -> Option<&'a str> {
    let trimmed = text.trim();
    for raw_cmd in commands_csv.split(',') {
        let cmd = raw_cmd.trim();
        if cmd.is_empty() {
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix(cmd)
            && (rest.is_empty() || rest.starts_with(char::is_whitespace))
        {
            let q = rest.trim();
            if !q.is_empty() {
                return Some(q);
            }
        }
    }
    None
}

fn is_song_banned(banned: &[String], title: &str, uri: &str) -> bool {
    let tl = title.to_ascii_lowercase();
    let ul = uri.to_ascii_lowercase();
    banned.iter().any(|b| {
        let bl = b.trim().to_ascii_lowercase();
        !bl.is_empty() && (tl.contains(&bl) || (!ul.is_empty() && ul == bl))
    })
}

fn presence_key(user_id: &str, username: &str) -> String {
    if !user_id.is_empty() && user_id != "0" {
        user_id.to_owned()
    } else {
        username.to_ascii_lowercase()
    }
}

fn touch_presence(map: &mut HashMap<String, ViewerPresence>, key: &str, points: u64, gifted: bool) {
    let now = Instant::now();
    let entry = map.entry(key.to_owned()).or_insert(ViewerPresence {
        participation: 0,
        has_gifted: false,
        last_active: now,
    });
    entry.participation = entry.participation.saturating_add(points);
    entry.has_gifted |= gifted;
    entry.last_active = now;
}

fn is_still_watching(map: &HashMap<String, ViewerPresence>, key: &str, window: Duration) -> bool {
    map.get(key)
        .is_some_and(|p| p.last_active.elapsed() <= window)
}

#[allow(clippy::too_many_arguments)]
async fn handle_song_request(
    http: &Client,
    cfg: &SpotifyConfig,
    tokens: &mut SpotifyTokens,
    requester_id: &str,
    requester: &str,
    query: &str,
    is_streamer: bool,
    presence: &HashMap<String, ViewerPresence>,
    queue: &mut VecDeque<QueuedSong>,
    now_playing: &mut Option<QueuedSong>,
    playing: &mut bool,
    played_uris: &mut HashSet<String>,
    requested_by_uri: &mut HashMap<String, (String, String)>,
    snapshot: &Arc<RwLock<MusicSnapshot>>,
    event_tx: &broadcast::Sender<AppEvent>,
) {
    if !is_streamer {
        if cfg.gifts_only && !presence.get(requester_id).is_some_and(|p| p.has_gifted) {
            let _ = event_tx.send(AppEvent::SystemNotice {
                level: "info".to_owned(),
                message: format!("Ignored song request from @{requester} (Gifts Only enabled)."),
            });
            return;
        }
        let score = presence.get(requester_id).map_or(0, |p| p.participation);
        if score < cfg.min_participation_score {
            let _ = event_tx.send(AppEvent::SystemNotice {
                level: "info".to_owned(),
                message: format!("Ignored song request from @{requester} (needs more live participation)."),
            });
            return;
        }
        let user_count = queue.iter().filter(|s| s.requester_id == requester_id).count();
        if user_count >= cfg.max_songs_per_user.max(1) {
            let _ = event_tx.send(AppEvent::SystemNotice {
                level: "info".to_owned(),
                message: format!("Ignored song request from @{requester} (reached max {}/user).", cfg.max_songs_per_user.max(1)),
            });
            return;
        }
    }

    let has_auth = !tokens.access_token.is_empty() || !tokens.refresh_token.is_empty();
    let meta = if has_auth {
        search_spotify_track(http, cfg, tokens, query, requester, requester_id).await
    } else {
        None
    };

    let song = if let Some(m) = meta {
        if !is_streamer {
            if is_song_banned(&cfg.banned_songs, &m.song.title, &m.song.uri) {
                let _ = event_tx.send(AppEvent::SystemNotice {
                    level: "info".to_owned(),
                    message: format!("Blocked banned song '{}' from @{requester}.", m.song.title),
                });
                return;
            }
            if cfg.block_explicit && m.explicit {
                let _ = event_tx.send(AppEvent::SystemNotice {
                    level: "info".to_owned(),
                    message: format!("Blocked explicit track '{}' from @{requester}.", m.song.title),
                });
                return;
            }
            if cfg.max_duration_secs > 0 && m.duration_secs > cfg.max_duration_secs {
                let _ = event_tx.send(AppEvent::SystemNotice {
                    level: "info".to_owned(),
                    message: format!("Blocked '{}' ({}s > max {}s).", m.song.title, m.duration_secs, cfg.max_duration_secs),
                });
                return;
            }
            if cfg.no_duplicates && queue.iter().any(|q| q.uri == m.song.uri) {
                return;
            }
            if cfg.no_stream_repeats && played_uris.contains(&m.song.uri) {
                let _ = event_tx.send(AppEvent::SystemNotice {
                    level: "info".to_owned(),
                    message: format!("Blocked repeat track '{}' (already played this stream).", m.song.title),
                });
                return;
            }
        }
        m.song
    } else {
        if has_auth {
            let _ = event_tx.send(AppEvent::SystemNotice {
                level: "warn".to_owned(),
                message: format!("Spotify search found no track for '{query}' (check OAuth connection)."),
            });
            return;
        }
        fallback_song(query, requester, requester_id)
    };

    if has_auth && !song.uri.is_empty() {
        requested_by_uri.insert(song.uri.clone(), (requester.to_owned(), requester_id.to_owned()));
        if let Err(err) = spotify_add_to_queue(http, cfg, tokens, &song.uri).await {
            let _ = event_tx.send(AppEvent::SystemNotice {
                level: "warn".to_owned(),
                message: format!("Could not add '{}' to Spotify queue: {err}", song.title),
            });
        } else {
            let _ = event_tx.send(AppEvent::SystemNotice {
                level: "info".to_owned(),
                message: format!("Queued '{}' on Spotify (@{requester}).", song.title),
            });
        }
    }

    if now_playing.is_none() && !has_auth {
        *now_playing = Some(song);
        *playing = true;
    } else {
        queue.push_back(song);
    }

    publish_music(snapshot, event_tx, has_auth, *playing, now_playing, queue);
}

fn fallback_song(query: &str, requester: &str, requester_id: &str) -> QueuedSong {
    QueuedSong {
        id: Uuid::now_v7().to_string(),
        title: query.to_owned(),
        artist: "Offline Queue".to_owned(),
        uri: String::new(),
        requester: requester.to_owned(),
        requester_id: requester_id.to_owned(),
    }
}

fn publish_music(
    snapshot: &Arc<RwLock<MusicSnapshot>>,
    event_tx: &broadcast::Sender<AppEvent>,
    connected: bool,
    playing: bool,
    now_playing: &Option<QueuedSong>,
    queue: &VecDeque<QueuedSong>,
) {
    let mut snap = MusicSnapshot {
        connected,
        playing,
        now_playing: now_playing.clone(),
        queue: queue.iter().cloned().collect(),
        volume_percent: None,
    };
    if let Ok(mut stored) = snapshot.write() {
        snap.volume_percent = stored.volume_percent;
        *stored = snap.clone();
    }
    let _ = event_tx.send(AppEvent::MusicUpdate(Box::new(snap)));
}

async fn exchange_auth_code(
    http: &Client,
    cfg: &SpotifyConfig,
    code: &str,
    redirect_uri: &str,
) -> Result<SpotifyTokens, String> {
    let basic = B64.encode(format!("{}:{}", cfg.client_id.trim(), cfg.client_secret.trim()));
    let resp = http
        .post("https://accounts.spotify.com/api/token")
        .header("Authorization", format!("Basic {basic}"))
        .form(&[
            ("grant_type", "authorization_code"),
            ("code", code),
            ("redirect_uri", redirect_uri),
        ])
        .send()
        .await
        .map_err(|e| e.to_string())?;
    let status = resp.status();
    let val: Value = resp.json().await.map_err(|e| e.to_string())?;
    if !status.is_success() {
        return Err(val
            .get("error_description")
            .and_then(Value::as_str)
            .unwrap_or("token exchange rejected")
            .to_owned());
    }
    let access_token = val
        .get("access_token")
        .and_then(Value::as_str)
        .ok_or_else(|| "missing access_token".to_owned())?
        .to_owned();
    let refresh_token = val
        .get("refresh_token")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    Ok(SpotifyTokens {
        access_token,
        refresh_token,
    })
}

async fn refresh_if_needed(http: &Client, cfg: &SpotifyConfig, tokens: &mut SpotifyTokens) {
    if tokens.refresh_token.is_empty() || cfg.client_id.is_empty() {
        return;
    }
    let basic = B64.encode(format!("{}:{}", cfg.client_id.trim(), cfg.client_secret.trim()));
    if let Ok(resp) = http
        .post("https://accounts.spotify.com/api/token")
        .header("Authorization", format!("Basic {basic}"))
        .form(&[
            ("grant_type", "refresh_token"),
            ("refresh_token", tokens.refresh_token.as_str()),
        ])
        .send()
        .await
        && let Ok(val) = resp.json::<Value>().await
        && let Some(new_at) = val.get("access_token").and_then(Value::as_str)
    {
        tokens.access_token = new_at.to_owned();
        save_tokens(tokens);
    }
}

async fn fetch_playback_state(
    http: &Client,
    cfg: &SpotifyConfig,
    tokens: &mut SpotifyTokens,
    requested_by_uri: &HashMap<String, (String, String)>,
) -> Option<(bool, Option<QueuedSong>, Option<u8>)> {
    if tokens.access_token.is_empty() {
        refresh_if_needed(http, cfg, tokens).await;
    }
    for attempt in 0..2 {
        let resp = http
            .get("https://api.spotify.com/v1/me/player")
            .bearer_auth(&tokens.access_token)
            .send()
            .await
            .ok()?;
        let code = resp.status().as_u16();
        if code == 401 && attempt == 0 {
            refresh_if_needed(http, cfg, tokens).await;
            continue;
        }
        if code == 204 {
            return Some((false, None, None));
        }
        if !resp.status().is_success() {
            return None;
        }
        let val: Value = resp.json().await.ok()?;
        let is_playing = val.get("is_playing").and_then(Value::as_bool).unwrap_or(false);
        let device = &val["device"];
        let volume_percent = device["volume_percent"]
            .as_u64()
            .filter(|&volume| {
                volume <= 100
                    && device["supports_volume"].as_bool() != Some(false)
                    && device["is_restricted"].as_bool() != Some(true)
            })
            .map(|volume| volume as u8);
        let item = &val["item"];
        let Some(title) = item["name"].as_str() else {
            return Some((is_playing, None, volume_percent));
        };
        let title = title.to_owned();
        let artist = item
            .get("artists")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(|a| a.get("name").and_then(Value::as_str))
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "Unknown".to_owned());
        let uri = item.get("uri").and_then(Value::as_str).unwrap_or("").to_owned();
        let (requester, requester_id) = requested_by_uri
            .get(&uri)
            .cloned()
            .unwrap_or_else(|| ("Spotify".to_owned(), "spotify".to_owned()));
        return Some((
            is_playing,
            Some(QueuedSong {
                id: if uri.is_empty() { Uuid::now_v7().to_string() } else { uri.clone() },
                title,
                artist,
                uri,
                requester,
                requester_id,
            }),
            volume_percent,
        ));
    }
    None
}

async fn search_spotify_track(
    http: &Client,
    cfg: &SpotifyConfig,
    tokens: &mut SpotifyTokens,
    query: &str,
    requester: &str,
    requester_id: &str,
) -> Option<TrackMeta> {
    if tokens.access_token.is_empty() {
        refresh_if_needed(http, cfg, tokens).await;
    }
    for attempt in 0..2 {
        let resp = http
            .get("https://api.spotify.com/v1/search")
            .bearer_auth(&tokens.access_token)
            .query(&[("q", query), ("type", "track"), ("limit", "1")])
            .send()
            .await
            .ok()?;
        if resp.status().as_u16() == 401 && attempt == 0 {
            refresh_if_needed(http, cfg, tokens).await;
            continue;
        }
        if !resp.status().is_success() {
            return None;
        }
        let val: Value = resp.json().await.ok()?;
        let item = val.pointer("/tracks/items/0")?;
        let title = item.get("name").and_then(Value::as_str)?.to_owned();
        let artist = item
            .get("artists")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(|a| a.get("name").and_then(Value::as_str))
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "Unknown".to_owned());
        let uri = item.get("uri").and_then(Value::as_str)?.to_owned();
        let duration_secs = item
            .get("duration_ms")
            .and_then(Value::as_u64)
            .unwrap_or(0)
            / 1000;
        let explicit = item
            .get("explicit")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        return Some(TrackMeta {
            song: QueuedSong {
                id: Uuid::now_v7().to_string(),
                title,
                artist,
                uri,
                requester: requester.to_owned(),
                requester_id: requester_id.to_owned(),
            },
            duration_secs,
            explicit,
        });
    }
    None
}

async fn resolve_active_device_id(
    http: &Client,
    cfg: &SpotifyConfig,
    tokens: &mut SpotifyTokens,
) -> Option<String> {
    if tokens.access_token.is_empty() {
        refresh_if_needed(http, cfg, tokens).await;
    }
    for attempt in 0..2 {
        let resp = http
            .get("https://api.spotify.com/v1/me/player/devices")
            .bearer_auth(&tokens.access_token)
            .send()
            .await
            .ok()?;
        if resp.status().as_u16() == 401 && attempt == 0 {
            refresh_if_needed(http, cfg, tokens).await;
            continue;
        }
        let val: Value = resp.json().await.ok()?;
        let devices = val.get("devices").and_then(Value::as_array)?;
        let active = devices
            .iter()
            .find(|d| d.get("is_active").and_then(Value::as_bool) == Some(true))
            .or_else(|| devices.first());
        return active
            .and_then(|d| d.get("id"))
            .and_then(Value::as_str)
            .map(ToOwned::to_owned);
    }
    None
}

async fn extract_spotify_err(resp: reqwest::Response) -> String {
    let status = resp.status().as_u16();
    let text = resp.text().await.unwrap_or_default();
    if let Ok(val) = serde_json::from_str::<Value>(&text)
        && let Some(msg) = val.pointer("/error/message").and_then(Value::as_str)
    {
        return format!("HTTP {status}: {msg}");
    }
    if status == 404 {
        return "HTTP 404: no active Spotify device (open Spotify and play any track first)".to_owned();
    }
    format!("HTTP {status}")
}

async fn spotify_add_to_queue(
    http: &Client,
    cfg: &SpotifyConfig,
    tokens: &mut SpotifyTokens,
    uri: &str,
) -> Result<(), String> {
    if uri.is_empty() {
        return Ok(());
    }
    if tokens.access_token.is_empty() {
        refresh_if_needed(http, cfg, tokens).await;
    }
    let device_id = resolve_active_device_id(http, cfg, tokens).await;
    for attempt in 0..2 {
        let mut req = http
            .post("https://api.spotify.com/v1/me/player/queue")
            .bearer_auth(&tokens.access_token)
            .header("Content-Length", "0")
            .body("")
            .query(&[("uri", uri)]);
        if let Some(dev) = &device_id {
            req = req.query(&[("device_id", dev.as_str())]);
        }
        let resp = req.send().await.map_err(|e| e.to_string())?;
        let status = resp.status().as_u16();
        if status == 401 && attempt == 0 {
            refresh_if_needed(http, cfg, tokens).await;
            continue;
        }
        if (200..300).contains(&status) {
            return Ok(());
        }
        return Err(extract_spotify_err(resp).await);
    }
    Err("Spotify auth failed".to_owned())
}

async fn spotify_player_post(
    http: &Client,
    cfg: &SpotifyConfig,
    tokens: &mut SpotifyTokens,
    endpoint: &str,
) -> Result<(), String> {
    if tokens.access_token.is_empty() {
        refresh_if_needed(http, cfg, tokens).await;
    }
    let device_id = resolve_active_device_id(http, cfg, tokens).await;
    for attempt in 0..2 {
        let mut req = http
            .post(endpoint)
            .bearer_auth(&tokens.access_token)
            .header("Content-Length", "0")
            .body("");
        if let Some(dev) = &device_id {
            req = req.query(&[("device_id", dev.as_str())]);
        }
        let resp = req.send().await.map_err(|e| e.to_string())?;
        let status = resp.status().as_u16();
        if status == 401 && attempt == 0 {
            refresh_if_needed(http, cfg, tokens).await;
            continue;
        }
        if (200..300).contains(&status) {
            return Ok(());
        }
        return Err(extract_spotify_err(resp).await);
    }
    Err("Spotify auth failed".to_owned())
}

async fn spotify_player_put(
    http: &Client,
    cfg: &SpotifyConfig,
    tokens: &mut SpotifyTokens,
    endpoint: &str,
    volume_percent: Option<u8>,
) -> Result<(), String> {
    if tokens.access_token.is_empty() {
        refresh_if_needed(http, cfg, tokens).await;
    }
    let device_id = if volume_percent.is_none() {
        resolve_active_device_id(http, cfg, tokens).await
    } else {
        None
    };
    for attempt in 0..2 {
        let mut req = http
            .put(endpoint)
            .bearer_auth(&tokens.access_token)
            .header("Content-Length", "0")
            .body("");
        if let Some(dev) = &device_id {
            req = req.query(&[("device_id", dev.as_str())]);
        }
        if let Some(percent) = volume_percent {
            req = req.query(&[("volume_percent", percent)]);
        }
        let resp = req.send().await.map_err(|e| e.to_string())?;
        let status = resp.status().as_u16();
        if status == 401 && attempt == 0 {
            refresh_if_needed(http, cfg, tokens).await;
            continue;
        }
        if (200..300).contains(&status) {
            return Ok(());
        }
        return Err(extract_spotify_err(resp).await);
    }
    Err("Spotify auth failed".to_owned())
}

fn percent_encode_uri(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 16);
    for b in input.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(char::from(b));
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn load_tokens() -> SpotifyTokens {
    std::fs::read_to_string(PathBuf::from(TOKENS_FILE))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save_tokens(tokens: &SpotifyTokens) {
    if let Ok(json) = serde_json::to_string_pretty(tokens) {
        if tokio::runtime::Handle::try_current().is_ok() {
            tokio::task::spawn_blocking(move || {
                let _ = crate::config::atomic_write(&PathBuf::from(TOKENS_FILE), json.as_bytes());
            });
        } else {
            let _ = crate::config::atomic_write(&PathBuf::from(TOKENS_FILE), json.as_bytes());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extract_sr_query_supports_multiple_commands() {
        assert_eq!(extract_sr_query("!sr, !rola", "!rola daft punk"), Some("daft punk"));
        assert_eq!(extract_sr_query("!sr, !rola", "!sr   mac demarco"), Some("mac demarco"));
        assert_eq!(extract_sr_query("!sr, !rola", "!srx fake"), None);
        assert_eq!(extract_sr_query("!sr", "!sr   "), None);
    }

    #[test]
    fn is_song_banned_matches_title_substring_or_uri() {
        let banned = vec!["baby shark".to_owned(), "spotify:track:999".to_owned()];
        assert!(is_song_banned(&banned, "Baby Shark Remix", "spotify:track:1"));
        assert!(is_song_banned(&banned, "Other Song", "spotify:track:999"));
        assert!(!is_song_banned(&banned, "For the First Time", "spotify:track:2"));
    }

    #[test]
    fn percent_encode_uri_encodes_callback_url() {
        let enc = percent_encode_uri("http://127.0.0.1:17845/api/spotify/callback");
        assert_eq!(enc, "http%3A%2F%2F127.0.0.1%3A17845%2Fapi%2Fspotify%2Fcallback");
    }
}
