import CryptoKit
import Foundation
import LocalAuthentication

enum EnclaveFailure: Error {
  case noEnclave
  case noControlOfAccess
  case notMade(any Error)
  case notRestored(any Error)
  case notConfirmed(any Error)
  case notSigned(any Error)
}

func controlOfAccess(for kind: KindOfKey) throws(EnclaveFailure) -> SecAccessControl {
  let control =
    switch kind {
    case .signsAlone:
      SecAccessControlCreateWithFlags(
        nil, kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly, .privateKeyUsage, nil)
    case .asksForAPerson:
      SecAccessControlCreateWithFlags(
        nil, kSecAttrAccessibleWhenUnlockedThisDeviceOnly, [.privateKeyUsage, .userPresence], nil)
    }
  guard let control else {
    throw .noControlOfAccess
  }
  return control
}

func wrappedNewKey(_ kind: KindOfKey) throws(EnclaveFailure) -> Data {
  let control = try controlOfAccess(for: kind)
  do {
    return try SecureEnclave.P256.Signing.PrivateKey(accessControl: control).dataRepresentation
  } catch {
    throw .notMade(error)
  }
}

func restoredKey(
  _ wrapped: Data, askingWith context: LAContext?
) throws(EnclaveFailure) -> SecureEnclave.P256.Signing.PrivateKey {
  do {
    return try SecureEnclave.P256.Signing.PrivateKey(
      dataRepresentation: wrapped, authenticationContext: context)
  } catch {
    throw .notRestored(error)
  }
}

let endsOfAQuestionThatNobodyConfirmed = [
  LAError.userCancel.rawValue, LAError.systemCancel.rawValue, LAError.appCancel.rawValue,
  LAError.authenticationFailed.rawValue,
]

func isAQuestionThatNobodyConfirmed(_ failure: NSError) -> Bool {
  if failure.domain == LAError.errorDomain {
    return endsOfAQuestionThatNobodyConfirmed.contains(failure.code)
  }
  if failure.domain == NSOSStatusErrorDomain && failure.code == Int(errSecUserCanceled) {
    return true
  }
  return failure.underlyingErrors.contains { isAQuestionThatNobodyConfirmed($0 as NSError) }
}

func signature(
  of message: Data, by key: SecureEnclave.P256.Signing.PrivateKey
) throws(EnclaveFailure) -> Data {
  do {
    return try key.signature(for: message).rawRepresentation
  } catch {
    if isAQuestionThatNobodyConfirmed(error as NSError) {
      throw .notConfirmed(error)
    }
    throw .notSigned(error)
  }
}

func contextThatAsks(_ reason: String) -> LAContext {
  let context = LAContext()
  context.localizedReason = reason
  return context
}

func refuseWithoutAnEnclave() throws(EnclaveFailure) {
  guard SecureEnclave.isAvailable else {
    throw .noEnclave
  }
}

func answer(to request: Request) throws(EnclaveFailure) -> Data {
  switch request {
  case .makeAKey(let kind):
    try refuseWithoutAnEnclave()
    return try wrappedNewKey(kind)
  case .givePublicKey(let wrapped):
    try refuseWithoutAnEnclave()
    return try restoredKey(wrapped, askingWith: nil).publicKey.x963Representation
  case .sign(let message, let wrapped):
    try refuseWithoutAnEnclave()
    return try signature(of: message, by: restoredKey(wrapped, askingWith: nil))
  case .signAfterAsking(let message, let wrapped, let reason):
    try refuseWithoutAnEnclave()
    let context = contextThatAsks(reason)
    return try signature(of: message, by: restoredKey(wrapped, askingWith: context))
  case .tellWhetherThereIsAnEnclave:
    return Data([SecureEnclave.isAvailable ? 1 : 0])
  }
}
