#![cfg(test)]

use std::fmt::Debug;

const MOST_FAULTS_THAT_ARE_SHOWN: usize = 40;

#[derive(Debug)]
pub struct Compared<Input> {
    pub input: Input,
    pub app: Vec<u8>,
    pub reference: Vec<u8>,
}

#[derive(Debug)]
pub struct KnownDifference<Input> {
    pub name: &'static str,
    pub covers: fn(&Compared<Input>) -> bool,
}

#[derive(Debug)]
pub struct Comparison<Input> {
    known: Vec<(KnownDifference<Input>, usize)>,
    compared: usize,
    count_of_faults: usize,
    shown_faults: Vec<String>,
}

impl<Input: Debug> Comparison<Input> {
    pub fn with(known: Vec<KnownDifference<Input>>) -> Self {
        Self {
            known: known.into_iter().map(|known| (known, 0)).collect(),
            compared: 0,
            count_of_faults: 0,
            shown_faults: Vec::new(),
        }
    }

    pub fn take(&mut self, compared: &Compared<Input>) {
        self.compared += 1;
        if compared.app == compared.reference {
            return;
        }
        let mut known = self.known.iter_mut();
        if let Some((_, count)) = known.find(|(known, _)| (known.covers)(compared)) {
            *count += 1;
            return;
        }
        self.count_of_faults += 1;
        if self.shown_faults.len() < MOST_FAULTS_THAT_ARE_SHOWN {
            self.shown_faults.push(format!(
                "{:?}: the app sends `{}` and the reference `{}`",
                compared.input,
                compared.app.escape_ascii(),
                compared.reference.escape_ascii()
            ));
        }
    }

    pub fn end(self) {
        println!("{} inputs were compared", self.compared);
        for (known, count) in &self.known {
            println!("{count} differ as known: {}", known.name);
        }
        assert!(
            self.shown_faults.is_empty(),
            "{} of {} inputs differ\n{}",
            self.count_of_faults,
            self.compared,
            self.shown_faults.join("\n")
        );
        let unmet = self.known.iter().filter(|(_, count)| *count == 0);
        let unmet = unmet.map(|(known, _)| known.name).collect::<Vec<_>>();
        assert!(unmet.is_empty(), "no input differs as known: {unmet:?}");
    }
}
