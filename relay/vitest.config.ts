import { readFileSync } from "node:fs";

import { cloudflareTest } from "@cloudflare/vitest-plugin";
import {
  countOfFounders,
  drawnFounders,
  listOf,
} from "hanji-relay/tests/founders";
import { defineConfig } from "vitest/config";

const founders = await drawnFounders(countOfFounders.of(60));

const CASES = new URL("../crates/hanji-trust/tests/cases/", import.meta.url);

export default defineConfig({
  plugins: [
    cloudflareTest({
      wrangler: { configPath: "./wrangler.jsonc" },
      miniflare: {
        bindings: {
          FOUNDERS: founders,
          LISTED_GROUPS: await listOf(founders),
          CASES_OF_MEMBERS: readFileSync(new URL("members.txt", CASES), "utf8"),
          CASES_OF_SIGNATURES: readFileSync(
            new URL("wycheproof.txt", CASES),
            "utf8",
          ),
        },
      },
    }),
  ],
  test: { include: ["tests/**/*.test.ts"], testTimeout: 60_000 },
});
