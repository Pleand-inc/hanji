# Take the landing out

## Why

The landing of hanji is built and served outside this repository. The page that this repository builds, `web/landing/out/index.html`, is deployed nowhere.

- A change of what hanji does, or of how it is built, still has to change that page, and `pnpm run web:test` still builds and tests it.
- `README.md` sends a reader to the build of a page that is not the one on the web.

## What Changes

- The page, its styles, its icon, the scripts that build it and its tests go, and with them the command `pnpm run landing:build`.
- The spec `landing` goes, with each of its 42 requirements.
- `README.md` loses the section "The landing", and says of `pnpm run web:test` again that it builds and tests the module. It names no address of a landing.
- `README.md` keeps the section "Building the app", with the needs and the five commands that the unit of the landing wrote.
- The module of `web/`, the command `web:build` and what the module gives stay as they are, and so do the helpers that the other tests of `web/` use.

## What it costs

- Nobody can build a page of hanji from this repository alone.
- No test holds the needs and the commands in `README.md` to `package.json` and to `bundle/`. The tests of the landing did.

## What stays out

- The landing that is served, and its address.
- The module of `web/` and the spec `web-drawing`.
- An address of the landing in `README.md`. `https://hanji.salesmaker.co.kr/` answered with 404 on 2026-12-28.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

None.

### Removed Capabilities

- `landing`: the whole spec.

## Impact

- `web/`: 12 files go, and `web/folders.ts` and `web/package.json` are again what they were before the landing.
- `package.json`, `pnpm-lock.yaml` and `.gitignore`: the lines of the landing go.
- `README.md`: the section "The landing" and one sentence on `web:test`.
- `specs/landing/`: the folder goes in the commit that files this unit.
- `bundle/`, `crates/`, `swift/`, `relay/` and `configuration/`: nothing changes.
