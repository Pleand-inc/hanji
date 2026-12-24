use std::fmt::Display;

use hanji_lisp::Language;
use hanji_lisp_rules::Purpose;

use crate::called::{Called, Part, Table};
use crate::choices::Choices;
use crate::wanted::Wanted;

const BEGINNING: &str = "\
(define (doubled made count)
  (if (= count 0) made (doubled (string-append made made) (- count 1))))
(define (nested count)
  (let loop ((left count) (made '()))
    (if (= left 0) made (loop (- left 1) (list made)))))
(define-value 'held '(1 \"a\"))
";
const FORMS: [&str; 21] = [
    "(if $a $v $v)",
    "(cond ($a $v) ($a) (else $v))",
    "(case $a ((1 a \"a\") $v) (else $v))",
    "(when $a $a $v)",
    "(unless $a $a $v)",
    "(and $a $v)",
    "(or $v $a)",
    "(let ((a $a) (b $a)) $v)",
    "(let* ((a $a) (b (list a $a))) (define c $a) $v)",
    "(letrec ((f (lambda (a) $a))) $v)",
    "(begin $a $v)",
    "(quote (a 1 \"b\" (c . 2)))",
    "`(a ,$a ,@$l (b ,$v))",
    "(guard (e ($a $v) ((refused? e) $v)) $v)",
    "(guard (e (#t (list (error-kind e) $a))) $a)",
    "(guard (e (#f 1)) (raise $a))",
    "(map (lambda (a) $a) $l)",
    "(fold (lambda (a b) $a) $a $l)",
    "(let loop ((a $n) (b '())) (if (< a 9) (loop (+ a 1) (cons $a b)) $v))",
    "(let loop ((a $a)) (loop (cons $a a)))",
    "(letrec ((f (lambda (a) (list (f $a))))) (f $a))",
];
const NAMES: [&str; 3] = ["a", "b", "f"];
const MOST_FORMS_INSIDE_EACH_OTHER: usize = 6;
const MOST_ITEMS: usize = 8;

#[derive(Debug)]
pub struct Program {
    pub text: String,
    pub choices: Choices,
    depth: usize,
}

impl Program {
    pub fn chosen_by(choices: Choices, language: &Language) -> Self {
        let mut program = Self {
            text: BEGINNING.to_owned(),
            choices,
            depth: 0,
        };
        program.write_the_items(language);
        program
    }

    fn write_the_items(&mut self, language: &Language) {
        let table = |purpose| Table::of(language, purpose);
        let loading = table(Purpose::Loading);
        let building = table(Purpose::Building);
        let running = table(Purpose::Running);
        let anything = Wanted::anything();
        for name in ["a", "b"] {
            self.write_between(format!("(define {name} "), |program| {
                program.write_a_constant(&anything);
            });
        }
        self.write_between("(define (f a) ", |program| {
            program.fill(&running, &anything);
        });
        for number in 0..=self.choices.below(MOST_ITEMS) {
            match self.choices.below(4) {
                0 => self.write_between(
                    format!("(define-command 'command-{number} (lambda arguments "),
                    |program| {
                        program.fill(&running, &anything);
                        program.text.push(')');
                    },
                ),
                1 => self.write_between("(define-part :window (lambda (view) ", |program| {
                    program.fill(&building, &Wanted::node());
                    program.text.push(')');
                }),
                _ => self.write_between("(guard (e (#t e)) ", |program| {
                    program.fill(&loading, &anything);
                }),
            }
        }
    }

    fn write_between(&mut self, start: impl Display, write: impl FnOnce(&mut Self)) {
        self.text.push_str(&start.to_string());
        write(self);
        self.text.push_str(")\n");
    }

    fn write_one_of(&mut self, texts: &[impl AsRef<str>]) {
        let chosen = texts.get(self.choices.below(texts.len()));
        self.text.push_str(chosen.map_or("#f", AsRef::as_ref));
    }

    fn write_a_constant(&mut self, wanted: &Wanted) {
        self.write_one_of(&wanted.constants);
    }

    fn fill(&mut self, table: &Table, wanted: &Wanted) {
        if self.depth == MOST_FORMS_INSIDE_EACH_OTHER {
            self.write_a_constant(wanted);
            return;
        }
        self.depth += 1;
        match self.choices.below(16) {
            5 | 6 => self.write_one_of(&NAMES),
            7..=10 => self.write_a_call(table, wanted),
            11..=14 => self.write_a_form(table, wanted),
            15 => self.write_a_constant(&Wanted::anything()),
            _ => self.write_a_constant(wanted),
        }
        self.depth -= 1;
    }

    fn write_a_form(&mut self, table: &Table, wanted: &Wanted) {
        let form = FORMS.get(self.choices.below(FORMS.len())).copied();
        let mut characters = form.unwrap_or_default().chars();
        while let Some(character) = characters.next() {
            if character != '$' {
                self.text.push(character);
                continue;
            }
            match characters.next() {
                Some('v') => self.fill(table, wanted),
                Some('l') => self.fill(table, &Wanted::list()),
                Some('n') => self.fill(table, &Wanted::number()),
                Some(_) | None => self.fill(table, &Wanted::anything()),
            }
        }
    }

    fn write_a_call(&mut self, table: &Table, wanted: &Wanted) {
        let known = table.that_give(wanted);
        let Some(called) = known.get(self.choices.below(known.len())) else {
            self.write_a_constant(wanted);
            return;
        };
        self.write_a_call_of(table, called);
    }

    fn write_a_call_of(&mut self, table: &Table, called: &Called) {
        self.text.push('(');
        self.text.push_str(&called.name);
        for part in &called.parts {
            match part {
                Part::One(wanted) => self.write_an_argument(table, wanted),
                Part::Perhaps(wanted) => {
                    if self.choices.below(2) == 1 {
                        self.write_an_argument(table, wanted);
                    }
                }
                Part::Several(repeated) => {
                    for _time in 0..self.choices.below(4) {
                        for wanted in repeated {
                            self.write_an_argument(table, wanted);
                        }
                    }
                }
                Part::Properties(properties) => self.write_properties(table, properties),
            }
        }
        self.text.push(')');
    }

    fn write_an_argument(&mut self, table: &Table, wanted: &Wanted) {
        self.text.push(' ');
        self.fill(table, wanted);
    }

    fn write_properties(&mut self, table: &Table, properties: &[(String, Wanted)]) {
        let count = self.choices.below(4).min(properties.len());
        let first = self.choices.below(properties.len());
        for (name, wanted) in properties.iter().cycle().skip(first).take(count) {
            self.text.push(' ');
            self.text.push_str(name);
            self.write_an_argument(table, wanted);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{BEGINNING, Program};
    use crate::called::Table;
    use crate::choices::Choices;
    use crate::wanted::Wanted;
    use hanji_app::configuration::offers;
    use hanji_lisp_rules::Purpose;

    fn written(bytes: &[u8], write: impl FnOnce(&mut Program, &Table)) -> String {
        let mut program = Program {
            text: String::new(),
            choices: Choices::of(bytes),
            depth: 0,
        };
        let language = offers::language().unwrap();
        write(&mut program, &Table::of(&language, Purpose::Running));
        program.text
    }

    #[test]
    fn no_choice_is_the_smallest_program() {
        let language = offers::language().unwrap();
        let program = Program::chosen_by(Choices::of(&[]), &language);
        let items = "(define a #t)\n(define b #t)\n(define (f a) #t)\n\
                     (define-command 'command-0 (lambda arguments #t))\n";
        assert_eq!(program.text, format!("{BEGINNING}{items}"));
    }

    #[test]
    fn a_form_has_the_wanted_kind_in_the_places_that_give_its_value() {
        let number = Wanted::number();
        let form = written(&[11, 0], |program, table| program.fill(table, &number));
        assert_eq!(form, "(if #t 1 1)");
    }

    #[test]
    fn a_call_takes_arguments_of_the_kinds_that_it_names() {
        let call = |name: &'static str, bytes: &[u8]| {
            written(bytes, |program, table| {
                let known = table.that_give(&Wanted::anything());
                let called = known.into_iter().find(|called| called.name == name);
                program.write_a_call_of(table, called.unwrap());
            })
        };
        assert_eq!(call("quotient", &[0, 3, 0, 1]), "(quotient 3 0)");
        assert_eq!(call("iota", &[0, 3, 1]), "(iota 3 1)");
        assert_eq!(call("list", &[2]), "(list #t #t)");
        assert_eq!(
            call("open-tab", &[1, 0, 0, 2]),
            "(open-tab :folder \"~/work\")"
        );
    }
}
