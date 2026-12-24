import Foundation

enum ProgramFailure: Error {
  case unknownArguments
  case request(RequestFailure)
  case enclave(EnclaveFailure)
  case answerNotWritten(any Error)
}

func requestRead(from input: FileHandle) throws(ProgramFailure) -> Request {
  do throws(RequestFailure) {
    return try request(in: bytesOfTheRequest(from: input))
  } catch {
    throw .request(error)
  }
}

func answerOfTheEnclave(to request: Request) throws(ProgramFailure) -> Data {
  do throws(EnclaveFailure) {
    return try answer(to: request)
  } catch {
    throw .enclave(error)
  }
}

func output(for arguments: [String]) throws(ProgramFailure) -> Data {
  let words = Array(arguments.dropFirst())
  if words == ["--version"] {
    return Data("hanji-enclave \(Build.version) \(Build.commit)\n".utf8)
  }
  guard words.isEmpty else {
    throw .unknownArguments
  }
  return try answerOfTheEnclave(to: requestRead(from: .standardInput))
}

func write(_ answer: Data, to output: FileHandle) throws(ProgramFailure) {
  do {
    try output.write(contentsOf: answer)
  } catch {
    throw .answerNotWritten(error)
  }
}

func status(of failure: EnclaveFailure) -> Int32 {
  switch failure {
  case .noEnclave:
    return 11
  case .noControlOfAccess, .notMade:
    return 12
  case .notRestored:
    return 13
  case .notConfirmed:
    return 14
  case .notSigned:
    return 15
  }
}

func status(of failure: ProgramFailure) -> Int32 {
  switch failure {
  case .unknownArguments, .request:
    return 10
  case .enclave(let failure):
    return status(of: failure)
  case .answerNotWritten:
    return 16
  }
}

func message(of failure: RequestFailure) -> String {
  switch failure {
  case .unread(let cause):
    return "the request was not read: \(cause)"
  case .empty:
    return "the request is empty"
  case .unknownKind(let kind):
    return "there is no request \(kind)"
  case .endsInsideAField:
    return "the request ends inside a field"
  case .wrongNumberOfFields(let count):
    return "the request does not take \(count) fields"
  case .unknownKindOfKey:
    return "the kind of the key is neither 1 nor 2"
  case .reasonIsNoText:
    return "the reason of the question is empty or not UTF-8"
  }
}

func message(of failure: EnclaveFailure) -> String {
  switch failure {
  case .noEnclave:
    return "this computer has no Secure Enclave"
  case .noControlOfAccess:
    return "macOS gave no access control for the key"
  case .notMade(let cause):
    return "the Secure Enclave made no key: \(cause)"
  case .notRestored(let cause):
    return "the Secure Enclave did not restore the key: \(cause)"
  case .notConfirmed(let cause):
    return "nobody confirmed the question: \(cause)"
  case .notSigned(let cause):
    return "the Secure Enclave did not sign: \(cause)"
  }
}

func message(of failure: ProgramFailure) -> String {
  switch failure {
  case .unknownArguments:
    return "usage: hanji-enclave [--version]"
  case .request(let failure):
    return message(of: failure)
  case .enclave(let failure):
    return message(of: failure)
  case .answerNotWritten(let cause):
    return "the answer was not written: \(cause)"
  }
}
