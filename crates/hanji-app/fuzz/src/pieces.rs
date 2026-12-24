use std::iter::Peekable;
use std::str::Chars;

pub fn pieces_of(text: &str) -> Vec<String> {
    let mut pieces = Vec::new();
    let mut characters = text.chars().peekable();
    while let Some(first) = characters.next() {
        if first.is_whitespace() {
            continue;
        }
        let mut piece = String::from(first);
        match first {
            '(' | ')' => {}
            '"' => take_a_string(&mut characters, &mut piece),
            ';' => take_while(&mut characters, &mut piece, |next| next != '\n'),
            _ => take_while(&mut characters, &mut piece, is_inside_a_word),
        }
        pieces.push(piece.trim_end().to_owned());
    }
    pieces
}

fn is_inside_a_word(character: char) -> bool {
    !character.is_whitespace() && !"()\";".contains(character)
}

fn take_while(
    characters: &mut Peekable<Chars<'_>>,
    piece: &mut String,
    is_a_part: impl Fn(char) -> bool,
) {
    while let Some(next) = characters.next_if(|next| is_a_part(*next)) {
        piece.push(next);
    }
}

fn take_a_string(characters: &mut Peekable<Chars<'_>>, piece: &mut String) {
    while let Some(next) = characters.next() {
        piece.push(next);
        match next {
            '"' => return,
            '\\' => piece.extend(characters.next()),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::pieces_of;

    #[test]
    fn a_word_a_string_and_a_comment_are_a_piece_each() {
        assert_eq!(
            pieces_of("(a 'b\"c \\\" ; d\" ; e (f  \n  2)"),
            ["(", "a", "'b", "\"c \\\" ; d\"", "; e (f", "2", ")"]
        );
    }

    #[test]
    fn the_space_between_two_pieces_is_none() {
        assert_eq!(pieces_of("(a\n\n   b)"), pieces_of("( a b )"));
    }

    #[test]
    fn the_space_inside_a_string_is_a_part_of_it() {
        assert_ne!(pieces_of("\"a  b\""), pieces_of("\"a b\""));
    }
}
