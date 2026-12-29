//! The engine: the draw port over a Blitz document, one latest frame per draw target.
//!
//! Pattern: Port implementation (`EngineDraw`) with a Registry of frames keyed by the target. The scene is checked by the caller
//! (`CheckedScene`); the engine refuses a block it cannot draw and a look it does not have BEFORE it builds the document, so nothing is
//! half drawn. The trusted layer is written last, above the client tree (`trusted`).

use std::collections::HashMap;
use std::sync::Mutex;

use fs_core_engine::{
    BlockName, CheckedScene, ConnectionAudience, DrawTarget, EngineCapabilities, EngineDraw, Frame,
    FrameFormat, LookName, MaxSize, Node, SceneCode, SceneEvent, SceneRefusal, TrustedEvent,
    engine_failed, refuse,
};

use crate::palette::Palette;

/// The blocks this engine draws, in the order of the table. A block not in it is refused as `block-unsupported`, so the compositor shows
/// the partial notice for it.
pub const BLOCKS: [&str; 11] = [
    "app-window",
    "detail-page",
    "empty-state",
    "item",
    "list",
    "partial-notice",
    "split",
    "status-line",
    "table",
    "text",
    "workbench",
];

/// The name of the one look this engine has: the palette it was made with.
const LOOK: &str = "default";

/// The largest side of a frame, in pixels.
const MAX_SIDE: u32 = 4096;

/// The Blitz engine.
#[derive(Debug)]
pub struct BlitzEngine {
    palette: Palette,
    frames: Mutex<HashMap<DrawTarget, Vec<u8>>>,
}

impl BlitzEngine {
    /// An engine that paints with `palette`.
    #[must_use]
    pub fn new(palette: Palette) -> Self {
        Self {
            palette,
            frames: Mutex::new(HashMap::new()),
        }
    }

    /// The PNG last drawn for `target` (a live host puts it on the screen), if any.
    #[must_use]
    pub fn frame(&self, target: DrawTarget) -> Option<Vec<u8>> {
        self.lock().get(&target).cloned()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<DrawTarget, Vec<u8>>> {
        self.frames
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

fn first_unsupported(node: &Node) -> Option<&str> {
    if !BLOCKS.contains(&node.block.as_str()) {
        return Some(node.block.as_str());
    }
    node.slots
        .iter()
        .flat_map(|slot| node.list_slot(slot.name.as_str()))
        .chain(&node.children)
        .find_map(first_unsupported)
}

impl EngineDraw for BlitzEngine {
    fn capabilities(&self) -> EngineCapabilities {
        EngineCapabilities {
            blocks: BLOCKS
                .iter()
                .map(|b| BlockName::parse(b).expect("a block name"))
                .collect(),
            max_size: MaxSize {
                width: MAX_SIDE,
                height: MAX_SIDE,
            },
            formats: vec![FrameFormat::Png],
            looks: vec![LookName::parse(LOOK).expect("a look name")],
            profile: crate::profile::engine_profile(),
        }
    }

    fn draw(&self, target: DrawTarget, scene: CheckedScene<'_>) -> Result<Frame, SceneRefusal> {
        let scene = scene.scene();
        self.capabilities().check_look(scene)?;
        if let Some(block) = first_unsupported(&scene.root) {
            return Err(refuse(SceneCode::BlockUnsupported).with_text("block", block));
        }
        let geometry = scene.root.geometry;
        let side =
            |origin: i32, extent: u32| u32::try_from(origin).unwrap_or(0).saturating_add(extent);
        let (width, height) = (
            side(geometry.x(), geometry.width()),
            side(geometry.y(), geometry.height()),
        );
        if width > MAX_SIDE || height > MAX_SIDE {
            return Err(refuse(SceneCode::SizeUnsupported)
                .with_number("width", u64::from(width))
                .with_number("height", u64::from(height)));
        }
        let html = crate::document::document(scene, width, height, &self.palette);
        let bytes = crate::render::png(&html, width, height).map_err(engine_failed)?;
        self.lock().insert(target, bytes.clone());
        Ok(Frame {
            format: FrameFormat::Png,
            width: geometry.width(),
            height: geometry.height(),
            bytes,
        })
    }

    fn deliver_client(&self, _target: DrawTarget) -> Vec<SceneEvent> {
        Vec::new()
    }

    fn deliver_trusted(
        &self,
        _target: DrawTarget,
        audience: ConnectionAudience,
    ) -> Result<Vec<TrustedEvent>, SceneRefusal> {
        if audience == ConnectionAudience::Compositor {
            Ok(Vec::new())
        } else {
            Err(refuse(SceneCode::TrustedEventsNeedCompositorAudience))
        }
    }

    fn forget(&self, target: DrawTarget) {
        self.lock().remove(&target);
    }
}
