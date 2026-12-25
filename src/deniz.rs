//! Deniz Destek: two builds of one source tree, chosen at compile time with `DENIZ_ROLE`.
//!
//! - `musteri`: sent to customers. Can only be connected to, never installs itself, and a
//!   session needs both the one-time password and a click on "Accept".
//! - `ana`: kept by the shop. Can only connect to others.
//!
//! The role is compiled in rather than read from a file so a customer build cannot be
//! switched into something else by placing a file next to it.

use serde_json::Value;
use std::collections::HashMap;

const ROLE: Option<&str> = option_env!("DENIZ_ROLE");

const MUSTERI: &str = include_str!("../deniz/musteri/ayar.json");
const ANA: &str = include_str!("../deniz/ana/ayar.json");

#[inline]
pub fn is_customer() -> bool {
    ROLE == Some("musteri")
}

/// Settings of this build. `None` for a build without a role, which stays stock RustDesk.
pub fn config() -> Option<HashMap<String, Value>> {
    let text = match ROLE? {
        "musteri" => MUSTERI,
        "ana" => ANA,
        // A typo must not silently produce an unrestricted client.
        other => panic!("unknown DENIZ_ROLE: {other}"),
    };
    Some(serde_json::from_str(text).expect("invalid embedded settings"))
}
