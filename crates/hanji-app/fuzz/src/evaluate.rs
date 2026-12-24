use std::mem;

use hanji_app::configuration::offers;
use hanji_lisp::{
    Configuration, Content, Evaluation, Function, Language, Limits, Loading, Reading, Reply, Spent,
    Turn,
};
use hanji_lisp_rules::Purpose;

use crate::choices::Choices;
use crate::fault::{Fault, demand, demand_not_internal};
use crate::host::{Host, view};
use crate::program::Program;

const FILE: &str = "init.scm";
const STEPS_AT_ONCE: usize = 1_000;

pub fn evaluate_a_program(bytes: &[u8]) -> Result<(), Fault> {
    let language = offers::language().map_err(Fault::NoLanguage)?;
    let program = Program::chosen_by(Choices::of(bytes), &language);
    let mut host = Host::answering_by(program.choices);
    evaluate((&language, &program.text), &mut host).map_err(|fault| Fault::InAProgram {
        program: program.text,
        fault: Box::new(fault),
    })
}

fn evaluate((language, text): (&Language, &str), host: &mut Host) -> Result<(), Fault> {
    let mut reading = Reading::starting_at(language, FILE);
    reading.give(Content::Bytes(text.as_bytes().to_vec()));
    let mut loading = match reading.end() {
        Ok(loading) => loading,
        Err(failures) => return failures.into_iter().try_for_each(demand_not_internal),
    };
    go_to_the_end(&mut loading, Purpose::Loading, host)?;
    let Some(mut configuration) = loading.end() else {
        return Ok(());
    };
    let held = format!("{configuration:?}");
    for called in mem::take(&mut host.functions) {
        call(&mut configuration, called, host)?;
        demand(
            format!("{configuration:?}") == held,
            "the configuration holds after an evaluation what it held before",
        )?;
    }
    Ok(())
}

fn call(
    configuration: &mut Configuration,
    (function, purpose): (Function, Purpose),
    host: &mut Host,
) -> Result<(), Fault> {
    let arguments = if configuration.takes(function, 1) {
        vec![view()]
    } else {
        Vec::new()
    };
    let mut call = CallOfAFunction {
        evaluation: Evaluation::of(function, purpose, arguments),
        configuration: mem::take(configuration),
    };
    let end = go_to_the_end(&mut call, purpose, host);
    *configuration = call.configuration;
    end
}

struct CallOfAFunction {
    evaluation: Evaluation,
    configuration: Configuration,
}

trait Evaluated {
    fn go_on(&mut self) -> Turn;
    fn take(&mut self, reply: Reply);
    fn has_spent(&self) -> Spent;
}

impl Evaluated for Loading {
    fn go_on(&mut self) -> Turn {
        self.advance(STEPS_AT_ONCE)
    }

    fn take(&mut self, reply: Reply) {
        self.reply(reply);
    }

    fn has_spent(&self) -> Spent {
        self.spent()
    }
}

impl Evaluated for CallOfAFunction {
    fn go_on(&mut self) -> Turn {
        self.evaluation
            .advance(&mut self.configuration, STEPS_AT_ONCE)
    }

    fn take(&mut self, reply: Reply) {
        self.evaluation.reply(reply);
    }

    fn has_spent(&self) -> Spent {
        self.evaluation.spent()
    }
}

fn go_to_the_end(
    evaluated: &mut impl Evaluated,
    purpose: Purpose,
    host: &mut Host,
) -> Result<(), Fault> {
    let limits = Limits::of(purpose);
    let mut steps_before = 0;
    loop {
        let turn = evaluated.go_on();
        let spent = evaluated.has_spent();
        demand_within(limits, spent)?;
        match turn {
            Turn::Paused => {
                if spent.steps == steps_before {
                    return Err(Fault::StandsStill(spent));
                }
            }
            Turn::Asked(call) => evaluated.take(host.reply_to(call)),
            Turn::Ended(result) => return result.map_or_else(demand_not_internal, |_| Ok(())),
        }
        steps_before = spent.steps;
    }
}

fn demand_within(limits: Limits, spent: Spent) -> Result<(), Fault> {
    let is_within =
        spent.steps <= limits.steps && spent.bytes <= limits.bytes && spent.deepest <= limits.depth;
    if is_within {
        Ok(())
    } else {
        Err(Fault::PastALimit { spent, limits })
    }
}

#[cfg(test)]
mod tests {
    use super::{demand_within, evaluate, evaluate_a_program};
    use crate::choices::Choices;
    use crate::host::Host;
    use hanji_app::configuration::offers;
    use hanji_lisp::{Data, Limits, Spent};
    use hanji_lisp_rules::Purpose;

    const PROGRAMS: u32 = 60;
    const BYTES_OF_A_PROGRAM: usize = 200;

    #[test]
    fn programs_of_drawn_choices_pass() {
        let mut state = 1_u32;
        for _program in 0..PROGRAMS {
            let bytes = (0..BYTES_OF_A_PROGRAM)
                .map(|_place| {
                    state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    state.to_be_bytes()[0]
                })
                .collect::<Vec<_>>();
            if let Err(fault) = evaluate_a_program(&bytes) {
                panic!("{fault}");
            }
        }
    }

    #[test]
    fn each_function_that_a_program_defines_is_called() {
        let language = offers::language().unwrap();
        let mut host = Host::answering_by(Choices::of(&[]));
        let text = "(define-command 'go (lambda () (set-value! 'gone #t)))
                    (define-part :window (lambda (view) (row :width (percent 30))))";
        evaluate((&language, text), &mut host).unwrap();
        assert!(host.functions.is_empty());
        assert_eq!(host.values, [("gone".to_owned(), Data::Boolean(true))]);
        assert_eq!(host.objects, 2);
    }

    #[test]
    fn what_is_spent_stays_at_or_below_each_limit() {
        let limits = Limits::of(Purpose::Building);
        let all = Spent {
            steps: limits.steps,
            bytes: limits.bytes,
            deepest: limits.depth,
        };
        assert!(demand_within(limits, all).is_ok());
        for spent in [
            Spent {
                steps: limits.steps + 1,
                ..all
            },
            Spent {
                bytes: limits.bytes + 1,
                ..all
            },
            Spent {
                deepest: limits.depth + 1,
                ..all
            },
        ] {
            assert!(demand_within(limits, spent).is_err(), "{spent:?}");
        }
    }
}
