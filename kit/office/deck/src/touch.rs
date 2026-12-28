use deckcraft_engine::geom::Point;
use deckcraft_engine::model::{ShapeId, ShapeKind};
use deckcraft_engine::tools::Hit;
use deckcraft_engine::{EngineError, Mods, PointerEvent, PointerKind, ToolKind};
use office_bridge::read;
use serde_json::{Value, json};

use crate::Editor;
use crate::frames::is_frame;
use crate::near::PLACES;
use crate::remark::{HELD, HOLD, REMARK};

pub const POINT: &str = "office.point";
pub const KEY: &str = "office.key";
pub const TYPE: &str = "office.type";
pub const TOOL: &str = "office.tool";
pub const SIGN: &str = "office.sign";
pub const TOGETHER: &str = "office.together";

pub fn stepping(id: &str, params: &Value) -> Option<&'static str> {
    let modifiers: Mods = read(&params["mods"]).ok()?;
    if id != KEY || !modifiers.cmd || modifiers.alt {
        return None;
    }
    match (params["key"].as_str()?, modifiers.shift) {
        ("z" | "Z", false) => Some("edit.undo"),
        ("z" | "Z", true) | ("y" | "Y", false) => Some("edit.redo"),
        _ => None,
    }
}

pub fn told(result: Result<Value, EngineError>) -> Result<Value, String> {
    result.map_err(|error| error.to_string())
}

impl Editor {
    pub(crate) fn touch(&mut self, id: &str, params: &Value) -> Option<Result<Value, String>> {
        match id {
            POINT => Some(self.point(params)),
            KEY => Some(self.key(params)),
            TYPE => Some(self.write(params)),
            TOOL => Some(self.tool(params)),
            SIGN => Some(Ok(self.signed(params))),
            PLACES => Some(self.places(params)),
            HOLD => Some(self.hold()),
            HELD => Some(self.held()),
            REMARK => Some(self.remark(params)),
            TOGETHER => Some(self.together(params)),
            _ => self.proofed(id, params).map(Ok),
        }
    }

    fn point(&mut self, params: &Value) -> Result<Value, String> {
        let events: Vec<PointerEvent> = read(&params["events"])?;
        let mut last = Value::Null;
        for event in events {
            if event.kind == PointerKind::Down {
                if self.turns_frame(&event) {
                    return Ok(last);
                }
                self.reach_cell(&event)?;
            }
            last = told(self.session.pointer(event))?;
        }
        Ok(last)
    }

    fn turns_frame(&self, event: &PointerEvent) -> bool {
        let at = Point::new(event.x, event.y);
        let Some(Hit::Rotate { id }) = self.session.hit_test(at, event.tol) else {
            return false;
        };
        let shape = self.state().and_then(|state| state.shape(id));
        shape.is_some_and(is_frame)
    }

    fn table(&self, id: ShapeId) -> bool {
        let shape = self.state().and_then(|state| state.shape(id));
        shape.is_some_and(|shape| matches!(shape.kind, ShapeKind::Table(_)))
    }

    fn reach_cell(&mut self, event: &PointerEvent) -> Result<(), String> {
        let Some(state) = self.state() else {
            return Ok(());
        };
        let selection = &state.selection;
        let plain = event.mods == Mods::default() && self.session.tool.kind == ToolKind::Select;
        if !plain {
            return Ok(());
        }
        let at = Point::new(event.x, event.y);
        let hit = self.session.hit_test(at, event.tol);
        let written = |id| selection.text.is_some() && selection.shapes == [id];
        match hit {
            Some(Hit::Shape { id, .. }) if self.table(id) && !written(id) => {
                told(self.session.execute("edit.select", &json!({ "ids": [id] })))?;
                told(self.session.pointer(*event))?;
                let up = PointerEvent {
                    kind: PointerKind::Up,
                    ..*event
                };
                told(self.session.pointer(up)).map(|_| ())
            }
            _ => Ok(()),
        }
    }

    pub(crate) fn enter_table(&mut self) -> Result<(), String> {
        let chosen = self.state().and_then(|state| match &state.selection {
            chosen if chosen.text.is_none() && chosen.shapes.len() == 1 => {
                chosen.shapes.first().copied()
            }
            _ => None,
        });
        match chosen {
            Some(id) if self.table(id) => {
                let place = json!({ "id": id, "cell": [0, 0] });
                told(self.session.execute("text.edit", &place)).map(|_| ())
            }
            _ => Ok(()),
        }
    }

    fn key(&mut self, params: &Value) -> Result<Value, String> {
        let modifiers: Mods = read(&params["mods"])?;
        let key = params["key"].as_str().unwrap_or_default();
        let place = |editor: &Self| {
            editor
                .state()
                .and_then(|state| state.selection.text.clone())
        };
        let before = place(self);
        let done = told(self.session.key(key, modifiers))?;
        if modifiers == Mods::default() && before == place(self) {
            self.leave_cell(key)?;
        }
        Ok(done)
    }

    fn leave_cell(&mut self, key: &str) -> Result<(), String> {
        let (down, right) = match key {
            "ArrowDown" => (1, 0),
            "ArrowUp" => (-1, 0),
            "ArrowRight" => (0, 1),
            "ArrowLeft" => (0, -1),
            _ => return Ok(()),
        };
        let Some(text) = self.state().and_then(|state| state.selection.text.clone()) else {
            return Ok(());
        };
        let Some((row, column)) = text.cell else {
            return Ok(());
        };
        let next = (
            row.checked_add_signed(down),
            column.checked_add_signed(right),
        );
        if let (Some(row), Some(column)) = next {
            let place = json!({ "id": text.shape, "cell": [row, column] });
            self.settled(|editor| told(editor.session.execute("text.edit", &place)))
                .ok();
        }
        Ok(())
    }

    fn tool(&mut self, params: &Value) -> Result<Value, String> {
        if params["cancel"].as_bool() == Some(true) {
            self.session.cancel_drag();
            return Ok(Value::Null);
        }
        let tool: ToolKind = read(&params["tool"])?;
        self.session.set_tool(tool);
        self.session.tool.sticky = params["keep"].as_bool() == Some(true);
        Ok(Value::Null)
    }

    fn signed(&mut self, params: &Value) -> Value {
        let name = params["name"].as_str().unwrap_or_default();
        self.session.prefs.author = name.chars().take(256).collect();
        Value::Null
    }

    fn together(&mut self, params: &Value) -> Result<Value, String> {
        let steps: Vec<(String, Value)> = read(&params["steps"])?;
        self.settled(|editor| {
            let mut last = Value::Null;
            for (id, step) in &steps {
                last = editor.run_alone(id, step)?["value"].take();
            }
            Ok(last)
        })
    }

    pub fn under(&self, x: f64, y: f64, tolerance: f64) -> Value {
        let at = Point::new(x, y);
        let Some(hit) = self.session.hit_test(at, tolerance) else {
            return Value::Null;
        };
        let turned = match hit {
            Hit::Resize { id, .. } => self
                .state()
                .and_then(|state| {
                    let shape = state.shape(id)?;
                    Some(deckcraft_engine::cmd::xfrm_of(&state.doc, &state.selection, shape).rot)
                })
                .unwrap_or_default(),
            _ => 0.0,
        };
        json!({ "hit": hit, "turned": turned })
    }
}
