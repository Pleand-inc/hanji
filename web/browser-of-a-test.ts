import { readFileSync } from "node:fs";
import { createServer } from "node:http";
import { join } from "node:path";
import { after, before } from "node:test";

import { FOLDER_OF_THE_LANDING } from "hanji-web/folders";
import { addressOf } from "hanji-web/server-of-a-test";
import {
  type Browser,
  type BrowserContextOptions,
  chromium,
  type Page,
} from "playwright-core";

const BUILT_PAGE = readFileSync(
  join(FOLDER_OF_THE_LANDING, "index.html"),
  "utf8",
);

export interface Visit extends BrowserContextOptions {
  body?: string;
  policy?: string;
  refusesTheClipboard?: boolean;
}

function refuseEachWayIntoTheClipboard() {
  navigator.clipboard.writeText = () =>
    Promise.reject(new DOMException("refused", "NotAllowedError"));
  document.execCommand = () => false;
}

export class BrowserOfATest {
  readonly asked = new Array<string>();
  private browser: Browser | undefined;
  private address = "";
  private readonly served = new Array<Pick<Visit, "body" | "policy">>();
  private readonly server = createServer((request, response) => {
    const path = request.url ?? "";
    this.asked.push(path);
    const answer = this.served[Number(path.slice(1))];
    if (answer === undefined) {
      response.writeHead(404).end();
      return;
    }
    const { body = BUILT_PAGE, policy } = answer;
    if (policy !== undefined) {
      response.setHeader("content-security-policy", policy);
    }
    response.setHeader("content-type", "text/html; charset=utf-8").end(body);
  });

  constructor() {
    before(async () => {
      this.browser = await chromium.launch();
      this.address = await addressOf(this.server);
    });
    after(async () => {
      await this.browser?.close();
      this.server.close();
    });
  }

  async open(visit: Visit, look: (page: Page) => Promise<void>) {
    if (this.browser === undefined) throw new Error("no browser was started");
    const { body, policy, refusesTheClipboard, ...options } = visit;
    const place = this.served.push({ body, policy }) - 1;
    const context = await this.browser.newContext({
      viewport: { width: 1440, height: 900 },
      permissions: ["clipboard-read", "clipboard-write"],
      ...options,
    });
    try {
      if (refusesTheClipboard === true) {
        await context.addInitScript(refuseEachWayIntoTheClipboard);
      }
      const page = await context.newPage();
      await page.goto(`${this.address}${place}`);
      await look(page);
    } finally {
      await context.close();
    }
  }
}
