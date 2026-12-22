#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub max_source_bytes: u64,
    pub max_parts: usize,
    pub max_part_bytes: u64,
    pub max_xml_bytes: u64,
    pub max_unpacked_bytes: u64,
    pub max_ratio: u64,
    pub max_xml_depth: usize,
    pub max_xml_nodes: usize,
    pub max_name_bytes: usize,
    pub max_model_bytes: u64,
}

impl Limits {
    pub const STANDARD: Self = Self {
        max_source_bytes: 64 * 1024 * 1024,
        max_parts: 4096,
        max_part_bytes: 128 * 1024 * 1024,
        max_xml_bytes: 48 * 1024 * 1024,
        max_unpacked_bytes: 512 * 1024 * 1024,
        max_ratio: 200,
        max_xml_depth: 128,
        max_xml_nodes: 4_000_000,
        max_name_bytes: 256,
        max_model_bytes: 96 * 1024 * 1024,
    };
}

impl Default for Limits {
    fn default() -> Self {
        Self::STANDARD
    }
}
