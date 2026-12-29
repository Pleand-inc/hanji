use crate::tokens::fault::TokenFault;
use crate::tokens::kind::Kind;
use crate::tokens::written::{WrittenToken, WrittenTokens};

fn is_in_words(name: &str) -> bool {
    let is_in_a_word = |byte: u8| byte.is_ascii_lowercase() || byte.is_ascii_digit();
    let mut words = name.split('-');
    words.all(|word| !word.is_empty() && word.bytes().all(is_in_a_word))
}

fn has_a_name_of_its_table(token: &WrittenToken) -> bool {
    let kind = Kind::of(&token.name);
    is_in_words(&token.name) && kind.is_some_and(|kind| kind.stands_in(token.table))
}

#[must_use]
pub fn faults_of(written: &WrittenTokens) -> Vec<TokenFault> {
    let mut faults = Vec::new();
    for token in &written.all {
        let fault = TokenFault::NameUnfit(token.name.clone());
        if !has_a_name_of_its_table(token) && !faults.contains(&fault) {
            faults.push(fault);
        }
    }
    faults
}
