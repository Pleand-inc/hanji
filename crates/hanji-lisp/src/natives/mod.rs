pub mod arguments;
mod failing;
mod likeness;
mod listing;
mod numeric;
pub mod table;
mod tabular;
mod textual;

use crate::failure::Fault;
use crate::memory::Memory;
use crate::value::Value;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FormName {
    Define,
    Lambda,
    If,
    Cond,
    Case,
    Else,
    When,
    Unless,
    And,
    Or,
    Let,
    LetInOrder,
    LetRecursive,
    Begin,
    Quote,
    Quasiquote,
    Unquote,
    UnquoteSplicing,
    Guard,
    Load,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Numeric {
    Add,
    Subtract,
    Multiply,
    Divide,
    Quotient,
    Remainder,
    Modulo,
    Abs,
    Min,
    Max,
    Floor,
    Ceiling,
    Round,
    Truncate,
    Equal,
    Less,
    Greater,
    LessOrEqual,
    GreaterOrEqual,
    IsZero,
    IsPositive,
    IsNegative,
    IsEven,
    IsOdd,
    IsNumber,
    IsInteger,
    ToText,
    FromText,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Likeness {
    Not,
    IsBoolean,
    IsSame,
    IsEquivalent,
    IsEqual,
    IsProcedure,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Listing {
    Cons,
    Car,
    Cdr,
    Cadr,
    Cddr,
    Caddr,
    List,
    Append,
    Reverse,
    Length,
    ListRef,
    ListTail,
    Memq,
    Member,
    Assq,
    Assoc,
    IsNull,
    IsPair,
    IsList,
    Iota,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Textual {
    IsText,
    Length,
    Substring,
    Append,
    Equal,
    Less,
    Upcase,
    Downcase,
    Contains,
    Prefix,
    Suffix,
    Join,
    Split,
    Trim,
    IsSymbol,
    OfASymbol,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tabular {
    Table,
    IsTable,
    Get,
    Put,
    Has,
    Keys,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Failing {
    IsErrorObject,
    Message,
    Irritants,
    Kind,
    IsRefused,
    Reason,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Walking {
    Map,
    ForEach,
    Filter,
    Fold,
    FoldRight,
    Find,
    Any,
    Every,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Control {
    Sort,
    Apply,
    Error,
    Raise,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Native {
    Numeric(Numeric),
    Likeness(Likeness),
    Listing(Listing),
    Textual(Textual),
    Tabular(Tabular),
    Failing(Failing),
    Walking(Walking),
    Control(Control),
}

impl Memory {
    pub fn call(&mut self, native: Native, arguments: &[Value]) -> Result<Value, Fault> {
        match native {
            Native::Numeric(numeric) => self.call_numeric(numeric, arguments),
            Native::Likeness(likeness) => self.call_likeness(likeness, arguments),
            Native::Listing(listing) => self.call_listing(listing, arguments),
            Native::Textual(textual) => self.call_textual(textual, arguments),
            Native::Tabular(tabular) => self.call_tabular(tabular, arguments),
            Native::Failing(failing) => self.call_failing(failing, arguments),
            Native::Walking(_) | Native::Control(_) => {
                Err(Fault::internal("a function that calls another"))
            }
        }
    }
}
