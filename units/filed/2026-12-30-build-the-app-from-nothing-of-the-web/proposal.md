# The app is built from nothing of the web

## Why

The spec `web-drawing` says that who builds the app needs nothing of the build for the web, and shows it by the lock file of the app: no package for the web stands in it. That lock file now names five such packages. No build of the app takes them.

Cargo locks what a package needs on every system, and not only on those for which hanji is built. The holder on Windows takes `keepawake`, which keeps the computer awake. That package takes `zbus` on Linux, `zbus` takes `uuid`, and `uuid` takes `js-sys` and `wasm-bindgen` on the web. The check fails, though the promise holds.

## What Changes

- **The requirement speaks of what the app is built from**, on macOS and on Windows, its tests included. It no longer speaks of the names in the lock file of the app.
- **The check asks Cargo** for the packages of the app on each of the two systems, and no longer reads the lock file of the app.

## What stays as it is

- The lock file of `web/` holds the packages that the build for the web takes.
- No file outside `web/` asks for a target for the web, and the workspace of the app leaves `web/` out.

## Capabilities

### Modified Capabilities

- `web-drawing`

## Impact

- `web/packages.test.ts`.
