use std::path::Path;

use hanji_holder::records::trust_folder_in;

#[test]
fn the_folder_of_the_trust_lies_in_the_folder_of_hanji() {
    assert_eq!(
        trust_folder_in(Path::new("/Users/person/hanji")),
        Path::new("/Users/person/hanji/trust")
    );
}
