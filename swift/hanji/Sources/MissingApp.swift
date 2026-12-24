import AppKit

private let reasonOfAMissingApp = "앱에 필요한 파일이 없어요.\nhanji를 다시 설치해 주세요"
private let titleOfTryingAgain = "다시 시도"
private let gap: CGFloat = 16

@MainActor
func reasonForAMissingApp(_ desk: Desk) -> NSView {
  let reason = NSTextField(labelWithString: reasonOfAMissingApp)
  let button = NSButton(
    title: titleOfTryingAgain, target: desk, action: #selector(Desk.tryAgain(_:)))
  let stack = NSStackView(views: [reason, button])
  stack.orientation = .vertical
  stack.spacing = gap
  return stack
}
