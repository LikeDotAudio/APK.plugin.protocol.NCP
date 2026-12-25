# LIB.NCP contracts

This repository holds no code and keeps no contract now. `README.md` records the retirement.

## History

At commit `69de5d4` the crate `apkaudio-ncp` held: `SRC/src/message.rs` (IS-12 wire types), `SRC/src/model.rs` (MS-05 object tree), `SRC/src/device.rs` (`NcpDevice::handle`), `SRC/src/self_test.rs` and `SRC/tests/protocol.rs`. It took JSON in and gave JSON out, with no socket.

## Standards it cited

AMWA IS-12 (NMOS Control Protocol) and MS-05 (control framework). Live work is in `PLUGIN.NMOS_CONTROL`.
