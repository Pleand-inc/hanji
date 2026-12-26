import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";

import {
  FOLDER_OF_CARGO,
  FOLDER_OF_THE_BUILD,
  REPOSITORY,
} from "hanji-web/folders";
import { BYTES_OF_THE_MODULE } from "hanji-web/module-of-a-test";

const JAVASCRIPT_OF_THE_MODULE = "./drawing_bg.js";

const NUMBER_AT_THE_END_OF_A_NAME = /_[0-9a-f]{16}$/u;

const WHAT_EACH_IMPORT_DOES = {
  __wbg_Error: "const ret = Error(getStringFromWasm0(arg0, arg1));",
  __wbg___wbindgen_string_get:
    "const ret = typeof(obj) === 'string' ? obj : undefined;",
  __wbg___wbindgen_throw: "throw new Error(getStringFromWasm0(arg0, arg1));",
  __wbg_fromEntries: "const ret = Object.fromEntries(arg0);",
  __wbg_new: "const ret = new Array();",
  __wbg_of: "const ret = Array.of(arg0, arg1);",
  __wbg_push: "const ret = arg0.push(arg1);",
  __wbindgen_generic: "const ret = getStringFromWasm0(arg0, arg1);",
  __wbindgen_init_externref_table: "const table = wasm.__wbindgen_externrefs;",
};

test("the module imports nothing but what hands over texts, lists and failures", () => {
  const javascript = readFileSync(
    join(FOLDER_OF_THE_BUILD, "drawing.js"),
    "utf8",
  );
  const imports = WebAssembly.Module.imports(
    new WebAssembly.Module(BYTES_OF_THE_MODULE),
  ).map(({ module, name }) => ({
    module,
    name: name.replace(NUMBER_AT_THE_END_OF_A_NAME, ""),
    does: javascript.split(`${name}: function(`)[1]?.split("\n        }")[0],
  }));
  assert.deepEqual(
    imports.map(({ name }) => name).toSorted(),
    Object.keys(WHAT_EACH_IMPORT_DOES).toSorted(),
  );
  const expected = new Map(Object.entries(WHAT_EACH_IMPORT_DOES));
  for (const { module, name, does } of imports) {
    assert.equal(module, JAVASCRIPT_OF_THE_MODULE);
    assert.ok(does?.includes(expected.get(name) ?? name), name);
  }
});

test("the JavaScript takes no other file, and asks the network only for a module that it gets by an address", () => {
  const javascript = readFileSync(
    join(FOLDER_OF_THE_BUILD, "drawing.js"),
    "utf8",
  );
  assert.doesNotMatch(
    javascript,
    /^import\b|\bimport\(|\brequire\(|\bfrom "/mu,
  );
  assert.equal(javascript.split("fetch(").length - 1, 1);
  assert.match(
    javascript,
    /if \(typeof module_or_path === 'string' [^{]+\{\s+module_or_path = fetch\(module_or_path\);\s+\}/u,
  );
});

test("no built file names a folder of the person who built it", () => {
  const files = readdirSync(FOLDER_OF_THE_BUILD);
  assert.deepEqual(files.toSorted(), [
    "drawing.d.ts",
    "drawing.js",
    "drawing_bg.wasm",
    "drawing_bg.wasm.d.ts",
  ]);
  for (const file of files) {
    const bytes = readFileSync(join(FOLDER_OF_THE_BUILD, file));
    assert.deepEqual(
      [homedir(), FOLDER_OF_CARGO, REPOSITORY].filter((folder) =>
        bytes.includes(folder),
      ),
      [],
      file,
    );
  }
});
