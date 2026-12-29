import Carbon.HIToolbox

struct HotKey {
  let code: UInt32
  let modifiers: UInt32
}

let keyOfTheQuickTerminal = HotKey(
  code: UInt32(kVK_Return), modifiers: UInt32(controlKey | optionKey))
