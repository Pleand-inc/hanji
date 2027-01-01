import { readFileSync, writeFileSync } from "node:fs";

const FILE = "swift/hanji/Sources/Canvas.swift";
const ways = {
  entered: [
    ["options: [.mouseMoved, ", "options: [.mouseMoved, .cursorUpdate, "],
    ["    window.invalidateCursorRects(for: self)\n", "    window.invalidateCursorRects(for: self)\n    shape.cursor.set()\n"],
    ["  override func resetCursorRects() {", "  override func cursorUpdate(with event: NSEvent) {\n    shape.cursor.set()\n  }\n\n  override func resetCursorRects() {"],
  ],
  moved: [
    ["    tell(.motion, event)\n", "    shape.cursor.set()\n    tell(.motion, event)\n"],
  ],
};

let text = readFileSync(FILE, "utf8");
for (const [before, after] of ways[process.argv[2]]) {
  if (text.split(before).length !== 2) {
    throw new Error(before);
  }
  text = text.replace(before, () => after);
}
writeFileSync(FILE, text);
