//! Staggered list delays and Framer Motion / `gpui-motion`-style variant orchestration.
//!
//! All delay calculations are pure stack math with zero heap allocations.

use std::time::Duration;

use crate::transition::Transition;

/// Origin from which staggered items begin counting intervals (mirrors NSH's `StaggerFrom`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum StaggerFrom {
    /// First item starts immediately; later items wait `index * interval`.
    #[default]
    First,
    /// Last item starts immediately; earlier items wait `(count - 1 - index) * interval`.
    Last,
    /// Center item(s) start immediately; items ripple outward symmetrically.
    Center,
    /// Item at `origin` starts immediately; items ripple outward by distance from `origin`.
    Index(usize),
}

/// Computes how many stagger intervals item `index` of `count` waits when counted from `from`.
#[must_use]
pub fn stagger_steps(index: usize, count: usize, from: StaggerFrom) -> usize {
    if count == 0 {
        return 0;
    }
    let index = index.min(count - 1);
    match from {
        StaggerFrom::First => index,
        StaggerFrom::Last => count - 1 - index,
        // Even counts have two center items; both start at step 0.
        StaggerFrom::Center => ((index as f32) - ((count - 1) as f32) * 0.5).abs().floor() as usize,
        StaggerFrom::Index(origin) => index.abs_diff(origin.min(count - 1)),
    }
}

/// Reusable stagger delay calculator with optional cap so long lists do not stall.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Stagger {
    /// Delay between consecutive stagger steps.
    pub interval: Duration,
    /// Base delay added to every item.
    pub delay: Duration,
    /// Origin from which steps are counted.
    pub from: StaggerFrom,
    /// Optional maximum step count (items past this step share the capped delay).
    pub max_steps: Option<usize>,
}

impl Default for Stagger {
    fn default() -> Self {
        Self::new(Duration::from_millis(50))
    }
}

impl Stagger {
    /// Creates a stagger with `interval` between consecutive items.
    pub const fn new(interval: Duration) -> Self {
        Self {
            interval,
            delay: Duration::ZERO,
            from: StaggerFrom::First,
            max_steps: None,
        }
    }

    /// Creates a stagger with `ms` milliseconds between consecutive items.
    #[must_use]
    pub fn ms(ms: f32) -> Self {
        let secs = if ms.is_finite() && ms > 0.0 {
            f64::from(ms) / 1000.0
        } else {
            0.0
        };
        Self::new(Duration::from_secs_f64(secs))
    }

    /// Sets the base delay added before the first item starts.
    #[must_use]
    pub const fn delay(mut self, delay: Duration) -> Self {
        self.delay = delay;
        self
    }

    /// Sets the stagger origin ([`StaggerFrom`]).
    #[must_use]
    pub const fn from(mut self, from: StaggerFrom) -> Self {
        self.from = from;
        self
    }

    /// Caps the maximum number of stagger intervals (prevents far-down list items from waiting).
    #[must_use]
    pub const fn cap(mut self, max_steps: usize) -> Self {
        self.max_steps = Some(max_steps);
        self
    }

    /// Returns the delay for item `index` out of `count`.
    #[must_use]
    pub fn delay_for(&self, index: usize, count: usize) -> Duration {
        let mut steps = stagger_steps(index, count, self.from);
        if let Some(cap) = self.max_steps {
            steps = steps.min(cap);
        }
        let steps_u32 = u32::try_from(steps).unwrap_or(u32::MAX);
        self.delay.saturating_add(self.interval.saturating_mul(steps_u32))
    }

    /// Returns the largest delay across `count` items.
    #[must_use]
    pub fn max_delay(&self, count: usize) -> Duration {
        if count == 0 {
            return self.delay;
        }
        let mut max_step = match self.from {
            StaggerFrom::First | StaggerFrom::Last => count - 1,
            StaggerFrom::Center => (count - 1) / 2,
            StaggerFrom::Index(origin) => {
                let o = origin.min(count - 1);
                o.max(count - 1 - o)
            }
        };
        if let Some(cap) = self.max_steps {
            max_step = max_step.min(cap);
        }
        let steps_u32 = u32::try_from(max_step).unwrap_or(u32::MAX);
        self.delay.saturating_add(self.interval.saturating_mul(steps_u32))
    }
}

/// Parent/child timing relationship for [`Orchestration`] (mirrors Framer Motion & `gpui-motion`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum When {
    /// Parent and children animate simultaneously (children still respect `delay_children` and `stagger`).
    #[default]
    Together,
    /// Parent finishes its duration before children start.
    BeforeChildren,
    /// Children finish before the parent animates.
    AfterChildren,
}

/// Parent-to-child orchestration rules for a variant group.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Orchestration {
    /// Relative ordering between parent and children.
    pub when: When,
    /// Delay before children begin.
    pub delay_children: Duration,
    /// Interval between consecutive children.
    pub stagger_children: Duration,
    /// Origin from which child stagger is counted.
    pub stagger_from: StaggerFrom,
    /// Optional cap on child stagger steps.
    pub stagger_cap: Option<usize>,
    /// Parent duration used when `when == When::BeforeChildren`.
    pub parent_duration: Duration,
    /// Typical child duration used when `when == When::AfterChildren`.
    pub child_duration: Duration,
}

impl Orchestration {
    /// Creates a default [`Orchestration`] (`When::Together`, zero delays).
    pub const fn new() -> Self {
        Self {
            when: When::Together,
            delay_children: Duration::ZERO,
            stagger_children: Duration::ZERO,
            stagger_from: StaggerFrom::First,
            stagger_cap: None,
            parent_duration: Duration::ZERO,
            child_duration: Duration::ZERO,
        }
    }

    /// Sets parent/child ordering ([`When`]).
    #[must_use]
    pub const fn when(mut self, when: When) -> Self {
        self.when = when;
        self
    }

    /// Sets the delay before children start.
    #[must_use]
    pub const fn delay_children(mut self, delay: Duration) -> Self {
        self.delay_children = delay;
        self
    }

    /// Sets the stagger interval between children.
    #[must_use]
    pub const fn stagger_children(mut self, interval: Duration) -> Self {
        self.stagger_children = interval;
        self
    }

    /// Sets the child stagger origin.
    #[must_use]
    pub const fn stagger_from(mut self, from: StaggerFrom) -> Self {
        self.stagger_from = from;
        self
    }

    /// Caps child stagger steps.
    #[must_use]
    pub const fn stagger_cap(mut self, cap: usize) -> Self {
        self.stagger_cap = Some(cap);
        self
    }

    /// Sets the parent's duration (used by [`When::BeforeChildren`]).
    #[must_use]
    pub const fn parent_duration(mut self, duration: Duration) -> Self {
        self.parent_duration = duration;
        self
    }

    /// Sets the child's duration (used by [`When::AfterChildren`]).
    #[must_use]
    pub const fn child_duration(mut self, duration: Duration) -> Self {
        self.child_duration = duration;
        self
    }

    fn stagger(&self) -> Stagger {
        Stagger {
            interval: self.stagger_children,
            delay: self.delay_children,
            from: self.stagger_from,
            max_steps: self.stagger_cap,
        }
    }

    /// Computes the parent's start delay given `child_count` children.
    #[must_use]
    pub fn parent_delay(&self, child_count: usize) -> Duration {
        match self.when {
            When::Together | When::BeforeChildren => Duration::ZERO,
            When::AfterChildren => {
                self.stagger().max_delay(child_count).saturating_add(self.child_duration)
            }
        }
    }

    /// Computes child `index`'s start delay out of `child_count` children.
    #[must_use]
    pub fn child_delay(&self, index: usize, child_count: usize) -> Duration {
        let base = self.stagger().delay_for(index, child_count);
        match self.when {
            When::BeforeChildren => self.parent_duration.saturating_add(base),
            When::Together | When::AfterChildren => base,
        }
    }
}

/// Active variant scope handed to the closure of [`MotionUiExt::variants`](crate::MotionUiExt::variants).
///
/// Propagates the parent's variant state `V` and computes allocation-free stagger delays
/// for child elements.
#[derive(Debug, Clone, Copy)]
pub struct VariantScope<V: Copy> {
    variant: V,
    orchestration: Orchestration,
    next_index: usize,
}

impl<V: Copy> VariantScope<V> {
    /// Creates a new variant scope.
    pub const fn new(variant: V, orchestration: Orchestration) -> Self {
        Self {
            variant,
            orchestration,
            next_index: 0,
        }
    }

    /// Returns the active variant state.
    #[must_use]
    pub const fn variant(&self) -> V {
        self.variant
    }

    /// Returns the orchestration rules.
    #[must_use]
    pub const fn orchestration(&self) -> Orchestration {
        self.orchestration
    }

    /// Computes the parent's delay for `child_count` children.
    #[must_use]
    pub fn parent_delay(&self, child_count: usize) -> Duration {
        self.orchestration.parent_delay(child_count)
    }

    /// Returns `transition` delayed by the parent's orchestrated delay.
    #[must_use]
    pub fn parent_transition(
        &self,
        child_count: usize,
        transition: impl Into<Transition>,
    ) -> Transition {
        let t = transition.into();
        let d = t.configured_delay().saturating_add(self.parent_delay(child_count));
        t.delay(d)
    }

    /// Computes child `index`'s delay out of `child_count` children.
    #[must_use]
    pub fn child_delay(&self, index: usize, child_count: usize) -> Duration {
        self.orchestration.child_delay(index, child_count)
    }

    /// Returns `transition` delayed by child `index`'s orchestrated stagger delay.
    #[must_use]
    pub fn child_transition(
        &self,
        index: usize,
        child_count: usize,
        transition: impl Into<Transition>,
    ) -> Transition {
        let t = transition.into();
        let d = t.configured_delay().saturating_add(self.child_delay(index, child_count));
        t.delay(d)
    }

    /// Computes the delay for the next sequential child (auto-incrementing index).
    pub fn next_child_delay(&mut self, total_children: usize) -> Duration {
        let index = self.next_index;
        self.next_index += 1;
        self.child_delay(index, total_children)
    }

    /// Returns `transition` delayed for the next sequential child (auto-incrementing index).
    pub fn next_child_transition(
        &mut self,
        total_children: usize,
        transition: impl Into<Transition>,
    ) -> Transition {
        let index = self.next_index;
        self.next_index += 1;
        self.child_transition(index, total_children, transition)
    }
}
