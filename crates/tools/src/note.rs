//! Note tool: click in a text frame to anchor an editorial note at the clicked position. The click
//! places the text caret where it landed and asks for the New Note dialog, whose OK runs
//! `note.new` at that caret, so the anchor goes in exactly where the pointer clicked.

use designcraft_geom::Point;
use serde_json::json;

use crate::{Action, Cursor, PointerEvent, PointerKind, Tool, ToolContext};

#[derive(Default)]
pub struct NoteTool;

impl Tool for NoteTool {
    fn id(&self) -> &'static str {
        "note"
    }
    fn pointer(&mut self, cx: &ToolContext, ev: &PointerEvent) -> Vec<Action> {
        if ev.kind != PointerKind::Down {
            return vec![];
        }
        let Some((_, id)) = cx.hit_text_frame(ev.pos) else { return vec![] };
        let sp = cx.layout.spread_at(ev.pos).map(|(_, p)| p).unwrap_or(ev.pos);
        vec![
            Action::Exec("text.placeCaret".into(), json!({"frame": id.0, "point": [sp.x, sp.y]})),
            Action::Dialog("cmd:note.new".into(), json!({})),
        ]
    }
    fn cursor(&self, cx: &ToolContext, p: Point, _mods: crate::Mods) -> Cursor {
        if cx.hit_text_frame(p).is_some() { Cursor::Text } else { Cursor::Arrow }
    }
}
