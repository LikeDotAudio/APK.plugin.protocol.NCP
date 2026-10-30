# Architecture — LIB.NCP

`apkaudio-ncp` is the MS-05 device model behind NMOS IS-12 (NCP), as a pure Rust library in the plugin workspace `PODS/POD.THICK/DISCOVERY.Engine/SRC/Cargo.toml`. No container, no `config.ini`, no bus surface.

## Using it

```rust
let mut device = apkaudio_ncp::NcpDevice::new();      // the APK.audio model, below
let reply: String = device.handle(r#"{"messageType":0,"commands":[
    {"handle":1,"oid":4,"methodId":{"level":1,"index":1},"arguments":{"id":{"level":4,"index":1}}}]}"#);
if let Some(notification) = device.take_notifications() { /* send to subscribers */ }
```

A host (none exists yet) would own the WebSocket, hand each frame's text to `handle`, send the reply, and drain `take_notifications` to every subscribed connection.

## Inside

| File | Role |
|---|---|
| `SRC/src/message.rs` | IS-12 v1.0.1 wire types: `MessageType` (Command 0 … Error 5), `MethodStatus`, `ElementId`, `Command`/`CommandMessage`, responses, `Notification`, subscriptions, `ErrorMessage`; each field and range cited to the harvested schema |
| `SRC/src/model.rs` | `DeviceModel::apk_audio()` — OID 1 root block, 2 `DeviceManager`, 3 `ClassManager`, 4 `Gain` (`setPoint` −100…+20 dB), 5 `Mute`; `Member`, `PropertySlot`, `Constraint`; `member_descriptors`, `control_classes` |
| `SRC/src/device.rs` | `NcpDevice` — parses the base message, routes Command (0) and Subscription (3), runs Get (1m1), Set (1m2) and GetMemberDescriptors (2m1), queues `PropertyChanged` (1e1) for subscribed OIDs |
| `SRC/src/self_test.rs` | `MODULE = "ncp"`; landing spots, the model builds, a malformed command is answered |
| `SRC/tests/protocol.rs` | 26 protocol tests: getter/setter, handles, members, class catalogue, constraints, errors, subscriptions |

## Data flow of one command

`handle(text)` → `BaseMessage` parse (fail → Error 5) → by `messageType`: Command → `CommandMessage` parse → per command: handle range check, OID lookup (`BadOid`), method dispatch (unknown → `NotImplemented`) → one `CommandResponse` (messageType 1) with a result per handle. A successful Set on a subscribed OID pushes a `PropertyChanged` into the pending list that `take_notifications` drains.
