//! Live Goals (Coins / Likes / Followers + Auto-Level-Up + Goal Reached alerts)
//! and Top 3 Leaderboard tracker (Estimated Active Watch Time, Gifts, Combined).

use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};

use tokio::sync::broadcast;
use tokio_util::sync::CancellationToken;

use crate::config::{GoalConfig, LeaderboardConfig};
use crate::protocol::{AppEvent, GoalSnapshot, TopEntry};

const ACTIVE_WINDOW: Duration = Duration::from_secs(300);
const STALE_VIEWER_WINDOW: Duration = Duration::from_secs(3600);
const LB_PUBLISH_INTERVAL: Duration = Duration::from_secs(2);

#[derive(Debug, Clone)]
struct ViewerStats {
    username: String,
    nickname: String,
    coins: u64,
    likes: u64,
    messages: u64,
    active_minutes: u64,
    last_active: Instant,
}

/// Live session totals for the Chat header & multi-mode Top 10 Leaderboards.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct SessionStats {
    pub coins: u64,
    pub viewers: u64,
    pub likes: u64,
    pub follows: u64,
}

/// Live labels state for StreamElements-style label widgets.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct LabelsSnapshot {
    pub latest_follower: String,
    pub total_followers: u64,
    pub latest_gifter: String,
    pub latest_gift_coins: u64,
    pub latest_sub: String,
    pub top_gifter: String,
    pub top_gifter_coins: u64,
}

/// Cloneable handle to inspect Goal, Top 10 Leaderboards, Stats, and Labels.
#[derive(Clone)]
pub struct TrackerHandle {
    goal_snap: Arc<RwLock<GoalSnapshot>>,
    top3_snap: Arc<RwLock<(String, Vec<TopEntry>)>>,
    labels_snap: Arc<RwLock<LabelsSnapshot>>,
    stats_snap: Arc<RwLock<SessionStats>>,
}

impl TrackerHandle {
    #[must_use]
    pub fn goal_snapshot(&self) -> GoalSnapshot {
        self.goal_snap
            .read()
            .map(|g| g.clone())
            .unwrap_or(GoalSnapshot {
                id: "main_goal".to_owned(),
                label: "Stream Goal".to_owned(),
                kind: "coins".to_owned(),
                style: "jar".to_owned(),
                current: 0,
                target: 500,
                recent_contributor: None,
            })
    }

    #[must_use]
    pub fn top3_snapshot(&self) -> (String, Vec<TopEntry>) {
        self.top3_snap
            .read()
            .map(|g| g.clone())
            .unwrap_or_else(|_| ("combined".to_owned(), Vec::new()))
    }

    #[must_use]
    pub fn labels_snapshot(&self) -> LabelsSnapshot {
        self.labels_snap
            .read()
            .map(|g| g.clone())
            .unwrap_or_default()
    }

    #[must_use]
    pub fn stats_snapshot(&self) -> SessionStats {
        self.stats_snap
            .read()
            .map(|g| g.clone())
            .unwrap_or_default()
    }
}

/// Spawns the background Goal & Top 3 Leaderboard tracker.
#[must_use]
pub fn spawn_tracker(
    initial_goal: GoalConfig,
    initial_lb: LeaderboardConfig,
    event_tx: broadcast::Sender<AppEvent>,
    cancel: CancellationToken,
) -> TrackerHandle {
    let initial_snap = GoalSnapshot {
        id: "main_goal".to_owned(),
        label: initial_goal.label.clone(),
        kind: initial_goal.kind.clone(),
        style: initial_goal.style.clone(),
        current: 0,
        target: initial_goal.target.max(1),
        recent_contributor: None,
    };
    let goal_snap = Arc::new(RwLock::new(initial_snap));
    let top3_snap = Arc::new(RwLock::new((initial_lb.mode.clone(), Vec::new())));
    let labels_snap = Arc::new(RwLock::new(LabelsSnapshot::default()));
    let stats_snap = Arc::new(RwLock::new(SessionStats::default()));

    let handle = TrackerHandle {
        goal_snap: Arc::clone(&goal_snap),
        top3_snap: Arc::clone(&top3_snap),
        labels_snap: Arc::clone(&labels_snap),
        stats_snap: Arc::clone(&stats_snap),
    };

    let mut event_rx = event_tx.subscribe();
    let goal_shared = Arc::clone(&goal_snap);
    let top3_shared = Arc::clone(&top3_snap);
    let labels_shared = Arc::clone(&labels_snap);
    let stats_shared = Arc::clone(&stats_snap);

    tokio::spawn(async move {
        let mut goal_cfg = initial_goal;
        let lb_cfg = initial_lb;
        let mut goal_current: u64 = 0;
        let mut goal_reached_for_target = false;
        let mut viewers: HashMap<String, ViewerStats> = HashMap::new();
        let mut minute_tick = tokio::time::interval(Duration::from_secs(60));
        let mut last_lb_pub = Instant::now()
            .checked_sub(LB_PUBLISH_INTERVAL)
            .unwrap_or_else(Instant::now);

        loop {
            tokio::select! {
                () = cancel.cancelled() => break,
                _ = minute_tick.tick() => {
                    let now = Instant::now();
                    let mut changed = false;
                    viewers.retain(|_, v| {
                        v.coins > 0 || now.saturating_duration_since(v.last_active) <= STALE_VIEWER_WINDOW
                    });
                    for v in viewers.values_mut() {
                        if now.saturating_duration_since(v.last_active) <= ACTIVE_WINDOW {
                            v.active_minutes = v.active_minutes.saturating_add(1);
                            changed = true;
                        }
                    }
                    if changed {
                        last_lb_pub = now;
                        publish_top3(&viewers, &lb_cfg, &top3_shared, &event_tx);
                    }
                }
                res = event_rx.recv() => {
                    let ev = match res {
                        Ok(ev) => ev,
                        Err(broadcast::error::RecvError::Lagged(_)) => continue,
                        Err(broadcast::error::RecvError::Closed) => break,
                    };
                    let now = Instant::now();
                    let mut lb_dirty = false;
                    match ev {
                        AppEvent::Chat(c) => {
                            let v = upsert_viewer(&mut viewers, &c.user_id, &c.username, &c.nickname, now);
                            v.messages = v.messages.saturating_add(1);
                            lb_dirty = true;
                        }
                        AppEvent::Gift(g) => {
                            let total_coins = g.coins.saturating_mul(g.repeat_count.max(1));
                            if let Ok(mut st) = stats_shared.write() {
                                st.coins = st.coins.saturating_add(total_coins);
                            }
                            let v = upsert_viewer(&mut viewers, &g.user_id, &g.username, &g.nickname, now);
                            v.coins = v.coins.saturating_add(total_coins);
                            let user_total_coins = v.coins;
                            if let Ok(mut lb) = labels_shared.write() {
                                lb.latest_gifter = g.username.clone();
                                lb.latest_gift_coins = total_coins;
                                if user_total_coins >= lb.top_gifter_coins {
                                    lb.top_gifter = g.username.clone();
                                    lb.top_gifter_coins = user_total_coins;
                                }
                            }
                            lb_dirty = true;

                            if goal_cfg.kind == "coins" {
                                advance_goal(
                                    &mut goal_cfg,
                                    &mut goal_current,
                                    &mut goal_reached_for_target,
                                    total_coins,
                                    Some(g.username.clone()),
                                    g.simulated,
                                    &goal_shared,
                                    &event_tx,
                                );
                            }
                        }
                        AppEvent::Like { user_id, username, count, simulated, .. } => {
                            if let Ok(mut st) = stats_shared.write() {
                                st.likes = st.likes.saturating_add(count);
                            }
                            let v = upsert_viewer(&mut viewers, &user_id, &username, &username, now);
                            v.likes = v.likes.saturating_add(count);
                            lb_dirty = true;

                            if goal_cfg.kind == "likes" {
                                advance_goal(
                                    &mut goal_cfg,
                                    &mut goal_current,
                                    &mut goal_reached_for_target,
                                    count,
                                    Some(username),
                                    simulated,
                                    &goal_shared,
                                    &event_tx,
                                );
                            }
                        }
                        AppEvent::Follow { user_id, username, nickname, simulated } => {
                            if let Ok(mut st) = stats_shared.write() {
                                st.follows = st.follows.saturating_add(1);
                            }
                            let _ = upsert_viewer(&mut viewers, &user_id, &username, &nickname, now);
                            if let Ok(mut lb) = labels_shared.write() {
                                lb.latest_follower = username.clone();
                                lb.total_followers = lb.total_followers.saturating_add(1);
                            }
                            if goal_cfg.kind == "followers" {
                                advance_goal(
                                    &mut goal_cfg,
                                    &mut goal_current,
                                    &mut goal_reached_for_target,
                                    1,
                                    Some(username),
                                    simulated,
                                    &goal_shared,
                                    &event_tx,
                                );
                            }
                        }
                        AppEvent::Subscribe { username, .. } => {
                            if let Ok(mut lb) = labels_shared.write() {
                                lb.latest_sub = username;
                            }
                        }
                        AppEvent::ViewerCount { count } => {
                            if let Ok(mut st) = stats_shared.write() {
                                st.viewers = count;
                            }
                        }
                        AppEvent::Join { user_id, username, nickname } => {
                            let _ = upsert_viewer(&mut viewers, &user_id, &username, &nickname, now);
                        }
                        _ => {}
                    }
                    if lb_dirty && now.saturating_duration_since(last_lb_pub) >= LB_PUBLISH_INTERVAL {
                        last_lb_pub = now;
                        publish_top3(&viewers, &lb_cfg, &top3_shared, &event_tx);
                    }
                }
            }
        }
    });

    handle
}

fn upsert_viewer<'a>(
    map: &'a mut HashMap<String, ViewerStats>,
    user_id: &str,
    username: &str,
    nickname: &str,
    now: Instant,
) -> &'a mut ViewerStats {
    let key = if !user_id.is_empty() && user_id != "0" {
        user_id.to_owned()
    } else {
        username.to_ascii_lowercase()
    };
    let entry = map.entry(key).or_insert_with(|| ViewerStats {
        username: username.to_owned(),
        nickname: nickname.to_owned(),
        coins: 0,
        likes: 0,
        messages: 0,
        active_minutes: 1,
        last_active: now,
    });
    entry.last_active = now;
    if !username.is_empty() {
        entry.username = username.to_owned();
    }
    if !nickname.is_empty() {
        entry.nickname = nickname.to_owned();
    }
    entry
}

#[allow(clippy::too_many_arguments)]
fn advance_goal(
    cfg: &mut GoalConfig,
    current: &mut u64,
    reached_flag: &mut bool,
    delta: u64,
    contributor: Option<String>,
    simulated: bool,
    shared: &Arc<RwLock<GoalSnapshot>>,
    event_tx: &broadcast::Sender<AppEvent>,
) {
    *current = current.saturating_add(delta);
    let target = cfg.target.max(1);

    if *current >= target && !*reached_flag {
        *reached_flag = true;
        let _ = event_tx.send(AppEvent::GoalReached {
            goal_id: "main_goal".to_owned(),
            label: cfg.label.clone(),
            target,
            simulated,
        });
        if cfg.auto_level_up && cfg.level_up_step > 0 {
            cfg.target = cfg.target.saturating_add(cfg.level_up_step);
            *reached_flag = false;
        }
    }

    publish_goal(cfg, *current, contributor, shared, event_tx);
}

fn publish_goal(
    cfg: &GoalConfig,
    current: u64,
    contributor: Option<String>,
    shared: &Arc<RwLock<GoalSnapshot>>,
    event_tx: &broadcast::Sender<AppEvent>,
) {
    let snap = GoalSnapshot {
        id: "main_goal".to_owned(),
        label: cfg.label.clone(),
        kind: cfg.kind.clone(),
        style: cfg.style.clone(),
        current,
        target: cfg.target.max(1),
        recent_contributor: contributor,
    };
    if let Ok(mut guard) = shared.write() {
        *guard = snap.clone();
    }
    let _ = event_tx.send(AppEvent::GoalUpdate(Box::new(snap)));
}

fn publish_top3(
    viewers: &HashMap<String, ViewerStats>,
    cfg: &LeaderboardConfig,
    shared: &Arc<RwLock<(String, Vec<TopEntry>)>>,
    event_tx: &broadcast::Sender<AppEvent>,
) {
    let mut ranked: Vec<TopEntry> = viewers
        .values()
        .map(|v| {
            let score = match cfg.mode.as_str() {
                "gifts" => v.coins,
                "likes" => v.likes,
                "watch_time" => v.active_minutes,
                _ => v
                    .coins
                    .saturating_mul(cfg.w_coins)
                    .saturating_add(v.active_minutes.saturating_mul(cfg.w_minutes))
                    .saturating_add(v.likes.saturating_mul(cfg.w_likes))
                    .saturating_add(v.messages.saturating_mul(cfg.w_messages)),
            };
            TopEntry {
                username: v.username.clone(),
                nickname: v.nickname.clone(),
                score,
                coins: v.coins,
                active_minutes: v.active_minutes,
                messages: v.messages,
            }
        })
        .filter(|e| e.score > 0)
        .collect();

    ranked.sort_by(|a, b| b.score.cmp(&a.score).then_with(|| a.username.cmp(&b.username)));
    ranked.truncate(10);

    if let Ok(mut guard) = shared.write() {
        *guard = (cfg.mode.clone(), ranked.clone());
    }
    let _ = event_tx.send(AppEvent::LeaderboardUpdate {
        mode: cfg.mode.clone(),
        entries: ranked,
    });
}
