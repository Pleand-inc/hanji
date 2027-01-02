# The pointer is known when a window comes forward

## Why

On macOS hanji learns where the pointer is only when the pointer moves. When the quick terminal opens over another app under a pointer that stands still, the shape of the mouse stays the arrow over the terminal until the pointer moves. When hanji comes forward again, as with Command-Tab, the row of a tab under the pointer has neither its colour nor the hand. The window looks as if nothing under the pointer could be pressed, and a press there acts all the same.

The other way round it is wrong too. A press of the right button on the row of a tab, in a window of hanji behind another app, leaves that app in front, and so does a turn of the wheel over it. When hanji comes forward later, the row has its colour for the pointer, though the pointer stands on the desktop.

On Windows the shape and the colour are right at once when hanji comes forward.

## What changes

- When the quick terminal opens under the pointer, the shape of the mouse is the one of what stands there at once, without a move.
- When the window of hanji becomes active under a pointer that stands still, the row or the button under it has its colour and the hand at once. The window becomes active when it comes forward, when hanji starts, and when the quick terminal gives the keyboard back to it.
- A row or a button that was pressed, or over which the wheel turned, while the window was not active does not keep its colour when hanji comes forward with the pointer elsewhere.

## What stays

- Which shape and which colour stand where.
- The arrow and the plain look of a window that is not active.
- What a press does, the press that brings the window forward among them.
- Windows.

## Capabilities

- `window`: what the window program of macOS tells of the pointer.
