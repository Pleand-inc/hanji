import Foundation

do throws(ProgramFailure) {
  try write(output(for: CommandLine.arguments), to: .standardOutput)
} catch {
  FileHandle.standardError.write(Data("\(message(of: error))\n".utf8))
  exit(status(of: error))
}
