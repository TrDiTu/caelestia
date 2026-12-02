//! Material 3 Expressive motion engine, bezier splines, blob spring physics, and lazy visibility (`Anim.qml`, `CAnim.qml`, `blobrect.cpp`).

use std::collections::HashMap;

use caelestia_config::theme::{AnimPreset, MotionTokens};
use iced_core::{Color, Element};
use iced_wgpu::Renderer;
use iced_widget::Space;

use crate::drawers::DrawerId;

/// Duration & cubic-bezier easing descriptor (`Anim.qml`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AnimSpec {
    pub duration_ms: u64,
    pub bezier: [f32; 4],
}

impl Default for AnimSpec {
    fn default() -> Self {
        Self {
            duration_ms: 200,
            bezier: [0.2, 0.0, 0.0, 1.0],
        }
    }
}

/// Linear RGBA color interpolation helper (`CAnim.qml`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ColorAnim {
    pub spec: AnimSpec,
}

impl ColorAnim {
    #[must_use]
    pub fn lerp(from: Color, to: Color, t: f32) -> Color {
        let t = t.clamp(0.0, 1.0);
        Color {
            r: from.r + (to.r - from.r) * t,
            g: from.g + (to.g - from.g) * t,
            b: from.b + (to.b - from.b) * t,
            a: from.a + (to.a - from.a) * t,
        }
    }
}

/// Spring/anchor layout offset helper (`AnchorAnim.qml`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SpringOffset {
    pub x: f32,
    pub y: f32,
}

impl SpringOffset {
    #[must_use]
    pub fn lerp(from: Self, to: Self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        Self {
            x: from.x + (to.x - from.x) * t,
            y: from.y + (to.y - from.y) * t,
        }
    }
}

/// Lazily mounts `build()` only when `visible` is true (`AnimLoader.qml`).
pub fn lazy_animated<'a, M: 'a>(
    visible: bool,
    build: impl FnOnce() -> Element<'a, M, iced_core::Theme, Renderer>,
) -> Element<'a, M, iced_core::Theme, Renderer> {
    if visible {
        build()
    } else {
        Space::new().into()
    }
}

/// Multi-segment cubic Bezier spline (`QEasingCurve::BezierSpline` in `anim.cpp`).
#[derive(Debug, Clone, PartialEq)]
pub struct BezierSpline {
    segments: Vec<[f32; 6]>,
}

impl Default for BezierSpline {
    fn default() -> Self {
        Self {
            segments: vec![[0.2, 0.0, 0.0, 1.0, 1.0, 1.0]],
        }
    }
}

impl BezierSpline {
    #[must_use]
    pub fn from_segments(segments: &[[f32; 6]]) -> Self {
        if segments.is_empty() {
            Self::default()
        } else {
            Self {
                segments: segments.to_vec(),
            }
        }
    }

    #[must_use]
    pub fn from_tokens(tokens: &MotionTokens, preset: AnimPreset) -> (u32, Self) {
        let (duration_ms, segs) = tokens.resolve(preset);
        (duration_ms, Self::from_segments(segs))
    }

    /// Evaluates `y(x)` for normalized time `x in [0, 1]` without clamping overshoot.
    #[must_use]
    pub fn sample(&self, x: f32) -> f32 {
        if x <= 0.0 {
            return 0.0;
        }
        if x >= 1.0 {
            return 1.0;
        }

        let mut p0x = 0.0f32;
        let mut p0y = 0.0f32;
        for seg in &self.segments {
            let p3x = seg[4];
            let p3y = seg[5];
            if x <= p3x || (p3x - 1.0).abs() < 1e-5 {
                let p1x = seg[0];
                let p1y = seg[1];
                let p2x = seg[2];
                let p2y = seg[3];
                let t = solve_cubic_t(p0x, p1x, p2x, p3x, x);
                return eval_cubic(p0y, p1y, p2y, p3y, t);
            }
            p0x = p3x;
            p0y = p3y;
        }
        1.0
    }
}

fn eval_cubic(p0: f32, p1: f32, p2: f32, p3: f32, t: f32) -> f32 {
    let u = 1.0 - t;
    let uu = u * u;
    let tt = t * t;
    uu * u * p0 + 3.0 * uu * t * p1 + 3.0 * u * tt * p2 + tt * t * p3
}

fn eval_cubic_deriv(p0: f32, p1: f32, p2: f32, p3: f32, t: f32) -> f32 {
    let u = 1.0 - t;
    3.0 * u * u * (p1 - p0) + 6.0 * u * t * (p2 - p1) + 3.0 * t * t * (p3 - p2)
}

fn solve_cubic_t(p0: f32, p1: f32, p2: f32, p3: f32, target_x: f32) -> f32 {
    let span = (p3 - p0).max(1e-6);
    let mut t = ((target_x - p0) / span).clamp(0.0, 1.0);
    for _ in 0..6 {
        let err = eval_cubic(p0, p1, p2, p3, t) - target_x;
        if err.abs() < 1e-5 {
            return t;
        }
        let deriv = eval_cubic_deriv(p0, p1, p2, p3, t);
        if deriv.abs() < 1e-5 {
            break;
        }
        t = (t - err / deriv).clamp(0.0, 1.0);
    }

    let mut lo = 0.0f32;
    let mut hi = 1.0f32;
    for _ in 0..12 {
        let mid = 0.5 * (lo + hi);
        let x = eval_cubic(p0, p1, p2, p3, mid);
        if (x - target_x).abs() < 1e-5 {
            return mid;
        }
        if x < target_x {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}

/// Stable identifier for any animated channel (drawers, Plasma panels, tabs, controls).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum AnimKey {
    DrawerOffset(DrawerId, String),
    PanelEdgeReveal(u64),
    DashboardTabX,
    DashboardTabWidth,
    DashboardContentSlide,
    MediaWavePhase,
    SwitchKnob(u64),
    StateRipple(u64),
    Custom(&'static str, u64),
}

/// Retargetable scalar tween supporting M3 expressive overshoot.
#[derive(Debug, Clone)]
pub struct ScalarTween {
    pub from: f32,
    pub to: f32,
    pub current: f32,
    pub elapsed_ms: f32,
    pub duration_ms: u32,
    pub spline: BezierSpline,
    pub settled: bool,
}

impl ScalarTween {
    #[must_use]
    pub fn settled_at(value: f32) -> Self {
        Self {
            from: value,
            to: value,
            current: value,
            elapsed_ms: 0.0,
            duration_ms: 0,
            spline: BezierSpline::default(),
            settled: true,
        }
    }

    pub fn retarget(&mut self, target: f32, duration_ms: u32, spline: BezierSpline) {
        if duration_ms == 0 {
            self.from = target;
            self.to = target;
            self.current = target;
            self.elapsed_ms = 0.0;
            self.duration_ms = 0;
            self.settled = true;
            return;
        }
        if (self.to - target).abs() < 1e-4
            && (!self.settled || (self.current - target).abs() < 1e-4)
        {
            return;
        }
        if (self.current - target).abs() < 1e-4 {
            self.from = target;
            self.to = target;
            self.current = target;
            self.elapsed_ms = 0.0;
            self.duration_ms = duration_ms;
            self.settled = true;
            return;
        }
        self.from = self.current;
        self.to = target;
        self.elapsed_ms = 0.0;
        self.duration_ms = duration_ms;
        self.spline = spline;
        self.settled = false;
    }

    pub fn advance(&mut self, dt_ms: f32) -> bool {
        if self.settled {
            return false;
        }
        if self.duration_ms == 0 {
            self.current = self.to;
            self.settled = true;
            return true;
        }
        self.elapsed_ms += dt_ms;
        let norm = (self.elapsed_ms / self.duration_ms as f32).clamp(0.0, 1.0);
        if norm >= 1.0 {
            self.current = self.to;
            self.settled = true;
        } else {
            let eased = self.spline.sample(norm);
            self.current = self.from + (self.to - self.from) * eased;
        }
        true
    }
}

/// Retargetable RGBA color tween (`CAnim.qml`).
#[derive(Debug, Clone)]
pub struct ColorTween {
    pub from: Color,
    pub to: Color,
    pub current: Color,
    pub elapsed_ms: f32,
    pub duration_ms: u32,
    pub spline: BezierSpline,
    pub settled: bool,
}

impl ColorTween {
    #[must_use]
    pub fn settled_at(color: Color) -> Self {
        Self {
            from: color,
            to: color,
            current: color,
            elapsed_ms: 0.0,
            duration_ms: 0,
            spline: BezierSpline::default(),
            settled: true,
        }
    }

    pub fn retarget(&mut self, target: Color, duration_ms: u32, spline: BezierSpline) {
        if duration_ms == 0 {
            self.from = target;
            self.to = target;
            self.current = target;
            self.elapsed_ms = 0.0;
            self.duration_ms = 0;
            self.settled = true;
            return;
        }
        if self.to == target {
            return;
        }
        self.from = self.current;
        self.to = target;
        self.elapsed_ms = 0.0;
        self.duration_ms = duration_ms;
        self.spline = spline;
        self.settled = false;
    }

    pub fn advance(&mut self, dt_ms: f32) -> bool {
        if self.settled {
            return false;
        }
        if self.duration_ms == 0 {
            self.current = self.to;
            self.settled = true;
            return true;
        }
        self.elapsed_ms += dt_ms;
        let norm = (self.elapsed_ms / self.duration_ms as f32).clamp(0.0, 1.0);
        if norm >= 1.0 {
            self.current = self.to;
            self.settled = true;
        } else {
            let eased = self.spline.sample(norm).clamp(0.0, 1.0);
            self.current = ColorAnim::lerp(self.from, self.to, eased);
        }
        true
    }
}

/// Demand-gated infinite phase loop (e.g. `CircularProgress` wavy arc).
#[derive(Debug, Clone, Copy)]
pub struct ContinuousPhase {
    pub phase: f32,
    pub period_ms: u32,
    pub playing: bool,
}

/// Velocity-driven 2x2 damped spring squash-and-stretch (`blobrect.cpp`).
#[derive(Debug, Clone, Copy)]
pub struct BlobDeformSpring {
    prev_pos: Option<(f32, f32)>,
    dm00: f32,
    dm01: f32,
    dm11: f32,
    vel00: f32,
    vel01: f32,
    vel11: f32,
    active: bool,
    stiffness: f32,
    damping: f32,
}

impl Default for BlobDeformSpring {
    fn default() -> Self {
        Self {
            prev_pos: None,
            dm00: 1.0,
            dm01: 0.0,
            dm11: 1.0,
            vel00: 0.0,
            vel01: 0.0,
            vel11: 0.0,
            active: false,
            stiffness: 280.0,
            damping: 18.0,
        }
    }
}

impl BlobDeformSpring {
    pub fn reset(&mut self, pos: (f32, f32)) {
        self.prev_pos = Some(pos);
        self.dm00 = 1.0;
        self.dm01 = 0.0;
        self.dm11 = 1.0;
        self.vel00 = 0.0;
        self.vel01 = 0.0;
        self.vel11 = 0.0;
        self.active = false;
    }

    #[must_use]
    pub fn is_active(&self) -> bool {
        self.active
    }

    pub fn step(&mut self, pos: (f32, f32), dt_s: f32, deform_scale: f32) -> bool {
        let Some(prev) = self.prev_pos else {
            self.prev_pos = Some(pos);
            return self.active;
        };
        let dx = pos.0 - prev.0;
        let dy = pos.1 - prev.1;
        let dist = (dx * dx + dy * dy).sqrt();
        if dist > 300.0 {
            self.reset(pos);
            return false;
        }
        if dt_s <= 0.0005 || dt_s > 0.1 {
            self.prev_pos = Some(pos);
            return self.active;
        }

        let vel_x = dx / dt_s;
        let vel_y = dy / dt_s;
        self.prev_pos = Some(pos);
        let speed = (vel_x * vel_x + vel_y * vel_y).sqrt();

        if !self.active {
            if speed < 5.0 || deform_scale <= 0.0 {
                return false;
            }
            self.active = true;
        }

        let mut target00 = 1.0f32;
        let mut target01 = 0.0f32;
        let mut target11 = 1.0f32;
        if speed > 5.0 && deform_scale > 0.0 {
            let stretch = 1.0 + (speed * deform_scale).min(0.35);
            let compress = 1.0 / stretch;
            let cos_a = vel_x / speed;
            let sin_a = vel_y / speed;
            let cos2 = cos_a * cos_a;
            let sin2 = sin_a * sin_a;
            let cs = cos_a * sin_a;
            target00 = stretch * cos2 + compress * sin2;
            target01 = (stretch - compress) * cs;
            target11 = stretch * sin2 + compress * cos2;
        }

        let inv_damp = 1.0 / (1.0 + self.damping * dt_s);
        self.vel00 = (self.vel00 - self.stiffness * (self.dm00 - target00) * dt_s) * inv_damp;
        self.dm00 += self.vel00 * dt_s;

        self.vel01 = (self.vel01 - self.stiffness * (self.dm01 - target01) * dt_s) * inv_damp;
        self.dm01 += self.vel01 * dt_s;

        self.vel11 = (self.vel11 - self.stiffness * (self.dm11 - target11) * dt_s) * inv_damp;
        self.dm11 += self.vel11 * dt_s;

        let settled = speed < 5.0
            && (self.dm00 - 1.0).abs() < 1e-3
            && self.dm01.abs() < 1e-3
            && (self.dm11 - 1.0).abs() < 1e-3
            && self.vel00.abs() < 1e-2
            && self.vel01.abs() < 1e-2
            && self.vel11.abs() < 1e-2;
        if settled {
            self.reset(pos);
        }
        self.active
    }

    /// Returns the inverse 2x2 deformation matrix `[d, -b, -c, a] * inv_det` for `blob_group.wgsl`.
    #[must_use]
    pub fn inv_deform(&self) -> [f32; 4] {
        if !self.active {
            return [1.0, 0.0, 0.0, 1.0];
        }
        let det = self.dm00 * self.dm11 - self.dm01 * self.dm01;
        if det.abs() < 1e-6 {
            return [1.0, 0.0, 0.0, 1.0];
        }
        let inv_det = 1.0 / det;
        [
            self.dm11 * inv_det,
            -self.dm01 * inv_det,
            -self.dm01 * inv_det,
            self.dm00 * inv_det,
        ]
    }
}

/// Summary returned by [`MotionEngine::advance`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MotionStepResult {
    pub changed: bool,
    pub still_active: bool,
}

/// Central, zero-idle-waste motion runtime driving drawers, panels, controls, and blob springs.
#[derive(Debug, Default)]
pub struct MotionEngine {
    scalars: HashMap<AnimKey, ScalarTween>,
    colors: HashMap<AnimKey, ColorTween>,
    phases: HashMap<AnimKey, ContinuousPhase>,
    blob_springs: HashMap<DrawerId, BlobDeformSpring>,
}

impl MotionEngine {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_scalar_target(
        &mut self,
        key: AnimKey,
        initial: f32,
        target: f32,
        tokens: &MotionTokens,
        preset: AnimPreset,
    ) -> f32 {
        let (duration_ms, spline) = BezierSpline::from_tokens(tokens, preset);
        let entry = self
            .scalars
            .entry(key)
            .or_insert_with(|| ScalarTween::settled_at(initial));
        entry.retarget(target, duration_ms, spline);
        entry.current
    }

    pub fn set_scalar_immediate(&mut self, key: AnimKey, value: f32) {
        self.scalars.insert(key, ScalarTween::settled_at(value));
    }

    #[must_use]
    pub fn get_scalar(&self, key: &AnimKey) -> Option<f32> {
        self.scalars.get(key).map(|s| s.current)
    }

    pub fn set_color_target(
        &mut self,
        key: AnimKey,
        initial: Color,
        target: Color,
        tokens: &MotionTokens,
        switching_theme: bool,
    ) -> Color {
        let (duration_ms, spline) = if switching_theme {
            (0, BezierSpline::default())
        } else {
            BezierSpline::from_tokens(tokens, AnimPreset::SlowEffects)
        };
        let entry = self
            .colors
            .entry(key)
            .or_insert_with(|| ColorTween::settled_at(initial));
        entry.retarget(target, duration_ms, spline);
        entry.current
    }

    #[must_use]
    pub fn get_color(&self, key: &AnimKey) -> Option<Color> {
        self.colors.get(key).map(|c| c.current)
    }

    pub fn set_phase_playing(
        &mut self,
        key: AnimKey,
        playing: bool,
        period_ms: u32,
        tokens: &MotionTokens,
    ) {
        let effective_period = tokens.duration_ms(period_ms);
        if !playing || effective_period == 0 {
            self.phases.remove(&key);
            return;
        }
        let entry = self.phases.entry(key).or_insert(ContinuousPhase {
            phase: 0.0,
            period_ms: effective_period,
            playing: true,
        });
        entry.playing = true;
        entry.period_ms = effective_period;
    }

    #[must_use]
    pub fn get_phase(&self, key: &AnimKey) -> f32 {
        self.phases.get(key).map_or(0.0, |p| p.phase)
    }

    pub fn step_blob_spring(
        &mut self,
        id: DrawerId,
        pos: (f32, f32),
        dt_s: f32,
        deform_scale: f32,
    ) -> [f32; 4] {
        let spring = self.blob_springs.entry(id).or_default();
        spring.step(pos, dt_s, deform_scale);
        spring.inv_deform()
    }

    #[must_use]
    pub fn blob_inv_deform(&self, id: DrawerId) -> [f32; 4] {
        self.blob_springs
            .get(&id)
            .map_or([1.0, 0.0, 0.0, 1.0], BlobDeformSpring::inv_deform)
    }

    #[must_use]
    pub fn has_active(&self) -> bool {
        self.scalars.values().any(|t| !t.settled)
            || self.colors.values().any(|t| !t.settled)
            || self.phases.values().any(|p| p.playing && p.period_ms > 0)
            || self.blob_springs.values().any(BlobDeformSpring::is_active)
    }

    pub fn advance(&mut self, dt_s: f32) -> MotionStepResult {
        let dt_ms = (dt_s.clamp(0.0005, 0.05)) * 1000.0;
        let mut changed = false;

        for tween in self.scalars.values_mut() {
            if tween.advance(dt_ms) {
                changed = true;
            }
        }
        for tween in self.colors.values_mut() {
            if tween.advance(dt_ms) {
                changed = true;
            }
        }
        for phase in self.phases.values_mut() {
            if phase.playing && phase.period_ms > 0 {
                phase.phase = (phase.phase + dt_ms / phase.period_ms as f32).fract();
                changed = true;
            }
        }

        MotionStepResult {
            changed,
            still_active: self.has_active(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use caelestia_config::schema::AppearanceAnimConfig;

    #[test]
    fn bezier_spline_endpoints_and_expressive_overshoot() {
        let tokens = MotionTokens::from_anim(&AppearanceAnimConfig::default());
        let (_, emp) = BezierSpline::from_tokens(&tokens, AnimPreset::Emphasized);
        assert!((emp.sample(0.0) - 0.0).abs() < 1e-4);
        assert!((emp.sample(1.0) - 1.0).abs() < 1e-4);

        let (_, fast_spatial) = BezierSpline::from_tokens(&tokens, AnimPreset::FastSpatial);
        let peak = (1..=20)
            .map(|i| fast_spatial.sample(i as f32 / 20.0))
            .fold(0.0f32, f32::max);
        assert!(
            peak > 1.02,
            "expected expressive overshoot > 1.0, got {peak}"
        );
    }

    #[test]
    fn scalar_tween_retarget_and_zero_duration_snap() {
        let tokens = MotionTokens::from_anim(&AppearanceAnimConfig::default());
        let mut engine = MotionEngine::new();
        let key = AnimKey::DrawerOffset(DrawerId::Dashboard, "default".to_string());

        engine.set_scalar_target(key.clone(), 1.0, 0.0, &tokens, AnimPreset::DefaultSpatial);
        assert!(engine.has_active());
        for _ in 0..5 {
            engine.advance(0.016);
        }
        let Some(mid) = engine.get_scalar(&key) else {
            panic!("missing scalar tween");
        };
        assert!(mid < 1.0 && mid > 0.0);

        // Retarget mid-flight back to 1.0 without jumping.
        engine.set_scalar_target(key.clone(), 1.0, 1.0, &tokens, AnimPreset::DefaultSpatial);
        let Some(after_retarget) = engine.get_scalar(&key) else {
            panic!("missing scalar tween");
        };
        assert!((after_retarget - mid).abs() < 1e-5);

        // Disabled animations snap immediately.
        let anim = AppearanceAnimConfig {
            enabled: false,
            ..Default::default()
        };
        let disabled = MotionTokens::from_anim(&anim);
        engine.set_scalar_target(key.clone(), 1.0, 0.0, &disabled, AnimPreset::DefaultSpatial);
        assert_eq!(engine.get_scalar(&key), Some(0.0));
        assert!(!engine.has_active());
    }

    #[test]
    fn blob_deform_spring_stretches_and_settles_to_identity() {
        let mut spring = BlobDeformSpring::default();
        let _ = spring.step((0.0, 0.0), 0.016, 0.0005);
        let _ = spring.step((0.0, 40.0), 0.016, 0.0005);
        let inv = spring.inv_deform();
        assert!(spring.is_active());
        assert!((inv[3] - 1.0).abs() > 1e-3);

        for _ in 0..240 {
            spring.step((0.0, 40.0), 0.016, 0.0005);
        }
        assert!(!spring.is_active());
        assert_eq!(spring.inv_deform(), [1.0, 0.0, 0.0, 1.0]);
    }
}
