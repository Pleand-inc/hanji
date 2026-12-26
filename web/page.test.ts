import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createServer } from "node:http";
import { join } from "node:path";
import { test } from "node:test";

import { FILES_OF_THE_REPOSITORY } from "hanji-web/files-of-a-test";
import { FOLDER_OF_THE_BUILD } from "hanji-web/folders";
import { BYTES_OF_THE_MODULE, drawingsOf } from "hanji-web/module-of-a-test";
import { chromium } from "playwright-core";
import * as z from "zod";

const PAGE = `<!doctype html><html lang="en"><title>drawings</title><script type="module">
import { drawings, initSync } from "/drawing.js";
const bytes = await (await fetch("/drawing_bg.wasm")).arrayBuffer();
const files = await (await fetch("/files.json")).json();
performance.clearResourceTimings();
initSync({ module: bytes });
const drawn = drawings(files.map(({ name }) => name), files.map(({ text }) => text));
const asked = performance.getEntriesByType("resource").map(({ name }) => name);
document.title = "drawn";
window.drawn = JSON.stringify({ asked, drawings: drawn });
</script></html>`;

const DRAWN = z.object({
  asked: z.array(z.string()),
  drawings: z.array(
    z.object({ name: z.string(), light: z.string(), dark: z.string() }),
  ),
});

const ANSWERS = new Map([
  ["/", { type: "text/html; charset=utf-8", body: Buffer.from(PAGE) }],
  [
    "/drawing.js",
    {
      type: "text/javascript",
      body: readFileSync(join(FOLDER_OF_THE_BUILD, "drawing.js")),
    },
  ],
  ["/drawing_bg.wasm", { type: "application/wasm", body: BYTES_OF_THE_MODULE }],
  [
    "/files.json",
    {
      type: "application/json",
      body: Buffer.from(JSON.stringify(FILES_OF_THE_REPOSITORY)),
    },
  ],
]);

async function addressOf(server: ReturnType<typeof createServer>) {
  await new Promise<void>((listening) => {
    server.listen(0, "127.0.0.1", listening);
  });
  const address = server.address();
  assert.ok(address !== null && typeof address === "object");
  return `http://127.0.0.1:${address.port}/` as const;
}

test("a page starts the module from bytes, gets the drawings of Node and asks the network for nothing", async () => {
  const server = createServer((request, response) => {
    const answer = ANSWERS.get(request.url ?? "");
    response.writeHead(answer === undefined ? 404 : 200, {
      "content-type": answer?.type ?? "text/plain",
    });
    response.end(answer?.body);
  });
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage();
    await page.goto(await addressOf(server));
    await page.waitForFunction('document.title === "drawn"');
    const { asked, drawings } = DRAWN.parse(
      JSON.parse(z.string().parse(await page.evaluate("window.drawn"))),
    );
    assert.deepEqual(asked, []);
    assert.deepEqual(drawings, drawingsOf(FILES_OF_THE_REPOSITORY));
  } finally {
    await browser.close();
    server.close();
  }
});
