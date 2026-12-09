//! Universal pure-Rust UDP OSC 1.0 router (VRChat, Resonite, Unity/Godot, DAWs).
//! Supports timed auto-revert pulses, template placeholders, and outbound rate limiting.

use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};

use tokio::net::UdpSocket;
use tokio::sync::{broadcast, mpsc};
use tokio_util::sync::CancellationToken;
use tracing::{debug, warn};

use crate::config::{OscConfig, OscRule, OscTrigger, OscValue};
use crate::protocol::AppEvent;

/// Cloneable handle to update OSC config or fire a manual test pulse.
#[derive(Clone)]
pub struct OscHandle {
    config: Arc<RwLock<OscConfig>>,
    test_tx: mpsc::Sender<OscRule>,
}

impl OscHandle {
    /// Updates the active OSC configuration live without restarting.
    pub fn update_config(&self, cfg: OscConfig) {
        if let Ok(mut guard) = self.config.write() {
            *guard = cfg;
        }
    }

    /// Manually fires a rule once for testing (works even if OSC auto-trigger is disabled).
    pub fn test_rule(&self, rule: OscRule) {
        let _ = self.test_tx.try_send(rule);
    }
}

/// Spawns the Universal OSC background router subscribed to the core Event Bus.
#[must_use]
pub fn spawn_osc_router(
    initial: OscConfig,
    event_tx: broadcast::Sender<AppEvent>,
    cancel: CancellationToken,
) -> OscHandle {
    let config = Arc::new(RwLock::new(initial));
    let (test_tx, mut test_rx) = mpsc::channel::<OscRule>(16);
    let handle = OscHandle {
        config: Arc::clone(&config),
        test_tx,
    };

    let mut event_rx = event_tx.subscribe();
    tokio::spawn(async move {
        let Ok(socket) = UdpSocket::bind("0.0.0.0:0").await else {
            warn!("Failed to bind local UDP socket for Universal OSC router");
            return;
        };
        let socket = Arc::new(socket);
        let mut last_sent = Instant::now()
            .checked_sub(Duration::from_secs(10))
            .unwrap_or_else(Instant::now);

        loop {
            tokio::select! {
                () = cancel.cancelled() => break,
                Some(rule) = test_rx.recv() => {
                    let (host, port) = {
                        config
                            .read()
                            .map(|c| (c.host.clone(), c.port))
                            .unwrap_or_else(|_| ("127.0.0.1".to_owned(), 9000))
                    };
                    dispatch_rule(&socket, &host, port, &rule, "test_viewer", "Galaxy", 100).await;
                }
                res = event_rx.recv() => {
                    let ev = match res {
                        Ok(ev) => ev,
                        Err(broadcast::error::RecvError::Lagged(_)) => continue,
                        Err(broadcast::error::RecvError::Closed) => break,
                    };
                    let cfg = match config.read() {
                        Ok(g) => g.clone(),
                        Err(_) => continue,
                    };
                    if !cfg.enabled {
                        continue;
                    }
                    let min_gap = Duration::from_millis(cfg.min_interval_ms.max(50));
                    if last_sent.elapsed() < min_gap {
                        continue;
                    }

                    let matched = match_rules(&cfg.rules, &ev);
                    if !matched.is_empty() {
                        last_sent = Instant::now();
                        for (rule, user, gift, coins) in matched {
                            dispatch_rule(&socket, &cfg.host, cfg.port, &rule, &user, &gift, coins).await;
                        }
                    }
                }
            }
        }
    });

    handle
}

fn match_rules(rules: &[OscRule], event: &AppEvent) -> Vec<(OscRule, String, String, u64)> {
    let mut out = Vec::new();
    for rule in rules {
        if !rule.enabled {
            continue;
        }
        match (&rule.trigger, event) {
            (OscTrigger::Gift { min_coins }, AppEvent::Gift(g))
                if g.coins.saturating_mul(g.repeat_count) >= *min_coins =>
            {
                out.push((
                    rule.clone(),
                    g.username.clone(),
                    g.gift_name.clone(),
                    g.coins.saturating_mul(g.repeat_count),
                ));
            }
            (OscTrigger::Follow, AppEvent::Follow { username, .. }) => {
                out.push((rule.clone(), username.clone(), "Follow".to_owned(), 0));
            }
            (OscTrigger::ChatCommand { command }, AppEvent::Chat(c)) => {
                let first = c.text.split_whitespace().next().unwrap_or("");
                if first.eq_ignore_ascii_case(command.trim()) {
                    out.push((rule.clone(), c.username.clone(), c.text.clone(), 0));
                }
            }
            (OscTrigger::GoalReached, AppEvent::GoalReached { label, target, .. }) => {
                out.push((rule.clone(), "Stream".to_owned(), label.clone(), *target));
            }
            _ => {}
        }
    }
    out
}

async fn dispatch_rule(
    socket: &Arc<UdpSocket>,
    host: &str,
    port: u16,
    rule: &OscRule,
    user: &str,
    gift: &str,
    coins: u64,
) {
    let addr = format!("{}:{port}", host.trim());
    let packet = encode_osc_value(&rule.address, &rule.value, user, gift, coins);
    if let Err(err) = socket.send_to(&packet, &addr).await {
        warn!(error = %err, %addr, osc_addr = %rule.address, "OSC UDP send failed");
        return;
    }
    debug!(%addr, osc_addr = %rule.address, "Sent OSC packet");

    if let Some(delay_ms) = rule.revert_after_ms
        && delay_ms > 0
        && let Some(revert_val) = zero_value_for(&rule.value)
    {
        let sock = Arc::clone(socket);
        let address = rule.address.clone();
        let target_addr = addr;
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(delay_ms)).await;
            let revert_pkt = encode_osc_value(&address, &revert_val, "", "", 0);
            let _ = sock.send_to(&revert_pkt, &target_addr).await;
        });
    }
}

const fn zero_value_for(val: &OscValue) -> Option<OscValue> {
    match val {
        OscValue::Bool(_) => Some(OscValue::Bool(false)),
        OscValue::Int(_) => Some(OscValue::Int(0)),
        OscValue::Float(_) => Some(OscValue::Float(0.0)),
        OscValue::String(_) => None,
    }
}

/// Encodes a single OSC 1.0 message into a 4-byte-aligned UDP payload.
#[must_use]
pub fn encode_osc_value(
    address: &str,
    value: &OscValue,
    user: &str,
    gift: &str,
    coins: u64,
) -> Vec<u8> {
    let mut buf = Vec::with_capacity(64);
    push_osc_string(&mut buf, address);

    match value {
        OscValue::Bool(b) => {
            push_osc_string(&mut buf, if *b { ",T" } else { ",F" });
        }
        OscValue::Int(v) => {
            push_osc_string(&mut buf, ",i");
            buf.extend_from_slice(&v.to_be_bytes());
        }
        OscValue::Float(v) => {
            push_osc_string(&mut buf, ",f");
            buf.extend_from_slice(&v.to_be_bytes());
        }
        OscValue::String(template) => {
            let rendered = template
                .replace("{user}", user)
                .replace("{gift}", gift)
                .replace("{coins}", &coins.to_string());
            if address == "/chatbox/input" {
                // VRChat chatbox signature: (string message, bool send_immediately, bool play_sfx)
                push_osc_string(&mut buf, ",sTF");
                push_osc_string(&mut buf, &rendered);
            } else {
                push_osc_string(&mut buf, ",s");
                push_osc_string(&mut buf, &rendered);
            }
        }
    }

    buf
}

fn push_osc_string(buf: &mut Vec<u8>, s: &str) {
    buf.extend_from_slice(s.as_bytes());
    buf.push(0);
    while !buf.len().is_multiple_of(4) {
        buf.push(0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encode_osc_bool_is_4_byte_aligned() {
        let pkt = encode_osc_value("/avatar/parameters/Test", &OscValue::Bool(true), "", "", 0);
        assert_eq!(pkt.len() % 4, 0);
        assert!(pkt.starts_with(b"/avatar/parameters/Test\0"));
    }

    #[test]
    fn encode_osc_int_encodes_big_endian() {
        let pkt = encode_osc_value("/val", &OscValue::Int(42), "", "", 0);
        assert_eq!(pkt.len() % 4, 0);
        assert_eq!(&pkt[pkt.len() - 4..], &42_i32.to_be_bytes());
    }

    #[test]
    fn encode_vrchat_chatbox_includes_stf_tag() {
        let pkt = encode_osc_value(
            "/chatbox/input",
            &OscValue::String("Hi {user}".to_owned()),
            "alice",
            "",
            0,
        );
        assert_eq!(pkt.len() % 4, 0);
        assert!(pkt.windows(4).any(|w| w == b",sTF"));
        assert!(pkt.windows(8).any(|w| w == b"Hi alice"));
    }
}
