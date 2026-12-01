//! Ready-made [`Orchestration`] choreography patterns for lists, menus, grids,
//! modals, and hero layouts.

use std::time::Duration;

use crate::variants::{Orchestration, StaggerFrom, When};

/// Smooth list entrance cascade (`40 ms` per item, capped at 8 steps = `320 ms`, parent before children).
#[must_use]
pub const fn list_cascade() -> Orchestration {
    Orchestration::new()
        .when(When::BeforeChildren)
        .delay_children(Duration::from_millis(30))
        .stagger_children(Duration::from_millis(40))
        .stagger_cap(8)
}

/// Crisp dropdown / context menu item cascade (`25 ms` per item, capped at 7 steps = `175 ms`).
#[must_use]
pub const fn menu_cascade() -> Orchestration {
    Orchestration::new()
        .when(When::Together)
        .delay_children(Duration::from_millis(20))
        .stagger_children(Duration::from_millis(25))
        .stagger_cap(7)
}

/// Relaxed editorial / hero section staggered reveal (`70 ms` per block, capped at 6 steps = `420 ms`).
#[must_use]
pub const fn hero_entrance() -> Orchestration {
    Orchestration::new()
        .when(When::BeforeChildren)
        .delay_children(Duration::from_millis(60))
        .stagger_children(Duration::from_millis(70))
        .stagger_cap(6)
}

/// Center-outward ripple stagger for dashboards and icon grids (`35 ms`, capped at 8 steps).
#[must_use]
pub const fn grid_center_ripple() -> Orchestration {
    Orchestration::new()
        .when(When::Together)
        .stagger_children(Duration::from_millis(35))
        .stagger_from(StaggerFrom::Center)
        .stagger_cap(8)
}

/// Ripple outward from a specific clicked or focused `origin` index (`30 ms`, capped at 8 steps).
#[must_use]
pub const fn grid_ripple_from(origin: usize) -> Orchestration {
    Orchestration::new()
        .when(When::Together)
        .stagger_children(Duration::from_millis(30))
        .stagger_from(StaggerFrom::Index(origin))
        .stagger_cap(8)
}

/// Fast bottom-up reverse exit cascade (`20 ms`, `AfterChildren`, capped at 8 steps).
#[must_use]
pub const fn exit_reverse() -> Orchestration {
    Orchestration::new()
        .when(When::AfterChildren)
        .stagger_children(Duration::from_millis(20))
        .stagger_from(StaggerFrom::Last)
        .stagger_cap(8)
}

/// Modal container enters first (`50 ms` lead), then its body sections enter briskly (`35 ms`).
#[must_use]
pub const fn modal_sequence() -> Orchestration {
    Orchestration::new()
        .when(When::BeforeChildren)
        .delay_children(Duration::from_millis(50))
        .stagger_children(Duration::from_millis(35))
        .stagger_cap(7)
}
