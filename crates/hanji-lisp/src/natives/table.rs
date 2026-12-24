use crate::natives::{
    Control, Failing, FormName, Likeness, Listing, Native, Numeric, Tabular, Textual, Walking,
};

type Count = (usize, Option<usize>);

const ONE: Count = (1, Some(1));
const TWO: Count = (2, Some(2));
const THREE: Count = (3, Some(3));
const ANY: Count = (0, None);
const FROM_ONE: Count = (1, None);
const FROM_TWO: Count = (2, None);

pub const TABLES: [&[(Native, Count, [&str; 5])]; 8] = [
    NUMBERS,
    LIKENESS,
    LISTS,
    WALKS,
    TEXTS,
    TABLES_OF_NAMES,
    CONTROLS,
    FAILURES,
];

const NUMBERS: &[(Native, Count, [&str; 5])] = &[
    (
        Native::Numeric(Numeric::Add),
        ANY,
        ["+", "number ...", "a number", "Adds numbers.", "(+ 1 2)"],
    ),
    (
        Native::Numeric(Numeric::Subtract),
        FROM_ONE,
        [
            "-",
            "number ...",
            "a number",
            "Takes the later numbers from the first, or changes the sign of a single one.",
            "(- 3 1)",
        ],
    ),
    (
        Native::Numeric(Numeric::Multiply),
        ANY,
        [
            "*",
            "number ...",
            "a number",
            "Multiplies numbers.",
            "(* 2 3)",
        ],
    ),
    (
        Native::Numeric(Numeric::Divide),
        FROM_ONE,
        [
            "/",
            "number ...",
            "a number",
            "Divides the first number by the later ones, or 1 by a single one.",
            "(/ 6 3)",
        ],
    ),
    (
        Native::Numeric(Numeric::Quotient),
        TWO,
        [
            "quotient",
            "number divisor",
            "a whole number",
            "Divides and drops the rest.",
            "(quotient 7 2)",
        ],
    ),
    (
        Native::Numeric(Numeric::Remainder),
        TWO,
        [
            "remainder",
            "number divisor",
            "a whole number",
            "Gives the rest of a division with the sign of the number.",
            "(remainder 7 2)",
        ],
    ),
    (
        Native::Numeric(Numeric::Modulo),
        TWO,
        [
            "modulo",
            "number divisor",
            "a whole number",
            "Gives the rest of a division with the sign of the divisor.",
            "(modulo 7 2)",
        ],
    ),
    (
        Native::Numeric(Numeric::Abs),
        ONE,
        [
            "abs",
            "number",
            "a number",
            "Gives a number without its sign.",
            "(abs -3)",
        ],
    ),
    (
        Native::Numeric(Numeric::Min),
        FROM_ONE,
        [
            "min",
            "number ...",
            "a number",
            "Gives the smallest number.",
            "(min 1 2)",
        ],
    ),
    (
        Native::Numeric(Numeric::Max),
        FROM_ONE,
        [
            "max",
            "number ...",
            "a number",
            "Gives the largest number.",
            "(max 1 2)",
        ],
    ),
    (
        Native::Numeric(Numeric::Floor),
        ONE,
        [
            "floor",
            "number",
            "a whole number",
            "Rounds down.",
            "(floor 2.5)",
        ],
    ),
    (
        Native::Numeric(Numeric::Ceiling),
        ONE,
        [
            "ceiling",
            "number",
            "a whole number",
            "Rounds up.",
            "(ceiling 2.5)",
        ],
    ),
    (
        Native::Numeric(Numeric::Round),
        ONE,
        [
            "round",
            "number",
            "a whole number",
            "Rounds to the nearest whole number, and to the even one between two.",
            "(round 2.5)",
        ],
    ),
    (
        Native::Numeric(Numeric::Truncate),
        ONE,
        [
            "truncate",
            "number",
            "a whole number",
            "Rounds towards 0.",
            "(truncate -2.5)",
        ],
    ),
    (
        Native::Numeric(Numeric::Equal),
        FROM_TWO,
        [
            "=",
            "number ...",
            "#t or #f",
            "Tells whether all numbers are equal.",
            "(= 1 1)",
        ],
    ),
    (
        Native::Numeric(Numeric::Less),
        FROM_TWO,
        [
            "<",
            "number ...",
            "#t or #f",
            "Tells whether each number is smaller than the next.",
            "(< 1 2)",
        ],
    ),
    (
        Native::Numeric(Numeric::Greater),
        FROM_TWO,
        [
            ">",
            "number ...",
            "#t or #f",
            "Tells whether each number is larger than the next.",
            "(> 2 1)",
        ],
    ),
    (
        Native::Numeric(Numeric::LessOrEqual),
        FROM_TWO,
        [
            "<=",
            "number ...",
            "#t or #f",
            "Tells whether no number is larger than the next.",
            "(<= 1 1)",
        ],
    ),
    (
        Native::Numeric(Numeric::GreaterOrEqual),
        FROM_TWO,
        [
            ">=",
            "number ...",
            "#t or #f",
            "Tells whether no number is smaller than the next.",
            "(>= 1 1)",
        ],
    ),
    (
        Native::Numeric(Numeric::IsZero),
        ONE,
        [
            "zero?",
            "number",
            "#t or #f",
            "Tells whether a number is 0.",
            "(zero? 0)",
        ],
    ),
    (
        Native::Numeric(Numeric::IsPositive),
        ONE,
        [
            "positive?",
            "number",
            "#t or #f",
            "Tells whether a number is above 0.",
            "(positive? 1)",
        ],
    ),
    (
        Native::Numeric(Numeric::IsNegative),
        ONE,
        [
            "negative?",
            "number",
            "#t or #f",
            "Tells whether a number is below 0.",
            "(negative? -1)",
        ],
    ),
    (
        Native::Numeric(Numeric::IsEven),
        ONE,
        [
            "even?",
            "number",
            "#t or #f",
            "Tells whether 2 divides a whole number.",
            "(even? 2)",
        ],
    ),
    (
        Native::Numeric(Numeric::IsOdd),
        ONE,
        [
            "odd?",
            "number",
            "#t or #f",
            "Tells whether 2 does not divide a whole number.",
            "(odd? 1)",
        ],
    ),
    (
        Native::Numeric(Numeric::IsNumber),
        ONE,
        [
            "number?",
            "value",
            "#t or #f",
            "Tells whether a value is a number.",
            "(number? 1)",
        ],
    ),
    (
        Native::Numeric(Numeric::IsInteger),
        ONE,
        [
            "integer?",
            "value",
            "#t or #f",
            "Tells whether a value is a whole number.",
            "(integer? 1)",
        ],
    ),
    (
        Native::Numeric(Numeric::ToText),
        ONE,
        [
            "number->string",
            "number",
            "a string",
            "Writes a number as text.",
            "(number->string 12)",
        ],
    ),
    (
        Native::Numeric(Numeric::FromText),
        ONE,
        [
            "string->number",
            "string",
            "a number or #f",
            "Reads a number from a text, and gives #f when it holds none.",
            "(string->number \"12\")",
        ],
    ),
];

const LIKENESS: &[(Native, Count, [&str; 5])] = &[
    (
        Native::Likeness(Likeness::Not),
        ONE,
        [
            "not",
            "value",
            "#t or #f",
            "Gives #t for #f and #f for every other value.",
            "(not #f)",
        ],
    ),
    (
        Native::Likeness(Likeness::IsBoolean),
        ONE,
        [
            "boolean?",
            "value",
            "#t or #f",
            "Tells whether a value is #t or #f.",
            "(boolean? #t)",
        ],
    ),
    (
        Native::Likeness(Likeness::IsSame),
        TWO,
        [
            "eq?",
            "value value",
            "#t or #f",
            "Tells whether two values are the same one.",
            "(eq? 'a 'a)",
        ],
    ),
    (
        Native::Likeness(Likeness::IsEquivalent),
        TWO,
        [
            "eqv?",
            "value value",
            "#t or #f",
            "Tells whether two values are the same one or the same number.",
            "(eqv? 1 1)",
        ],
    ),
    (
        Native::Likeness(Likeness::IsEqual),
        TWO,
        [
            "equal?",
            "value value",
            "#t or #f",
            "Tells whether two values hold the same.",
            "(equal? '(1 2) '(1 2))",
        ],
    ),
    (
        Native::Likeness(Likeness::IsProcedure),
        ONE,
        [
            "procedure?",
            "value",
            "#t or #f",
            "Tells whether a value is a function.",
            "(procedure? car)",
        ],
    ),
];

const LISTS: &[(Native, Count, [&str; 5])] = &[
    (
        Native::Listing(Listing::Cons),
        TWO,
        [
            "cons",
            "first rest",
            "a pair",
            "Puts a value before a list.",
            "(cons 1 '(2))",
        ],
    ),
    (
        Native::Listing(Listing::Car),
        ONE,
        [
            "car",
            "pair",
            "a value",
            "Gives the first element of a list.",
            "(car '(1 2))",
        ],
    ),
    (
        Native::Listing(Listing::Cdr),
        ONE,
        [
            "cdr",
            "pair",
            "a value",
            "Gives a list without its first element.",
            "(cdr '(1 2))",
        ],
    ),
    (
        Native::Listing(Listing::Cadr),
        ONE,
        [
            "cadr",
            "list",
            "a value",
            "Gives the second element of a list.",
            "(cadr '(1 2))",
        ],
    ),
    (
        Native::Listing(Listing::Cddr),
        ONE,
        [
            "cddr",
            "list",
            "a value",
            "Gives a list without its first two elements.",
            "(cddr '(1 2 3))",
        ],
    ),
    (
        Native::Listing(Listing::Caddr),
        ONE,
        [
            "caddr",
            "list",
            "a value",
            "Gives the third element of a list.",
            "(caddr '(1 2 3))",
        ],
    ),
    (
        Native::Listing(Listing::List),
        ANY,
        [
            "list",
            "value ...",
            "a list",
            "Makes a list of its arguments.",
            "(list 1 2)",
        ],
    ),
    (
        Native::Listing(Listing::Append),
        ANY,
        [
            "append",
            "list ...",
            "a list",
            "Joins lists.",
            "(append '(1) '(2))",
        ],
    ),
    (
        Native::Listing(Listing::Reverse),
        ONE,
        [
            "reverse",
            "list",
            "a list",
            "Gives the elements from the last to the first.",
            "(reverse '(1 2))",
        ],
    ),
    (
        Native::Listing(Listing::Length),
        ONE,
        [
            "length",
            "list",
            "an integer",
            "Counts the elements of a list.",
            "(length '(1 2))",
        ],
    ),
    (
        Native::Listing(Listing::ListRef),
        TWO,
        [
            "list-ref",
            "list place",
            "a value",
            "Gives the element at a place, counted from 0.",
            "(list-ref '(1 2) 0)",
        ],
    ),
    (
        Native::Listing(Listing::ListTail),
        TWO,
        [
            "list-tail",
            "list count",
            "a list",
            "Gives a list without its first elements.",
            "(list-tail '(1 2 3) 2)",
        ],
    ),
    (
        Native::Listing(Listing::Memq),
        TWO,
        [
            "memq",
            "value list",
            "a list or #f",
            "Gives the list from the first element that is eq? to a value.",
            "(memq 'b '(a b c))",
        ],
    ),
    (
        Native::Listing(Listing::Member),
        TWO,
        [
            "member",
            "value list",
            "a list or #f",
            "Gives the list from the first element that is equal? to a value.",
            "(member \"b\" '(\"a\" \"b\"))",
        ],
    ),
    (
        Native::Listing(Listing::Assq),
        TWO,
        [
            "assq",
            "value list-of-pairs",
            "a pair or #f",
            "Gives the first pair whose first part is eq? to a value.",
            "(assq 'b '((a 1) (b 2)))",
        ],
    ),
    (
        Native::Listing(Listing::Assoc),
        TWO,
        [
            "assoc",
            "value list-of-pairs",
            "a pair or #f",
            "Gives the first pair whose first part is equal? to a value.",
            "(assoc \"b\" '((\"a\" 1) (\"b\" 2)))",
        ],
    ),
    (
        Native::Listing(Listing::IsNull),
        ONE,
        [
            "null?",
            "value",
            "#t or #f",
            "Tells whether a value is the empty list.",
            "(null? '())",
        ],
    ),
    (
        Native::Listing(Listing::IsPair),
        ONE,
        [
            "pair?",
            "value",
            "#t or #f",
            "Tells whether a value is a pair.",
            "(pair? '(1))",
        ],
    ),
    (
        Native::Listing(Listing::IsList),
        ONE,
        [
            "list?",
            "value",
            "#t or #f",
            "Tells whether a value is a list.",
            "(list? '(1))",
        ],
    ),
    (
        Native::Listing(Listing::Iota),
        (1, Some(3)),
        [
            "iota",
            "count [start [step]]",
            "a list of numbers",
            "Makes a list of numbers that begins with start and grows by step.",
            "(iota 3)",
        ],
    ),
];

const WALKS: &[(Native, Count, [&str; 5])] = &[
    (
        Native::Walking(Walking::Map),
        FROM_TWO,
        [
            "map",
            "function list ...",
            "a list",
            "Gives the results of a function for each element.",
            "(map abs '(-1 2))",
        ],
    ),
    (
        Native::Walking(Walking::ForEach),
        FROM_TWO,
        [
            "for-each",
            "function list ...",
            "#f",
            "Calls a function with each element.",
            "(for-each car '())",
        ],
    ),
    (
        Native::Walking(Walking::Filter),
        TWO,
        [
            "filter",
            "test list",
            "a list",
            "Gives the elements for which a test is true.",
            "(filter even? '(1 2))",
        ],
    ),
    (
        Native::Walking(Walking::Fold),
        THREE,
        [
            "fold",
            "function start list",
            "a value",
            "Calls a function with each element and the result so far, from the first element.",
            "(fold + 0 '(1 2))",
        ],
    ),
    (
        Native::Walking(Walking::FoldRight),
        THREE,
        [
            "fold-right",
            "function start list",
            "a value",
            "Calls a function with each element and the result so far, from the last element.",
            "(fold-right cons '() '(1 2))",
        ],
    ),
    (
        Native::Walking(Walking::Find),
        TWO,
        [
            "find",
            "test list",
            "a value or #f",
            "Gives the first element for which a test is true.",
            "(find even? '(1 2))",
        ],
    ),
    (
        Native::Walking(Walking::Any),
        TWO,
        [
            "any",
            "test list",
            "a value or #f",
            "Gives the first true value of a test.",
            "(any even? '(1 2))",
        ],
    ),
    (
        Native::Walking(Walking::Every),
        TWO,
        [
            "every",
            "test list",
            "a value or #f",
            "Gives #f when a test fails for an element, and else its last value.",
            "(every even? '(2 4))",
        ],
    ),
    (
        Native::Control(Control::Sort),
        TWO,
        [
            "sort",
            "list before?",
            "a list",
            "Orders a list, and keeps the order of elements that before? does not tell apart.",
            "(sort '(2 1) <)",
        ],
    ),
];

const TEXTS: &[(Native, Count, [&str; 5])] = &[
    (
        Native::Textual(Textual::IsText),
        ONE,
        [
            "string?",
            "value",
            "#t or #f",
            "Tells whether a value is a string.",
            "(string? \"a\")",
        ],
    ),
    (
        Native::Textual(Textual::Length),
        ONE,
        [
            "string-length",
            "string",
            "an integer",
            "Counts the Unicode scalar values of a string.",
            "(string-length \"ab\")",
        ],
    ),
    (
        Native::Textual(Textual::Substring),
        THREE,
        [
            "substring",
            "string start end",
            "a string",
            "Gives the part of a string from one place up to another, counted from 0.",
            "(substring \"abc\" 0 2)",
        ],
    ),
    (
        Native::Textual(Textual::Append),
        ANY,
        [
            "string-append",
            "string ...",
            "a string",
            "Joins strings.",
            "(string-append \"a\" \"b\")",
        ],
    ),
    (
        Native::Textual(Textual::Equal),
        FROM_TWO,
        [
            "string=?",
            "string ...",
            "#t or #f",
            "Tells whether all strings are equal.",
            "(string=? \"a\" \"a\")",
        ],
    ),
    (
        Native::Textual(Textual::Less),
        FROM_TWO,
        [
            "string<?",
            "string ...",
            "#t or #f",
            "Tells whether each string stands before the next.",
            "(string<? \"a\" \"b\")",
        ],
    ),
    (
        Native::Textual(Textual::Upcase),
        ONE,
        [
            "string-upcase",
            "string",
            "a string",
            "Gives a string in capital letters.",
            "(string-upcase \"a\")",
        ],
    ),
    (
        Native::Textual(Textual::Downcase),
        ONE,
        [
            "string-downcase",
            "string",
            "a string",
            "Gives a string in small letters.",
            "(string-downcase \"A\")",
        ],
    ),
    (
        Native::Textual(Textual::Contains),
        TWO,
        [
            "string-contains",
            "text part",
            "an integer or #f",
            "Gives the place of the first part in a text, counted from 0.",
            "(string-contains \"a tab\" \"tab\")",
        ],
    ),
    (
        Native::Textual(Textual::Prefix),
        TWO,
        [
            "string-prefix?",
            "part text",
            "#t or #f",
            "Tells whether a text starts with a part.",
            "(string-prefix? \"a\" \"ab\")",
        ],
    ),
    (
        Native::Textual(Textual::Suffix),
        TWO,
        [
            "string-suffix?",
            "part text",
            "#t or #f",
            "Tells whether a text ends with a part.",
            "(string-suffix? \"b\" \"ab\")",
        ],
    ),
    (
        Native::Textual(Textual::Join),
        TWO,
        [
            "string-join",
            "list separator",
            "a string",
            "Joins the strings of a list with a separator between them.",
            "(string-join '(\"a\" \"b\") \"-\")",
        ],
    ),
    (
        Native::Textual(Textual::Split),
        TWO,
        [
            "string-split",
            "text separator",
            "a list of strings",
            "Gives the parts of a text between the separators.",
            "(string-split \"a-b\" \"-\")",
        ],
    ),
    (
        Native::Textual(Textual::Trim),
        ONE,
        [
            "string-trim",
            "text",
            "a string",
            "Gives a text without the spaces, tabs and line ends at its two ends.",
            "(string-trim \" a \")",
        ],
    ),
    (
        Native::Textual(Textual::IsSymbol),
        ONE,
        [
            "symbol?",
            "value",
            "#t or #f",
            "Tells whether a value is a symbol.",
            "(symbol? 'a)",
        ],
    ),
    (
        Native::Textual(Textual::OfASymbol),
        ONE,
        [
            "symbol->string",
            "symbol",
            "a string",
            "Gives the text of a symbol.",
            "(symbol->string 'a)",
        ],
    ),
];

const TABLES_OF_NAMES: &[(Native, Count, [&str; 5])] = &[
    (
        Native::Tabular(Tabular::Table),
        ANY,
        [
            "table",
            ":name value ...",
            "a table",
            "Makes a table of names and values.",
            "(table :a 1)",
        ],
    ),
    (
        Native::Tabular(Tabular::IsTable),
        ONE,
        [
            "table?",
            "value",
            "#t or #f",
            "Tells whether a value is a table.",
            "(table? (table))",
        ],
    ),
    (
        Native::Tabular(Tabular::Get),
        (2, Some(3)),
        [
            "get",
            "table :name [value-when-missing]",
            "a value",
            "Gives the value under a name.",
            "(get (table :a 1) :a)",
        ],
    ),
    (
        Native::Tabular(Tabular::Put),
        THREE,
        [
            "put",
            "table :name value",
            "a table",
            "Gives a table with another value under a name.",
            "(put (table :a 1) :a 2)",
        ],
    ),
    (
        Native::Tabular(Tabular::Has),
        TWO,
        [
            "has?",
            "table :name",
            "#t or #f",
            "Tells whether a table has a name.",
            "(has? (table :a 1) :a)",
        ],
    ),
    (
        Native::Tabular(Tabular::Keys),
        ONE,
        [
            "keys",
            "table",
            "a list of symbols",
            "Gives the names of a table in the order in which they were first put.",
            "(keys (table :a 1))",
        ],
    ),
];

const CONTROLS: &[(Native, Count, [&str; 5])] = &[
    (
        Native::Control(Control::Apply),
        FROM_TWO,
        [
            "apply",
            "function value ... list",
            "a value",
            "Calls a function with the elements of a list as its last arguments.",
            "(apply + '(1 2))",
        ],
    ),
    (
        Native::Control(Control::Error),
        FROM_ONE,
        [
            "error",
            "message value ...",
            "nothing",
            "Ends the evaluation, or the body of a guard, with an error.",
            "(guard (e (#t (error-object-message e))) (error \"no tab\" 3))",
        ],
    ),
    (
        Native::Control(Control::Raise),
        ONE,
        [
            "raise",
            "value",
            "nothing",
            "Ends the evaluation, or the body of a guard, with a value.",
            "(guard (e (#t e)) (raise 42))",
        ],
    ),
];

const FAILURES: &[(Native, Count, [&str; 5])] = &[
    (
        Native::Failing(Failing::IsErrorObject),
        ONE,
        [
            "error-object?",
            "value",
            "#t or #f",
            "Tells whether a value is an error.",
            "(guard (e (#t (error-object? e))) (car '()))",
        ],
    ),
    (
        Native::Failing(Failing::Message),
        ONE,
        [
            "error-object-message",
            "error",
            "a string",
            "Gives the message of an error.",
            "(guard (e (#t (error-object-message e))) (error \"no tab\"))",
        ],
    ),
    (
        Native::Failing(Failing::Irritants),
        ONE,
        [
            "error-object-irritants",
            "error",
            "a list",
            "Gives the values that error was given beside its message.",
            "(guard (e (#t (error-object-irritants e))) (error \"no tab\" 3))",
        ],
    ),
    (
        Native::Failing(Failing::Kind),
        ONE,
        [
            "error-kind",
            "error",
            "a symbol",
            "Gives the kind of an error.",
            "(guard (e (#t (error-kind e))) (car '()))",
        ],
    ),
    (
        Native::Failing(Failing::IsRefused),
        ONE,
        [
            "refused?",
            "value",
            "#t or #f",
            "Tells whether a value is a refusal of an operation.",
            "(refused? #f)",
        ],
    ),
    (
        Native::Failing(Failing::Reason),
        ONE,
        [
            "refusal-reason",
            "refusal",
            "a symbol",
            "Gives the reason of a refusal.",
            "(define (reason-of result) (if (refused? result) (refusal-reason result) #f))",
        ],
    ),
];

pub const FORMS: [(FormName, [&str; 5]); 20] = [
    (
        FormName::Define,
        [
            "define",
            "name value, or (name parameter ...) body ...",
            "nothing",
            "Gives a name to a value or to a function.",
            "(define (twice x) (* 2 x))",
        ],
    ),
    (
        FormName::Lambda,
        [
            "lambda",
            "(parameter ...) body ...",
            "a function",
            "Makes a function.",
            "((lambda (x) (* 2 x)) 3)",
        ],
    ),
    (
        FormName::If,
        [
            "if",
            "test then [else]",
            "a value",
            "Evaluates one of two forms.",
            "(if #t 1 2)",
        ],
    ),
    (
        FormName::Cond,
        [
            "cond",
            "(test body ...) ... [(else body ...)]",
            "a value",
            "Evaluates the body of the first test that is true.",
            "(cond (#f 1) (else 2))",
        ],
    ),
    (
        FormName::Case,
        [
            "case",
            "value ((datum ...) body ...) ... [(else body ...)]",
            "a value",
            "Evaluates the body of the first list that holds a value.",
            "(case 1 ((1 2) \"low\") (else \"high\"))",
        ],
    ),
    (
        FormName::Else,
        [
            "else",
            "body ...",
            "a value",
            "Stands in place of the last test of cond, case and guard.",
            "(cond (#f 1) (else 2))",
        ],
    ),
    (
        FormName::When,
        [
            "when",
            "test body ...",
            "a value or #f",
            "Evaluates a body when a test is true.",
            "(when #t 1)",
        ],
    ),
    (
        FormName::Unless,
        [
            "unless",
            "test body ...",
            "a value or #f",
            "Evaluates a body when a test is #f.",
            "(unless #f 1)",
        ],
    ),
    (
        FormName::And,
        [
            "and",
            "form ...",
            "a value",
            "Gives #f at the first form that is #f, and else the last value.",
            "(and 1 2)",
        ],
    ),
    (
        FormName::Or,
        [
            "or",
            "form ...",
            "a value",
            "Gives the first value that is true, and else #f.",
            "(or #f 2)",
        ],
    ),
    (
        FormName::Let,
        [
            "let",
            "[name] ((name value) ...) body ...",
            "a value",
            "Binds names for a body, and with a name before them makes a loop.",
            "(let loop ((n 3)) (if (= n 0) 0 (loop (- n 1))))",
        ],
    ),
    (
        FormName::LetInOrder,
        [
            "let*",
            "((name value) ...) body ...",
            "a value",
            "Binds names one after another, so that each value sees the names before it.",
            "(let* ((a 1) (b (+ a 1))) b)",
        ],
    ),
    (
        FormName::LetRecursive,
        [
            "letrec",
            "((name function) ...) body ...",
            "a value",
            "Binds functions that may call each other.",
            "(letrec ((f (lambda (n) (if (= n 0) 0 (f (- n 1)))))) (f 2))",
        ],
    ),
    (
        FormName::Begin,
        [
            "begin",
            "form ...",
            "a value",
            "Evaluates forms in their order and gives the last value.",
            "(begin 1 2)",
        ],
    ),
    (
        FormName::Quote,
        [
            "quote",
            "datum",
            "the datum",
            "Gives what is written without evaluating it, as ' does.",
            "(quote (1 2))",
        ],
    ),
    (
        FormName::Quasiquote,
        [
            "quasiquote",
            "datum",
            "the datum",
            "Gives what is written with the parts after a comma evaluated, as ` does.",
            "(quasiquote (1 (unquote (+ 1 1))))",
        ],
    ),
    (
        FormName::Unquote,
        [
            "unquote",
            "form",
            "a value",
            "Evaluates a part of a quasiquote, as a comma does.",
            "`(1 ,(+ 1 1))",
        ],
    ),
    (
        FormName::UnquoteSplicing,
        [
            "unquote-splicing",
            "form",
            "a list",
            "Puts the elements of a list into a quasiquote, as ,@ does.",
            "`(1 ,@(list 2 3))",
        ],
    ),
    (
        FormName::Guard,
        [
            "guard",
            "(name (test body ...) ...) body ...",
            "a value",
            "Handles an error of a body with the clauses.",
            "(guard (e (#t (error-kind e))) (car '()))",
        ],
    ),
    (
        FormName::Load,
        [
            "load",
            "\"path\"",
            "nothing",
            "Reads another file of the configuration, at the top of a file.",
            "(load \"keys.scm\")",
        ],
    ),
];
