# LIB.NCP contracts

This repository holds no code and keeps no contract now. `README.md` records the retirement.

## History

At commit `69de5d4` the crate `apkaudio-ncp` held: `SRC/src/message.rs` (IS-12 wire types), `SRC/src/model.rs` (MS-05 object tree), `SRC/src/device.rs` (`NcpDevice::handle`), `SRC/src/self_test.rs` and `SRC/tests/protocol.rs`. It took JSON in and gave JSON out, with no socket.

## Standards it cited

AMWA IS-12 (NMOS Control Protocol) and MS-05 (control framework). Live work is in `PLUGIN.NMOS_CONTROL`.

## Names from the retirement record

`README.md` names the live module `PLUGIN.NMOS_CONTROL` and the Git tag form `sdk-v*` that a revived crate would use.

## Audit coverage

Read completely: `README.md` and the file list of the repository. The repository tracks no source, configuration or manifest.
Not read: the other pages in `Documentation/`. The source at commit `69de5d4` was not read; the history section above is not verified against it.
