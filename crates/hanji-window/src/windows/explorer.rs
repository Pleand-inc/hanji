use std::fmt;
use std::io;
use std::path::{self, Path};
use std::thread;
use std::time::Duration;

use windows::System::Launcher;
use windows::core::HSTRING;
use winsafe::prelude::oleaut_IDispatch;
use winsafe::{CLSIDFromProgID, CoCreateInstance, IDispatch, IUnknown, Variant, co};

const SHELL: &str = "Shell.Application";
const SELECTED_ALONE_VISIBLE_AND_FOCUSED: i32 = 1 | 4 | 8 | 16;
const LOOKS_AT_THE_WINDOW: u32 = 50;
const BETWEEN_TWO_LOOKS: Duration = Duration::from_millis(100);

#[derive(Debug)]
pub enum Failure {
    NoFolder(io::Error),
    NotLaunched(windows::core::Error),
    NoExplorer(co::HRESULT),
    NotAnswered(String),
    OfAnotherKind,
    NotSelected,
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoFolder(cause) => write!(formatter, "no folder holds the item: {cause}"),
            Self::NotLaunched(cause) => {
                write!(formatter, "Windows did not show the folder: {cause}")
            }
            Self::NoExplorer(cause) => write!(formatter, "the Explorer was not reached: {cause}"),
            Self::NotAnswered(cause) => write!(formatter, "the Explorer did not answer: {cause}"),
            Self::OfAnotherKind => write!(formatter, "the Explorer answered with another kind"),
            Self::NotSelected => write!(formatter, "the Explorer did not select the item"),
        }
    }
}

impl From<io::Error> for Failure {
    fn from(cause: io::Error) -> Self {
        Self::NoFolder(cause)
    }
}

impl From<windows::core::Error> for Failure {
    fn from(cause: windows::core::Error) -> Self {
        Self::NotLaunched(cause)
    }
}

impl From<co::HRESULT> for Failure {
    fn from(cause: co::HRESULT) -> Self {
        Self::NoExplorer(cause)
    }
}

fn not_answered(cause: impl fmt::Display) -> Failure {
    Failure::NotAnswered(cause.to_string())
}

fn object_of(value: Variant) -> Result<IDispatch, Failure> {
    let Variant::Dispatch(object) = value else {
        return Err(Failure::OfAnotherKind);
    };
    Ok(object)
}

fn text_of(value: Variant) -> Result<String, Failure> {
    let Variant::Bstr(text) = value else {
        return Err(Failure::OfAnotherKind);
    };
    Ok(text)
}

fn value_of(object: &IDispatch, name: &str) -> Result<Variant, Failure> {
    object.invoke_get(name, &[]).map_err(not_answered)
}

fn answer_of(object: &IDispatch, name: &str, given: &[&Variant]) -> Result<Variant, Failure> {
    object.invoke_method(name, given).map_err(not_answered)
}

fn part_of(object: &IDispatch, name: &str) -> Result<IDispatch, Failure> {
    object_of(value_of(object, name)?)
}

fn folder_shown_in(view: &IDispatch) -> Result<String, Failure> {
    let folder = part_of(&part_of(view, "Folder")?, "Self")?;
    text_of(value_of(&folder, "Path")?)
}

fn views_of_the_explorer() -> Result<Vec<IDispatch>, Failure> {
    let shell = CoCreateInstance::<IDispatch>(
        &CLSIDFromProgID(SHELL)?,
        None::<&IUnknown>,
        co::CLSCTX::INPROC_SERVER,
    )?;
    let windows = object_of(answer_of(&shell, "Windows", &[])?)?;
    let Variant::I4(count) = value_of(&windows, "Count")? else {
        return Err(Failure::OfAnotherKind);
    };
    let views = (0..count).filter_map(|place| {
        let window = answer_of(&windows, "Item", &[&Variant::I4(place)]).ok()?;
        part_of(&object_of(window).ok()?, "Document").ok()
    });
    Ok(views.collect())
}

fn view_that_shows(folder: &Path) -> Result<Option<IDispatch>, Failure> {
    let folder = folder.to_string_lossy();
    let shows_it = |view: &IDispatch| {
        folder_shown_in(view).is_ok_and(|shown| shown.eq_ignore_ascii_case(&folder))
    };
    Ok(views_of_the_explorer()?.into_iter().find(shows_it))
}

fn ask_for(view: &IDispatch, name: &str) -> Result<(), Failure> {
    let item = answer_of(
        &part_of(view, "Folder")?,
        "ParseName",
        &[&Variant::from_str(name)],
    )?;
    let asked = [&item, &Variant::I4(SELECTED_ALONE_VISIBLE_AND_FOCUSED)];
    answer_of(view, "SelectItem", &asked)?;
    Ok(())
}

fn holds_selected_alone(view: &IDispatch, item: &Path) -> Result<bool, Failure> {
    let selected = object_of(answer_of(view, "SelectedItems", &[])?)?;
    let Variant::I4(1) = value_of(&selected, "Count")? else {
        return Ok(false);
    };
    let alone = object_of(answer_of(&selected, "Item", &[&Variant::I4(0)])?)?;
    let path = text_of(value_of(&alone, "Path")?)?;
    Ok(path.eq_ignore_ascii_case(&item.to_string_lossy()))
}

fn is_selected_when_asked(item: &Path) -> Result<bool, Failure> {
    let (Some(folder), Some(name)) = (item.parent(), item.file_name()) else {
        return Ok(false);
    };
    let Some(view) = view_that_shows(folder)? else {
        return Ok(false);
    };
    ask_for(&view, &name.to_string_lossy())?;
    holds_selected_alone(&view, item)
}

pub fn show_selected(path: &str) -> Result<(), Failure> {
    let item = path::absolute(path)?;
    let folder = item
        .parent()
        .ok_or_else(|| io::Error::from(io::ErrorKind::NotFound))?;
    Launcher::LaunchFolderPathAsync(&HSTRING::from(folder))?.join()?;
    for _ in 0..LOOKS_AT_THE_WINDOW {
        if is_selected_when_asked(&item)? {
            return Ok(());
        }
        thread::sleep(BETWEEN_TWO_LOOKS);
    }
    Err(Failure::NotSelected)
}
