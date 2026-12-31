## ADDED Requirements

### Requirement: A notice stands in a box at the top of the terminals

A notice stands in a box of its own in the middle of the place of the terminals, 8 points below its upper edge, or 8 points below the find bar when that stands there. The box is as wide as its words need. Words that need more than 480 points, or more than the place gives, go on in a further line, and are cut with `…` only where one word alone is too wide. The box has the colour of the text of the terminals, and its words have the colour of their background, in the font of the app. When the description of the window places no terminal, the whole window is that place.

#### Scenario: A short sentence beside the list

- **WHEN** the notice `복사하지 못했어요` appears in a window that is 1,200 points wide and shows the list beside a tab
- **THEN** the box stands in the middle between the list and the right edge of the window, 8 points below its upper edge
- **AND** it is as wide as these words with 14 points on each side, has the colour of the text of the terminals, and shows the words in the colour of their background and in the font of the app

#### Scenario: The buttons under the list

- **GIVEN** a window with the default configuration and a tab whose agent has ended
- **WHEN** a notice appears
- **THEN** the buttons `새 탭` and `열기` under the list and the box that tells of the end are drawn whole

#### Scenario: A long sentence

- **WHEN** a notice says `명령을 찾지 못했어요: claude. 설치하거나 설정 파일에서 새 탭의 명령을 바꿔 주세요` in a window that is 480 points wide
- **THEN** its words are read whole, in more than one line

#### Scenario: A long sentence in a wide window

- **WHEN** a notice whose words need 700 points in one line appears in a window that is 1,200 points wide
- **THEN** its words stand in two lines, neither of them wider than 480 points

#### Scenario: A word that is wider than the box

- **WHEN** a notice holds the path of a folder that needs 600 points, and words after it
- **THEN** the path stands in a line of its own that closes with `…`, and the words after it are read whole in the next line

#### Scenario: The find bar is open

- **WHEN** the find bar stands over the first rows of the terminal, and a notice appears
- **THEN** the box stands 8 points below the find bar, and the text of the find bar can be read

#### Scenario: A window without a terminal

- **WHEN** the description of the window places no terminal, and a notice appears
- **THEN** the box stands in the middle of the width of the window, 8 points below its upper edge

### Requirement: A notice leaves open settings and an open panel usable

While the settings or the panel for other computers is open, a notice stands 8 points above the lower edge of the place of the terminals, whichever side it had before. After they are closed, it stands on its own side again.

#### Scenario: A choice that cannot be saved

- **WHEN** the settings are open in a narrow window, and a choice cannot be saved
- **THEN** the notice stands at the lower edge, and the title of the settings and the button `닫기` can be read and pressed

#### Scenario: The panel for other computers opens under a notice

- **GIVEN** a notice at the top that says that the tabs cannot be saved
- **WHEN** the person opens the panel for other computers, and closes it later
- **THEN** the notice stands at the lower edge while the panel is open, and at the top after that

### Requirement: A notice does not cover the cursor when it comes

When a notice comes and its box would cover a part of the row in which the cursor of the focused terminal stands, it stands 8 points above the lower edge of the place of the terminals instead, or 8 points above the find bar when that stands there. It stays on its side until it leaves, also when the cursor moves. A notice that a later one covered comes again when the later one leaves. While a text stands in a terminal in the place of a program that has ended or did not start, a notice stands at the top.

#### Scenario: A shell that has just started

- **WHEN** the quick terminal shows the prompt of its shell in the first row, and a notice appears
- **THEN** the box stands 8 points above the lower edge, and the prompt and what the user types can be read

#### Scenario: The find bar stands over the last rows

- **WHEN** the cursor is in the first row, the find bar stands over the last rows, and a notice appears
- **THEN** the box stands 8 points above the find bar

#### Scenario: The cursor of the terminal without the keyboard

- **WHEN** the drawer has the keyboard, the cursor of the agent is in the first row, and a notice appears
- **THEN** the box stands at the top

#### Scenario: A shell that ended at its start

- **WHEN** the shell of the quick terminal ended at its start with its cursor in the first row, and a notice appears
- **THEN** the box stands at the top, and the text that says how to start the shell again can be read

#### Scenario: The cursor moves while the notice is shown

- **WHEN** a notice stands at the lower edge, and the output of a command moves the cursor down
- **THEN** the notice stays at the lower edge until it leaves
- **AND** the next notice stands at the top, and stays there when the cursor moves to the first row

#### Scenario: A notice is shown again

- **GIVEN** a notice at the top that says that the tabs cannot be saved, and a later one that covers it
- **WHEN** the cursor moves to the first row, and the later notice leaves
- **THEN** the notice about the tabs stands at the lower edge

#### Scenario: A hidden cursor

- **WHEN** the program of the focused terminal hides the cursor in the first row, and a notice appears
- **THEN** the box stands at the top

## MODIFIED Requirements

### Requirement: A notice moves nothing and takes no key

A notice is drawn over what the window shows. The regions and the focus stay as they are.

#### Scenario: A notice while the user types

- **WHEN** a notice appears while the user types into the agent terminal
- **THEN** each key goes to the agent terminal
- **AND** no new room is told for a terminal

#### Scenario: The place of a notice

- **WHEN** a notice appears
- **THEN** what lies outside its box is drawn as before

### Requirement: A notice leaves by itself

A notice of something that happened leaves after 6 seconds, and a notice of a state stays as long as the state lasts.

#### Scenario: A notice of something that happened

- **WHEN** a notice says that a copy was refused, and 6 s pass
- **THEN** the notice is gone, and what lay below it can be read again

#### Scenario: The 6 seconds are not over

- **WHEN** a notice says that a copy was refused, and 5 s pass without a click and without another notice
- **THEN** the notice is still shown

#### Scenario: A notice of a state

- **WHEN** a notice says that the connection to the holder is lost, and the connection comes back after 30 s
- **THEN** the notice is shown for these 30 s and is gone after them

### Requirement: A click takes a notice away

A click on a notice removes it, also while the state that it tells of lasts. It comes back only when that state ended and began again. The click does nothing else.

#### Scenario: The state still lasts

- **WHEN** the tabs cannot be saved, and the user clicks the notice that says so
- **THEN** the notice is gone, what lay below it can be read, and the program below it gets no click

#### Scenario: A node or another terminal lies below the notice

- **WHEN** the agent terminal is focused, and the user clicks a notice where it covers the drawer, or a node with a command
- **THEN** the notice is gone, the agent terminal is still focused, and no command runs

#### Scenario: The state goes on after the click

- **WHEN** the user clicked away the notice that the tabs cannot be saved, the holder fails to save them once more, a copy is refused, and 6 s pass
- **THEN** the notice about the tabs does not come back

#### Scenario: The state begins again after the click

- **WHEN** the user clicked away the notice that the tabs cannot be saved, the tabs are saved, and later they cannot be saved again
- **THEN** the notice about the tabs is shown

### Requirement: A link under the pointer shows its address

While Command is held over a link, the app underlines the link and shows its address in a label. The label is one row high and as long as the address, and stands at the lower edge of the place of the terminals, from the left edge. While the pointer is less than a row above it or in it, it stands at the upper edge. Where the find bar stands at one of these edges, the label stands beside the find bar. The label takes no click, and a notice is shown beside it.

#### Scenario: The text and the address differ

- **WHEN** a program writes the text `https://example.com` with a link to `https://example.org/a`, and the user holds Command over it
- **THEN** the text is underlined, and the label shows `https://example.org/a`

#### Scenario: Command is let go or the pointer leaves

- **WHEN** a link is underlined, and the user lets Command go or moves the pointer off the link
- **THEN** the link is not underlined any more, and the label is gone

#### Scenario: An address that is longer than the notice

- **WHEN** the user holds Command over a link whose address is longer than a row of the terminals
- **THEN** the label is as long as the row, shows the beginning of the address and closes with `…`

#### Scenario: A short address

- **WHEN** the user holds Command over a link to `https://example.org/a` in the first row of a terminal with 80 columns
- **THEN** the label stands in the lower left corner of the terminal, ends 8 points after the last letter of the address, and the rest of that row can be read

#### Scenario: The pointer goes to the label

- **WHEN** the label stands at the lower edge, and the user clicks a link in the lowest row with Command
- **THEN** that link opens

#### Scenario: The find bar and a link in the lowest row

- **WHEN** the find bar stands over the first rows, and the user holds Command over a link in the lowest row
- **THEN** the label stands below the find bar, and the text of the find bar can be read

#### Scenario: A link in the lowest row

- **WHEN** the user holds Command over a link in the lowest row of the terminal
- **THEN** the label stands at the upper edge, and the link can be read

#### Scenario: A notice is shown at the same time

- **WHEN** a notice says that the tabs cannot be saved, and the user holds Command over a link
- **THEN** the notice and the address can both be read

### Requirement: The app holds only the rows near the view

The app keeps, for each shown terminal, the shown rows and at most as many again above and below them. While the user selects a word or a line, or points at an address with `cmd` held, the app also keeps the rows over which that word, line or address wraps, and asks the holder for those that it does not have. When they have not come 5 s after the app asked, nothing is selected, copied or opened, and the app shows `글을 모두 불러오지 못해서 선택하지 못했어요. 다시 시도해 주세요` for a selection and `주소를 모두 불러오지 못해서 열지 못했어요. 다시 시도해 주세요` for an address. A later click, selection or copy drops the selection or the click that waits for rows, and rows that come then change nothing. While the user finds a text, the app also reads the history in pieces of at most 1,000 rows, keeps at most two pieces at a time, and of the pieces that it has read the places of the matches alone, which it drops when the find bar closes. The app keeps no row of a terminal that is not shown.

#### Scenario: A long way back

- **WHEN** the user scrolls through 10,000 rows of a history
- **THEN** the app holds at no time more than three times the shown rows of that terminal

#### Scenario: A word begins above the kept rows

- **GIVEN** a word, a line and an address, each of which wraps over more rows than the app keeps above the view
- **WHEN** the user double-clicks the end of the word, triple-clicks the end of the line, or clicks the end of the address with `cmd` held
- **THEN** the whole word or the whole line is selected, and the whole address is opened

#### Scenario: The pointer rests on an address that begins above the kept rows

- **WHEN** an address wraps over more rows than the app keeps above the view, and the user points at its end with `cmd` held and does not click
- **THEN** the label shows the address from its beginning

#### Scenario: The rows above do not come

- **GIVEN** a word, a line and an address that begin above the kept rows, and a holder that does not answer a request to read
- **WHEN** the user double-clicks the word, triple-clicks the line, or clicks the address with `cmd` held, and 5 s pass
- **THEN** nothing is selected, copied or opened, and the app shows `글을 모두 불러오지 못해서 선택하지 못했어요. 다시 시도해 주세요` for the word and for the line, and `주소를 모두 불러오지 못해서 열지 못했어요. 다시 시도해 주세요` for the address

#### Scenario: The user selects something else before the rows come

- **GIVEN** a word that begins above the kept rows, and a holder that answers a request to read after 3 s
- **WHEN** the user double-clicks the end of that word, selects `ls` in another row 1 s later and copies it, and the rows come
- **THEN** `ls` is still selected, and the clipboard holds `ls`

#### Scenario: The user clicks elsewhere before the rows come

- **GIVEN** a word and an address that begin above the kept rows, and a holder that answers a request to read after 3 s
- **WHEN** the user double-clicks the end of the word, or clicks the end of the address with `cmd` held, clicks in another row 1 s later, and the rows come
- **THEN** nothing is selected, the clipboard stays as it was, and no address is opened

#### Scenario: Another tab is shown

- **WHEN** the user switches from one tab to another
- **THEN** the app holds no row of the first one any more

#### Scenario: The drawer is not shown any more

- **WHEN** the user closes the drawer of the shown tab
- **THEN** the app holds no row of the drawer any more

#### Scenario: The user finds a text in a long history

- **WHEN** the user finds a text in a history of 10,000 rows, goes through its matches and closes the find bar
- **THEN** no request of the app asks for more than 1,000 rows, the app holds at no time more than 2,000 rows beside those near the view, and after the close it holds those near the view alone and the place of no match

### Requirement: An address in the text is a link

An address in plain text that begins with `http://` or `https://` is a link, over all rows that its line wraps over. It ends before a blank, before a character outside ASCII and at a line end that the program wrote. A closing bracket without its opening one and a mark that ends a sentence are not part of it. An address of more than 2083 bytes is no link.

#### Scenario: An address over two rows

- **WHEN** an address wraps at the right edge and goes on in the next row
- **THEN** a click with Command on either row opens the whole address

#### Scenario: An address without encryption

- **WHEN** a row holds `see http://example.com/a now`
- **THEN** the link is `http://example.com/a`

#### Scenario: A Korean particle after an address

- **WHEN** a row holds `https://example.com/a를 보세요`
- **THEN** the link is `https://example.com/a`

#### Scenario: The program breaks an address itself

- **WHEN** a program writes `https://example.com/a`, a line end and `/b` in the next row, and the user holds Command over the first row
- **THEN** the link is `https://example.com/a`, and the label shows this address

#### Scenario: An address in brackets

- **WHEN** a row holds `(https://example.com/a).`
- **THEN** the link is `https://example.com/a`

#### Scenario: An address that holds both brackets

- **WHEN** a row holds `https://example.com/a_(b)`
- **THEN** the link is `https://example.com/a_(b)`

#### Scenario: An address that is too long

- **WHEN** a program writes an address of 2084 bytes, and the user clicks on it with Command
- **THEN** nothing is opened
