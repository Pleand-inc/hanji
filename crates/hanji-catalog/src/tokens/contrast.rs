use hanji_configuration::contrast::{LEAST_CONTRAST_OF_A_TEXT, contrast_of};

use crate::appearances::APPEARANCES;
use crate::catalogue::Catalogue;
use crate::tokens::fault::TokenFault;
use crate::tokens::kind::Kind;
use crate::tokens::written::WrittenTokens;

#[must_use]
pub fn faults_of(catalogue: &Catalogue, written: &WrittenTokens) -> Vec<TokenFault> {
    let names = written.names().into_iter();
    let mut faults = Vec::new();
    for token in names.filter(|name| Kind::of(name) == Some(Kind::TextColor)) {
        for background in catalogue.backgrounds_named_by(&token) {
            for appearance in APPEARANCES {
                let color = |name: &str| written.color(name, appearance);
                let (Some(text), Some(ground)) = (color(&token), color(background)) else {
                    continue;
                };
                let ratio = contrast_of(text, ground);
                if ratio < LEAST_CONTRAST_OF_A_TEXT {
                    faults.push(TokenFault::HardToRead {
                        token: token.clone(),
                        background: background.clone(),
                        appearance,
                        ratio,
                    });
                }
            }
        }
    }
    faults
}
