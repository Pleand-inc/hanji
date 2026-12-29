use std::mem;

use hanji_lisp::{Argument, Failure, Place, Span};

use crate::complaint::Complaint;
use crate::definitions::{Binding, Does, Order, check_what_a_key_reaches, duplicate};
use crate::keys::{Reach, WrittenKey};
use crate::layers::{Layers, nothing_binds};
use crate::lines::application::LinesTogether;
use crate::lines::colors::ColorOfTheTerminals;
use crate::lines::files::JudgedLines;
use crate::lines::left_out::LeftOut;
use crate::lines::meaning::{Act, ArgumentOfAKey, MeantLine};
use crate::lines::reading::Word;
use crate::names::nearest_to;
use crate::terminal::colors::Appearances;

const TABLES_OF_THE_COLORS: [&str; 2] = [":light-colors", ":dark-colors"];

fn key_in(word: &Word) -> Result<WrittenKey, Box<LeftOut>> {
    WrittenKey::read(&word.text).map_err(|complaint| LeftOut::at(&word.place, complaint))
}

fn reach_of((key, command): (&Word, &Word)) -> Result<Reach, Box<LeftOut>> {
    let WrittenKey { reach, .. } = key_in(key)?;
    check_what_a_key_reaches(&reach, &command.text)
        .map_err(|complaint| LeftOut::at(&command.place, complaint))?;
    Ok(reach)
}

fn order_in((command, arguments): (&Word, &[ArgumentOfAKey])) -> Order {
    let arguments = arguments.iter().map(|argument| argument.data.clone());
    Order {
        command: command.text.clone(),
        arguments: arguments.collect(),
    }
}

fn sets_the_option(line: &MeantLine, option: &str) -> bool {
    match &line.act {
        Act::SetsAnOption { name, .. } => option.strip_prefix(':') == Some(name),
        Act::SetsAColor { .. } => TABLES_OF_THE_COLORS.contains(&option),
        Act::SetsAToken { .. }
        | Act::Binds { .. }
        | Act::Unbinds { .. }
        | Act::NamesALook { .. } => false,
    }
}

impl Layers {
    fn place_in_the_scheme_files(&self, line: &MeantLine) -> Result<Option<Place>, Box<LeftOut>> {
        let user = self.user.as_ref();
        let option = |name: &str| user?.definitions.place_of_the_option(name);
        let span = match &line.act {
            Act::SetsAnOption { name, .. } => option(&format!(":{name}")),
            Act::SetsAColor { .. } => TABLES_OF_THE_COLORS.into_iter().find_map(option),
            Act::Binds { key, .. } | Act::Unbinds { key } => {
                let key = key_in(key)?.combination;
                user.and_then(|user| Some(user.definitions.binding(key)?.span))
            }
            Act::SetsAToken { .. } | Act::NamesALook { .. } => None,
        };
        Ok(span.and_then(|span| Some(user?.configuration.place_of(span))))
    }

    fn check_that_no_scheme_file_sets(&self, line: &MeantLine) -> Result<(), Box<LeftOut>> {
        match self.place_in_the_scheme_files(line)? {
            Some(first) => {
                let places = [first, line.named_at.clone()];
                let complaint = duplicate(&line.what_it_sets(), places);
                Err(LeftOut::at(&line.named_at, complaint))
            }
            None => Ok(()),
        }
    }

    fn check_what_the_key_does(&self, line: &MeantLine) -> Result<(), Box<LeftOut>> {
        match &line.act {
            Act::Binds {
                key,
                command,
                arguments,
            } => {
                let reach = reach_of((key, command))?;
                let is_known = self.command(&command.text).is_some();
                self.check_what_a_key_does((&reach, &order_in((command, arguments))))
                    .map_err(|complaint| {
                        if is_known {
                            return LeftOut::at(&line.starts_at, complaint);
                        }
                        let nearest = nearest_to(&command.text, &self.names_of_the_commands());
                        LeftOut::at(&command.place, complaint).with_the_nearest(nearest)
                    })
            }
            Act::Unbinds { key } => {
                let WrittenKey { combination, .. } = key_in(key)?;
                if self.default.definitions.binding(combination).is_some() {
                    return Ok(());
                }
                Err(LeftOut::at(&key.place, nothing_binds(combination)))
            }
            Act::SetsAnOption { .. }
            | Act::SetsAToken { .. }
            | Act::SetsAColor { .. }
            | Act::NamesALook { .. } => Ok(()),
        }
    }

    pub(crate) fn check_a_line(&self, line: &MeantLine) -> Result<(), Box<LeftOut>> {
        self.check_that_no_scheme_file_sets(line)?;
        self.check_what_the_key_does(line)
    }

    fn check_a_line_that_the_scheme_files_do_not_know(
        &self,
        line: &MeantLine,
    ) -> Result<(), Box<LeftOut>> {
        self.check_that_no_scheme_file_sets(line)?;
        match &line.act {
            Act::Binds { key, command, .. } if self.command(&command.text).is_none() => {
                reach_of((key, command)).map(drop)
            }
            Act::Binds { .. }
            | Act::Unbinds { .. }
            | Act::SetsAnOption { .. }
            | Act::SetsAToken { .. }
            | Act::SetsAColor { .. }
            | Act::NamesALook { .. } => self.check_what_the_key_does(line),
        }
    }

    #[must_use]
    pub fn left_out_without_the_scheme_files(&self, lines: &JudgedLines) -> Vec<LeftOut> {
        let lines =
            lines.together(|line| self.check_a_line_that_the_scheme_files_do_not_know(line));
        lines.left_out().cloned().collect()
    }

    fn apply_an_option(&mut self, line: &MeantLine) -> Result<(), Complaint> {
        let Act::SetsAnOption { name, value } = &line.act else {
            return Ok(());
        };
        let argument = Argument {
            data: value.clone(),
            span: Span::default(),
            items: Vec::new(),
        };
        self.options.take(&format!(":{name}"), &argument)
    }

    fn apply_a_key(&mut self, line: &MeantLine) -> Result<(), Complaint> {
        let (key, does) = match &line.act {
            Act::Binds {
                key,
                command,
                arguments,
            } => {
                let does = Does::Runs {
                    order: order_in((command, arguments)),
                    named_at: Span::default(),
                };
                (key, does)
            }
            Act::Unbinds { key } => (key, Does::Nothing),
            Act::SetsAnOption { .. }
            | Act::SetsAToken { .. }
            | Act::SetsAColor { .. }
            | Act::NamesALook { .. } => return Ok(()),
        };
        let WrittenKey { combination, reach } = WrittenKey::read(&key.text)?;
        self.keys_of_the_lines.push(Binding {
            key: combination,
            reach,
            does,
            span: Span::default(),
        });
        Ok(())
    }

    fn apply_the_colors(&mut self, lines: &LinesTogether) {
        let mut set = Vec::new();
        for line in lines.applied() {
            if let Act::SetsAColor { name, light, dark } = &line.act {
                let mut colors = ColorOfTheTerminals::all().into_iter();
                let color = colors.find(|color| color.name() == *name);
                set.extend(color.map(|color| (color, *light, *dark)));
            }
        }
        if set.is_empty() {
            return;
        }
        let Appearances {
            mut light,
            mut dark,
            ..
        } = self.options.description().appearances;
        for (color, in_the_light, in_the_dark) in set {
            color.put_into(&mut light, in_the_light);
            color.put_into(&mut dark, in_the_dark);
        }
        self.options.light_colors = light.into();
        self.options.dark_colors = dark.into();
    }

    pub(crate) fn join(&mut self, lines: LinesTogether) -> Result<(), Box<Failure>> {
        for line in lines.applied() {
            let applied = self
                .apply_an_option(line)
                .and_then(|()| self.apply_a_key(line));
            let at_the_line = |complaint: Complaint| complaint.failure(|_| line.named_at.clone());
            applied.map_err(|complaint| Box::new(at_the_line(complaint)))?;
        }
        self.options = mem::take(&mut self.options).on(&self.default.definitions.options);
        self.apply_the_colors(&lines);
        self.lines = lines;
        Ok(())
    }

    #[must_use]
    pub fn file_of_the_line_that_sets(&self, option: &str) -> Option<String> {
        let mut lines = self.lines.applied();
        let line = lines.find(|line| sets_the_option(line, option))?;
        Some(line.named_at.file.clone())
    }
}
