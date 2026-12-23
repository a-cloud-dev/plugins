use std::collections::BTreeMap;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldType {
    Text,
    CheckBox,
    RadioButton,
    ComboBox,
    ListBox,
    Button,
    Signature,
}

pub const DISPLAY_VISIBLE: i32 = 0;

pub const DISPLAY_HIDDEN: i32 = 1;

pub const DISPLAY_NO_PRINT: i32 = 2;

pub const DISPLAY_NO_VIEW: i32 = 3;

#[derive(Clone, Debug, PartialEq)]
pub struct FieldState {
    pub name: String,
    pub object_id: Option<u64>,
    pub instance_id: u64,
    pub kind: FieldType,
    pub value: Vec<String>,
    pub default: Vec<String>,
    pub default_known: bool,
    pub readonly: bool,
    pub required: bool,
    pub display: i32,
    pub options: Vec<(String, String)>,
    pub char_limit: Option<usize>,
    pub text_color: Option<Arc<[String]>>,
    pub fill_color: Option<Arc<[String]>>,
    pub caption: Option<String>,
    pub caption_written: bool,
    pub rect: Option<[f64; 4]>,
    pub page_rotation: i64,
    pub page_crop: [f64; 4],
    pub stroke_color: Option<Arc<[String]>>,
    pub text_size: f64,
    pub line_width: f64,
    pub border_style: String,
    pub user_name: String,
    pub icon: Option<u64>,
    pub caption_mixed: bool,
    pub icon_mixed: bool,
    pub icon_written: bool,
    pub actions: Vec<(String, String)>,
}

impl FieldState {
    pub fn new(name: impl Into<String>, kind: FieldType, value: Vec<String>) -> FieldState {
        FieldState {
            name: name.into(),
            object_id: None,
            instance_id: 0,
            kind,
            value,
            default: Vec::new(),
            default_known: true,
            readonly: false,
            required: false,
            display: DISPLAY_VISIBLE,
            options: Vec::new(),
            char_limit: None,
            text_color: None,
            fill_color: None,
            caption: None,
            caption_written: false,
            rect: None,
            page_rotation: 0,
            page_crop: [0.0; 4],
            stroke_color: None,
            text_size: 0.0,
            line_width: 1.0,
            border_style: "solid".into(),
            user_name: String::new(),
            icon: None,
            caption_mixed: false,
            icon_mixed: false,
            icon_written: false,
            actions: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Event {
    pub name: String,
    pub kind: String,
    pub target: Option<String>,
    pub target_id: Option<u64>,
    pub value: String,
    pub change: String,
    pub will_commit: bool,
}

impl Event {
    pub fn field(name: &str, target: &str, value: &str) -> Event {
        Event {
            name: name.into(),
            kind: "Field".into(),
            target: Some(target.into()),
            target_id: None,
            value: value.into(),
            change: String::new(),
            will_commit: true,
        }
    }

    pub fn doc(name: &str) -> Event {
        Event {
            name: name.into(),
            kind: "Doc".into(),
            target: None,
            target_id: None,
            value: String::new(),
            change: String::new(),
            will_commit: false,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DocInfo {
    pub icon_epoch: u64,
    pub icon_versions: Arc<BTreeMap<u64, u64>>,
    pub file_name: String,
    pub num_pages: usize,
    pub page: usize,
    pub info: Vec<(String, String)>,
    pub page_boxes: Vec<[[f64; 4]; 5]>,
    pub page_rotations: Vec<i64>,
    pub xfa: bool,
    pub templates: Vec<(String, bool)>,
    pub zoom: f64,
    pub runtime_highlight: bool,
    pub layers: Vec<Layer>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Layer {
    pub name: String,
    pub on: bool,
    pub initial: bool,
}

pub fn rotate_rect(
    [x0, y0, x1, y1]: [f64; 4],
    [cx0, cy0, cx1, cy1]: [f64; 4],
    rotation: i64,
) -> [f64; 4] {
    match rotation.rem_euclid(360) {
        90 => [y0 - cy0, cx1 - x0, y1 - cy0, cx1 - x1],
        180 => [cx1 - x1, cy1 - y0, cx1 - x0, cy1 - y1],
        270 => [cy1 - y1, x1 - cx0, cy1 - y0, x0 - cx0],
        _ => [x0 - cx0, y1 - cy0, x1 - cx0, y0 - cy0],
    }
}

pub fn unrotate_rect(
    [l, t, r, b]: [f64; 4],
    [cx0, cy0, cx1, cy1]: [f64; 4],
    rotation: i64,
) -> [f64; 4] {
    match rotation.rem_euclid(360) {
        90 => [cx1 - t, cy0 + l, cx1 - b, cy0 + r],
        180 => [cx1 - r, cy1 - t, cx1 - l, cy1 - b],
        270 => [cx0 + b, cy1 - r, cx0 + t, cy1 - l],
        _ => [l + cx0, b + cy0, r + cx0, t + cy0],
    }
}
