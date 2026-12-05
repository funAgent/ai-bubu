//! Edge-triggered reactions layered over the existing movement system (#73 / #128).
//! Activity means distinct active providers, not subagents within a single provider.

use std::collections::BTreeSet;
use std::time::{Duration, Instant};

pub const WORK_DONE_MIN_ACTIVE: Duration = Duration::from_secs(30);
pub const WORK_START_COOLDOWN: Duration = Duration::from_secs(15);
pub const MULTI_TOOL_COOLDOWN: Duration = Duration::from_secs(30);
pub const WORK_DONE_COOLDOWN: Duration = Duration::from_secs(120);

/// Health loop (#74): a pause shorter than this does not break the sedentary
/// streak — only a real break of at least this long counts as rest.
pub const SIT_GAP_GRACE: Duration = Duration::from_secs(5 * 60);
pub const SIT_TOO_LONG_THRESHOLD: Duration = Duration::from_secs(50 * 60);
pub const SIT_COOLDOWN: Duration = Duration::from_secs(30 * 60);

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReactEvent {
    pub event: &'static str,
    pub provider: String,
    pub duration_secs: u64,
}

#[derive(Default)]
pub struct ReactDetector {
    active_providers: BTreeSet<String>,
    active_since: Option<Instant>,
    /// Start of the current sedentary (sitting) streak; reset only after a
    /// real break. Pauses shorter than `SIT_GAP_GRACE` keep the streak.
    sit_since: Option<Instant>,
    inactive_since: Option<Instant>,
    last_start: Option<Instant>,
    last_multi: Option<Instant>,
    last_done: Option<Instant>,
    last_sit: Option<Instant>,
}

impl ReactDetector {
    pub fn new() -> Self {
        Self::default()
    }

    /// At most one reaction per scan. On 0 -> 2+ prefer multi_tool over work_start.
    /// `sit_too_long` is level-triggered and only fires when no edge event did.
    /// Cooldown-suppressed edges are discarded, never queued for stale playback.
    pub fn observe(&mut self, active: BTreeSet<String>, now: Instant) -> Option<ReactEvent> {
        let was_active = !self.active_providers.is_empty();
        let now_active = !active.is_empty();
        let mut candidate = None;

        if !was_active && now_active {
            self.active_since = Some(now);
        }

        if active.len() >= 2 && self.active_providers.len() < 2 {
            candidate = Some(("multi_tool", &mut self.last_multi, MULTI_TOOL_COOLDOWN));
        } else if !was_active && now_active {
            candidate = Some(("work_start", &mut self.last_start, WORK_START_COOLDOWN));
        } else if was_active && !now_active {
            if let Some(since) = self.active_since {
                if now.duration_since(since) >= WORK_DONE_MIN_ACTIVE {
                    candidate = Some(("work_done", &mut self.last_done, WORK_DONE_COOLDOWN));
                }
            }
        }

        let event = candidate.and_then(|(name, last, cooldown)| {
            if last.is_some_and(|t| now.duration_since(t) < cooldown) {
                return None;
            }
            *last = Some(now);
            // Stable attribution: first currently active provider, or previous set on stop.
            let providers = if now_active {
                &active
            } else {
                &self.active_providers
            };
            Some(ReactEvent {
                event: name,
                provider: providers.iter().next().cloned().unwrap_or_default(),
                duration_secs: self
                    .active_since
                    .map_or(0, |t| now.duration_since(t).as_secs()),
            })
        });

        // --- sedentary streak bookkeeping (#74) ---
        if now_active {
            let gap = self.inactive_since.map(|t| now.duration_since(t));
            if self.sit_since.is_none() || gap.is_some_and(|g| g >= SIT_GAP_GRACE) {
                self.sit_since = Some(now);
            }
            self.inactive_since = None;
        } else {
            self.inactive_since.get_or_insert(now);
            if let Some(t) = self.inactive_since {
                if now.duration_since(t) >= SIT_GAP_GRACE {
                    self.sit_since = None;
                }
            }
        }

        let event = if now_active {
            event.or_else(|| self.check_sit(&active, now))
        } else {
            event
        };

        if !now_active {
            self.active_since = None;
        }
        self.active_providers = active;
        event
    }

    /// Level-triggered: while the sedentary streak keeps running, remind at
    /// most once per `SIT_COOLDOWN`. Never fires while the user is inactive.
    fn check_sit(&mut self, active: &BTreeSet<String>, now: Instant) -> Option<ReactEvent> {
        let since = self.sit_since?;
        if now.duration_since(since) < SIT_TOO_LONG_THRESHOLD {
            return None;
        }
        if self
            .last_sit
            .is_some_and(|t| now.duration_since(t) < SIT_COOLDOWN)
        {
            return None;
        }
        self.last_sit = Some(now);
        Some(ReactEvent {
            event: "sit_too_long",
            provider: active.iter().next().cloned().unwrap_or_default(),
            duration_secs: now.duration_since(since).as_secs(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(ids: &[&str]) -> BTreeSet<String> {
        ids.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn starts_once_and_short_work_does_not_celebrate() {
        let mut d = ReactDetector::new();
        let t = Instant::now();
        assert!(d.observe(set(&[]), t).is_none());
        let ev = d.observe(set(&["codex-cli"]), t).unwrap();
        assert_eq!(ev.event, "work_start");
        assert_eq!(ev.duration_secs, 0);
        assert!(d
            .observe(set(&["codex-cli"]), t + Duration::from_secs(1))
            .is_none());
        assert!(d.observe(set(&[]), t + Duration::from_secs(10)).is_none());
    }

    #[test]
    fn bridge_payload_retains_camel_case_contract() {
        let mut d = ReactDetector::new();
        let ev = d.observe(set(&["codex-cli"]), Instant::now()).unwrap();
        assert_eq!(
            serde_json::to_value(ev).unwrap(),
            serde_json::json!({ "event": "work_start", "provider": "codex-cli", "durationSecs": 0 })
        );
    }

    #[test]
    fn concurrent_start_prefers_multi_and_uses_stable_attribution() {
        let mut d = ReactDetector::new();
        let t = Instant::now();
        let ev = d.observe(set(&["trae", "claude-code"]), t).unwrap();
        assert_eq!(ev.event, "multi_tool");
        assert_eq!(ev.provider, "claude-code");
        assert!(d
            .observe(
                set(&["trae", "claude-code", "codex-cli"]),
                t + Duration::from_secs(1)
            )
            .is_none());
    }

    #[test]
    fn threshold_crossing_not_provider_identity_triggers_multi() {
        let mut d = ReactDetector::new();
        let t = Instant::now();
        d.observe(set(&["claude-code"]), t);
        assert!(d
            .observe(set(&["codex-cli"]), t + Duration::from_secs(1))
            .is_none());
        let ev = d
            .observe(
                set(&["claude-code", "codex-cli"]),
                t + Duration::from_secs(2),
            )
            .unwrap();
        assert_eq!(ev.event, "multi_tool");
        assert_eq!(ev.duration_secs, 2);
        assert!(d
            .observe(set(&["trae", "codex-cli"]), t + Duration::from_secs(3))
            .is_none());
    }

    #[test]
    fn multi_cooldown_discards_edges_and_requires_a_new_crossing() {
        let mut d = ReactDetector::new();
        let t = Instant::now();
        d.observe(set(&["a", "b"]), t);
        d.observe(set(&["a"]), t + Duration::from_secs(1));
        assert!(d
            .observe(set(&["a", "b"]), t + Duration::from_secs(29))
            .is_none());
        assert!(d
            .observe(set(&["a", "b"]), t + Duration::from_secs(30))
            .is_none());
        d.observe(set(&["a"]), t + Duration::from_secs(31));
        assert_eq!(
            d.observe(set(&["a", "b"]), t + Duration::from_secs(32))
                .unwrap()
                .event,
            "multi_tool"
        );
    }

    #[test]
    fn start_cooldown_boundary() {
        let mut d = ReactDetector::new();
        let t = Instant::now();
        d.observe(set(&["a"]), t);
        d.observe(set(&[]), t + Duration::from_secs(1));
        assert!(d
            .observe(set(&["a"]), t + Duration::from_secs(14))
            .is_none());
        d.observe(set(&[]), t + Duration::from_secs(14));
        assert_eq!(
            d.observe(set(&["a"]), t + Duration::from_secs(15))
                .unwrap()
                .event,
            "work_start"
        );
    }

    #[test]
    fn completion_waits_for_all_providers_and_keeps_session_duration() {
        let mut d = ReactDetector::new();
        let t = Instant::now();
        d.observe(set(&["a"]), t);
        d.observe(set(&["a", "b"]), t + Duration::from_secs(10));
        assert!(d
            .observe(set(&["b"]), t + Duration::from_secs(20))
            .is_none());
        let ev = d.observe(set(&[]), t + WORK_DONE_MIN_ACTIVE).unwrap();
        assert_eq!(ev.event, "work_done");
        assert_eq!(ev.duration_secs, 30);
        assert_eq!(ev.provider, "b");
        assert!(d.active_since.is_none());
        assert!(d.observe(set(&[]), t + Duration::from_secs(31)).is_none());
    }

    #[test]
    fn cooldowns_are_independent_and_completion_retains_120s_boundary() {
        let mut d = ReactDetector::new();
        let t = Instant::now();
        d.observe(set(&["a"]), t);
        assert_eq!(
            d.observe(set(&[]), t + Duration::from_secs(30))
                .unwrap()
                .event,
            "work_done"
        );
        assert_eq!(
            d.observe(set(&["a"]), t + Duration::from_secs(31))
                .unwrap()
                .event,
            "work_start"
        );
        assert_eq!(
            d.observe(set(&["a", "b"]), t + Duration::from_secs(32))
                .unwrap()
                .event,
            "multi_tool"
        );
        assert!(d.observe(set(&[]), t + Duration::from_secs(61)).is_none());
        d.observe(set(&["b"]), t + Duration::from_secs(120));
        assert_eq!(
            d.observe(set(&[]), t + Duration::from_secs(150))
                .unwrap()
                .event,
            "work_done"
        );
    }

    const MIN: Duration = Duration::from_secs(60);

    #[test]
    fn sit_too_long_fires_at_50_minutes() {
        let mut d = ReactDetector::new();
        let t = Instant::now();
        d.observe(set(&["a"]), t); // work_start
        assert!(d.observe(set(&["a"]), t + 49 * MIN).is_none());
        let ev = d.observe(set(&["a"]), t + 50 * MIN).unwrap();
        assert_eq!(ev.event, "sit_too_long");
        assert_eq!(ev.duration_secs, 50 * 60);
        assert_eq!(ev.provider, "a");
    }

    #[test]
    fn short_gap_does_not_break_sedentary_streak() {
        let mut d = ReactDetector::new();
        let t = Instant::now();
        d.observe(set(&["a"]), t);
        // 4-minute pause — shorter than the 5-minute grace (work_done fires
        // on the stop edge, which this test deliberately ignores)
        let _ = d.observe(set(&[]), t + 30 * MIN);
        let _ = d.observe(set(&[]), t + 34 * MIN);
        let _ = d.observe(set(&["a"]), t + 34 * MIN + Duration::from_secs(1));
        assert!(d.observe(set(&["a"]), t + 49 * MIN).is_none());
        let ev = d.observe(set(&["a"]), t + 50 * MIN).unwrap();
        assert_eq!(ev.event, "sit_too_long");
        // streak duration includes the tolerated gap
        assert_eq!(ev.duration_secs, 50 * 60);
    }

    #[test]
    fn real_break_resets_sedentary_streak() {
        let mut d = ReactDetector::new();
        let t = Instant::now();
        d.observe(set(&["a"]), t);
        let _ = d.observe(set(&[]), t + 30 * MIN);
        let _ = d.observe(set(&[]), t + 35 * MIN + Duration::from_secs(1)); // real rest
        let _ = d.observe(set(&["a"]), t + 35 * MIN + Duration::from_secs(2)); // work_start
                                                                               // 50 min after the ORIGINAL start must not fire — streak restarted
        assert!(d.observe(set(&["a"]), t + 50 * MIN).is_none());
        let ev = d
            .observe(set(&["a"]), t + 85 * MIN + Duration::from_secs(3))
            .unwrap();
        assert_eq!(ev.event, "sit_too_long");
    }

    #[test]
    fn sit_cooldown_gates_level_triggered_repeat() {
        let mut d = ReactDetector::new();
        let t = Instant::now();
        d.observe(set(&["a"]), t);
        assert_eq!(
            d.observe(set(&["a"]), t + 50 * MIN).unwrap().event,
            "sit_too_long"
        );
        // still sitting: suppressed until 30 more minutes pass
        assert!(d.observe(set(&["a"]), t + 60 * MIN).is_none());
        assert!(d.observe(set(&["a"]), t + 79 * MIN).is_none());
        assert_eq!(
            d.observe(set(&["a"]), t + 80 * MIN).unwrap().event,
            "sit_too_long"
        );
    }

    #[test]
    fn edge_reactions_take_precedence_over_sit() {
        let mut d = ReactDetector::new();
        let t = Instant::now();
        d.observe(set(&["a"]), t);
        // a second tool joins at the exact scan where sit becomes due
        let ev = d.observe(set(&["a", "b"]), t + 50 * MIN).unwrap();
        assert_eq!(ev.event, "multi_tool");
        // sit fires on the next scan instead
        let ev = d
            .observe(set(&["a", "b"]), t + 50 * MIN + Duration::from_secs(2))
            .unwrap();
        assert_eq!(ev.event, "sit_too_long");
    }

    #[test]
    fn sit_never_fires_during_inactivity() {
        let mut d = ReactDetector::new();
        let t = Instant::now();
        d.observe(set(&["a"]), t);
        // work stops right at the threshold — only work_done may fire
        assert_eq!(
            d.observe(set(&[]), t + 50 * MIN).unwrap().event,
            "work_done"
        );
        assert!(d
            .observe(set(&[]), t + 50 * MIN + Duration::from_secs(5))
            .is_none());
    }
}
