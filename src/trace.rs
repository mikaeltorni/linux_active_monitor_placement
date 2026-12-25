//! Optional function tracing on stderr, enabled with `AMP_DEBUG=1`.

use std::fmt::Debug;

/// Print one trace line when tracing is enabled.
///
/// Parameters: `label` - function name and direction; `value` - parameters or result to show.
/// Returns: nothing.
pub fn trace(label: &str, value: &dyn Debug) {
    if std::env::var_os("AMP_DEBUG").is_some_and(|flag| flag == "1") {
        eprintln!("{label}: {value:?}");
    }
}
