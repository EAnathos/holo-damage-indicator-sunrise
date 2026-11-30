//! Transient runtime state shared by Sunrise hooks.
//!
//! The tracker and live indicators are intentionally separate from settings so
//! world changes and disconnect can reset them without touching user preferences.

use crate::config::Config;
use crate::indicator::{self, Indicator};
use crate::tracker::{DamageTracker, HealthChange};
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

/// Everything that lives only while the client is in a world.
#[derive(Default)]
pub struct Runtime {
    tracker: DamageTracker,
    indicators: Vec<Indicator>,
    tick: u64,
    seed_counter: u64,
}

static RUNTIME: OnceLock<Mutex<Runtime>> = OnceLock::new();

fn state() -> &'static Mutex<Runtime> {
    RUNTIME.get_or_init(|| Mutex::new(Runtime::default()))
}

/// Runs `f` with the shared runtime, skipping the call if the lock is poisoned.
pub fn with<R>(f: impl FnOnce(&mut Runtime) -> R) -> Option<R> {
    state().lock().ok().map(|mut runtime| f(&mut runtime))
}

impl Runtime {
    /// Feeds one health observation into the tracker and creates an indicator if needed.
    #[allow(clippy::too_many_arguments)]
    pub fn observe(
        &mut self,
        change: HealthChange,
        config: &Config,
        entity_id: u64,
        entity_position: [f64; 3],
        bounding_box_height: f64,
        is_self: bool,
    ) {
        let seed = self.next_seed();
        if let Some(indicator) = indicator::create_indicator(
            change,
            config,
            entity_id,
            entity_position,
            bounding_box_height,
            is_self,
            seed,
        ) {
            self.indicators.push(indicator);
        }
    }

    /// Marks a critical hit for the next observed damage event.
    pub fn mark_critical(&mut self, entity_id: u64) {
        self.tracker.mark_critical(entity_id);
    }

    /// Advances one game tick and removes expired indicators.
    pub fn advance_tick(&mut self) {
        self.tick += 1;
        for indicator in &mut self.indicators {
            indicator.animation.advance();
        }
        self.indicators
            .retain(|indicator| !indicator.animation.is_removed());
        self.tracker.prune(self.tick);
    }

    /// Returns a clone of the live indicators for rendering.
    pub fn indicators(&self) -> Vec<Indicator> {
        self.indicators.clone()
    }

    /// Drops all transient state, used on world change or disconnect.
    pub fn clear(&mut self) {
        self.tracker.clear();
        self.indicators.clear();
    }

    fn next_seed(&mut self) -> u64 {
        self.seed_counter += 1;
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos() as u64)
            .unwrap_or(0);
        now ^ self.seed_counter.wrapping_mul(0x9E37_79B9_7F4A_7C15)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{Config, SourceKind};
    use crate::tracker::HealthChange;

    #[test]
    fn indicators_expire_after_their_lifetime() {
        let mut runtime = Runtime::default();
        runtime.observe(
            HealthChange::Damage {
                amount: 1.0,
                source: SourceKind::None,
                critical: false,
            },
            &Config::default(),
            1,
            [0.0; 3],
            1.0,
            false,
        );
        assert_eq!(runtime.indicators().len(), 1);
        for _ in 0..30 {
            runtime.advance_tick();
        }
        assert!(runtime.indicators().is_empty());
    }

    #[test]
    fn clearing_drops_all_transient_state() {
        let mut runtime = Runtime::default();
        runtime.mark_critical(1);
        runtime.advance_tick();
        runtime.clear();
        assert_eq!(runtime.tick, 1);
        assert!(runtime.indicators().is_empty());
    }
}
