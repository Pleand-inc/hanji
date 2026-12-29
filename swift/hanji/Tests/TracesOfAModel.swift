import Foundation

private let seed = "0x5eed"
private let stepsOfATrace = "50"
private let countOfTraces = "40"

private struct NameInATrace: CodingKey {
  let stringValue: String
  let intValue: Int? = nil

  init(stringValue: String) {
    self.stringValue = stringValue
  }

  init?(intValue: Int) {
    nil
  }

  init(withoutTheModulesOf path: [any CodingKey]) {
    let names = path.last?.stringValue.components(separatedBy: "::")
    stringValue = names?.last ?? ""
  }
}

struct NumberInATrace: Decodable {
  let digits: String

  enum CodingKeys: String, CodingKey {
    case digits = "#bigint"
  }
}

private struct Trace<State: Decodable>: Decodable {
  let states: [State]
}

struct Model {
  let file: String

  private var place: URL {
    URL(filePath: #filePath).deletingLastPathComponent()
      .appending(path: "../../../models/\(file)").standardizedFileURL
  }

  func traces<State: Decodable>(
    of module: String, takenBy step: String
  ) throws(TestFailure) -> [[State]] {
    try traces(
      of: module,
      from: [
        "run", "--mbt", "--step", step, "--invariant", "safe", "--max-steps", stepsOfATrace,
        "--max-samples", countOfTraces, "--n-traces", countOfTraces,
      ])
  }

  func tracesOfTheRuns<State: Decodable>(
    of module: String
  ) throws(TestFailure) -> [[State]] {
    try traces(of: module, from: ["test"])
  }

  private func traces<State: Decodable>(
    of module: String, from command: [String]
  ) throws(TestFailure) -> [[State]] {
    let decoder = JSONDecoder()
    decoder.keyDecodingStrategy = .custom(NameInATrace.init(withoutTheModulesOf:))
    let files = FileManager.default
    let folder = files.temporaryDirectory.appending(path: "hanji-traces-\(UUID().uuidString)")
    do {
      try files.createDirectory(at: folder, withIntermediateDirectories: true)
      try write(module, from: command, into: folder)
      let traces = try files.contentsOfDirectory(at: folder, includingPropertiesForKeys: nil)
        .map { try decoder.decode(Trace<State>.self, from: Data(contentsOf: $0)).states }
      try files.removeItem(at: folder)
      return traces
    } catch {
      throw .noTraces(error)
    }
  }

  private func write(
    _ module: String, from command: [String], into folder: URL
  ) throws(TestFailure) {
    let quint = Process()
    quint.executableURL = URL(filePath: "/usr/bin/env")
    quint.arguments =
      [ProcessInfo.processInfo.environment["QUINT"] ?? "quint"] + command + [
        place.path(percentEncoded: false), "--main", module, "--backend", "typescript",
        "--seed", seed, "--out-itf",
        folder.appending(path: "trace_{test}_{seq}.itf.json").path(percentEncoded: false),
      ]
    quint.standardOutput = FileHandle.nullDevice
    do {
      try quint.run()
    } catch {
      throw .notStarted(error)
    }
    quint.waitUntilExit()
    try expect(quint.terminationStatus, is: 0)
  }
}
