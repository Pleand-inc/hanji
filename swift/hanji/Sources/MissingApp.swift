import AppKit

private let titleOfTryingAgain = "다시 시도"
private let gap: CGFloat = 16

enum MissingApp {
  case hasNoFile
  case isOfAnotherBuild

  fileprivate var reason: String {
    switch self {
    case .hasNoFile: "앱에 필요한 파일이 없어요.\nhanji를 다시 설치해 주세요"
    case .isOfAnotherBuild: "hanji가 업데이트됐어요.\nhanji를 종료하고 다시 열어 주세요"
    }
  }
}

@MainActor
func reason(of missingApp: MissingApp, for desk: Desk) -> NSView {
  let reason = NSTextField(labelWithString: missingApp.reason)
  let button = NSButton(
    title: titleOfTryingAgain, target: desk, action: #selector(Desk.tryAgain(_:)))
  let stack = NSStackView(views: [reason, button])
  stack.orientation = .vertical
  stack.spacing = gap
  return stack
}
