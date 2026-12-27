import assert from "node:assert/strict";
import type { createServer } from "node:http";

export async function addressOf(server: ReturnType<typeof createServer>) {
  await new Promise<void>((listening) => {
    server.listen(0, "127.0.0.1", listening);
  });
  const address = server.address();
  assert.ok(address !== null && typeof address === "object");
  return `http://127.0.0.1:${address.port}/` as const;
}
