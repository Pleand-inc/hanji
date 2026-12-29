# Design: see-through background on Windows

## Context

`hanji-app` gives the ground of each picture the opacity of the description and every other item its own (`drawing/scene.rs`). The window program of macOS makes its window see-through when that ground is not opaque. The window program of Windows drew the ground without its opacity, into a swap chain that belongs to the window and that Windows shows as opaque.

A trial ran on a computer of GitHub with Windows Server 2025 before this design was written. It drew a ground of half blue and an opaque green fill into a surface of the composition, over a red window, and read the colours of the screen.

| What the trial did | What it showed |
| --- | --- |
| Half blue beside green over the red window | `7f0080` and `00ff00` |
| A second picture, three waits for a refresh, and no message handled in between | The first picture stayed on the screen |
| The same, after messages were handled | The second picture |
| 120 pictures, each without a wait | 147 ms |
| 120 pictures, each with a wait for a refresh | 2.08 s |
| 120 pictures of a swap chain of a window | 1.93 s |

## Decisions

### The window draws into a surface of the composition of Windows

The window is made without a surface of its own (`no_redirection_bitmap` of `windows-window`). A `Compositor` of `windows-composition` shows one visual in it, painted with a drawing surface whose pixels hold their opacity, and the painter draws into that surface as it drew into the swap chain.

Reason: Windows puts such a surface together with what is behind the window, pixel by pixel. Each call is a safe function of the crates that the window program has or that they bring.

Rejected: an opacity of the whole window, which Windows gives a layered window. The letters, the list and the notices would be see-through too. Rejected: a swap chain for the composition. `windows-composition` 0.101.0 has no safe function that shows one in a visual.

### An opaque window takes the same way

Reason: Windows takes the choice when a window is made, before `hanji-app` gave the first picture, and the opacity can change while the window is open. Two ways to draw would each need their tests.

What it accepts: Windows can send an opaque swap chain of a window straight to the screen, and no surface of the composition. The makers of Windows Terminal write that this lowers the delay of the display a lot. How much later a key is seen in hanji was not measured.

### The surface gets its size in the drawing

`Canvas::draw` takes the room of the picture and gives the surface and the visual that size before it draws. A change of the size asks for a drawing.

Reason: Windows shows what changed when the thread of the window goes back to its messages. A size that is given in one message and drawn in the next could show an empty surface in between, through which the desktop would be seen.

### A thread waits for a refresh and then answers for the picture

The desk hands the number of a drawn picture to a thread, which calls `DwmFlush` and then writes the answer into the line to the app. When that call fails, the thread waits 16 ms.

Reason: `hanji-app` sends the next picture after the answer. The swap chain waited for the screen by itself, and the surface does not, as the last three rows of the trial show. A wait in the thread of the window would hold up the picture itself, as the second row shows, and the keys. GPUI, which draws the editor Zed, waits with the same call on a thread of its own.

Rejected: no wait. A program that writes without a pause would then have hanji draw pictures that no person sees.

### The desk replaces a device that was lost

When Windows takes the graphics device away, `Canvas` gives the composition another device and the desk asks for a drawing. The surface and the visual stay, by the documentation of `windows-canvas`. The channels over which the desk asked for another swap chain are gone.

## The questions of the design levels

This unit touches the levels code and architecture, and the look of the ground.

| Level | Question | Answer | Where it is checked |
| --- | --- | --- | --- |
| Code | Is the responsibility clear? | `canvas.rs` owns the surface, its size and its device. `refreshes.rs` owns when an answer leaves. The desk says what is drawn | "A window that became larger and then smaller", "Each picture is drawn after the answer for the one before" |
| Code | Does success also hold on the combined path? | One test starts the three programs over a red window of another program and reads the colours of the screen | "A window of another program behind the terminal" |
| Architecture | Who owns the data and the rules? | `hanji-app` owns which item is see-through. The window program draws each colour with the opacity that it gets | "Letters and fills on a ground that is not opaque" |
| Architecture | What is compatible? | No message changes | |
| Architecture | How far does a failure reach? | A window that gets no surface ends the window program with the cause, as a window without a swap chain did | |
| Screen | Can the text still be read? | The letters stay opaque, and the option takes no value under 0.2 | "Letters and fills on a ground that is not opaque" |

## Risks

- Until its first drawing the window shows what is behind it. The drawing follows the message that shows the window.
- On a computer on which Windows shows an outline alone while a window is dragged, the window keeps its size and its picture until the button is let go. The computers of GitHub are set so, and the test of a dragged edge turns the setting on for its time.
- What a program that takes a picture of one window gets of this window was not looked at.

## Not verified

| What is not known | What shows it |
| --- | --- |
| How a see-through window looks on a screen with a graphics card, and while a person moves it and changes its size | A look on a PC with Windows 11 |
| Whether a key is seen later than with the swap chain, and whether the letters are smoothed as before | The same look, beside the version before this unit |
| That hanji draws again after Windows took the graphics device away | No test takes a device away. The way before this unit was not shown by a test either |
| What the thread does when `DwmFlush` fails | No test makes it fail |
| How long `DwmFlush` waits while the screen sleeps, and so whether hanji draws again within 1 s after it woke, as the spec `window` asks on macOS | The same look, with the screen turned off and on. A computer of GitHub has no screen that sleeps |

## Domains read

`windows-app-windows` of Home, its file on presenting: the way of GPUI and of Windows Terminal to the screen, and what a see-through window needs. The other facts of this design come from the source of the crates and from the trial.

## Scenario review

One run searched 3 requirements with 6 scenarios. It returned 7 clauses, 5 of them not shown, 1 in whole and 4 in part, and 5 behaviors.

A second run searched "A picture fills the window of Windows after a change of its size", after the condition on a computer that shows the content of a dragged window came into it. It returned 3 clauses, 2 of them shown in part, and 2 behaviors.

Ended: 2026-12-29T00:42:27Z

Ended: 2026-12-29T01:26:38Z

Cut:

- none

Added:

| The clause that no scenario showed, or the behavior that every scenario passed | The sentence that forbids the behavior | What shows or rejects it now |
| --- | --- | --- |
| An item is drawn with its own opacity, for an item that is not opaque | "An item on the ground is drawn with its own opacity" | The second fill of "Letters and fills on a ground that is not opaque" |
| A new opacity waits for the next key, or is taken only when the ground becomes opaque | "A new opacity is in force at once" of the proposal, and "whatever the opacity of the picture before was" | "Another opacity while the window is open", which goes back to 0.5 without a key |
| A window that became smaller | "After each change of the size of the window" | "A window that became larger and then smaller" |
| The last picture is stretched over the new inside | "each item at the place that the picture gives it" | The same scenario, by the places of the list, its line and the row |
| The new part stays empty until a drag ends | "It does so also while the person still drags an edge" | "An edge that is still dragged" |
| The refresh follows the drawing | "after the first refresh of the screen that follows the drawing" | "Each picture is drawn after the answer for the one before": 30 answers that did not wait would take less time |
| An answer comes several refreshes late | The same sentence | The same scenario: the 30 answers would take several times as long |
| Each item at its place, for the text of the terminal | "each item at the place that the picture gives it" | "A window that became larger and then smaller", by the first line of the terminal |
| Each item at its place while an edge is still dragged | "It does so also while the person still drags an edge" | "An edge that is still dragged", by the list, its line, the row of the shown tab and the first line of the terminal |

Asked:

- none

Dropped:

- "`hanji-app` sends at most one picture for a refresh". The sentence left the requirement, because it speaks of `hanji-app`, and the spec `window` holds that rule.
- The desktop behind the window, beside a window of another program. The requirement now says "what is behind the window", which Windows treats alike.
- An answer that waits while the screen sleeps. No sentence of the delta speaks of a screen that sleeps, and "Not verified" names it.
- Another edge, and an edge that is dragged inwards. "An edge" treats them alike, and an edge that goes inwards leaves no new part.
- Several pictures for one refresh while an edge is dragged. "The app makes at most one frame for each refresh of the screen" of the spec `window` forbids it, and its scenario "Output faster than the screen" rejects two frames in one refresh.
- A new part that stays without a ground until the rows of the new size arrive. "Before the rows of the new size arrive" of the spec `window` rejects it.

Not searched: the sentences and the scenarios that this review wrote.
