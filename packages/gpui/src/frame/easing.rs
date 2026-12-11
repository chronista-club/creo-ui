//! Pure easing curves and CSS-compatible [`CubicBezier`] solver for `gpui::Animation::with_easing`.
// Action: mem_1ChuBaQK4WtBBNT1epetgL

/// Clamp normalized time `t` into `[0.0, 1.0]`, mapping `NaN` safely to `0.0`.
#[inline]
#[must_use]
pub const fn clamp_unit(t: f32) -> f32 {
    if t.is_nan() || t <= 0.0 {
        0.0
    } else if t >= 1.0 {
        1.0
    } else {
        t
    }
}

/// Linear easing (`f(t) = t` on `[0.0, 1.0]`).
#[inline]
#[must_use]
pub fn ease_linear(t: f32) -> f32 {
    clamp_unit(t)
}

/// Quadratic ease-out (`1 - (1 - t)^2`).
#[inline]
#[must_use]
pub fn ease_out_quad(t: f32) -> f32 {
    let u = 1.0 - clamp_unit(t);
    1.0 - u * u
}

/// Symmetric quadratic ease-in-out.
#[inline]
#[must_use]
pub fn ease_in_out_quad(t: f32) -> f32 {
    let t = clamp_unit(t);
    if t < 0.5 {
        2.0 * t * t
    } else {
        let u = -2.0 * t + 2.0;
        1.0 - (u * u) * 0.5
    }
}

/// Cubic ease-out (`1 - (1 - t)^3`).
#[inline]
#[must_use]
pub fn ease_out_cubic(t: f32) -> f32 {
    let u = 1.0 - clamp_unit(t);
    1.0 - u * u * u
}

/// Symmetric cubic ease-in-out.
#[inline]
#[must_use]
pub fn ease_in_out_cubic(t: f32) -> f32 {
    let t = clamp_unit(t);
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        let u = -2.0 * t + 2.0;
        1.0 - (u * u * u) * 0.5
    }
}

/// Quartic ease-out (`1 - (1 - t)^4`).
#[inline]
#[must_use]
pub fn ease_out_quart(t: f32) -> f32 {
    let u = 1.0 - clamp_unit(t);
    let u2 = u * u;
    1.0 - u2 * u2
}

/// Exponential ease-out (`1 - 2^(-10 t)`, exact at `t = 0.0` and `t = 1.0`).
#[inline]
#[must_use]
pub fn ease_out_expo(t: f32) -> f32 {
    let t = clamp_unit(t);
    if t <= 0.0 {
        0.0
    } else if t >= 1.0 {
        1.0
    } else {
        1.0 - 2.0_f32.powf(-10.0 * t)
    }
}

/// CSS `cubic-bezier(x1, y1, x2, y2)` curve with safeguarded Newton-Raphson + bisection solver.
///
/// Control point abscissae `x1` and `x2` are clamped to `[0.0, 1.0]` during evaluation so `x(u)` is
/// guaranteed monotonic on `u ∈ [0, 1]`, while `y1` and `y2` remain unconstrained to allow overshoot.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CubicBezier {
    pub x1: f32,
    pub y1: f32,
    pub x2: f32,
    pub y2: f32,
}

impl CubicBezier {
    /// Creo / VP signature crisp spatial curve (`cubic-bezier(0.2, 0.8, 0.2, 1.0)` — matches `--motion-easing-spring`).
    pub const CREO_SPATIAL: Self = Self::new(0.2, 0.8, 0.2, 1.0);

    /// Standard emphasized transition curve (`cubic-bezier(0.2, 0.0, 0.0, 1.0)`).
    pub const STANDARD: Self = Self::new(0.2, 0.0, 0.0, 1.0);

    /// Decelerating entrance curve (`cubic-bezier(0.0, 0.0, 0.2, 1.0)` — matches `--motion-easing-out`).
    pub const DECELERATE: Self = Self::new(0.0, 0.0, 0.2, 1.0);

    /// Accelerating exit curve (`cubic-bezier(0.4, 0.0, 1.0, 1.0)` — matches `--motion-easing-in`).
    pub const ACCELERATE: Self = Self::new(0.4, 0.0, 1.0, 1.0);

    /// Balanced state-change curve (`cubic-bezier(0.4, 0.0, 0.2, 1.0)` — matches `--motion-easing-in-out`).
    pub const IN_OUT: Self = Self::new(0.4, 0.0, 0.2, 1.0);

    #[inline]
    #[must_use]
    pub const fn new(x1: f32, y1: f32, x2: f32, y2: f32) -> Self {
        Self { x1, y1, x2, y2 }
    }

    /// Evaluate `y` at normalized time `t ∈ [0.0, 1.0]` without panicking for any `f32` input.
    #[must_use]
    pub fn eval(&self, t: f32) -> f32 {
        let t = clamp_unit(t);
        if t <= 0.0 {
            return 0.0;
        }
        if t >= 1.0 {
            return 1.0;
        }

        let x1 = f64::from(clamp_unit(self.x1));
        let x2 = f64::from(clamp_unit(self.x2));
        let y1 = if self.y1.is_finite() {
            f64::from(self.y1)
        } else {
            x1
        };
        let y2 = if self.y2.is_finite() {
            f64::from(self.y2)
        } else {
            x2
        };

        if (x1 - y1).abs() < 1e-6 && (x2 - y2).abs() < 1e-6 {
            return t;
        }

        // Parametric cubic x(u) = ((ax * u + bx) * u + cx) * u
        let cx = 3.0 * x1;
        let bx = 3.0 * (x2 - x1) - cx;
        let ax = 1.0 - cx - bx;

        let cy = 3.0 * y1;
        let by = 3.0 * (y2 - y1) - cy;
        let ay = 1.0 - cy - by;

        let sample_x = |u: f64| ((ax * u + bx) * u + cx) * u;
        let sample_dx = |u: f64| (3.0 * ax * u + 2.0 * bx) * u + cx;
        let sample_y = |u: f64| ((ay * u + by) * u + cy) * u;

        let target_x = f64::from(t);
        let mut lo = 0.0_f64;
        let mut hi = 1.0_f64;
        let mut u = target_x;

        // Safeguarded Newton-Raphson with dynamic bracket tightening.
        for _ in 0..8 {
            let err = sample_x(u) - target_x;
            if err.abs() < 1e-7 {
                return sample_y(u) as f32;
            }
            if err < 0.0 {
                lo = u;
            } else {
                hi = u;
            }

            let dx = sample_dx(u);
            if dx.abs() < 1e-6 {
                break;
            }
            let candidate = u - err / dx;
            u = if candidate > lo && candidate < hi {
                candidate
            } else {
                0.5 * (lo + hi)
            };
        }

        // Guaranteed-convergent bisection fallback on the tightened bracket.
        u = 0.5 * (lo + hi);
        for _ in 0..20 {
            let err = sample_x(u) - target_x;
            if err.abs() < 1e-7 || (hi - lo) < 1e-7 {
                break;
            }
            if err < 0.0 {
                lo = u;
            } else {
                hi = u;
            }
            u = 0.5 * (lo + hi);
        }

        sample_y(u) as f32
    }

    /// Convert into a `Copy` closure directly consumable by `gpui::Animation::with_easing`.
    #[inline]
    pub const fn into_easing_fn(self) -> impl Fn(f32) -> f32 + Copy + Send + Sync + 'static {
        move |t| self.eval(t)
    }
}

impl Default for CubicBezier {
    fn default() -> Self {
        Self::CREO_SPATIAL
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    type EasingFn = fn(f32) -> f32;

    #[test]
    fn polynomial_and_expo_easings_respect_endpoints_monotonicity_and_nan_safety() {
        let fns: &[(&str, EasingFn)] = &[
            ("linear", ease_linear),
            ("out_quad", ease_out_quad),
            ("in_out_quad", ease_in_out_quad),
            ("out_cubic", ease_out_cubic),
            ("in_out_cubic", ease_in_out_cubic),
            ("out_quart", ease_out_quart),
            ("out_expo", ease_out_expo),
        ];

        for &(name, f) in fns {
            assert_eq!(f(0.0), 0.0, "{name}(0.0)");
            assert_eq!(f(1.0), 1.0, "{name}(1.0)");
            assert_eq!(f(-5.0), 0.0, "{name}(-5.0) clamp");
            assert_eq!(f(5.0), 1.0, "{name}(5.0) clamp");
            assert_eq!(f(f32::NAN), 0.0, "{name}(NaN) safe");

            let mut prev = 0.0_f32;
            for step in 0..=100 {
                let t = step as f32 / 100.0;
                let y = f(t);
                assert!(
                    y >= prev - 1e-6 && (0.0..=1.0).contains(&y),
                    "{name} non-monotonic at t={t}: prev={prev}, y={y}"
                );
                prev = y;
            }
        }
    }

    #[test]
    fn cubic_bezier_presets_are_monotonic_exact_at_endpoints_and_handle_steep_tangents() {
        let presets = [
            ("CREO_SPATIAL", CubicBezier::CREO_SPATIAL),
            ("STANDARD", CubicBezier::STANDARD),
            ("DECELERATE", CubicBezier::DECELERATE),
            ("ACCELERATE", CubicBezier::ACCELERATE),
            ("IN_OUT", CubicBezier::IN_OUT),
            // Steep zero-derivative inflection stress test (forces bisection fallback).
            ("STEEP_INFLECTION", CubicBezier::new(0.0, 1.0, 1.0, 0.0)),
        ];

        for (name, curve) in presets {
            let f = curve.into_easing_fn();
            assert_eq!(f(0.0), 0.0, "{name}(0.0)");
            assert_eq!(f(1.0), 1.0, "{name}(1.0)");
            assert_eq!(f(-1.0), 0.0, "{name}(-1.0)");
            assert_eq!(f(2.0), 1.0, "{name}(2.0)");
            assert_eq!(f(f32::NAN), 0.0, "{name}(NaN)");

            if name != "STEEP_INFLECTION" {
                let mut prev = 0.0_f32;
                for i in 0..=200 {
                    let t = i as f32 / 200.0;
                    let y = f(t);
                    assert!(
                        y >= prev - 1e-5,
                        "{name} lost monotonicity at t={t}: prev={prev}, y={y}"
                    );
                    prev = y;
                }
            }
        }

        // CREO_SPATIAL (0.2, 0.8, 0.2, 1.0) accelerates briskly into >0.75 by t=0.4.
        assert!(CubicBezier::CREO_SPATIAL.eval(0.4) > 0.75);
        //Overshoot curve (y2 > 1.0) is permitted and still lands strictly on 1.0 at t=1.0.
        let overshoot = CubicBezier::new(0.2, 1.35, 0.4, 1.0);
        assert!(overshoot.eval(0.5) > 1.0);
        assert_eq!(overshoot.eval(1.0), 1.0);
    }
}
