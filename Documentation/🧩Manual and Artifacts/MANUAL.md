# LIB.NCP manual

This manual uses ASD-STE100 Simplified Technical English.

## Purpose

LIB.NCP is retired. Its retirement date is 2026-10-30. The repository holds no code. You cannot install it or start it.

It was a Rust model of NMOS IS-12 (NCP) and MS-05. No program used it.

## Before you start

- For NMOS control on the bus, use `PLUGIN.NMOS_CONTROL` in the discovery engine.
- To read the old source, you must have this Git repository with its history.

## Read the old source

1. Open a terminal in the repository.
2. Run `git ls-tree -r --name-only 69de5d4 -- SRC` to list the files.
3. Run `git show 69de5d4:SRC/src/lib.rs` to read one file.

CAUTION: Do not run `git checkout` in a shared working tree. Copy files into a new clone.

## What the last source held

This picture shows the files of the last source commit.

![The files of commit 69de5d4, the last source of LIB.NCP](../%F0%9F%93%B8Shots/last-source.png)

*Output of `git ls-tree -r --name-only 69de5d4 -- SRC README.md`.*

## Bring it back

1. Write the host program first. A model with no host is the reason for the retirement.
2. Restore `SRC/` from commit `69de5d4` in a new branch.
3. Make the crate standalone, as `LIB.MAC_LOOKUP` is.

## Troubleshooting

| Problem | Cause | Action |
|---|---|---|
| A build asks for `apkaudio-ncp`. | An old manifest names it. | Remove the dependency. |
| The folder has no `SRC/`. | The crate is retired. | This is correct. |

## Limits

- The repository gives no function to any running program.
