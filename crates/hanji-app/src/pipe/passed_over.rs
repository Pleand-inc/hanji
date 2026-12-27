use hanji_configuration::pipe::order::{FolderPanel, Order};
use hanji_configuration::pipe::told::{Clipboard, Told};

#[must_use]
pub fn answer_to_an_order_that_is_passed_over(order: &Order) -> Option<Told> {
    match order {
        Order::ReadTheClipboard { question, .. } => Some(Told::Clipboard {
            question: *question,
            holds: Clipboard::NeitherTextNorFiles,
        }),
        Order::OpenAMenu { number, .. } => Some(Told::TheMenuEnded {
            number: *number,
            chosen_line: None,
        }),
        Order::OpenTheFolderPanel(FolderPanel { number, .. }) => Some(Told::TheFolderPanelEnded {
            number: *number,
            folder: None,
        }),
        Order::AskForTheFontsOfOneWidth => Some(Told::TheFontsOfOneWidth(Vec::new())),
        Order::Draw { .. }
        | Order::UseFonts(_)
        | Order::UseKeyRules(_)
        | Order::EndTheComposition
        | Order::ShowMenus(_)
        | Order::ShowElements(_)
        | Order::Announce(_)
        | Order::WriteTheClipboard { .. }
        | Order::Open { .. }
        | Order::ShowInTheFinder(_)
        | Order::Act(_)
        | Order::End
        | Order::CloseWhatIsOpen { .. }
        | Order::AskWhatMacosAllows
        | Order::AskForThePermission
        | Order::GiveTheNotification(_)
        | Order::TakeAwayTheNotification { .. }
        | Order::MarkTheIcon(_)
        | Order::OpenAsPlainText(_) => None,
    }
}
