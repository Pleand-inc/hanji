const FIRST_SYLLABLE: u32 = 0xAC00;
const SYLLABLES: u32 = 11_172;
const VOWELS_OF_A_LEADING_LETTER: u32 = 21;
const ENDS_OF_A_VOWEL: u32 = 28;
const FIRST_LEADING_LETTER: u32 = 0x1100;
const FIRST_VOWEL: u32 = 0x1161;
const FIRST_FINAL_LETTER: u32 = 0x11A8;
const LEADING_LETTERS: &str = "ㄱㄲㄴㄷㄸㄹㅁㅂㅃㅅㅆㅇㅈㅉㅊㅋㅌㅍㅎ";
const VOWELS: &str = "ㅏㅐㅑㅒㅓㅔㅕㅖㅗㅘㅙㅚㅛㅜㅝㅞㅟㅠㅡㅢㅣ";
const FINAL_LETTERS: &str = "ㄱㄲㄳㄴㄵㄶㄷㄹㄺㄻㄼㄽㄾㄿㅀㅁㅂㅄㅅㅆㅇㅈㅊㅋㅌㅍㅎ";
const TYPED_WITH_TWO_KEYS: [(char, [char; 2]); 18] = [
    ('ㄳ', ['ㄱ', 'ㅅ']),
    ('ㄵ', ['ㄴ', 'ㅈ']),
    ('ㄶ', ['ㄴ', 'ㅎ']),
    ('ㄺ', ['ㄹ', 'ㄱ']),
    ('ㄻ', ['ㄹ', 'ㅁ']),
    ('ㄼ', ['ㄹ', 'ㅂ']),
    ('ㄽ', ['ㄹ', 'ㅅ']),
    ('ㄾ', ['ㄹ', 'ㅌ']),
    ('ㄿ', ['ㄹ', 'ㅍ']),
    ('ㅀ', ['ㄹ', 'ㅎ']),
    ('ㅄ', ['ㅂ', 'ㅅ']),
    ('ㅘ', ['ㅗ', 'ㅏ']),
    ('ㅙ', ['ㅗ', 'ㅐ']),
    ('ㅚ', ['ㅗ', 'ㅣ']),
    ('ㅝ', ['ㅜ', 'ㅓ']),
    ('ㅞ', ['ㅜ', 'ㅔ']),
    ('ㅟ', ['ㅜ', 'ㅣ']),
    ('ㅢ', ['ㅡ', 'ㅣ']),
];

fn letter_of(letters: &str, place: u32) -> Option<char> {
    letters.chars().nth(usize::try_from(place).ok()?)
}

fn letters_of_a_syllable(place: u32) -> Vec<char> {
    let ends = VOWELS_OF_A_LEADING_LETTER * ENDS_OF_A_VOWEL;
    let end = (place % ENDS_OF_A_VOWEL).checked_sub(1);
    [
        letter_of(LEADING_LETTERS, place / ends),
        letter_of(VOWELS, place % ends / ENDS_OF_A_VOWEL),
        end.and_then(|end| letter_of(FINAL_LETTERS, end)),
    ]
    .into_iter()
    .flatten()
    .collect()
}

fn letter_that_stands_alone(character: char) -> char {
    [
        (FIRST_LEADING_LETTER, LEADING_LETTERS),
        (FIRST_VOWEL, VOWELS),
        (FIRST_FINAL_LETTER, FINAL_LETTERS),
    ]
    .into_iter()
    .find_map(|(first, letters)| letter_of(letters, u32::from(character).checked_sub(first)?))
    .unwrap_or(character)
}

fn in_the_letters_of_hangul(character: char) -> Vec<char> {
    let place = u32::from(character).checked_sub(FIRST_SYLLABLE);
    place.filter(|place| *place < SYLLABLES).map_or_else(
        || vec![letter_that_stands_alone(character)],
        letters_of_a_syllable,
    )
}

fn by_its_keys(letter: char) -> Vec<char> {
    TYPED_WITH_TWO_KEYS
        .into_iter()
        .find(|(held, _)| *held == letter)
        .map_or_else(|| vec![letter], |(_, keys)| keys.to_vec())
}

fn as_typed(text: &str) -> Vec<char> {
    text.chars()
        .filter(|character| !character.is_whitespace() && *character != '-')
        .flat_map(in_the_letters_of_hangul)
        .flat_map(by_its_keys)
        .flat_map(char::to_lowercase)
        .collect()
}

#[must_use]
pub fn holds_as_typed(text: &str, sought: &str) -> bool {
    let sought = as_typed(sought);
    sought.is_empty()
        || as_typed(text)
            .windows(sought.len())
            .any(|letters| letters == sought)
}
