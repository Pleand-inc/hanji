use std::fmt;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Row {
    ErasureAtAPendingWrap,
    StringCutOff,
    ByteInsideASequence,
    EarlierContentOfTheAlternateScreen,
    EarlierKeyboardOfTheAlternateScreen,
    RowWithoutItsContinuation,
    BlankOfLineDrawing,
    ErasureAtAMarkedPrompt,
    CharacterOfManyPoints,
    RepeatAboveTheColumns,
    TabStopsAfterAChangeOfTheColumns,
    ChangeOfTheColumnsWithoutWrapping,
    ThreeEmDash,
    EndOfACommand,
    DroppedByte,
    CountOfZero,
    StepsDownPastTheMargin,
    StopToTheLeftAtAPendingWrap,
    SwitchBackAtAPendingWrap,
    WrapFromBeforeTheWrappingWasOn,
    InsertionOfAWideCharacter,
    WidthOfALaterCodePoint,
    GapBeforeANarrowerCharacter,
    BackgroundOfAnEmptyCell,
    CodePointsThatUnicodeJoins,
    CodePointThatJoinsNothing,
    CharacterThatACodePointJoins,
    RepeatOfAJoinedCharacter,
    RepeatOfACharacterThatJoinsItself,
    OneReportOfTheMouseAfterAnother,
    PromptAtAChangeOfTheSize,
    CursorOnAWideCharacterThatIsWrapped,
    RowsAfterAChangeOfTheSize,
    SavedCursorBelowTheText,
    ColumnOfACursorWhoseRowLeft,
    RepeatAfterAChangeOfTheCharacterSet,
    CursorRestoredOutsideTheMargins,
    StepUpAtAPendingWrap,
    ErasureInsideARowThatGoesOn,
    LookOfAGapAtAChangeOfTheSize,
    LookOfAGapWhoseRowEnds,
    CursorLeftBehindTheText,
    SavedCursorOfTheAlternateScreen,
    SelectorBehindNoPictograph,
    CharacterThatGetsWiderAfterAChangeOfTheLook,
    LookOfAnEmptyCellOfNoLine,
    CodePointThatJoinsNothingWithoutClusters,
}

pub const TABLE: [Row; 47] = [
    Row::DroppedByte,
    Row::CountOfZero,
    Row::StepsDownPastTheMargin,
    Row::StopToTheLeftAtAPendingWrap,
    Row::SwitchBackAtAPendingWrap,
    Row::WrapFromBeforeTheWrappingWasOn,
    Row::WidthOfALaterCodePoint,
    Row::GapBeforeANarrowerCharacter,
    Row::BackgroundOfAnEmptyCell,
    Row::CodePointsThatUnicodeJoins,
    Row::CodePointThatJoinsNothing,
    Row::CharacterThatACodePointJoins,
    Row::OneReportOfTheMouseAfterAnother,
    Row::ErasureAtAPendingWrap,
    Row::StringCutOff,
    Row::ByteInsideASequence,
    Row::EarlierContentOfTheAlternateScreen,
    Row::EarlierKeyboardOfTheAlternateScreen,
    Row::RowWithoutItsContinuation,
    Row::BlankOfLineDrawing,
    Row::ErasureAtAMarkedPrompt,
    Row::CharacterOfManyPoints,
    Row::RepeatAboveTheColumns,
    Row::InsertionOfAWideCharacter,
    Row::RepeatOfAJoinedCharacter,
    Row::RepeatOfACharacterThatJoinsItself,
    Row::RepeatAfterAChangeOfTheCharacterSet,
    Row::CursorRestoredOutsideTheMargins,
    Row::TabStopsAfterAChangeOfTheColumns,
    Row::ChangeOfTheColumnsWithoutWrapping,
    Row::ThreeEmDash,
    Row::EndOfACommand,
    Row::PromptAtAChangeOfTheSize,
    Row::CursorOnAWideCharacterThatIsWrapped,
    Row::RowsAfterAChangeOfTheSize,
    Row::SavedCursorBelowTheText,
    Row::ColumnOfACursorWhoseRowLeft,
    Row::StepUpAtAPendingWrap,
    Row::ErasureInsideARowThatGoesOn,
    Row::LookOfAGapAtAChangeOfTheSize,
    Row::LookOfAGapWhoseRowEnds,
    Row::CursorLeftBehindTheText,
    Row::SavedCursorOfTheAlternateScreen,
    Row::SelectorBehindNoPictograph,
    Row::CharacterThatGetsWiderAfterAChangeOfTheLook,
    Row::LookOfAnEmptyCellOfNoLine,
    Row::CodePointThatJoinsNothingWithoutClusters,
];

const LOOK_BEFORE_A_WIDE_CHARACTER: &str = "the look of the empty cell before a wide character \
                                            that goes to the next row at a change of the size";
const LOOK_THAT_A_WIDE_CHARACTER_LEFT: &str = "the look of the empty cell that a wide character \
                                               left, when its row no longer goes on";
const LOOK_OF_NO_LINE: &str =
    "the look of an empty cell that belongs to no line, after a change of the columns";

impl fmt::Display for Row {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(match self {
            Self::ErasureAtAPendingWrap => "CSI K and CSI J while a wrap is pending",
            Self::StringCutOff => "a string that is cut off",
            Self::ByteInsideASequence => "a byte from 80 on inside a sequence",
            Self::EarlierContentOfTheAlternateScreen => {
                "the alternate screen after an earlier use, and a switch to the screen in use"
            }
            Self::EarlierKeyboardOfTheAlternateScreen => {
                "the keyboard stack of the alternate screen after an earlier use"
            }
            Self::RowWithoutItsContinuation => "a row whose continuation is gone",
            Self::BlankOfLineDrawing => "_ in the set of line drawing",
            Self::ErasureAtAMarkedPrompt => "CSI 2 J at a marked prompt",
            Self::CharacterOfManyPoints => "a character of more than 16 code points",
            Self::RepeatAboveTheColumns => "CSI n b with a number above the columns",
            Self::TabStopsAfterAChangeOfTheColumns => "the tab stops after a change of the columns",
            Self::ChangeOfTheColumnsWithoutWrapping => "a change of the columns after CSI ? 7 l",
            Self::ThreeEmDash => "U+2E3B",
            Self::EndOfACommand => "OSC 133 ; D or OSC 133 ; A after a command",
            Self::DroppedByte => "the byte 00 or 7F",
            Self::CountOfZero => "the count 0 of CSI n I, Z, L, M, S, T, P, a and e",
            Self::StepsDownPastTheMargin => "CSI n e past the bottom margin",
            Self::StopToTheLeftAtAPendingWrap => "CSI n Z while a wrap is pending",
            Self::SwitchBackAtAPendingWrap => "CSI ? 1047 l while a wrap is pending",
            Self::WrapFromBeforeTheWrappingWasOn => {
                "a character in the last column from before CSI ? 7 h"
            }
            Self::InsertionOfAWideCharacter => {
                "a character that is inserted and takes a second cell by a later code point, or \
                 goes to the next row for its width"
            }
            Self::WidthOfALaterCodePoint => {
                "a character whose later code point would take a cell alone"
            }
            Self::GapBeforeANarrowerCharacter => {
                "the empty cell before a character in column 1 that gets narrower"
            }
            Self::BackgroundOfAnEmptyCell => {
                "the background of the cell that a character leaves empty when it gets narrower"
            }
            Self::CodePointsThatUnicodeJoins => "code points that Unicode 18.0 joins or divides",
            Self::CodePointThatJoinsNothing => "a code point that joins nothing",
            Self::CharacterThatACodePointJoins => {
                "a code point behind the first half of a wide character, or in the last column \
                 without a pending wrap"
            }
            Self::RepeatOfAJoinedCharacter => "CSI n b after a character of several code points",
            Self::RepeatOfACharacterThatJoinsItself => {
                "CSI n b after a character of one code point that joins one like itself"
            }
            Self::OneReportOfTheMouseAfterAnother => {
                "a report of the mouse while another is in force"
            }
            Self::PromptAtAChangeOfTheSize => "a marked prompt at a change of the size",
            Self::CursorOnAWideCharacterThatIsWrapped => {
                "a cursor on a wide character that a change of the columns puts into the next row"
            }
            Self::RowsAfterAChangeOfTheSize => {
                "the rows of the history that are on the screen after a change of the size"
            }
            Self::SavedCursorBelowTheText => {
                "a saved cursor below the text and the cursor at a change of the size"
            }
            Self::ColumnOfACursorWhoseRowLeft => {
                "a cursor whose row left the screen at a change of the size"
            }
            Self::RepeatAfterAChangeOfTheCharacterSet => {
                "CSI n b after a change of the character set"
            }
            Self::CursorRestoredOutsideTheMargins => {
                "a cursor that is restored outside the margins from which places count"
            }
            Self::StepUpAtAPendingWrap => {
                "ESC M in the first row of the screen above the margins while a wrap is pending"
            }
            Self::ErasureInsideARowThatGoesOn => {
                "CSI n X that leaves the last cell of a row that goes on"
            }
            Self::LookOfAGapAtAChangeOfTheSize => LOOK_BEFORE_A_WIDE_CHARACTER,
            Self::LookOfAGapWhoseRowEnds => LOOK_THAT_A_WIDE_CHARACTER_LEFT,
            Self::CursorLeftBehindTheText => {
                "the cursor that was left behind the text of the main screen, after a change of \
                 the columns under the alternate screen"
            }
            Self::SavedCursorOfTheAlternateScreen => {
                "a cursor that was saved on the alternate screen and whose row left"
            }
            Self::SelectorBehindNoPictograph => {
                "U+FE0E or U+FE0F after CSI ? 2027 l behind a character whose first code point is \
                 no pictograph"
            }
            Self::CharacterThatGetsWiderAfterAChangeOfTheLook => {
                "a character that a later code point makes wide after a change of the look"
            }
            Self::LookOfAnEmptyCellOfNoLine => LOOK_OF_NO_LINE,
            Self::CodePointThatJoinsNothingWithoutClusters => {
                "a code point that joins nothing, after CSI ? 2027 l"
            }
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Allowed {
    pub row: Row,
    pub offset: usize,
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub enum Outcome {
    #[default]
    Same,
    Differs {
        offset: usize,
        difference: String,
    },
    NoReference {
        offset: usize,
    },
    LeftAtARowOfTheTable {
        row: Row,
        offset: usize,
    },
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Report {
    pub bytes: usize,
    pub places: usize,
    pub allowed: Vec<Allowed>,
    pub outcome: Outcome,
}

impl Report {
    #[must_use]
    pub fn offsets_of(&self, row: Row) -> Vec<usize> {
        self.allowed
            .iter()
            .filter(|allowed| allowed.row == row)
            .map(|allowed| allowed.offset)
            .collect()
    }

    #[must_use]
    pub fn has_no_fault(&self) -> bool {
        match self.outcome {
            Outcome::Same | Outcome::NoReference { .. } | Outcome::LeftAtARowOfTheTable { .. } => {
                true
            }
            Outcome::Differs { .. } => false,
        }
    }
}

impl fmt::Display for Report {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(
            out,
            "{} bytes, {} places compared, {} places under the table",
            self.bytes,
            self.places,
            self.allowed.len()
        )?;
        for row in TABLE {
            let offsets = self.offsets_of(row);
            if !offsets.is_empty() {
                writeln!(
                    out,
                    "  {row}: {} times, at the bytes {offsets:?}",
                    offsets.len()
                )?;
            }
        }
        match &self.outcome {
            Outcome::Same => writeln!(out, "no other difference")?,
            Outcome::Differs { offset, difference } => {
                writeln!(out, "a fault up to byte {offset}: {difference}")?;
            }
            Outcome::NoReference { offset } => writeln!(
                out,
                "the reference failed at a sequence up to byte {offset}, so nothing after it counts"
            )?,
            Outcome::LeftAtARowOfTheTable { row, offset } => writeln!(
                out,
                "left at byte {offset}: {row}, and the reference cannot be brought to it"
            )?,
        }
        writeln!(out, "the histories were not compared")
    }
}

#[cfg(test)]
mod tests {
    use super::{Allowed, Outcome, Report, Row};

    #[test]
    fn a_report_names_the_counts_the_places_and_what_was_not_compared() {
        let report = Report {
            bytes: 9_000,
            places: 3,
            allowed: vec![
                Allowed {
                    row: Row::StringCutOff,
                    offset: 12,
                },
                Allowed {
                    row: Row::ThreeEmDash,
                    offset: 40,
                },
                Allowed {
                    row: Row::StringCutOff,
                    offset: 70,
                },
            ],
            outcome: Outcome::Same,
        };
        assert_eq!(
            report.to_string(),
            "9000 bytes, 3 places compared, 3 places under the table\n  \
             a string that is cut off: 2 times, at the bytes [12, 70]\n  \
             U+2E3B: 1 times, at the bytes [40]\n\
             no other difference\n\
             the histories were not compared\n"
        );
    }

    #[test]
    fn only_a_difference_is_a_fault() {
        let with = |outcome| Report {
            outcome,
            ..Report::default()
        };
        assert!(with(Outcome::NoReference { offset: 1 }).has_no_fault());
        assert!(
            with(Outcome::LeftAtARowOfTheTable {
                row: Row::RowWithoutItsContinuation,
                offset: 1
            })
            .has_no_fault()
        );
        let fault = with(Outcome::Differs {
            offset: 7,
            difference: "the cursor".to_owned(),
        });
        assert!(!fault.has_no_fault());
        assert!(
            fault
                .to_string()
                .contains("a fault up to byte 7: the cursor\n")
        );
    }
}
