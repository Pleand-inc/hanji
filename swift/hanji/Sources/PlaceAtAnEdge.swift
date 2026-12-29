import CoreGraphics

private let leastColumns = 20
private let leastRows = 5

enum EdgeOfTheScreen: UInt8 {
  case top = 1
  case bottom
  case left
  case right
}

struct PlaceAtAnEdge: Equatable {
  let edge: EdgeOfTheScreen
  let percent: Double

  func frame(in room: CGRect, withRoomFor cell: CellSize) -> CGRect {
    switch edge {
    case .top:
      let height = length(of: room.height, atLeast: leastRows * cell.height, at: cell.scale)
      return CGRect(x: room.minX, y: room.maxY - height, width: room.width, height: height)
    case .bottom:
      let height = length(of: room.height, atLeast: leastRows * cell.height, at: cell.scale)
      return CGRect(x: room.minX, y: room.minY, width: room.width, height: height)
    case .left:
      let width = length(of: room.width, atLeast: leastColumns * cell.width, at: cell.scale)
      return CGRect(x: room.minX, y: room.minY, width: width, height: room.height)
    case .right:
      let width = length(of: room.width, atLeast: leastColumns * cell.width, at: cell.scale)
      return CGRect(x: room.maxX - width, y: room.minY, width: width, height: room.height)
    }
  }

  private func length(of free: CGFloat, atLeast pixels: Int, at scale: CGFloat) -> CGFloat {
    let share = (free * scale * percent / 100).rounded(.down)
    return min(max(share, CGFloat(pixels)) / scale, free)
  }
}
