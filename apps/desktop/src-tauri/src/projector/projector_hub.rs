use crate::shared::lock;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

use rollive_setup::{Projector, ProjectorKind, ProjectorPlacement};

use super::tile_labels::TileLabels;

/// One open projector window as the render thread sees it.
#[derive(Debug, Clone, PartialEq)]
pub struct ProjectorView {
    pub label: String,
    pub kind: ProjectorKind,
    /// Physical pixels.
    pub size: (u32, u32),
    /// False while minimized, hidden or of zero size: nothing is drawn for it.
    pub shown: bool,
}

#[derive(Debug, Default)]
struct Inner {
    open: BTreeMap<String, (Projector, (u32, u32))>,
    surfaces: Vec<(String, wgpu::Surface<'static>)>,
    closed: Vec<String>,
    hidden: BTreeSet<String>,
    instance: Option<wgpu::Instance>,
    next: u64,
    tile_labels: TileLabels,
}

/// The open projector windows, shared by their commands and the render thread, which takes
/// each new window's surface and paints it every frame.
#[derive(Debug, Clone, Default)]
pub struct ProjectorHub {
    inner: Arc<Mutex<Inner>>,
}

impl ProjectorHub {
    /// The GPU instance projector surfaces are made with, set once rendering starts.
    pub fn set_instance(&self, instance: wgpu::Instance) {
        lock(&self.inner).instance = Some(instance);
    }

    pub fn instance(&self) -> Option<wgpu::Instance> {
        lock(&self.inner).instance.clone()
    }

    /// A number no other projector window of this run uses.
    pub fn next_id(&self) -> u64 {
        let mut inner = lock(&self.inner);
        inner.next += 1;
        inner.next
    }

    pub fn open(&self, label: &str, projector: Projector, size: (u32, u32)) {
        lock(&self.inner)
            .open
            .insert(label.to_owned(), (projector, size));
    }

    /// Hands a window's surface to the render thread.
    pub fn attach(&self, label: &str, surface: wgpu::Surface<'static>) {
        lock(&self.inner).surfaces.push((label.to_owned(), surface));
    }

    pub fn take_surfaces(&self) -> Vec<(String, wgpu::Surface<'static>)> {
        std::mem::take(&mut lock(&self.inner).surfaces)
    }

    /// Forgets a closed window; returns what it showed.
    pub fn close(&self, label: &str) -> Option<Projector> {
        let mut inner = lock(&self.inner);
        inner.closed.push(label.to_owned());
        inner.surfaces.retain(|(l, _)| l != label);
        inner.hidden.remove(label);
        inner.open.remove(label).map(|(projector, _)| projector)
    }

    pub fn take_closed(&self) -> Vec<String> {
        std::mem::take(&mut lock(&self.inner).closed)
    }

    pub fn resize(&self, label: &str, size: (u32, u32)) {
        if let Some((_, kept)) = lock(&self.inner).open.get_mut(label) {
            *kept = size;
        }
    }

    pub fn set_shown(&self, label: &str, shown: bool) {
        let mut inner = lock(&self.inner);
        if shown {
            inner.hidden.remove(label);
        } else if inner.open.contains_key(label) {
            inner.hidden.insert(label.to_owned());
        }
    }

    pub fn place(&self, label: &str, placement: ProjectorPlacement) {
        if let Some((projector, _)) = lock(&self.inner).open.get_mut(label) {
            projector.placement = placement;
        }
    }

    pub fn views(&self) -> Vec<ProjectorView> {
        let inner = lock(&self.inner);
        inner
            .open
            .iter()
            .map(|(label, (projector, size))| ProjectorView {
                label: label.clone(),
                kind: projector.kind,
                size: *size,
                shown: size.0 > 0 && size.1 > 0 && !inner.hidden.contains(label),
            })
            .collect()
    }

    /// What every open window shows and where, to save with the setup.
    pub fn projectors(&self) -> Vec<Projector> {
        lock(&self.inner)
            .open
            .values()
            .map(|(projector, _)| projector.clone())
            .collect()
    }

    pub fn labels(&self) -> Vec<String> {
        lock(&self.inner).open.keys().cloned().collect()
    }

    pub fn set_tile_labels(&self, labels: TileLabels) {
        lock(&self.inner).tile_labels = labels;
    }

    pub fn tile_labels(&self) -> TileLabels {
        lock(&self.inner).tile_labels.clone()
    }
}
