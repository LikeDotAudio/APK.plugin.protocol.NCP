# Principles — LIB.NCP

The principles `apkaudio-ncp` keeps, each pointed at the code that keeps it. Ecosystem rules are the monorepo's [Doctrine](../../../../../../Documentation/%F0%9F%8F%9BPhilosophy/Doctrine/readme.Doctrine.md) — in particular [Refusal over fabrication](../../../../../../Documentation/%F0%9F%8F%9BPhilosophy/Doctrine/readme.Refusal%20over%20fabrication.md) — and the [Bare Metal golden rules](../../../../../../Documentation/%F0%9F%8F%9BPhilosophy/Bare%20Metal/goldenrule.md); cited, not copied.

## Kept

1. **The model and the sockets are different artefacts.** `serde` + `serde_json` and nothing else, so the crate builds for `wasm32-unknown-unknown` unchanged; a `std::net` or `tokio` line here is a defect. — `SRC/Cargo.toml` (dependency comment), `SRC/src/lib.rs:14–17`. Checked 2026-10-30: `cargo build -p apkaudio-ncp --target wasm32-unknown-unknown` finishes.
2. **JSON in, JSON out.** The whole public surface is `NcpDevice::handle(&str) -> String` and `take_notifications() -> Option<String>`; notifications are queued, not pushed, because a push needs the host's connection list. — `SRC/src/device.rs:12–23`, `handle` (`device.rs:60`), `take_notifications` (`device.rs:90`).
3. **Every message gets an answer.** Unparseable JSON, an out-of-range `messageType`, a device-only message type and a handle outside the schema all come back as an IS-12 Error (messageType 5), never a panic or an empty string. — `handle` (`device.rs:60–87`); `SRC/tests/protocol.rs` `invalid_json_comes_back_as_an_error_message_not_a_panic` and its three neighbours.
4. **Refuse, don't clamp or coerce.** A Gain outside its constraint, a Set of the wrong type and a Set on a read-only property are refused with a status. — `tests/protocol.rs` `a_gain_outside_its_constraint_is_refused_and_not_clamped`, `a_set_of_the_wrong_type_is_refused_rather_than_coerced`, `a_set_on_a_read_only_property_is_refused`.
5. **Cite or mark** (refusal over fabrication). Every IS-12 message shape and range in `message.rs` names the harvested schema it came from (`PODS/POD.THIN/Softapps/CAPTURE/CAPTURE.WebScraper/scrapes/specs-amwa-tv-is-12-MD/`); MS-05-02 class/property IDs and `NcMethodStatus` values, which are not in the tree, are marked uncheckable rather than presented as verified. — `SRC/src/lib.rs:23–33`, `SRC/src/model.rs`, `METHOD_GET_MEMBER_DESCRIPTORS` marked `UNCITED` (`device.rs:30–32`).
6. **A pure function owns no clock.** No registry, no mDNS, no time. — `SRC/src/lib.rs:14–17`.

## Where the code falls short

- **A model with no host** (LOOSE-ncp, open). No crate depends on `apkaudio-ncp`; the WebSocket server and the browser WASM host PLAN-317.01 describes do not exist, so principle 1 is kept for a consumer nobody has written. Whether to build a host or retire the crate is the owner's call.
- **No `config.ini`, so no section check.** Unlike the other libraries, the self test records only `landing_spots_build` and two model checks (`SRC/src/self_test.rs`). That is correct for a crate with no bus surface; the comments said otherwise until 2026-10-30.
