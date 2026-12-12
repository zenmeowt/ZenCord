#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ZoomConfig {
    step: u16,
    maximum: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ZoomError;

impl ZoomConfig {
    pub fn new(step: u16, maximum: u16) -> Result<Self, ZoomError> {
        if !(5..=50).contains(&step) || !(100..=400).contains(&maximum) {
            return Err(ZoomError);
        }
        Ok(Self { step, maximum })
    }
}

impl Default for ZoomConfig {
    fn default() -> Self {
        Self { step: 25, maximum: 400 }
    }
}

pub fn zoom(current: u16, steps: i16, config: ZoomConfig) -> u16 {
    let current = i32::from(current.clamp(100, config.maximum));
    let delta = i32::from(steps.clamp(-24, 24)) * i32::from(config.step);
    (current + delta).clamp(100, i32::from(config.maximum)) as u16
}

pub(crate) fn format_elapsed(ms: u64) -> String {
    let seconds = ms / 1000;
    let hours = seconds / 3600;
    let minutes = seconds / 60 % 60;
    let seconds = seconds % 60;
    if hours > 0 {
        format!("{hours:02}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes:02}:{seconds:02}")
    }
}

/// Labels are presentation-only, not a permission bitmask or grant.
pub(crate) fn visible_labels(labels: &[&str]) -> Vec<String> {
    let mut result = Vec::new();
    for label in labels.iter().take(128) {
        if label.is_empty() || label.chars().count() > 100 || label.chars().any(char::is_control) {
            continue;
        }
        result.push((*label).to_owned());
    }
    result.sort();
    result.dedup();
    result
}

pub(crate) fn valid_attachment_handle(id: &str) -> bool {
    !id.is_empty() && id.len() <= 64
        && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}
