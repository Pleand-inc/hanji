# Open hanji with a landing

## Why

hanji has no page on the web. A developer who heard the name finds the repository, whose `README.md` starts with the checks of the specs and is written for the people who change hanji.

- What hanji looks like is shown nowhere outside the app.
- The way to get it is spread over the code. There is no release, and `README.md` gives one command. On a Mac that never built hanji that command ends with an error, because the build signs with a certificate that has to be made first, and `README.md` names neither the certificate nor Git, Node and the compiler of Swift that the build needs.

## What Changes

- **One page, the landing of hanji**. It says what hanji is, shows its window, says what it does and how to get it. It has no sign-in, no form and no field.
- **The page speaks English**, because the repository is public with a `README.md` in English, and a developer who does not read Korean reads the page. The window on it stays as the app draws it, so the words inside the drawing are Korean, and the caption under the window says what the drawing shows. A page in Korean, as the app speaks, was rejected: a developer who does not read Korean would read neither the page nor the drawing.
- **The window on the page is the drawing of the app.** The build of the page builds the module of `web/` from the sources of the checkout, runs it, and writes the example `창/좁은 창`, light and dark, into the page. The page loads no module.
- **The look of hanji.** The colours of the page are those of `tokens.scm` and of the terminals, and the page is light or dark as the device is. The outline of the focus is in the colour of the text, so that it stands out from its ground.
- **It asks no other host for anything**: no font, no script, no picture and no tracker. It is read whole with scripts off. The one script copies the commands.
- **The way to get hanji that works today**: the address of the source, what the build needs, Git among it, and the commands from the clone to `Hanji.app`, in a block that a button copies. One of them makes the certificate.
- **`README.md` gives the same needs and the same commands**, so that the two say one thing.
- **`pnpm run landing:build`** writes the folder to serve, `web/landing/out`, which holds one file.

The page is made to be served at `https://hanji.salesmaker.co.kr/`, and names that address as its own.

## What it costs

- The page says what hanji does and how it is built. A change of either has to change the page too. Tests hold the needs, the commands and the window to the code, and nothing holds the other sentences to the specs.
- The first release makes the section on getting hanji wrong until it is rewritten.
- The build of the page needs what the build of the module needs, rustup among it, though the page itself is one file of text.
- The window on the page shows an empty terminal and no drawer.

## What stays out

- The record of `hanji.salesmaker.co.kr`, the project of a host and a deployment. They are settings of services outside the repository. The unit ends with a folder that any host of static files serves.
- A release of hanji and a file to download.
- A page in Korean, and any second page.
- An example of the window that also shows the drawer of the shell.
- The reach from another computer. A build by the commands of the page sets no relay, and reaches no other device.
- A description and a picture for a link to the page that is shared.

## What was tried

A page with the two documents of the example in two frames was opened in Chromium without a window, with scripts on and off, light and dark, in windows 320 and 1280 pixels wide. Each time the frame of the appearance was shown, scaled to the width of its place, and the page did not scroll sideways. The two documents have 17,464 bytes together, and the module that draws them 910,390. Safari and Firefox were not tried.

## Capabilities

### New Capabilities

- `landing`: the folder that the build writes, the words of the page, its window, its look, what it asks for, and the copying of the commands.

### Modified Capabilities

None.

## Impact

- `web/`: the parts of the page in `web/landing/`, the script that builds it, the script that copies the commands, and the tests in Node and in Chromium. The module and what it gives stay as they are.
- `package.json` and `web/package.json`: the command `landing:build`. `pnpm run web:test` also builds the page and tests it, and one of its tests takes the package `hanji-bundle` of the workspace, which `pnpm-lock.yaml` names.
- `.gitignore`: the folder `web/landing/out`.
- `README.md`: what the build of the app needs, its commands, and the build of the page.
- `bundle/`, `crates/`, `swift/`, `relay/` and `configuration/`: nothing changes.
