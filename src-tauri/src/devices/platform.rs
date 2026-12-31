use serde::{Deserialize, Serialize};

/// The phone systems Duoview is planned for, on equal terms.
///
/// Keep in sync with `PhonePlatform` in `src/types/device.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PhonePlatform {
    Ios,
    Android,
}
