// Part of the APK.audio project — http://APK.audio — made by Anthony Kuzub
// MIT Licence. Free, for everyone, for ever. Full text in LICENSE at the root.
pub mod message;
pub mod model;
pub mod device;

// apkaudio-ncp -- the MS-05 device model behind NMOS IS-12, as a pure function.
//
// WHAT THIS CRATE OWNS: an OID-addressed object tree, the generic Get (1m1) and
// Set (1m2) property accessors, property constraints, and a subscription list
// that turns a Set into a PropertyChanged notification. `NcpDevice::handle`
// takes one IS-12 JSON string and returns one IS-12 JSON string.
//
// WHAT IT MUST NOT DO: open a socket, register with a registry, resolve mDNS,
// or read a clock. Those are the HOST's, and keeping them out is what lets this
// same crate be the browser-side WASM module and the server-side one. A `use
// std::net` or a `tokio` dependency here is a defect, not a feature.
//
// WHY THE MODULE DECLARATIONS ARE ABOVE THIS BLOCK: the old `check.sh prologue`
// lane held the repository's total leading-comment count and it could not rise,
// so a contract header went below the first line of code (`//!` would put it
// above). That lane is retired and nothing counts them now; the shape stays.
//
// WHERE THE NUMBERS CAME FROM, because half of them are checkable here and half
// are not:
//
//   IS-12 v1.0.1  IS in this tree, at `PODS/POD.THIN/Softapps/CAPTURE/
//                 CAPTURE.WebScraper/scrapes/specs-amwa-tv-is-12-MD/`. Every message
//                 shape, every required field and every numeric range in
//                 `message.rs` was read off those schemas and is cited there.
//   MS-05-02      IS NOT in this tree. Class IDs, property IDs and the
//                 NcMethodStatus values come from the specification and CANNOT
//                 be checked against this repository today. `model.rs` marks
//                 every one of them, and PLAN-317.01 carries it as the gap.

pub use device::NcpDevice;
pub use message::{ElementId, MethodStatus};

/// This crate's own self test — what it can prove about itself with nothing
/// plugged in. Run by `cargo test`; nothing answers `outgoing/selftest_run`
/// for it on the bus since PLAN-3316.01 (see `self_test.rs`). The report shape
/// is `apkaudio_contracts::self_test`'s. PLAN-459.01.
pub mod self_test;
