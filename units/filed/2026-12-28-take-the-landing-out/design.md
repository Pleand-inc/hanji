# Design

## Context

The commit `fbe5c1a`, "feat(web): open hanji with a landing", added the landing with the unit `2026-12-27-open-hanji-with-a-landing`. It also moved helpers of the tests of `web/` into files of their own, where the page and its tests use them too, and wrote the section "Building the app" of `README.md` anew.

`web/drawing.test.ts` is the one file of that commit outside `specs/` and `units/` that changed after it, up to `d12bf2d`.

## Decisions

### The landing goes out of this repository

The page, its build, its tests and its spec go together.

- Reason: the landing is built and served outside this repository, and the page of this one is deployed nowhere. While it stays, each change of what hanji does or of how it is built has to change a page that nobody opens.
- Cost: nobody can build a page of hanji from this repository alone.

### The other tests of `web/` keep the helpers that the landing gave them

`web/configuration-files.ts`, `web/started-module.ts`, `web/failure-of-a-test.ts` and `web/server-of-a-test.ts` stay under their names, and the tests that import them do not change.

- Reason: `web/drawing.test.ts`, `web/built-files.test.ts` and `web/page.test.ts` import them, and `web/drawing.test.ts` changed after the landing.
- Rejected: the helpers as they were before, in `web/module-of-a-test.ts`, `web/files-of-a-test.ts` and `web/page.test.ts`. It changes each of these tests again, and none of them would show anything else.
- Cost: `configuration-files.ts` and `started-module.ts` have names without `-of-a-test`, though tests alone use them.

### The README keeps how the app is built

The section "Building the app" stays word for word. The section "The landing" goes, and the paragraph on `pnpm run web:test` is again the one from before.

- Reason: the section on the build speaks of the app and not of the page. The one from before named one command, which ends with an error on a Mac whose keychain holds no certificate of hanji, and named neither Git, Node nor the compiler for Swift.
- Rejected: an address of the landing in place of the section. `https://hanji.salesmaker.co.kr/` answered with 404 on 2026-12-28.

### No requirement holds the section on the build to the code

The requirements that held the section "Building the app" go with the page: "The page names what the build of the app needs", "The README says how to build the app as the page does" and "The commands of the page build the app". The unit adds none in their place.

- Reason: each of the three states what the page says, and the README only as the page does. Without the page they have no subject. A requirement on the README alone is a new behavior of the repository, and this unit removes.
- Accepted: when `package.json` asks for another Node, or the build starts one more program, no test fails and the README is wrong until a reader meets it, as it was before the landing.
- Rejected: a requirement of `window` that the guide of the repository says how the bundle is built, beside "The guide says how the state of the comparison is reached", with the tests "The needs and `package.json`" and "The needs and the programs that the build starts" of `web/landing.test.ts` moved into `bundle/`. It is a change of its own, with a proposal of its own.

### The folder of the spec goes in the commit that files the unit

The delta removes each of the 42 requirements. After `spec-units apply`, `git rm -r -f specs/landing` takes the folder out, and both go into one commit.

- Reason: `spec-units apply` writes the main spec that is left and deletes none (`writes` in `spec-units/src/apply.rs`), so it leaves a `spec.md` with a title, a purpose and no requirement. `spec-units check` passes with that file and without it, and tells nobody that it was left. `-f` is needed because `apply` changed the file and did not commit it. A trial with this delta in a clone gave each of these results.
- Rejected: the folder removed before `apply`. `check` then refuses the delta, because the main spec does not hold what it removes (`remove` in `spec-units/src/plan.rs`).
- Rejected: the emptied file kept. It would describe a page that the repository does not hold.

### No other spec changes

- Reason: a search of `specs/` for `landing` and for the address of the page finds the spec `landing` alone. `web-drawing` says what the module gives to any caller, and the page was one caller. The colours, the radius and the example `창/좁은 창` that the page took are ruled by `design-tokens` and shipped in `configuration/`, and neither names the page.

### The filed unit of the landing stays

`units/filed/2026-12-27-open-hanji-with-a-landing/` does not change.

- Reason: a filed unit is the record of a change that was made. `spec-units` reads none of them, by the requirement "Specs and units have fixed places" of its spec `layout`.

## Each file of the landing

What becomes of each file that `fbe5c1a` added or changed.

| File | What the unit does | Why |
| --- | --- | --- |
| `web/landing/page.html`, `web/landing/look.css`, `web/landing/icon.png` | Removes it | A part of the page |
| `web/landing.ts`, `web/writing-the-landing.ts`, `web/build-landing.ts`, `web/copy-the-commands.ts` | Removes it | The build of the page and its script. Nothing else imports them |
| `web/landing.test.ts`, `web/landing-in-a-browser.test.ts` | Removes it | The tests of the page |
| `web/browser-of-a-test.ts`, `web/colors-of-a-test.ts`, `web/words-of-a-test.ts` | Removes it | Only the two tests of the page import them |
| `specs/landing/spec.md` | Removes it when the unit is filed | "The folder of the spec goes in the commit that files the unit" |
| `.gitignore`, `package.json`, `pnpm-lock.yaml`, `web/folders.ts`, `web/package.json` | Puts back what it was before | Each line that the commit added there serves the page: the ignored folder, the command `landing:build`, its step in `test`, the two folders of the page, and the package `hanji-bundle`, which `web/landing.test.ts` alone imports |
| `README.md` | Puts back the paragraph on `web:test`, removes the section "The landing", and leaves the section "Building the app" | "The README keeps how the app is built" |
| `web/configuration-files.ts` | Leaves it | `app-of-a-test.ts`, `files-of-a-test.ts`, `started-module.ts`, `drawing.test.ts` and `page.test.ts` import it |
| `web/started-module.ts`, which was `web/module-of-a-test.ts` | Leaves it | `drawing.test.ts`, `built-files.test.ts` and `page.test.ts` import it |
| `web/failure-of-a-test.ts` | Leaves it | `drawing.test.ts` imports it |
| `web/server-of-a-test.ts` | Leaves it | `page.test.ts` imports it |
| `web/app-of-a-test.ts`, `web/files-of-a-test.ts`, `web/built-files.test.ts`, `web/drawing.test.ts`, `web/page.test.ts` | Leaves it | The commit moved helpers out of them or changed their imports, and the helpers stay where they are now |
| `units/filed/2026-12-27-open-hanji-with-a-landing/` | Leaves it | "The filed unit of the landing stays" |

`playwright-core` stays in `web/package.json`: `web/page.test.ts` opens a page in Chromium with it.

## What a reader of the repository loses and keeps

| Thing | Lost | Kept |
| --- | --- | --- |
| Commands | `pnpm run landing:build` | `pnpm run web:build`, and `pnpm run web:test`, which builds and tests the module alone |
| `README.md` | How the page is built, where its parts are and the address that it was made for | What the build of the app needs, its five commands and what they do |
| The icon | The picture of 84 by 84 pixels in `web/landing/icon.png` | `bundle/icon.png`, of 1,024 by 1,024 pixels. `sips --resampleWidth 84` made the small file from it again, byte for byte, on 2026-12-28 |
| What the specs promise | The page, that the needs in `README.md` are those of the build, and that its commands build the app | What the build of the bundle does, in `window`, and what the module gives, in `web-drawing` |

## How the removal is checked

The delta adds and modifies no requirement, so no scenario shows the removal. These commands do, on the branch before the unit is filed:

| Command | What it has to give |
| --- | --- |
| `git grep -il landing -- . ':!units' ':!specs/landing'` | Nothing |
| `pnpm install --frozen-lockfile` | It ends with 0, so the lock file fits `web/package.json` |
| `pnpm run web:test` | It ends with 0. The tests of `web-drawing` show that the module and the helpers that stay work |
| `pnpm --filter hanji-web run typecheck`, `pnpm run lint`, `pnpm run format:check` and `pnpm run comments:check` | Each ends with 0 |

After the unit is filed, `ls specs/landing` finds no folder, and `pnpm run specs:check` ends with 0.

## The questions of the design levels

This unit touches the levels code and architecture. It changes no screen of the app.

| Level | Question | Answer |
| --- | --- | --- |
| Code | Is the responsibility of a module clear? | The modules that stay do what they did. No function is added |
| Architecture | Do the dependencies point in the intended direction? | The page took the module, and nothing takes the page. `web/` depends on `bundle/` no longer |
| Architecture | What is compatible and what changed? | `web/out` holds the same files. `landing:build` is gone, and nothing in the repository calls it |

## Risks

- A checkout that built the page keeps `web/landing/out`. Without its line in `.gitignore`, git shows that folder as untracked until it is deleted by hand.

## Not verified

- The tests of `web/` were not run before the removal. That 88 tests go, 18 of `web/landing.test.ts` and 70 of `web/landing-in-a-browser.test.ts`, was counted by reading those two files, and the 22 that stay were run after the removal.
- The commands of the section "How the removal is checked" ran on a Mac with an Apple processor. No other computer ran them before the push.

## Scenario review

No run searched the delta. It removes 42 requirements and adds and modifies none, so it holds no sentence and no scenario to search: 0 requirements and 0 scenarios were searched, and 0 clauses, 0 clauses not shown and 0 behaviors were returned.

Ended: 2026-12-28T06:54:49Z

Cut:

- Nothing was cut. The delta holds the section of removed requirements alone, with the headings of the 42 requirements of `specs/landing/spec.md`, and no sentence and no scenario.

Added:

none

Asked:

none

Dropped:

none

Not searched: none
