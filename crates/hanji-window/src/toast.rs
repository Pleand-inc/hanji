use hanji_configuration::pipe::order::Notification;

const START: &str = r#"<toast><visual><binding template="ToastGeneric">"#;
const END: &str = r#"</binding></visual><audio silent="true"/></toast>"#;

#[must_use]
pub fn document_of(notification: &Notification) -> String {
    let subtitle = held_by_xml(&notification.subtitle);
    let lines = [
        Some(held_by_xml(&notification.title)),
        Some(subtitle).filter(|subtitle| !subtitle.is_empty()),
        Some(held_by_xml(&notification.text)),
    ];
    let texts: String = lines
        .into_iter()
        .flatten()
        .map(|line| text_of(&line))
        .collect();
    format!("{START}{texts}{END}")
}

fn held_by_xml(line: &str) -> String {
    line.chars()
        .filter(|letter| is_held_by_xml(*letter))
        .collect()
}

fn is_held_by_xml(letter: char) -> bool {
    match letter {
        '\t' | '\n' | '\r' => true,
        '\u{FFFE}' | '\u{FFFF}' => false,
        other => other >= ' ',
    }
}

fn text_of(line: &str) -> String {
    let written: String = line.chars().map(written_in_xml).collect();
    format!("<text>{written}</text>")
}

fn written_in_xml(letter: char) -> String {
    match letter {
        '&' => "&amp;".to_owned(),
        '<' => "&lt;".to_owned(),
        '>' => "&gt;".to_owned(),
        '"' => "&quot;".to_owned(),
        '\'' => "&apos;".to_owned(),
        other => other.to_string(),
    }
}
