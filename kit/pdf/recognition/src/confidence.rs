#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ConfidenceBand {
    Low,
    Medium,
    High,
}

impl ConfidenceBand {
    pub fn legend(self) -> &'static str {
        match self {
            ConfidenceBand::High => "HIGH (>= 90%)",
            ConfidenceBand::Medium => "MEDIUM (70-89%)",
            ConfidenceBand::Low => "LOW (< 70%)",
        }
    }
}

pub fn band_for(confidence: f32) -> ConfidenceBand {
    if confidence >= 90.0 {
        ConfidenceBand::High
    } else if confidence >= 70.0 {
        ConfidenceBand::Medium
    } else {
        ConfidenceBand::Low
    }
}

pub fn low_confidence(confidence: f32, threshold: f32) -> bool {
    (0.0..=threshold).contains(&confidence)
}

pub fn is_suspect(confidence: Option<f32>) -> bool {
    confidence.is_some_and(|c| band_for(c) == ConfidenceBand::Low)
}
