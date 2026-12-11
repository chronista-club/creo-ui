//! Analytic damped harmonic oscillator (`SpringConfig` & `SpringState`) for GPUI animations and real-time retargeting.
//!
//! Supports two complementary execution modes:
//! 1. **Normalized `gpui::Animation` easing mode** (`SpringConfig::to_animation` / `eval_normalized`):
//!    Evaluates the closed-form step response `x(tau)` over `0..settling_duration` (`80ms..=1200ms`)
//!    with exact boundary alignment (`t = 0.0 => 0.0`, `t = 1.0 => 1.0`) while preserving natural
//!    underdamped overshoot (`> 1.0` for `SpringConfig::BOUNCY` / `SNAPPY`).
//! 2. **Continuous target-tracking mode** (`SpringState::step`):
//!    Uses the exact 2×2 analytic state-transition propagator `exp(A * dt)` across underdamped (`ζ < 1`),
//!    critically damped (`ζ ≈ 1`), and overdamped (`ζ > 1`) regimes. Unconditionally stable and
//!    frame-rate independent for arbitrarily large `dt_secs` (never diverges).
// Action: mem_1ChuBaQK4WtBBNT1epetgL

use std::time::Duration;

const CRITICAL_ZETA_EPS: f64 = 1e-4;
const SETTLE_AMPLITUDE_EPS: f64 = 0.001;
const MIN_SETTLE_SECS: f64 = 0.080;
const MAX_SETTLE_SECS: f64 = 1.200;

/// Linearly interpolate between `from` and `to` by factor `t` (allows spring overshoot `t > 1.0`).
#[inline]
#[must_use]
pub fn lerp(from: f32, to: f32, t: f32) -> f32 {
    if !t.is_finite() {
        return to;
    }
    from + (to - from) * t
}

/// Linearly interpolate between `from` and `to` by factor `t` and clamp the result to `[0.0, 1.0]`.
///
/// Use this for properties such as `gpui::Styled::opacity` that require `[0.0, 1.0]` bounds even when
/// driven by an underdamped overshooting spring (`SpringConfig::BOUNCY` / `SpringConfig::SNAPPY`).
#[inline]
#[must_use]
pub fn lerp_clamped01(from: f32, to: f32, t: f32) -> f32 {
    lerp(from, to, t).clamp(0.0, 1.0)
}

/// Hooke's-law physical spring parameters (`m * x'' + c * x' + k * x = 0`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpringConfig {
    /// Spring stiffness `k` (`> 0`).
    pub stiffness: f32,
    /// Viscous damping coefficient `c` (`>= 0`).
    pub damping: f32,
    /// Moving mass `m` (`> 0`).
    pub mass: f32,
}

/// Disambiguating alias when both `gpui::*` and `creo_ui_gpui::*` are wildcard-imported.
pub type CreoSpringConfig = SpringConfig;

impl SpringConfig {
    /// Crisp UI toggle / disclosure spring (`ζ ≈ 0.77`, subtle micro-snap).
    pub const SNAPPY: Self = Self::new(380.0, 30.0, 1.0);

    /// Smooth panel / ambient fade spring (`ζ ≈ 0.89`).
    pub const GENTLE: Self = Self::new(180.0, 24.0, 1.0);

    /// Expressive badge / card pop spring (`ζ ≈ 0.50`, overshoots `1.0` before settling).
    pub const BOUNCY: Self = Self::new(320.0, 18.0, 1.0);

    /// Fastest non-overshooting monotonic convergence (`c = 2 * sqrt(300 * 1) ≈ 34.641018`, `ζ = 1.0`).
    pub const CRITICALLY_DAMPED: Self = Self::new(300.0, 34.641_018, 1.0);

    #[inline]
    #[must_use]
    pub const fn new(stiffness: f32, damping: f32, mass: f32) -> Self {
        Self {
            stiffness,
            damping,
            mass,
        }
    }

    #[inline]
    fn sanitized_kcm(self) -> (f64, f64, f64) {
        let k = if self.stiffness.is_finite() && self.stiffness > 1e-3 {
            f64::from(self.stiffness)
        } else {
            300.0
        };
        let c = if self.damping.is_finite() && self.damping >= 0.0 {
            f64::from(self.damping)
        } else {
            30.0
        };
        let m = if self.mass.is_finite() && self.mass > 1e-4 {
            f64::from(self.mass)
        } else {
            1.0
        };
        (k, c, m)
    }

    /// Natural angular frequency `ω0 = sqrt(k / m)` and damping ratio `ζ = c / (2 * sqrt(k * m))`.
    #[inline]
    #[must_use]
    pub fn canonical(self) -> (f32, f32) {
        let (k, c, m) = self.sanitized_kcm();
        let omega0 = (k / m).sqrt();
        let zeta = c / (2.0 * (k * m).sqrt());
        (omega0 as f32, zeta as f32)
    }

    /// Exact closed-form `(displacement, velocity)` after `dt_secs >= 0` from `(x0, v0)` around equilibrium `0`.
    fn propagate_displacement(self, x0: f64, v0: f64, dt_secs: f64) -> (f64, f64) {
        if dt_secs <= 0.0 {
            return (x0, v0);
        }

        let (k, c, m) = self.sanitized_kcm();
        let omega0 = (k / m).sqrt();
        let zeta = c / (2.0 * (k * m).sqrt());

        if zeta < 1.0 - CRITICAL_ZETA_EPS {
            let alpha = zeta * omega0;
            if alpha * dt_secs > 80.0 {
                return (0.0, 0.0);
            }
            let omega_d = omega0 * (1.0 - zeta * zeta).sqrt();
            let decay = (-alpha * dt_secs).exp();
            let cos_wt = (omega_d * dt_secs).cos();
            let sin_wt = (omega_d * dt_secs).sin();
            let b = (v0 + alpha * x0) / omega_d;
            let x = decay * (x0 * cos_wt + b * sin_wt);
            let v =
                decay * ((b * omega_d - alpha * x0) * cos_wt - (x0 * omega_d + alpha * b) * sin_wt);
            (x, v)
        } else if zeta <= 1.0 + CRITICAL_ZETA_EPS {
            if omega0 * dt_secs > 80.0 {
                return (0.0, 0.0);
            }
            let decay = (-omega0 * dt_secs).exp();
            let b = v0 + omega0 * x0;
            let x = decay * (x0 + b * dt_secs);
            let v = decay * (v0 - omega0 * b * dt_secs);
            (x, v)
        } else {
            let gamma = (zeta * zeta - 1.0).sqrt();
            let r1 = -omega0 * (zeta - gamma); // slower decaying negative root (< 0)
            let r2 = -omega0 * (zeta + gamma); // faster decaying negative root (< r1 < 0)
            if -r1 * dt_secs > 80.0 {
                return (0.0, 0.0);
            }
            let denom = r1 - r2;
            let c1 = (v0 - r2 * x0) / denom;
            let c2 = (r1 * x0 - v0) / denom;
            let e1 = (r1 * dt_secs).exp();
            let e2 = if -r2 * dt_secs > 80.0 {
                0.0
            } else {
                (r2 * dt_secs).exp()
            };
            let x = c1 * e1 + c2 * e2;
            let v = c1 * r1 * e1 + c2 * r2 * e2;
            (x, v)
        }
    }

    /// Evaluate the analytic unit-step response `x(tau)` (`0.0 -> 1.0`) at elapsed seconds `tau >= 0`.
    #[inline]
    fn unit_step_at_secs(self, tau_secs: f64) -> (f64, f64) {
        let (disp, vel) = self.propagate_displacement(-1.0, 0.0, tau_secs);
        (1.0 + disp, vel)
    }

    /// Estimated settling duration where total energy envelope drops below `0.001` (`80ms..=1200ms`).
    #[must_use]
    pub fn settling_duration(self) -> Duration {
        let (k, c, m) = self.sanitized_kcm();
        let omega0 = (k / m).sqrt();
        let zeta = c / (2.0 * (k * m).sqrt());

        if zeta <= 1e-5 {
            return Duration::from_secs_f64(MAX_SETTLE_SECS);
        }

        let dt = 1.0 / 240.0;
        let mut t = MIN_SETTLE_SECS;
        while t < MAX_SETTLE_SECS {
            let (pos, vel) = self.unit_step_at_secs(t);
            // Total normalized mechanical amplitude sqrt((x - 1)^2 + (v / omega0)^2)
            // ensures we don't mistakenly declare settlement at a zero-crossing where velocity is nonzero.
            let norm_vel = vel / omega0;
            let energy_amp = ((pos - 1.0).powi(2) + norm_vel.powi(2)).sqrt();
            if energy_amp < SETTLE_AMPLITUDE_EPS {
                return Duration::from_secs_f64(t.clamp(MIN_SETTLE_SECS, MAX_SETTLE_SECS));
            }
            t += dt;
        }

        Duration::from_secs_f64(MAX_SETTLE_SECS)
    }

    /// Evaluate normalized spring progress at `t ∈ [0.0, 1.0]` with exact `0.0` and `1.0` endpoints.
    ///
    /// Underdamped configurations (`BOUNCY`, `SNAPPY`) naturally overshoot `> 1.0` mid-flight.
    #[must_use]
    pub fn eval_normalized(self, t: f32) -> f32 {
        if !t.is_finite() || t <= 0.0 {
            return 0.0;
        }
        if t >= 1.0 {
            return 1.0;
        }

        let settle_secs = self.settling_duration().as_secs_f64();
        let t64 = f64::from(t);
        let (pos, _) = self.unit_step_at_secs(t64 * settle_secs);
        let (end_pos, _) = self.unit_step_at_secs(settle_secs);
        let residual = 1.0 - end_pos;
        (pos + residual * t64) as f32
    }

    /// Build a `gpui::Animation` preconfigured with [`Self::settling_duration`] and [`Self::eval_normalized`].
    #[must_use]
    pub fn to_animation(self) -> gpui::Animation {
        gpui::Animation::new(self.settling_duration()).with_easing(move |t| self.eval_normalized(t))
    }

    /// Convert into `gpui::SpringConfig` for interoperability with `gpui::AnimationExt::with_spring`.
    #[inline]
    #[must_use]
    pub const fn to_gpui_spring_config(self) -> gpui::SpringConfig {
        gpui::SpringConfig::new(self.stiffness, self.damping, self.mass)
    }
}

impl Default for SpringConfig {
    fn default() -> Self {
        Self::SNAPPY
    }
}

impl From<SpringConfig> for gpui::SpringConfig {
    fn from(cfg: SpringConfig) -> Self {
        cfg.to_gpui_spring_config()
    }
}

impl From<gpui::SpringConfig> for SpringConfig {
    fn from(cfg: gpui::SpringConfig) -> Self {
        Self::new(cfg.stiffness, cfg.damping, cfg.mass)
    }
}

/// Stateful 1D spring tracker for real-time retargeting (drag resize, MIDI fader smoothing, live layout).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpringState {
    pub position: f32,
    pub velocity: f32,
    pub target: f32,
}

/// Disambiguating alias when both `gpui::*` and `creo_ui_gpui::*` are wildcard-imported.
pub type CreoSpringState = SpringState;

impl SpringState {
    /// Initialize a settled spring at `initial` (`position = target = initial, velocity = 0`).
    #[inline]
    #[must_use]
    pub const fn new(initial: f32) -> Self {
        Self {
            position: initial,
            velocity: 0.0,
            target: initial,
        }
    }

    /// Initialize a spring starting at `position` moving toward `target` with zero initial velocity.
    #[inline]
    #[must_use]
    pub const fn with_target(position: f32, target: f32) -> Self {
        Self {
            position,
            velocity: 0.0,
            target,
        }
    }

    /// Update the target while preserving current position and momentum (`velocity`).
    #[inline]
    pub fn set_target(&mut self, target: f32) {
        if target.is_finite() {
            self.target = target;
        }
    }

    /// Return `true` when both position error and velocity are within `epsilon`.
    #[inline]
    #[must_use]
    pub fn is_settled(&self, epsilon: f32) -> bool {
        let eps = if epsilon.is_finite() && epsilon > 0.0 {
            epsilon
        } else {
            SETTLE_AMPLITUDE_EPS as f32
        };
        (self.position - self.target).abs() <= eps && self.velocity.abs() <= eps
    }

    /// Advance the spring by `dt_secs` using the exact analytic propagator.
    ///
    /// Returns `true` while still in motion, or `false` once converged (snapping `position = target, velocity = 0.0`).
    pub fn step(&mut self, dt_secs: f32, config: SpringConfig) -> bool {
        if !self.target.is_finite() {
            self.target = 0.0;
        }
        if !self.position.is_finite() || !self.velocity.is_finite() {
            self.position = self.target;
            self.velocity = 0.0;
            return false;
        }
        if !dt_secs.is_finite() || dt_secs < 0.0 {
            return !self.is_settled(SETTLE_AMPLITUDE_EPS as f32);
        }
        if dt_secs == 0.0 {
            if self.is_settled(SETTLE_AMPLITUDE_EPS as f32) {
                self.position = self.target;
                self.velocity = 0.0;
                return false;
            }
            return true;
        }

        let target = f64::from(self.target);
        let x0 = f64::from(self.position) - target;
        let v0 = f64::from(self.velocity);

        let (x_next, v_next) = config.propagate_displacement(x0, v0, f64::from(dt_secs));

        if x_next.abs() <= SETTLE_AMPLITUDE_EPS && v_next.abs() <= SETTLE_AMPLITUDE_EPS {
            self.position = self.target;
            self.velocity = 0.0;
            false
        } else {
            self.position = (target + x_next) as f32;
            self.velocity = v_next as f32;
            true
        }
    }
}

impl Default for SpringState {
    fn default() -> Self {
        Self::new(0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spring_eval_normalized_matches_exact_endpoints_and_expected_overshoot_regimes() {
        let presets = [
            ("SNAPPY", SpringConfig::SNAPPY),
            ("GENTLE", SpringConfig::GENTLE),
            ("BOUNCY", SpringConfig::BOUNCY),
            ("CRITICALLY_DAMPED", SpringConfig::CRITICALLY_DAMPED),
            // Overdamped regime (ζ > 1)
            ("OVERDAMPED", SpringConfig::new(200.0, 60.0, 1.0)),
        ];

        for (name, cfg) in presets {
            let dur = cfg.settling_duration();
            assert!(
                dur >= Duration::from_millis(80) && dur <= Duration::from_millis(1200),
                "{name} duration out of [80ms, 1200ms]: {dur:?}"
            );

            assert_eq!(cfg.eval_normalized(0.0), 0.0, "{name}(0.0)");
            assert_eq!(cfg.eval_normalized(1.0), 1.0, "{name}(1.0)");
            assert_eq!(cfg.eval_normalized(-1.0), 0.0, "{name}(-1.0)");
            assert_eq!(cfg.eval_normalized(2.0), 1.0, "{name}(2.0)");
            assert_eq!(cfg.eval_normalized(f32::NAN), 0.0, "{name}(NaN)");

            // Continuity near t -> 1.0
            let near_end = cfg.eval_normalized(0.999);
            assert!(
                (1.0 - near_end).abs() < 0.01,
                "{name} discontinuous near 1.0: {near_end}"
            );

            // GPUI Animation construction sanity check
            let anim = cfg.to_animation();
            assert_eq!(anim.duration, dur);
            assert_eq!((anim.easing)(0.0), 0.0);
            assert_eq!((anim.easing)(1.0), 1.0);
        }

        // BOUNCY must meaningfully overshoot 1.0 (> 1.10) before settling.
        let max_bouncy = (0..=200)
            .map(|i| SpringConfig::BOUNCY.eval_normalized(i as f32 / 200.0))
            .fold(0.0_f32, f32::max);
        assert!(
            max_bouncy > 1.10,
            "BOUNCY expected >1.10 overshoot, got {max_bouncy}"
        );

        // CRITICALLY_DAMPED and OVERDAMPED must not overshoot 1.0.
        for cfg in [
            SpringConfig::CRITICALLY_DAMPED,
            SpringConfig::new(200.0, 60.0, 1.0),
        ] {
            for i in 0..=200 {
                let v = cfg.eval_normalized(i as f32 / 200.0);
                assert!(
                    (-1e-5..=1.001).contains(&v),
                    "monotonic spring overshot: {v} at step {i}"
                );
            }
        }
    }

    #[test]
    fn lerp_clamped01_protects_opacity_against_bouncy_overshoot() {
        let bouncy_peak = 1.16_f32;
        assert!(lerp(0.25, 1.0, bouncy_peak) > 1.0);
        assert_eq!(lerp_clamped01(0.25, 1.0, bouncy_peak), 1.0);
        assert_eq!(lerp_clamped01(1.0, 0.0, bouncy_peak), 0.0);
        assert_eq!(lerp_clamped01(0.25, 1.0, f32::NAN), 1.0);
    }

    #[test]
    fn spring_state_is_unconditionally_stable_under_huge_dt_and_preserves_momentum_on_retarget() {
        for cfg in [
            SpringConfig::SNAPPY,
            SpringConfig::BOUNCY,
            SpringConfig::CRITICALLY_DAMPED,
            SpringConfig::new(200.0, 60.0, 1.0),
        ] {
            // Huge frame spike (5 seconds, 1000 seconds) must never diverge or produce NaN.
            let mut spike_state = SpringState::with_target(0.0, 240.0);
            let still_moving = spike_state.step(5.0, cfg);
            assert!(!still_moving, "5.0s step should settle cleanly");
            assert_eq!(spike_state.position, 240.0);
            assert_eq!(spike_state.velocity, 0.0);

            let mut huge_state = SpringState::with_target(-500.0, 500.0);
            assert!(!huge_state.step(1_000.0, cfg));
            assert_eq!(huge_state.position, 500.0);
            assert_eq!(huge_state.velocity, 0.0);
        }

        // Frame-rate independence & live retargeting momentum preservation:
        let mut s_60hz = SpringState::with_target(0.0, 100.0);
        let mut s_240hz = SpringState::with_target(0.0, 100.0);
        for _ in 0..6 {
            s_60hz.step(1.0 / 60.0, SpringConfig::SNAPPY);
        }
        for _ in 0..24 {
            s_240hz.step(1.0 / 240.0, SpringConfig::SNAPPY);
        }
        assert!(
            (s_60hz.position - s_240hz.position).abs() < 1e-3,
            "analytic propagator must be frame-rate independent: 60Hz={} vs 240Hz={}",
            s_60hz.position,
            s_240hz.position
        );
        assert!(s_60hz.velocity > 0.0);

        // Retarget backwards mid-flight: positive forward momentum persists on the first short dt.
        let pos_before = s_60hz.position;
        s_60hz.set_target(0.0);
        assert!(s_60hz.step(0.002, SpringConfig::SNAPPY));
        assert!(s_60hz.position > pos_before);

        // Eventually converges to new target 0.0.
        let mut steps = 0;
        while s_60hz.step(1.0 / 60.0, SpringConfig::SNAPPY) {
            steps += 1;
            assert!(steps < 600, "spring failed to converge within 10s");
        }
        assert_eq!(s_60hz.position, 0.0);
        assert_eq!(s_60hz.velocity, 0.0);
    }

    #[test]
    fn gpui_spring_config_roundtrip_preserves_parameters() {
        let gpui_cfg: gpui::SpringConfig = SpringConfig::SNAPPY.into();
        assert_eq!(gpui_cfg.stiffness, 380.0);
        assert_eq!(gpui_cfg.damping, 30.0);
        assert_eq!(gpui_cfg.mass, 1.0);
        assert_eq!(SpringConfig::from(gpui_cfg), SpringConfig::SNAPPY);
    }
}
