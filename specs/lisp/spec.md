# lisp

## Purpose

A user, and the coding agents that work for the user, write in a Lisp how hanji looks and what its keys do. This spec says what that language is, what the app offers to it, what bounds it, and what happens when a configuration fails or changes while the app runs.

The words of this spec:

- The configuration of the user is the Lisp files under `~/.config/hanji/`. The default configuration is the one that the app holds in itself. It is written in the same Lisp.
- An evaluation is one run of Lisp code. There are three kinds: loading the files, building a part of the look, and running a command.
- A part is a function that describes one region of the window. A node is one piece of that description, and a tree is a node with all that it holds.
- A command is a function with a name that a key or a click runs.
- The view is the value in which the app gives the Lisp the tabs, their statuses and the state of the window.
- An operation is a function of the app that does something outside the Lisp. A refusal is the value that an operation returns when the rules of the holder or of the app say no. An error is the end of an evaluation, or of the part of it that a `guard` surrounds.
- The configuration in force is the one whose keys, commands and parts the app uses now.
- A notice is a line of text that the app itself shows, as the spec `window` says.

What a tab is, its default keys and which report of an agent gives the status of its tab are in the spec `tabs`. The states and the kinds that an agent can report are in the spec `engine`. How a tree is laid out and drawn, fonts, notices, the input of keys and the menu are in the spec `window`. The rules by which the holder accepts a request are in the specs `tabs` and `holder`. How the window comes to show the holder of another device is in the spec `remote`.

## Requirements

### Requirement: The text of a configuration is written as Scheme writes it

A file is UTF-8 text that holds forms in the notation of R7RS Scheme: lists in `(` and `)`, a pair with a dot, symbols, strings with the escapes `\n`, `\t`, `\\`, `\"` and `\x<hex>;`, integers, decimals, `#t`, `#f`, `#true`, `#false`, the marks `'`, `` ` ``, `,` and `,@`, and comments from `;` to the end of the line. A symbol may hold letters outside ASCII. Other notation is an error of the kind `read` that names the characters found and what stands in their place.

#### Scenario: A form in the notation of Scheme

- **WHEN** a file holds `(define names '("a" "b"))` and a comment after `;`
- **THEN** `names` is a list of the two strings, and the comment has no effect

#### Scenario: Each other notation that is read

- **WHEN** a file holds `'(a . b)`, `"\n\t\\\"\xD55C;"`, `-3`, `2.5`, `#t`, `#f`, `#true`, `#false` and `` `(1 ,x ,@y) ``
- **THEN** each is read as the value that R7RS gives it

#### Scenario: A name in Korean

- **WHEN** a file holds `(define 목록 1)`, and `목록` is evaluated
- **THEN** the result is 1

#### Scenario: Notation of Scheme that is left out

- **WHEN** a file holds `[x 1]`, `{x 1}`, `#(1 2)`, `#\a`, `#| text |#` or `#;x`
- **THEN** each is an error of the kind `read` at its first character, and the error names the characters found and what is written in their place

#### Scenario: A file that is not UTF-8

- **WHEN** a file holds the byte `0xFF`
- **THEN** loading ends with an error of the kind `read` that gives the line and the column of that byte

### Requirement: A symbol that starts with a colon stands for itself

A symbol whose first character is `:` is the name of a property. It evaluates to itself, and no form binds it.

#### Scenario: A property name is evaluated

- **WHEN** `(list :width 40)` is evaluated without a definition of `:width`
- **THEN** the result is a list of the symbol `:width` and the number 40

#### Scenario: A property name is defined

- **WHEN** a file holds `(define :width 40)`
- **THEN** loading ends with an error at `:width`

#### Scenario: Another form binds a property name

- **WHEN** a file binds `:width` as a parameter of a `lambda`, in a `let`, a `let*`, a `letrec` or a `let` with a name, or as the variable of a `guard`
- **THEN** loading ends with an error at `:width`

### Requirement: Only `#f` is false

In `if`, `cond`, `when`, `unless`, `and`, `or` and `not`, the value `#f` is false and every other value is true.

#### Scenario: A value that another Lisp takes as false

- **WHEN** `(if '() 1 2)` and `(if 0 1 2)` are evaluated
- **THEN** each gives 1

#### Scenario: Such a value in the other forms

- **WHEN** `(cond ('() 1) (else 2))`, `(when 0 1)`, `(unless "" 1)`, `(and 0 1)`, `(or '() 1)` and `(not 0)` are evaluated
- **THEN** the results are 1, 1, `#f`, 1, `'()` and `#f`

#### Scenario: `#f` in each form

- **WHEN** `(if #f 1 2)`, `(cond (#f 1) (else 2))`, `(when #f 1)`, `(unless #f 1)`, `(and #f 1)`, `(or #f 1)` and `(not #f)` are evaluated
- **THEN** the results are 2, 2, `#f`, 1, `#f`, 1 and `#t`

### Requirement: The core forms do what R7RS says

The forms are `define`, `lambda`, `if`, `cond` with `else` and without `=>`, `case` with `else`, `when`, `unless`, `and`, `or`, `let`, `let*`, `letrec`, `let` with a name, `begin`, `quote`, `quasiquote` with `unquote` and `unquote-splicing`, and `guard`. Each gives the result that R7RS gives, and `define` at the start of a body makes a name of that body. A `define` in another place than the top of a file and the start of a body is an error of the kind `not-allowed-here`. A form that is not well made is an error that loading gives before anything is evaluated, also in a function that nothing calls. It has the kind `arguments` when the form has too few or too many parts, `type` when a part has another shape, and `duplicate` when the form binds one name twice, which `let*` alone may do. A form whose result R7RS leaves open, such as `if` without an alternative or `when` whose test is `#f`, gives `#f`. The arguments of a call and the first values of a `let` are evaluated from the left to the right.

#### Scenario: An expression of each form

- **WHEN** the table of expressions of the tests, which holds at least three for each form with the result that R7RS gives, is evaluated
- **THEN** each expression gives the result that stands beside it

#### Scenario: A definition at the start of a body

- **WHEN** the file defines `x` as 1, and a function whose body is `(define x 2) (+ x 1)` is called
- **THEN** the call gives 3, and the `x` of the file is still 1

#### Scenario: A definition in another place

- **WHEN** a file holds `(list (define a 1))`, `(lambda () 1 (define a 1))` or `(if 1 (define a 1))`
- **THEN** loading ends with an error of the kind `not-allowed-here` at that `define`

#### Scenario: A form that is not well made in a function that nothing calls

- **WHEN** three configurations each define a function that nothing calls, whose body is `(if)`, `(let ((x)) x)` or `(lambda (x x) x)`
- **THEN** loading and `hanji check` give for each an error in that form, of the kind `arguments`, `type` and `duplicate`

#### Scenario: A clause of `cond` with `=>`

- **WHEN** a file holds `(cond (1 => abs))`
- **THEN** loading ends with an error of the kind `unknown-name` at `=>`

#### Scenario: A form whose result R7RS leaves open

- **WHEN** `(if #f 1)`, `(when #f 1)`, `(unless #t 1)`, `(cond (#f 1))`, `(case 3 ((1) 1))` and `(for-each car '())` are evaluated
- **THEN** each gives `#f`

#### Scenario: Two arguments that each do something

- **WHEN** a command evaluates `(list (open-tab :folder "~/a") (open-tab :folder "~/b"))`, and another binds the same two calls to two names of one `let`
- **THEN** each command opens the tab in `~/a` first and the tab in `~/b` second

### Requirement: A function and a value share one namespace

A name in the place of a function means what it means in the place of an argument.

#### Scenario: A function is passed by its name

- **WHEN** `(map string-length '("a" "bc"))` is evaluated
- **THEN** the result is `(1 2)`

#### Scenario: A name that holds a function is called

- **WHEN** `(let ((f string-length)) (f "ab"))` and `((lambda (f) (f "ab")) string-length)` are evaluated
- **THEN** each gives 2

### Requirement: Names have lexical scope

A name means the nearest binding in the text around it, and a function keeps the bindings of the place where it was written.

#### Scenario: A caller has a binding of the same name

- **WHEN** a function that reads the file's `width` is called from inside a `let` that binds another `width`
- **THEN** the function reads the `width` of the file

#### Scenario: A function is called after the form around it ended

- **WHEN** a file holds `(define add-two (let ((n 2)) (lambda (x) (+ x n))))` and `(add-two 1)` is evaluated
- **THEN** the result is 3

#### Scenario: Two bindings stand around a name

- **WHEN** `(let ((n 1)) (let ((n 2)) n))` is evaluated
- **THEN** the result is 2

### Requirement: A call in tail position takes no depth

A call in the tail position that R7RS defines does not add to the depth of nested calls, so a function that calls itself there is bounded by the steps and by the memory alone.

#### Scenario: A loop longer than the limit on depth

- **WHEN** a `let` with a name counts from 0 to 50,000 by calling itself in tail position while a command runs
- **THEN** it returns 50,000

#### Scenario: Each tail position

- **WHEN** functions call themselves 20,000 times as the last form of `if`, `cond`, `case`, `and`, `or`, `when`, `unless`, `let`, `let*`, `letrec` and `begin` and by `apply`, and two functions call each other as often, each in a command of its own
- **THEN** no command ends with an error of the kind `limit-depth`

### Requirement: A value never changes after it was made

No form and no function changes a value or gives a bound name another value. `set!`, `set-car!`, `set-cdr!`, `string-set!` and `vector-set!` are errors of the kind `unknown-name`, and the error names `define-value` with `set-value!` for what has to change.

#### Scenario: A configuration uses a form that changes a value

- **WHEN** a file holds `(set! width 300)`, or a call of `set-car!`, `set-cdr!`, `string-set!` or `vector-set!`
- **THEN** loading ends with an error of the kind `unknown-name` at that name, which names `define-value` and `set-value!`

#### Scenario: A table gets another entry

- **WHEN** `(put t :a 2)` is evaluated on a table `t` whose `:a` is 1
- **THEN** the result is a table whose `:a` is 2, and the `:a` of `t` is still 1

#### Scenario: A list is given to a function that orders or joins

- **WHEN** `(sort names string<?)`, `(reverse names)` and `(append names names)` are evaluated on a list `names` of `"b"` and `"a"`
- **THEN** each gives a new list, and `names` is still `("b" "a")`

### Requirement: Numbers are 64-bit integers and decimals

An integer has 64 bits with a sign, and a decimal is an IEEE 754 number of 64 bits. `/` gives an integer when the division leaves no rest and a decimal otherwise. A result that no finite number holds is an error of the kind `number`, and so is a number of a file that does not fit. `string->number` gives `#f` for a text of such a number.

#### Scenario: A division

- **WHEN** `(/ 6 3)` and `(/ 1 4)` are evaluated
- **THEN** the results are 2 and 0.25

#### Scenario: A sum that does not fit

- **WHEN** 1 is added to 9223372036854775807
- **THEN** the evaluation ends with an error of the kind `number`, and no wrapped number is given

#### Scenario: The other results that do not fit

- **WHEN** `(- -9223372036854775808 1)`, `(* 9223372036854775807 2)`, `(abs -9223372036854775808)` or `(quotient -9223372036854775808 -1)` is evaluated
- **THEN** the evaluation ends with an error of the kind `number`

#### Scenario: A written integer that does not fit

- **WHEN** one file holds `9223372036854775808`, and another holds `(string->number "9223372036854775808")`
- **THEN** loading the first ends with an error of the kind `number` at that integer, and the call in the second gives `#f`

#### Scenario: A division by zero

- **WHEN** `(/ 1 0)`, `(/ 1.0 0)` or `(modulo 1 0)` is evaluated
- **THEN** the evaluation ends with an error of the kind `number`

#### Scenario: A decimal that does not fit

- **WHEN** 10.0 is multiplied by itself until the result is above the largest decimal of 64 bits
- **THEN** the evaluation ends with an error of the kind `number`, and no infinite number is given

### Requirement: A table holds values under names

`(table :a 1 :b 2)` makes a table. A name is a symbol that starts with a colon, and another value in its place is an error of the kind `type`. A name that stands twice in one call of `table` is an error of the kind `value`. `get`, `put`, `has?` and `keys` read it and make changed ones, and `keys` gives the names in the order in which they were first put. `get` on a name that the table lacks gives the third argument, and is an error of the kind `value` that lists the names of the table when there is no third argument. Two tables are `equal?` when they hold equal values under the same names, in any order.

#### Scenario: A name that is there

- **WHEN** `(get (table :a 1) :a)` is evaluated
- **THEN** the result is 1

#### Scenario: A misspelled name

- **WHEN** `(get tab :nmae)` is evaluated on a tab of the view
- **THEN** the evaluation ends with an error of the kind `value` at that call that lists `:name` among the names of the table

#### Scenario: A name that may be missing

- **WHEN** `(get (table :a 1) :b 0)` is evaluated
- **THEN** the result is 0

#### Scenario: The names of a table that was changed

- **WHEN** `(keys (put (put (table :b 1) :a 2) :b 3))` is evaluated
- **THEN** the result is `(:b :a)`

#### Scenario: Whether a table has a name

- **WHEN** `(has? (table :a #f) :a)` and `(has? (table :a #f) :b)` are evaluated
- **THEN** the results are `#t` and `#f`

#### Scenario: A number or a string as a name

- **WHEN** `(put (table) 3 "x")` or `(table "a" 1)` is evaluated
- **THEN** the evaluation ends with an error of the kind `type` that says that a symbol with a colon was expected

#### Scenario: A symbol without a colon as a name

- **WHEN** `(table 'a 1)`, `(get (table :a 1) 'a)` or `(has? (table :a 1) 'a)` is evaluated
- **THEN** the evaluation ends with an error of the kind `type` that says that a symbol with a colon was expected

#### Scenario: A name that stands twice

- **WHEN** `(table :a 1 :a 2)` is evaluated
- **THEN** the evaluation ends with an error of the kind `value` that names `:a`

#### Scenario: Two tables are compared

- **WHEN** `(equal? (table :a 1 :b 2) (table :b 2 :a 1))`, `(equal? (table :a 1) (table :a 2))` and `(equal? (table :a 1) (table :a 1 :b 2))` are evaluated
- **THEN** the results are `#t`, `#f` and `#f`

### Requirement: The functions on values carry the names of Scheme

The language offers these functions, and no other function that acts on values alone:

| On | Names |
| --- | --- |
| Numbers | `+` `-` `*` `/` `quotient` `remainder` `modulo` `abs` `min` `max` `floor` `ceiling` `round` `truncate` `=` `<` `>` `<=` `>=` `zero?` `positive?` `negative?` `even?` `odd?` `number?` `integer?` `number->string` `string->number` |
| Truth and likeness | `not` `boolean?` `eq?` `eqv?` `equal?` |
| Pairs and lists | `cons` `car` `cdr` `cadr` `cddr` `caddr` `list` `append` `reverse` `length` `list-ref` `list-tail` `memq` `member` `assq` `assoc` `null?` `pair?` `list?` `map` `for-each` `filter` `fold` `fold-right` `find` `any` `every` `iota` `sort` |
| Strings and symbols | `string?` `string-length` `substring` `string-append` `string=?` `string<?` `string-upcase` `string-downcase` `string-contains` `string-prefix?` `string-suffix?` `string-join` `string-split` `string-trim` `symbol?` `symbol->string` |
| Tables | `table` `table?` `get` `put` `has?` `keys` |
| Functions and errors | `procedure?` `apply` `error` `raise` `error-object?` `error-object-message` `error-object-irritants` `error-kind` |
| Refusals | `refused?` `refusal-reason` |

Each of these functions that R7RS defines gives the result that R7RS gives for the arguments that this language takes. `member` and `assoc` take two arguments and compare as `equal?` does. `string->number` and `number->string` take one argument, and `string->number` reads the notation of this language alone. `string-downcase` gives the same small letter for a capital letter wherever it stands, so a capital sigma becomes `σ` at the end of a word too.

#### Scenario: A capital sigma at the end of a word

- **WHEN** `(string-downcase "ΟΔΟΣ ΣΑΣ")` is evaluated
- **THEN** the result is `"οδοσ σασ"`

#### Scenario: Each function with accepted arguments

- **WHEN** the table of expressions of the tests, which holds at least two for each name, is evaluated
- **THEN** each expression gives the result that stands beside it

#### Scenario: A decimal halfway between two integers

- **WHEN** `(round 2.5)` and `(round 3.5)` are evaluated
- **THEN** the results are 2.0 and 4.0

#### Scenario: An integer beside the decimal nearest to it

- **WHEN** `(= 9007199254740992.0 9007199254740993)` and `(< 9007199254740992.0 9007199254740993)` are evaluated
- **THEN** the results are `#f` and `#t`

#### Scenario: `member` and `assoc` compare

- **WHEN** `(member (list 'a) '(b (a) c))`, `(member 2.0 '(1 2))` and `(assoc (list 'a) '(((a)) ((b))))` are evaluated
- **THEN** the results are `((a) c)`, `#f` and `((a))`

#### Scenario: An argument that Scheme takes and this language does not

- **WHEN** `(member 1 '(1) =)`, `(assoc 1 '((1 2)) =)`, `(string->number "ff" 16)` or `(number->string 10 2)` is evaluated
- **THEN** the evaluation ends with an error of the kind `arguments`

#### Scenario: A function of Scheme that is not offered

- **WHEN** a file holds `(string-copy "a")`
- **THEN** loading ends with an error of the kind `unknown-name` at `string-copy`

#### Scenario: The functions on values are those of the table

- **WHEN** the functions on values that `hanji names` lists are compared with the names of the table
- **THEN** the two hold the same names

### Requirement: The functions that R7RS does not define do what this table says

R7RS defines no function of these names. In the table, `test`, `before?` and `f` are functions:

| Call | Gives |
| --- | --- |
| `(filter test list)` | the elements for which `test` gives a true value, in their order |
| `(find test list)` | the first element for which `test` gives a true value, or `#f` |
| `(any test list)` | the first true value that `test` gives, or `#f` |
| `(every test list)` | `#f` when `test` gives `#f` for an element, or else the value for the last one, and `#t` for the empty list |
| `(fold f start list)` | the result of calling `(f element result)` for each element from the first to the last, with `start` as the first `result` |
| `(fold-right f start list)` | the same from the last element to the first |
| `(iota count start step)` | a list of `count` numbers that begins with `start` and grows by `step`, which are 0 and 1 when they are left out |
| `(sort list before?)` | the elements in the order that `before?` gives, where elements that it does not tell apart keep their order |
| `(string-contains text part)` | the place of the first `part` in `text`, counted from 0, or `#f` |
| `(string-prefix? part text)`, `(string-suffix? part text)` | whether `text` starts or ends with `part` |
| `(string-join list separator)` | the strings of the list with `separator` between them |
| `(string-split text separator)` | the list of strings from which `string-join` with the same separator makes `text`, none of which holds the separator |
| `(string-trim text)` | `text` without the spaces, tabs and line ends at its two ends |

An empty separator of `string-split` is an error of the kind `value`.

#### Scenario: The functions on lists

- **WHEN** `(filter even? '(1 2 3 4))`, `(find even? '(1 2 4))`, `(any even? '(1 3))`, `(every even? '())`, `(fold cons '() '(1 2))`, `(fold-right cons '() '(1 2))`, `(iota 3)`, `(iota 3 1 2)` and `(sort '(2 3 1) <)` are evaluated
- **THEN** the results are `(2 4)`, 2, `#f`, `#t`, `(2 1)`, `(1 2)`, `(0 1 2)`, `(1 3 5)` and `(1 2 3)`

#### Scenario: The functions on strings

- **WHEN** `(string-contains "a tab" "tab")`, `(string-contains "a" "b")`, `(string-prefix? "a" "ab")`, `(string-suffix? "a" "ab")`, `(string-join '("a" "b") "-")`, `(string-split "a--b" "-")` and `(string-trim " a b ")` are evaluated
- **THEN** the results are 2, `#f`, `#t`, `#f`, `"a-b"`, `("a" "" "b")` and `"a b"`

#### Scenario: Elements that the order does not tell apart

- **WHEN** a part sorts the tabs A, B and C so that `:blocked` stands first, and A and C are `:blocked`
- **THEN** the order is A, C, B

#### Scenario: A separator without a character

- **WHEN** `(string-split "ab" "")` is evaluated
- **THEN** the evaluation ends with an error of the kind `value`

### Requirement: Lengths and places in a string count Unicode scalar values

`string-length` and `substring` count Unicode scalar values.

#### Scenario: Korean text is measured and cut

- **WHEN** `(string-length "한지")` and `(substring "한지" 0 1)` are evaluated
- **THEN** the results are 2 and `"한"`

#### Scenario: Characters that other counts take as one or as two

- **WHEN** `(string-length "\x1F600;")` and `(string-length "e\x301;")` are evaluated
- **THEN** the results are 1 and 2

### Requirement: A wrong argument is an error of the Lisp

A function of the language, an operation and a function of the configuration check the count of their arguments, and a function of the language and an operation check their kinds and their ranges. A wrong count and a property that an operation does not have are errors of the kind `arguments`, a wrong kind one of the kind `type`, and a number or a place out of range one of the kind `value`. An operation that gets a wrong argument does nothing.

#### Scenario: Too many arguments for a function of the configuration

- **WHEN** a function with one parameter is called with two arguments
- **THEN** the evaluation ends with an error of the kind `arguments` that says 1 was expected and 2 were found

#### Scenario: Another wrong count

- **WHEN** a command calls a function of the configuration with one argument too few, or `car` or `select-tab` with none or with two
- **THEN** the command ends with an error of the kind `arguments` that gives the count that was expected and the count that was found

#### Scenario: A property that an operation does not have

- **WHEN** a command calls `(open-tab :foldr "~/work")`
- **THEN** the command ends with an error of the kind `arguments` that names `:foldr` and lists `:folder`, `:command` and `:resume-command`, and no tab opens

#### Scenario: An operation gets a number out of range

- **WHEN** a command calls `(set-font-size! 200)`, `(set-font-size! 5)` or `(move-tab 3 0)`
- **THEN** the command ends with an error of the kind `value`, the size of the font and the order of the tabs are as before, and the holder gets no request

#### Scenario: A place outside the list

- **WHEN** `(list-ref '(1 2) 5)` or `(substring "ab" 1 9)` is evaluated
- **THEN** the evaluation ends with an error of the kind `value`, and the app goes on

#### Scenario: A value of another kind

- **WHEN** `(string-append "a" 1)` is evaluated
- **THEN** the evaluation ends with an error of the kind `type` that names the second argument, a string as what was expected and the integer 1 as what was found

#### Scenario: An operation gets a value of another kind

- **WHEN** a command calls `(move-tab 3 "first")`
- **THEN** the command ends with an error of the kind `type`, and the holder gets no request

### Requirement: `guard` handles an error and the evaluation goes on

`(guard (e clause ...) body ...)` evaluates its body. An error inside it that a clause accepts gives the value of that clause. `error-kind`, `error-object-message` and `error-object-irritants` read the error. After `(raise value)` the variable of the `guard` holds that value itself. An error that no clause accepts goes on outward.

#### Scenario: An error of `error` is handled

- **WHEN** `(guard (e (#t (error-object-message e))) (error "no tab" 3))` is evaluated
- **THEN** the result is `"no tab"`

#### Scenario: The body ends without an error

- **WHEN** `(guard (e (#t 0)) (+ 1 2))` is evaluated
- **THEN** the result is 3

#### Scenario: What `error` was given beside the message

- **WHEN** `(guard (e (#t (error-object-irritants e))) (error "no tab" 3))` is evaluated
- **THEN** the result is `(3)`

#### Scenario: A value is raised

- **WHEN** `(guard (e (#t e)) (raise 42))` is evaluated
- **THEN** the result is 42

#### Scenario: An error of the language is handled

- **WHEN** the body calls `(car '())` and a clause tests that `(error-kind e)` is `type`
- **THEN** the evaluation goes on with the value of that clause

#### Scenario: No clause accepts the error

- **WHEN** the one clause of the `guard` gives `#f`
- **THEN** the evaluation ends with the error, whose place is the call that failed and not the `guard`

### Requirement: Every name is known before anything runs

After all files were read and before the first form is evaluated, each name in them, those inside functions that nothing calls included, is a binding of the text around it, a definition of the files or a name of the language or of the app. A name that is none of these is an error of the kind `unknown-name`, which gives the nearest known name when one differs by at most two letters.

#### Scenario: A misspelled name in a function that is not called

- **WHEN** a command that no one ran yet holds `(opne-tab)`
- **THEN** loading ends with an error of the kind `unknown-name` at `opne-tab` that names `open-tab`

#### Scenario: An unknown name stands below a form that would run

- **WHEN** `init.scm` holds `(log-message "ran")` at its top, and a file that it loads after that holds an unknown name
- **THEN** loading ends with the error at that name, and the log holds no `ran`

#### Scenario: A function uses one that stands later

- **WHEN** a function calls another that is defined further down or in a file that is loaded later
- **THEN** loading accepts it, and a call after loading works

#### Scenario: A name that is near no other

- **WHEN** a file holds `(frobnicate)`
- **THEN** loading ends with an error at `frobnicate` that gives no other name

### Requirement: A name is read after its definition ran

A form that reads a definition of the files before that `define` was evaluated ends loading with an error of the kind `not-yet-defined` that gives the place of the `define`. A name of a body or of a `letrec` that is read before its value was evaluated ends the evaluation with the same kind of error, which gives the place where the name is bound.

#### Scenario: A name of a body is read too early

- **WHEN** a command calls a function whose body is `(define a b) (define b 1) a`, or evaluates `(letrec ((a b) (b 1)) a)`
- **THEN** the command ends with an error of the kind `not-yet-defined` at the `b` that was read, which gives the place where `b` is bound

#### Scenario: A name is used while loading before its definition ran

- **WHEN** a form at the top of a file calls a function whose `define` stands below it
- **THEN** loading ends with an error of the kind `not-yet-defined` that gives the place of that `define`

### Requirement: A form of another Lisp is answered with the form of this one

An `unknown-name` error on one of these names gives the replacement that stands beside it:

| Name | Answer |
| --- | --- |
| `nil` | `#f` for false, `'()` for the empty list |
| `t` | `#t` |
| `defun`, `defn`, `defvar`, `setq` | `define` |
| `fn` | `lambda` |
| `define-syntax`, `defmacro`, `let-syntax` | a function, because the language has no macros |
| `do`, `while`, `dolist`, `loop` | `let` with a name, `map` or `for-each` |
| `vector`, `make-vector`, `hash-map`, `make-hash-table` | `list` or `table` |
| `call/cc`, `call-with-current-continuation`, `dynamic-wind`, `condition-case` | `guard` |
| `require`, `import`, `include` | `load` |
| `display`, `print`, `format`, `message` | `log-message` with `string-append` |
| `eval`, `string->symbol` | that the language does not have it |

#### Scenario: Each name of the table

- **WHEN** a file calls a name of the table, such as `defun` in `(defun twice (x) (* 2 x))`
- **THEN** the error at that name gives the answer that stands beside it, `define` for `defun`

#### Scenario: A macro

- **WHEN** a file holds a `define-syntax`
- **THEN** the error says that the language has no macros and names a function as the replacement

### Requirement: The configuration sets each thing once

A name, a command, a part, an example, a value of the configuration, a key or an option that the files of the user set in two places is an error of the kind `duplicate` that gives both places. What the default configuration sets does not count as one of them. The two forms that declare an example share their names.

#### Scenario: Two files set the same thing

- **WHEN** `keys.scm` and `init.scm` both hold `(define-command 'close-tab ...)`, or both set the same name, part, value, key or option
- **THEN** loading ends with an error of the kind `duplicate` that gives the file and the line of each

#### Scenario: One file sets a thing twice

- **WHEN** `init.scm` defines the command `review` on line 3 and again on line 9
- **THEN** loading ends with an error of the kind `duplicate` that gives both lines

#### Scenario: The user sets what the default configuration sets

- **WHEN** the files of the user set a command, a part, a key and an option once each, all of which the default configuration sets too
- **THEN** loading ends without an error

#### Scenario: Two examples of one name

- **WHEN** the files of the user hold `(define-example "줄" ...)` on line 2 and `(define-window-example "줄" ...)` on line 7, or the same form of the two twice with one name
- **THEN** loading ends with an error of the kind `duplicate` that gives both lines

#### Scenario: The user declares an example that the default configuration declares

- **WHEN** the files of the user declare, once, an example with the name of an example of the default configuration, and define, once, a name that the default configuration defines for itself
- **THEN** loading ends without an error

### Requirement: A name of the language or of the app is not defined anew

A `define` at the top of a file on a name that the language or the app offers is an error of the kind `duplicate`. A parameter or a `let` may use such a name inside its own text.

#### Scenario: A definition of `list`

- **WHEN** a file holds `(define (list x) x)`
- **THEN** loading ends with an error of the kind `duplicate` at `list` that says that the language has this name

#### Scenario: A definition of `open-tab`

- **WHEN** a file holds `(define (open-tab) #f)`
- **THEN** loading ends with an error of the kind `duplicate` at `open-tab` that says that the app has this name

#### Scenario: A parameter named as a function

- **WHEN** a function has a parameter `list` and reads it, and another binds `list` in a `let` and reads it there
- **THEN** the first reads its argument and the second the value of the `let`, and `list` outside them is unchanged

### Requirement: The Lisp reaches nothing but the operations

No name of the language or of the app reads or writes a file, opens a connection, starts a program, reads a variable of the environment, reads a clock or gives a random number. The exceptions are:

- `load`, which reads the files of the configuration;
- `open-tab`, `open-drawer` and `open-tab-in-configuration`, which ask the holder to start a program in a terminal;
- `select-tab` and `close-tab`, after which the app asks the holder to start the agent of the tab that the window then shows when that tab is `off`, as the spec `tabs` says;
- `toggle-quick-terminal`, after which `hanji` starts the `hanji-app` of the quick terminal, which asks the holder to start the quick shell, as the spec `quick-terminal` says;
- `send-text` and `paste`, which give input to the program of a terminal, so that a shell runs the commands in it;
- `log-message`, which writes to the log;
- `save-option`, `edit-configuration` and `open-tab-in-configuration`, which write the files that the spec `settings` names, into the folder of the configuration;
- `edit-configuration`, which has macOS open `init.scm` in an app;
- `used-folders`, which gives folders that the app read from a file of its own, and `choose-folder` and `choose-font`, which give what the user chose among the folders and the fonts of the computer.

When an operation shows another tab of this computer, the app keeps the number of that tab in a file of its own, because it shows again the tab it showed last, as the spec `tabs` says. When one opens a tab of this computer, the app keeps the folder in another such file, as that spec says too. When a configuration of the person comes into force, the app keeps the relay that it names, or that it names none, in a file of its own beside the copy of that configuration, because what the person named last goes on while the default configuration is in force, as the spec `remote` says.

#### Scenario: The names are listed

- **WHEN** the list of all names of `hanji names` is compared with the names in this spec
- **THEN** the two hold the same names

#### Scenario: What the names reach

- **WHEN** each name of the language and of the app is called with accepted arguments, with a holder of the tests
- **THEN** the app opens no file but those of the configuration, their copy, the file with the relay beside that copy, the files that the spec `settings` has it write, the log, the one in which it keeps the tab that it showed last and the one with the folders used before, opens no connection to another computer and none to a program of this computer but the holder, and starts no program
- **AND** the holder gets input for a terminal from `send-text` and `paste` alone, and macOS is asked to open `init.scm` and no other file, by `edit-configuration` alone

#### Scenario: The environment, the time and chance change no result

- **WHEN** each name of the language and of the app is called with the same arguments in two runs of the app, which have different variables in their environment and start at different times, with the same holder of the tests and the same files of the app
- **THEN** each call gives the same in both runs

#### Scenario: The names after which the holder starts a program

- **WHEN** a command calls `(select-tab 3)` for a tab that is `off`, another closes the shown tab, after which the window shows the tab 4, which is `off` too, and each other name of the app is called while the agent of the shown tab runs
- **THEN** the holder is asked to start the agent of the tab 3 and that of the tab 4, and apart from these a program for `open-tab`, `open-drawer` and `open-tab-in-configuration`, and the quick shell after `toggle-quick-terminal`, alone

#### Scenario: The number of the shown tab is kept

- **WHEN** a command calls `(select-tab 2)` while the window shows this computer, and another calls `(select-tab 3)` while it shows `회사 맥`
- **THEN** the file in which the app keeps the tab that it showed last holds 2 after the first command and after the second

#### Scenario: The folder of an opened tab is kept

- **WHEN** a command calls `(open-tab :folder "~/shop")` while the window shows this computer, and another calls `(open-tab :folder "~/blog")` while it shows `회사 맥`
- **THEN** the file in which the app keeps the folders used before holds `~/shop` and not `~/blog`

#### Scenario: The relay of the person is kept

- **WHEN** a configuration of the person that names `relay.example.org` came into force, and the app is started with the default configuration
- **THEN** that app uses `relay.example.org`

#### Scenario: That the person names no relay is kept

- **WHEN** a configuration of the person that names `relay.example.org` came into force, after it one whose file of lines holds `set relay off`, and the app is then started with the default configuration
- **THEN** that app uses no relay

#### Scenario: What is given of the folders and the fonts of the computer

- **WHEN** commands call `(choose-folder "폴더를 골라 주세요" 'open-in)` and `(choose-font 'use-font)`, and the user chooses `/Users/person/work` in the panel and `Monaco` in the menu
- **THEN** `open-in` gets `"~/work"` and `use-font` gets `"Monaco"`, and neither the calls nor the two commands get another folder or font of the computer

#### Scenario: The operation of the quick terminal starts no program by itself

- **WHEN** a command calls `(toggle-quick-terminal)` for the first time since hanji was started
- **THEN** the app that ran the command starts no program, `hanji` starts one more `hanji-app`, and that one asks the holder for the quick shell

### Requirement: An error names its place and what was expected

Each error holds its kind, the file, the line and the column of the form that failed, what was expected and what was found. What it holds of a value that was found takes at most 64 KiB: of a longer one it holds a part, and the error keeps its kind. The kinds are `read`, `file`, `unknown-name`, `not-yet-defined`, `duplicate`, `arguments`, `type`, `value`, `number`, `not-allowed-here`, `raised` for an error that the configuration made with `error` or `raise`, `limit-steps`, `limit-depth`, `limit-memory`, `limit-waiting`, and `internal` for a fault of hanji itself, which ends the whole evaluation and which no clause of a `guard` receives. An error inside a called function also holds the names and the places of up to 8 calls that led there, those nearest to the failure. Lines and columns count from 1, and a column counts Unicode scalar values.

#### Scenario: An error inside a function that a command calls

- **WHEN** a command calls `row-of` in `list.scm`, and line 12 there adds a string to a number
- **THEN** the error has the kind `type`, gives `list.scm`, line 12 and the column of the addition, says that a number was expected and which string was found, and lists `row-of` with the place of its call

#### Scenario: An error that the configuration made

- **WHEN** a command calls `(error "no tab" 3)` or `(raise 42)` outside a `guard`
- **THEN** the command ends with an error of the kind `raised` at that call that gives `no tab` and 3, or 42

#### Scenario: A fault of hanji itself

- **WHEN** a test build of the app answers `(open-tab)` with an error of the kind `internal`, and a command calls it in a `guard` whose clause is `#t`
- **THEN** the command ends with the error of the kind `internal`, and the clause is not evaluated

#### Scenario: The word of each other kind

- **WHEN** configurations each hold one of these at the top of `init.scm`: `[x 1]`, a `load` of a file that does not exist, `(opne-tab)`, a call of a function whose `define` stands below it, a second `(define a 1)`, `(car)`, `(get (table) :a)`, `(/ 1 0)` and `(open-tab)`, and commands pass the limit of steps, of depth, of memory and of waiting
- **THEN** the errors have the kinds `read`, `file`, `unknown-name`, `not-yet-defined`, `duplicate`, `arguments`, `value`, `number`, `not-allowed-here`, `limit-steps`, `limit-depth`, `limit-memory` and `limit-waiting`, in this order

#### Scenario: A large value that was found

- **WHEN** a command adds 1 to a string of 8 MiB, another adds 1 to a list of 100,000 numbers, and a third calls `(get (table) name)`, where `name` is defined on another line as a symbol of 100 KiB that starts with a colon
- **THEN** the errors have the kinds `type`, `type` and `value`, and neither the notice nor the log holds more than 64 KiB of the string, the list or the symbol

#### Scenario: More calls than an error holds

- **WHEN** an error happens inside 20 calls that wait for each other
- **THEN** the error holds the names and the places of 8 of them, the innermost and the 7 around it

#### Scenario: An error after Korean letters

- **WHEN** a line holds `(list "한지" (opne-tab))` from its first column
- **THEN** the error at `opne-tab` gives the column 13

#### Scenario: An error after characters that other counts take as one or as two

- **WHEN** a line holds, from its first column, `(list "`, the characters U+1F600, `e` and U+0301, and `" (opne-tab))`
- **THEN** the error at `opne-tab` gives the column 14

### Requirement: An error of parentheses gives the place of the wrong one

A form that is not closed is an error of the kind `read` at its start, which also gives the next line that starts with `(` in the first column, or the end of the file when there is none, as the place before which `)` is missing. A `)` that closes nothing is an error of the kind `read` at its place.

#### Scenario: A form that is not closed

- **WHEN** the form that starts on line 4 lacks its last `)` and line 9 starts with `(` in the first column
- **THEN** the error has the kind `read` and gives line 4 as the form that is not closed and line 9 as the place before which `)` is missing

#### Scenario: The last form is not closed

- **WHEN** the form that starts on line 4 lacks its last `)`, and no later line starts with `(` in the first column
- **THEN** the error gives line 4 as the form that is not closed and the end of the file as the place before which `)` is missing

#### Scenario: A `)` that closes nothing

- **WHEN** a file holds one `)` more than it holds `(`
- **THEN** the error has the kind `read` and gives the place of the first `)` that closes nothing

### Requirement: An evaluation ends at its limit of steps

A step is the evaluation of one form or the call of one function. An evaluation that passes its limit ends with an error of the kind `limit-steps` that gives the limit:

| Evaluation | Steps |
| --- | --- |
| Loading all files of a configuration | 1,000,000 |
| Building one part once | 100,000 |
| Running one command | 1,000,000 |

#### Scenario: A command that never ends

- **WHEN** a command calls itself in tail position without end
- **THEN** it ends with an error of the kind `limit-steps` that gives 1,000,000, and the next key runs its command

#### Scenario: Forms without a call

- **WHEN** the body of one function holds the form `1` 1,000 times, that of another holds it 500 times, and each is called once
- **THEN** the first call counts 500 steps more than the second

#### Scenario: A part that never ends

- **WHEN** a part calls itself in tail position without end
- **THEN** its building ends with an error of the kind `limit-steps` that gives 100,000

#### Scenario: A file that never ends

- **WHEN** a form at the top of a file calls a function that calls itself in tail position without end
- **THEN** loading ends with an error of the kind `limit-steps` that gives 1,000,000

### Requirement: The work inside one call counts as steps

A function of the language that goes over a list, a table or a string adds one step for each element and for each 64 bytes of text that it reads or makes, and the limit is asked before each of them, not after the call.

#### Scenario: One call with more work than the limit

- **WHEN** a part calls `equal?` once on two equal lists of 200,000 elements that were made while loading
- **THEN** the building ends with an error of the kind `limit-steps` with no more than 100,000 steps counted

#### Scenario: A long text is read

- **WHEN** `string-length` is called on a string of 64 KiB and on an empty string
- **THEN** the first call counts 1,024 steps more than the second

#### Scenario: A table is read

- **WHEN** `keys` is called on a table of 1,000 names and on an empty one
- **THEN** the first call counts 1,000 steps more than the second

#### Scenario: A long text is made

- **WHEN** `string-append` makes a string of 64 KiB, and in another call an empty one
- **THEN** the first call counts at least 1,024 steps more than the second

### Requirement: Nested calls end at a depth of 10,000

A call inside the evaluation of another that is still waiting for it adds one to the depth. A call of a function such as `map`, `fold` or `sort`, which waits for the function that it was given, adds one, however many elements it goes over. The 10,001st is an error of the kind `limit-depth`.

#### Scenario: A recursion without end

- **WHEN** a function returns `(+ 1 (f))` where `f` is itself
- **THEN** the evaluation ends with an error of the kind `limit-depth`, and the app goes on

#### Scenario: A recursion over a long list

- **WHEN** a function that is not tail recursive goes over a list of 9,000 elements in a command
- **THEN** it returns its result

#### Scenario: The depth at the limit and past it

- **WHEN** one command nests 10,000 calls that wait for each other, and another nests 10,001
- **THEN** the first gives its result, and the second ends with an error of the kind `limit-depth`

#### Scenario: The depth inside `map`

- **WHEN** one command gives `map` a list of three elements and a function that nests 9,999 calls for each, and another gives it a list of one element and a function that nests 10,000
- **THEN** the first gives its result, and the second ends with an error of the kind `limit-depth`

#### Scenario: The depth inside `fold` and `sort`

- **WHEN** two commands give `fold` and `sort` a list of three elements and a function that nests 9,999 calls each time, and two others give them a list of two elements and a function that nests 10,000
- **THEN** the first two give their results, and the other two end with an error of the kind `limit-depth`

### Requirement: The values of an evaluation end at their limit of memory

The values that an evaluation makes and the calls that wait in it are counted in bytes, with nothing given back before the evaluation ends. The limit is 16 MiB for loading, 4 MiB for building one part and 16 MiB for a command. What would pass it is not made, and the evaluation ends with an error of the kind `limit-memory`.

#### Scenario: A string that doubles

- **WHEN** a command joins a string to itself again and again
- **THEN** it ends with an error of the kind `limit-memory`, and the string that would have passed the limit is never made

#### Scenario: Values that nothing uses any more

- **WHEN** a command makes a string of 1 MiB 20 times and keeps none of them
- **THEN** it ends with an error of the kind `limit-memory`

#### Scenario: Loading and building a part have limits of their own

- **WHEN** a form at the top of a file makes a string of 1 MiB 20 times, and a part of another configuration makes one 5 times
- **THEN** the loading of the first and the building of the second each end with an error of the kind `limit-memory`

#### Scenario: Calls that wait

- **WHEN** a function that makes no value calls itself until 9,000 calls wait for each other, and in another command until 10 wait
- **THEN** more bytes are counted for the first command than for the second

#### Scenario: Below the limits

- **WHEN** a loading and a command each make values of 12 MiB, and the building of a part makes values of 2 MiB
- **THEN** none of the three ends with an error of the kind `limit-memory`

### Requirement: Source text has a limit of size and of nesting

A file holds at most 1 MiB, a configuration at most 64 files and 4 MiB together, and forms nest at most 256 deep. Passing one is an error of the kind `read` that gives the limit, and a file that is larger than the limit is not read into memory whole.

#### Scenario: Nesting at the limit and past it

- **WHEN** a file nests 256 lists, and another nests 257
- **THEN** the first is read, and the second is an error of the kind `read` at the 257th `(` that gives the limit of 256

#### Scenario: A file of one long row

- **WHEN** a file of 1 MiB holds one list of 200,000 numbers
- **THEN** it is read and its values are dropped again without an end of the app

#### Scenario: A file past the size

- **WHEN** a file of the configuration has 2 MiB
- **THEN** loading ends with an error of the kind `read` that gives the file and the limit of 1 MiB, and the file was not read into memory whole

#### Scenario: Too many files or too much text together

- **WHEN** a configuration has 65 files, or 5 files of 900 KiB
- **THEN** loading ends with an error of the kind `read` that gives the limit of 64 files or of 4 MiB

### Requirement: A value that leaves the Lisp nests at most 64 deep

An argument of an operation, a value of the configuration, a tree and what an error carries nest at most 64 deep, where the empty list counts as a level as another list does. What `error` and `raise` give to an error that ends an evaluation takes at most 64 KiB. A deeper or a larger one is an error of the kind `value`. Inside the Lisp a deeper value can be made, compared and dropped within the limits of the evaluation.

#### Scenario: A deep value is kept

- **WHEN** a command wraps a list in a list 20,000 times and gives it to `set-value!`
- **THEN** the command ends with an error of the kind `value`, and the value of the configuration is unchanged

#### Scenario: The empty list is the innermost level

- **WHEN** a command wraps the empty list in a table 64 times and gives it to `set-value!`
- **THEN** the command ends with an error of the kind `value`

#### Scenario: A deep tree and a deep value in an error

- **WHEN** a part returns 65 rows inside each other, and a command calls `error` with a list that nests 65 deep
- **THEN** the building and the command each end with an error of the kind `value`

#### Scenario: An operation and the depth of 64

- **WHEN** a command gives `set-value!` a list that nests 64 deep, and then gives `open-tab` a `:command` that nests 65 deep
- **THEN** the value is kept, and the command ends with an error of the kind `value` without a request to the holder

#### Scenario: A large value in an error

- **WHEN** a command calls `error` with a string of 8 MiB, or `raise` with a list of 100,000 numbers, outside a `guard`
- **THEN** the command ends with an error of the kind `value` that gives the limit of 64 KiB, and neither the notice nor the log holds the string or the list

#### Scenario: Two deep values are compared

- **WHEN** a command makes two such lists of 20,000 levels and compares them with `equal?`
- **THEN** the result is `#t`, and the app goes on after the command ended and the two lists were dropped

### Requirement: `guard` does not handle a limit

An error of the kinds `limit-steps`, `limit-depth`, `limit-memory` and `limit-waiting` ends the whole evaluation, and no clause of a `guard` receives it.

#### Scenario: Each limit inside a `guard` that accepts all

- **WHEN** a command holds an endless loop, a recursion without end, a string that doubles without end or a wait past its limit in a `guard` whose clause is `#t`
- **THEN** the command ends with the error of the kind `limit-steps`, `limit-depth`, `limit-memory` or `limit-waiting`, and the clause is not evaluated

### Requirement: An evaluation leaves nothing of its values behind

When an evaluation ends, by its result, an error or a limit, the values that it made are dropped, except for a configuration that loaded and the tree that a part returned. A tree is dropped when the next one of its part takes its place, and a configuration when another one is in force and no command of it runs any more. The configuration in force and the values that other evaluations made are as they were.

#### Scenario: A command that runs many times

- **WHEN** a command that makes 1 MiB of values has run 1,000 times
- **THEN** the bytes that the Lisp holds are the same as after its first run

#### Scenario: Evaluations that end in another way

- **WHEN** a command that ends with an error, a command that passes its limit of memory, a loading that fails and the building of a part from a changed view have each run 1,000 times
- **THEN** the bytes that the Lisp holds are the same as after the first run of each

#### Scenario: A configuration is saved many times

- **WHEN** an agent saves a configuration 100 times without changing its text, and it comes into force each time
- **THEN** the bytes that the Lisp holds are the same as after the first time

#### Scenario: A command that passed its limit runs again

- **WHEN** a command ended with an error of the kind `limit-memory` and is run again with an argument for which it makes little
- **THEN** it has its whole limit again and gives its result

#### Scenario: The configuration after a command that passed its limit

- **WHEN** a command ended with an error of the kind `limit-memory`
- **THEN** the window shows the trees that it showed before, and each key runs its command

### Requirement: No text of a configuration ends the app

Whatever bytes the files of a configuration hold, and whatever arguments their code gives to the language and to the operations, the app goes on, and each evaluation gives a result, a refusal or an error.

#### Scenario: A file of random bytes

- **WHEN** `init.scm` holds bytes that no person chose
- **THEN** the app runs, and the failure is handled as a failure of loading

#### Scenario: An operation gets a place that does not exist

- **WHEN** a command calls `(select-tab 999999)` for a tab that does not exist
- **THEN** the call gives a refusal with the reason `no-such-tab`, and the app goes on

#### Scenario: The functions of the language get arguments that no person chose

- **WHEN** each function of the language is called with arguments of every kind, in wrong counts and with numbers at the ends of their range
- **THEN** each call gives a result or an error, and the app goes on

### Requirement: Typing and output go on while the Lisp runs

While an evaluation runs, whatever it does, a key that no command has goes where the spec `window` sends it, and output of the terminals is drawn.

#### Scenario: A command that runs to its limit

- **WHEN** a command runs into its limit of 1,000,000 steps while the user types letters and the agent prints lines
- **THEN** the letters reach the program and the lines are drawn without waiting for the end of the command

#### Scenario: A loading and a part that run to their limits

- **WHEN** a saved configuration runs into its limit of steps while it is loaded, or a part while it is built, and the user types letters and the agent prints lines meanwhile
- **THEN** the letters reach the program and the lines are drawn without waiting for the end of the evaluation

### Requirement: Each kind of evaluation may call its own functions only

A call in another kind of evaluation is an error of the kind `not-allowed-here` that names the kind in which the call is allowed. The functions on values and `log-message` are allowed in all three. A function of a moment, as the spec `events` has it, runs as a command does. The function of an example is called as a part is built that is not `:window`: what building such a part allows is allowed in it, and nothing else, so the four places `tab-bar`, `agent-list`, `agent-terminal` and `drawer` are not. `terminal-sample`, which the part `:settings` alone may hold, is allowed in it.

| Functions | Loading | Building a part | Running a command |
| --- | --- | --- | --- |
| `load`, `define-command`, `define-part`, `define-value`, `define-example`, `define-window-example`, `bind-key`, `unbind-key`, `add-hook`, `set-options!` | yes | no | no |
| `row`, `column`, `scroll`, `text`, `turning-sign`, `percent`, `at-most`, `tab-bar`, `agent-list`, `agent-terminal`, `drawer`, `terminal-sample` | no | yes | no |
| `claude-command`, `claude-resume-command` | yes | no | yes |
| `value`, `key-of` | no | yes | yes |
| `view`, `set-value!`, the operations on tabs and on the app | no | no | yes |

A definition at the top of a file may hold a function whose body calls what a later evaluation allows.

#### Scenario: A file opens a tab while it loads

- **WHEN** a form at the top of a file calls `(open-tab)`
- **THEN** loading ends with an error of the kind `not-allowed-here`, and no tab opens

#### Scenario: A part changes something

- **WHEN** a part calls `(set-value! 'wide #t)` or `(close-tab 1)`
- **THEN** its building ends with an error of the kind `not-allowed-here`, and nothing changes

#### Scenario: A command binds a key

- **WHEN** a command calls `bind-key`
- **THEN** the command ends with an error of the kind `not-allowed-here`, and the keys are as they were

#### Scenario: A command and a function of a moment add a function

- **WHEN** a command calls `add-hook`, and in another case a function that `add-hook` added calls it
- **THEN** each ends with an error of the kind `not-allowed-here`, and the functions of the moments are as they were

#### Scenario: Each function of the table where it is not allowed

- **WHEN** each function of the table is called in each kind of evaluation that has a no for it
- **THEN** the evaluation ends with an error of the kind `not-allowed-here` that names the kinds that have a yes

#### Scenario: Each function where it is allowed

- **WHEN** each function of the table is called in each kind of evaluation that has a yes for it, and a function on values in all three
- **THEN** no call is an error of the kind `not-allowed-here`

#### Scenario: A function for a later evaluation

- **WHEN** a file defines a function whose body calls `(open-tab)`, and a command calls that function
- **THEN** loading accepts the file, and the command opens a tab

#### Scenario: The log is written from each kind of evaluation

- **WHEN** a form at the top of a file, a part and a command each call `log-message`
- **THEN** no call is an error, and the log holds the three texts

#### Scenario: The function of an example calls what a part may not

- **WHEN** the function of an example calls each function of the table that has a no for building a part, one in each run of `hanji check`
- **THEN** the check ends with an error of the kind `not-allowed-here` each time, for `load` when the file is loaded and for each other when the example is built

#### Scenario: The function of an example calls what a part may

- **WHEN** the function of an example calls each function of the table that has a yes for building a part but the four places, a function on values and `log-message`
- **THEN** no call is an error of the kind `not-allowed-here`

### Requirement: The view is one table

A part gets the view as its argument, and `(view)` gives it to a command. It holds:

| Name | Value |
| --- | --- |
| `:tabs` | a list of tabs in their order |
| `:selected` | the `:id` of the tab that the window shows, or `#f` without a tab |
| `:focus` | `:agent` or `:drawer`, the terminal that takes the keys |
| `:settings` | `#t` while the settings stand in the place of the terminals |
| `:window` | a table with `:width` and `:height` in points and `:focused` |
| `:appearance` | `:light` or `:dark`, the appearance of macOS |
| `:connection` | `:attached` or `:lost`, the connection to the holder |
| `:device` | the name of the one computer whose holder the window shows, this computer or another device |
| `:font-size` | the size of the terminal font in points |
| `:first-file` | the path of the `init.scm` in the folder of the configuration of this computer, whether that file is there or not, from `~/` when it is in the folder of the user |

Each tab is a table of these, whose meaning is in the spec `tabs`:

| Name | Value |
| --- | --- |
| `:id` | the number that the holder gives the tab, as the spec `holder` says. It means a tab of the computer in `:device` and of no other |
| `:name`, `:folder` | strings |
| `:place` | the place text of the tab, a string that is `""` when there is none |
| `:condition` | `:running`, `:ended` or `:off` |
| `:status` | `:idle`, `:working`, `:done`, `:blocked`, `:error`, or `#f` when the tab has no status |
| `:kind` | the kind of a `:blocked` status, `:permission`, `:question` or `:auth`, or `#f` when there is none |
| `:seen` | `#t` when a `:done`, or an `:error` of an agent that ended, was seen |
| `:message` | the message of the record that decides the status, or `#f` when it has none |
| `:drawer` | `#t` while the drawer is open |

While `:connection` is `:lost`, the view keeps the tabs and the statuses that the holder told last.

#### Scenario: Each entry of the view

- **WHEN** the second of two tabs is shown with its drawer open and the keys in the drawer, the window has the focus and 1,200 by 800 points, macOS is dark, the font of the terminals has 13 points, and the first tab, whose agent runs, has a seen `done` without a message
- **THEN** `:selected` is the `:id` of the second tab, `:focus` is `:drawer`, `:window` holds 1200, 800 and `#t`, `:appearance` is `:dark`, `:connection` is `:attached` and `:font-size` is 13
- **AND** the first table of `:tabs` holds `:condition` `:running`, `:status` `:done`, `:kind` `#f`, `:seen` `#t`, `:message` `#f` and `:drawer` `#f`, and the second holds `:drawer` `#t`

#### Scenario: The other values of the window

- **WHEN** the window has no focus, its keys go to the agent terminal, it shows the holder of this computer, and macOS is light
- **THEN** `:focused` in `:window` is `#f`, `:focus` is `:agent`, `:device` is the name of this computer and `:appearance` is `:light`

#### Scenario: The settings are opened and closed

- **WHEN** the user opens the settings beside a shown tab and closes them
- **THEN** `:settings` is `#f` before, `#t` while they are open and `#f` after that, and `:selected` is the `:id` of the tab all the time

#### Scenario: The path of the first file

- **WHEN** hanji starts on macOS without an `init.scm`, in another case with one, and in a third the window shows the holder of another device
- **THEN** `:first-file` is `"~/.config/hanji/init.scm"` in each case

#### Scenario: The number, the name and the folder of a tab

- **WHEN** the holder tells of a tab with the number 7, the name `결제` and the folder `~/work`
- **THEN** its table holds `:id` 7, `:name` `"결제"` and `:folder` `"~/work"`

#### Scenario: The place text of a tab

- **WHEN** the holder tells of two tabs, the first with the place text `fix-login` and the second with none
- **THEN** `:place` is `"fix-login"` for the first and `""` for the second

#### Scenario: The name of a tab with an asked text

- **WHEN** the holder tells of two tabs with the asked text `로그인 고치기`, of which a person named the second `로그인`
- **THEN** `:name` is `"로그인 고치기"` for the first and `"로그인"` for the second

#### Scenario: Each other status and kind

- **WHEN** the agents of seven tabs reported `idle`, `working`, a `done` that nobody saw, `error`, `blocked` with the kind `question`, `blocked` with the kind `auth`, and nothing
- **THEN** their `:status` is `:idle`, `:working`, `:done`, `:error`, `:blocked`, `:blocked` and `#f`, their `:kind` is `:question` and `:auth` for the two that are blocked and `#f` for the others, and `:seen` is `#f` for each

#### Scenario: An error that was looked at

- **WHEN** the agents of two tabs reported `error`, that of the first ended and that of the second runs, and the user then looked at both tabs
- **THEN** `:seen` is `#t` for the first tab and `#f` for the second

#### Scenario: A status with a message

- **WHEN** the record that decides the status of a tab has the message `테스트 실행`
- **THEN** `:message` of that tab is `"테스트 실행"`

#### Scenario: The view without a holder

- **WHEN** the connection to the holder is lost while three tabs are open and the second is shown
- **THEN** `:connection` is `:lost`, `:tabs` holds the three tabs as before, and `:selected` is the `:id` of the second

#### Scenario: Two tabs whose agents do not run

- **WHEN** the agent of one tab has ended, and that of another was not started since the holder began
- **THEN** their `:condition` is `:ended` and `:off`

#### Scenario: An agent waits for a permission

- **WHEN** the status of the second tab is `blocked` with the kind `permission`
- **THEN** the second table of `:tabs` holds `:status` `:blocked` and `:kind` `:permission`

#### Scenario: The window shows another device

- **WHEN** the user chooses another device, and the window shows the holder of that device
- **THEN** `:device` is the name of that device, and `:tabs` holds the tabs of its holder alone

#### Scenario: Two computers have a tab with the same number

- **WHEN** this computer and `회사 맥` each have a tab with the `:id` 3, the window shows `회사 맥`, and a command calls `(name-tab 3 "review")`
- **THEN** the tab 3 of `회사 맥` has the name `review`, and that of this computer keeps its name

#### Scenario: There is no tab

- **WHEN** a part is built while no tab is open
- **THEN** `:tabs` is the empty list and `:selected` is `#f`

#### Scenario: The view is kept in a name

- **WHEN** a command binds `(view)`, closes a tab and reads the binding again
- **THEN** the binding still holds the closed tab, and a new `(view)` does not

### Requirement: A string in the view holds at most 1 KiB

A longer string is cut after the last whole character that fits.

#### Scenario: A long message

- **WHEN** an agent reports a status with a message of 600 Hangul syllables, which are 1,800 bytes
- **THEN** `:message` holds the first 341 syllables of it

#### Scenario: The other strings

- **WHEN** a tab has a folder of 1,500 bytes, its name has 1,024 bytes, and the name of the shown computer has 1,500 bytes, all of ASCII letters
- **THEN** `:folder` and `:device` hold the first 1,024 bytes, and `:name` holds the whole name

### Requirement: An operation on tabs asks the holder and gives its answer

These operations ask the holder and give what it answered:

| Operation | Asks for | Gives |
| --- | --- | --- |
| `(open-tab :folder f :command c :resume-command r)` | a new tab, each property that is left out taken from the options. With `:command` and without `:resume-command` the tab has no resume command. A folder or a start command that neither the call nor the options give is an error of the kind `value` | the `:id` of the tab, which this window then shows |
| `(close-tab id)` | the end of a tab. The app itself asks the question of the spec `tabs` when the holder answers `needs-confirmation`, and closes the tab when the user confirms | `#t` |
| `(move-tab id place)` | a place in the order, counted from 1 | `#t` |
| `(name-tab id name)` | a name, or `#f` for none | `#t` |
| `(open-drawer id)`, `(close-drawer id)` | the drawer of a tab open or closed | `#t` |

After the answer, `(view)` shows the tabs with the change in them.

#### Scenario: A tab is opened and named

- **WHEN** a command calls `(name-tab (open-tab) "review")` and the holder accepts both
- **THEN** a tab opens in the folder and with the start command and the resume command of the options, and carries the name `review`

#### Scenario: A tab whose agent works is closed

- **WHEN** a command calls `(close-tab id)` for a tab whose agent works
- **THEN** the call gives a refusal with the reason `needs-confirmation` at once, the window asks, and the command does not wait for the user

#### Scenario: The view after an answer

- **WHEN** a command calls `(open-tab)` and then `(view)`
- **THEN** the view holds the tab with the `:id` that `open-tab` gave

#### Scenario: A tab with a command of its own

- **WHEN** a command calls `(open-tab :command '("codex"))` and the holder accepts it
- **THEN** the holder was asked for a tab with the folder of the options, the start command `codex` and no resume command, and this window shows the tab

#### Scenario: A tab with a folder and a resume command of its own

- **WHEN** a command calls `(open-tab :folder "~/b" :command '("codex") :resume-command '("codex" "resume" "{session}"))`
- **THEN** the holder is asked for a tab with that folder and these two commands

#### Scenario: Neither the call nor the options give the folder or the start command

- **WHEN** a test build of the app holds an empty text as its default configuration, the files of the user set no option, and a command calls `(open-tab :command '("codex"))` or `(open-tab :folder "~/a")`
- **THEN** the command ends with an error of the kind `value` that names `:new-tab-folder` for the first call and `:new-tab-command` for the second, and the holder gets no request

#### Scenario: A tab closes without a question

- **WHEN** a command calls `(close-tab id)`, and the holder accepts it
- **THEN** the call gives `#t`, the tab is closed, and the window asks nothing

#### Scenario: The user confirms the end of a tab

- **WHEN** `(close-tab id)` was refused with `needs-confirmation`, and the user confirms the question of the window
- **THEN** the tab is closed

#### Scenario: Each of the other operations

- **WHEN** a command calls `(move-tab 3 1)`, `(name-tab 3 #f)`, `(open-drawer 3)` and `(close-drawer 3)`, and the holder accepts each
- **THEN** each gives `#t`, and the tab 3 is the first, has no name, and its drawer was opened and closed again

#### Scenario: The view after each of the other operations

- **WHEN** a command calls `move-tab`, `name-tab`, `open-drawer`, `close-drawer` and `close-tab` on a tab, the holder accepts each, and the command calls `(view)` after each
- **THEN** these views show the tab at its new place, with its new name, with `:drawer` `#t`, with `:drawer` `#f`, and no longer

### Requirement: Text is sent to a terminal without waiting

`(send-text id terminal text)` sends text of at most 64 KiB as typed input to the terminal `:agent` or `:drawer` of a tab. A line end in the text goes to the program as the key Enter does. A longer text is an error of the kind `value`. It gives `#t` when the text was sent, because the holder answers input only when it refuses it. Such a later refusal is no value of the command, and what the window shows for it is in the spec `window`. A terminal whose program does not run gives a refusal with the reason `not-running`, and nothing is sent.

#### Scenario: Text for the agent

- **WHEN** a command calls `(send-text id :agent "ls")` for a tab whose agent runs
- **THEN** the call gives `#t` without waiting, and the program gets `ls`

#### Scenario: A line for the shell

- **WHEN** a command calls `(send-text id :drawer "ls\n")` for a tab whose drawer shell waits at its prompt
- **THEN** the shell gets `ls` and Enter and runs `ls`

#### Scenario: The agent has ended

- **WHEN** a command calls `(send-text id :agent "ls")` for a tab that is `ended`
- **THEN** the call gives a refusal with the reason `not-running`, and the holder gets no input

#### Scenario: The agent was not started, or the drawer has no shell

- **WHEN** a command calls `(send-text id :agent "ls")` for a tab that is `off`, or `(send-text id :drawer "ls")` for a tab without a drawer shell
- **THEN** the call gives a refusal with the reason `not-running`, and the holder gets no input

#### Scenario: The holder refuses the text afterwards

- **WHEN** the holder answers the text of a command with `input-full`
- **THEN** the call has given `#t`, and the notice for `input-full` is shown

#### Scenario: A text past the limit

- **WHEN** a command calls `send-text` with a text of 65 KiB
- **THEN** the command ends with an error of the kind `value` that gives the limit of 64 KiB, and nothing is sent

### Requirement: A refusal is a value with a reason

An operation that the holder or the app refuses gives a refusal. `(refused? x)` tells it from other values, and `(refusal-reason x)` gives its reason as a symbol. The reasons are the results of the specs `tabs` and `holder`, and twelve of the app: `disconnected` when the holder is not reached, `drawer-closed`, `no-name-shown`, `no-tab-shown`, `other-computer`, `set-in-a-file`, `default-configuration`, `not-saved`, `not-read`, `quick-terminal`, `no-person` and `person-busy`.

#### Scenario: A command handles a refusal

- **WHEN** the holder refuses a new tab, and the command tests the result with `refused?`
- **THEN** the command goes on with the branch that it wrote for this

#### Scenario: A command tests a result that is no refusal

- **WHEN** the holder accepts a new tab, and the command tests the result with `refused?`
- **THEN** the command goes on with the branch that it wrote for an opened tab

#### Scenario: Reasons of the holder and of the app

- **WHEN** commands call `refusal-reason` on the refusal of `(open-tab)` with too many tabs, of `(focus :drawer)` with a closed drawer, of `(edit-name 3)` without a text of that name, of `(open-find)` without a tab, of `(used-folders)` while the window shows 회사 맥, of `(open-tab)` in the quick terminal, and of `(save-option :font-size 16)` while `init.scm` sets that option, while `기본 설정 사용` has its check mark, while the folder cannot be written to and while `settings.scm` may not be read, and a function of a moment calls it on that of `(send-text 1 :agent "1")` and, while the person types, on that of `(select-tab 1)`
- **THEN** the calls give `too-many-tabs`, `drawer-closed`, `no-name-shown`, `no-tab-shown`, `other-computer`, `quick-terminal`, `set-in-a-file`, `default-configuration`, `not-saved`, `not-read`, `no-person` and `person-busy`

#### Scenario: The connection is lost

- **WHEN** a command calls `(open-tab)` while `:connection` is `:lost`
- **THEN** the call gives a refusal with the reason `disconnected` at once

### Requirement: A request that gets no answer any more is refused at once

When the connection to the holder ends while a command waits, by a `closing` with `handed-over` or because the holder is lost, the operation gives a refusal with the reason `disconnected` at once, and the log says that the connection ended before the answer. The holder may have done what was asked. A request that the app sends again after a handover, because the holder did not handle it, goes on waiting for its answer.

#### Scenario: The answer did not come by the closing of a handover

- **GIVEN** a command that waits for the answer to `(open-tab)`, which the holder has handled
- **WHEN** the holder closes the viewer with `handed-over` before the answer
- **THEN** the call gives a refusal with the reason `disconnected` at once, and the command goes on
- **AND** the request is not sent again, and the log says that the connection ended before the answer

#### Scenario: The holder is lost while a command waits

- **WHEN** the holder ends while a command waits for the answer to `(open-tab)`
- **THEN** the call gives a refusal with the reason `disconnected` at once, and the command goes on
- **AND** the log says that the connection ended before the answer

#### Scenario: The request of a command is sent again after a handover

- **GIVEN** a command that waits for the answer to `(open-tab)`, which the holder has not handled
- **WHEN** the holder hands over, and the new version answers the request that is sent again
- **THEN** the call gives that answer

#### Scenario: A value that is no refusal

- **WHEN** `(refused? #f)`, `(refused? '())` and `(refused? 'no-such-tab)` are evaluated
- **THEN** each gives `#f`

#### Scenario: Each reason is read

- **WHEN** an operation is refused with each result of the specs `tabs` and `holder` that a request can get, and with each of the ten reasons of the app, and the command calls `refusal-reason` on the refusal
- **THEN** the call gives the name of that result or reason as a symbol, such as `folder-missing`

### Requirement: No operation takes a refusal as an argument

A refusal given to an operation as an argument is an error of the kind `type` that names the reason.

#### Scenario: A refusal is used as a tab

- **WHEN** the holder refuses the new tab in `(name-tab (open-tab) "review")`
- **THEN** the command ends with an error of the kind `type` that gives the reason of the refusal, and no tab is named

### Requirement: A command waits for the holder and the app does not

While a command waits for an answer, the window is drawn, parts are built, the mouse and the menu work, and a key that no command has goes where the spec `window` sends it.

#### Scenario: The holder answers late

- **WHEN** the holder takes 2 seconds to answer `(open-tab)`, and the status of another tab changes in that time
- **THEN** the agent list shows the new status before the answer, and the command goes on with the `:id` after it

#### Scenario: The user types while a command waits

- **WHEN** a command waits for the holder, and the user types `ls` into the focused terminal
- **THEN** the program of that terminal gets `ls` before the holder answers

#### Scenario: The user uses the mouse and the menu while a command waits

- **WHEN** a command waits for the holder, and the user turns the wheel over the agent terminal, selects a word and picks the item `복사` of the menu
- **THEN** the terminal scrolls and the clipboard holds the word before the holder answers

### Requirement: A command waits for at most 15 seconds

The waiting of one command adds up to at most 15 seconds, more than the time after which the holder gives up a start. Past that the command ends with an error of the kind `limit-waiting`, which says that the holder may still do what was asked.

#### Scenario: The holder gives up a start

- **WHEN** the holder answers `(open-tab)` with `start-timed-out` 10 seconds after the request
- **THEN** the call gives a refusal with that reason, and the command goes on

#### Scenario: The holder does not answer

- **WHEN** the holder gives no answer for 15 seconds
- **THEN** the command ends with an error of the kind `limit-waiting` that says that the holder may still do what was asked, and the next command runs

#### Scenario: Several late answers

- **WHEN** a command calls `(open-tab)` three times, and the holder answers each 6 seconds after its request
- **THEN** the command ends with an error of the kind `limit-waiting` 3 seconds after the third request

### Requirement: Operations on the app act on this window only

These operations change what this window shows, the last two also the quick terminal beside it, and ask the holder for no change of the tabs. Each gives `#t` or a refusal.

| Operation | Does |
| --- | --- |
| `(select-tab id)` | shows a tab |
| `(focus terminal)` | gives the keys to `:agent` or `:drawer` of the shown tab, and is refused with `drawer-closed` when the drawer is closed |
| `(copy)`, `(paste)` | what the spec `window` says of the clipboard |
| `(scroll-by rows)`, `(scroll-to place)` | moves the shown rows of the terminal with the focus, by a count or to `:start` or `:end`. A positive count moves towards `:end`, a negative one towards `:start` |
| `(set-font-size! size)` | sets the size of the terminal font from 6 to 72 points until the app ends, the option changes or a `:font-size` that `save-option` wrote comes into force |
| `(edit-name id)` | makes the name of a tab editable, as the spec `tabs` says, in the place of the text with `:name-of` that tab. Without such a text in the window it is refused with `no-name-shown` |
| `(close-window)` | closes the window |
| `(reload-configuration)` | reads the configuration again after the command has ended, for the main window and for the quick terminal, whichever of the two the command runs in |
| `(toggle-quick-terminal)` | shows or hides the quick terminal, as a press of its key does |

#### Scenario: Another viewer shows another tab

- **WHEN** a command calls `(select-tab 2)` while a second viewer of the same holder shows tab 1
- **THEN** this window shows tab 2, and the second viewer still shows tab 1

#### Scenario: Another viewer shows the same tab

- **GIVEN** two viewers of one holder that both show tab 1 with its drawer open, with the keys in the agent terminal, at the last rows of both terminals and at 14 points
- **WHEN** commands of the first call `(focus :drawer)`, `(scroll-to :start)`, `(set-font-size! 16)`, `(edit-name 1)` and `(close-window)`
- **THEN** the second is still open, with the keys in the agent terminal, at the last rows, at 14 points and without a field to edit the name

#### Scenario: The drawer is closed

- **WHEN** a command calls `(focus :drawer)` while the drawer is closed
- **THEN** the call gives a refusal with the reason `drawer-closed`, and the focus stays

#### Scenario: The keys are given to each terminal

- **WHEN** the drawer is open, and a command calls `(focus :drawer)` and a later one `(focus :agent)`
- **THEN** each call gives `#t`, and the next key goes to the drawer after the first and to the agent terminal after the second

#### Scenario: The holder is asked for no change

- **WHEN** each operation of the table is called where it is not refused
- **THEN** each gives `#t`, and the holder gets no request to open, close, move or name a tab or to open or close a drawer

#### Scenario: A name is edited in a list of the user

- **WHEN** the agent list of the user holds `(text :name-of 3 "review")`, and a command calls `(edit-name 3)`
- **THEN** the field to edit the name stands in the place of that text

#### Scenario: No text shows the name

- **WHEN** a command calls `(edit-name 3)` and no text of the window has `:name-of` 3
- **THEN** the call gives a refusal with the reason `no-name-shown`

#### Scenario: Text is copied and pasted

- **WHEN** a command calls `(copy)` while `ls` is selected in the terminal with the focus, and another command then calls `(paste)`
- **THEN** the clipboard holds `ls`, and the program of that terminal gets `ls` as a paste

#### Scenario: The rows are moved to an end

- **WHEN** a command calls `(scroll-to :start)`, and a later one `(scroll-to :end)`
- **THEN** the terminal with the focus shows the first rows of its history, and after the second command its last rows

#### Scenario: The rows are moved by a count

- **WHEN** the terminal with the focus shows its last rows, and a command calls `(scroll-by -5)` and a later one `(scroll-by 2)`
- **THEN** the terminal shows rows that lie 5 rows further back, and after the second command 3 rows further back

#### Scenario: The app ends after the size of the font was set

- **WHEN** a command calls `(set-font-size! 16)`, and the app is quit and started again
- **THEN** the terminals are drawn at the size of the option

#### Scenario: The size of the font is set

- **WHEN** a command calls `(set-font-size! 16)`, and later a configuration with another `:font-size` than before comes into force
- **THEN** the terminals of this window are drawn at 16 points, and after that at the size of the option

#### Scenario: The ends of the size of the font

- **WHEN** commands call `(set-font-size! 6)`, `(set-font-size! 72)`, `(set-font-size! 5)` and `(set-font-size! 73)`, one after the other
- **THEN** the terminals of this window are drawn at 6 points and then at 72, each of the last two commands ends with an error of the kind `value`, and the size stays at 72

#### Scenario: The size that the option has already is chosen

- **WHEN** `settings.scm` holds the size 16, a command calls `(set-font-size! 15)`, and a later one `(save-option :font-size 16)`
- **THEN** the terminals of this window are drawn at 15 points, and after the second command at 16 points

#### Scenario: A command closes the window

- **WHEN** a command calls `(close-window)` while an agent works
- **THEN** the window is closed, and the agent works on

#### Scenario: A command reads the configuration again

- **WHEN** a command calls `(reload-configuration)` and then `(name-tab 3 "review")`
- **THEN** the tab is named first, and the configuration is read after the command has ended

#### Scenario: The main window reads the configuration again for both windows

- **GIVEN** a quick terminal that was shown since hanji was started
- **WHEN** a command in the main window calls `(reload-configuration)`
- **THEN** the main window and the quick terminal each read the files of the configuration again

#### Scenario: A command shows and hides the quick terminal

- **WHEN** a command in the main window calls `(toggle-quick-terminal)` while the quick terminal is hidden, and a later one in the quick terminal calls it again
- **THEN** each call gives `#t`, and the quick terminal is shown with the keyboard after the first and hidden after the second

### Requirement: A command is a function with a name

`(define-command 'name function)` makes a command. A key or a click runs it with the arguments that they carry. `:title` and a string between the name and the function give it a title, which the command palette of the spec `command-palette` shows. A title has 1 to 80 characters, one of them no space at least, and no control character; another string is an error of the kind `value`, and another value one of the kind `type`.

#### Scenario: A command of the user

- **WHEN** a file defines the command `review` that opens a tab in another folder, and binds `cmd+r` to it
- **THEN** the key opens that tab

#### Scenario: A command with a title

- **WHEN** a file holds `(define-command 'review :title "리뷰 탭 열기" (lambda () (open-tab :folder "~/review")))` and binds `cmd+r` to it
- **THEN** the key opens that tab, and the command palette shows `리뷰 탭 열기`

#### Scenario: The shortest and the longest title

- **WHEN** a file gives one command the title `a`, and another one of 80 characters
- **THEN** the command palette shows both

#### Scenario: A title that is none

- **WHEN** files give a command the title `""`, `"  "`, one of 81 characters, one with a line end, and `'review`, one in each file
- **THEN** loading ends with an error of the kind `value` for the first four and of the kind `type` for the last, each at the title

#### Scenario: A command that is no function, and another property

- **WHEN** one file holds `(define-command 'review :title "리뷰")`, and another `(define-command 'review :name "리뷰" (lambda () #t))`
- **THEN** loading ends with an error at each of the two forms, and the second names `:name`

#### Scenario: A key and a click with an argument

- **WHEN** `(bind-key "cmd+2" 'select-tab-at 2)` stands in a file, a node has `:on-click '(select-tab-at 2)`, and the user presses the key and then clicks the node
- **THEN** the function of `select-tab-at` is called with 2 each time

### Requirement: A key and a click name a command that takes their arguments

A command name that a key or a click names and that does not exist, or a count of arguments that the function does not take, is an error where the key or the click is written.

#### Scenario: A key names a command that does not exist

- **WHEN** a file holds `(bind-key "cmd+r" 'reveiw)` and only `review` is a command
- **THEN** loading ends with an error at `'reveiw` that names `review`

#### Scenario: A key gives an argument too many

- **WHEN** a file holds `(bind-key "cmd+r" 'review 1)` and the function of `review` takes no argument
- **THEN** loading ends with an error of the kind `arguments` at that form

#### Scenario: A click names a command that does not exist

- **WHEN** a part returns a text with `:on-click '(reveiw)` and only `review` is a command
- **THEN** its building ends with an error at that text that names `review`

#### Scenario: A click gives an argument too many

- **WHEN** a part returns a text with `:on-click '(review 1)` and the function of `review` takes no argument
- **THEN** its building ends with an error of the kind `arguments` at that text

### Requirement: Commands run one at a time in the order of their keys

A command starts when the one before it has ended. Up to 64 wait. A key or a click past that runs nothing and shows a notice.

#### Scenario: Two keys in a row

- **WHEN** the user presses the key of `new-tab` and then the key of `close-tab` before the holder answered the first
- **THEN** the tab is opened first, and `close-tab` then acts on the tab that is shown after that

#### Scenario: More keys than can wait

- **WHEN** 64 commands wait and a key of a command is pressed, or a node with a command is clicked
- **THEN** that command does not run, and a notice says so

### Requirement: A key is bound to a command

`(bind-key key 'command argument ...)` makes a key run a command with these arguments.

#### Scenario: A key with an argument

- **WHEN** a file holds `(bind-key "cmd+1" 'select-tab-at 1)`
- **THEN** `cmd+1` runs `select-tab-at` with 1

### Requirement: `unbind-key` takes a default key away

`(unbind-key key)` takes a key of the default configuration away, and the key then goes where the spec `window` sends a key without a binding. On a key that nothing binds it is an error of the kind `value`. In the files of the user it sets its key as `bind-key` does, so both on one key are an error of the kind `duplicate`.

#### Scenario: A default key is taken away

- **WHEN** a file holds `(unbind-key "cmd+t")`, a key of the default configuration
- **THEN** `cmd+t` runs no command, and no program gets it

#### Scenario: A key that nothing binds is unbound

- **WHEN** a file holds `(unbind-key "cmd+opt+y")` and nothing binds that key
- **THEN** loading ends with an error of the kind `value` at that form

#### Scenario: The user binds and unbinds one key

- **WHEN** the files of the user hold `(bind-key "cmd+t" 'review)` and `(unbind-key "cmd+t")`, or the same two forms for `cmd+r`, which the default configuration does not bind
- **THEN** loading ends with an error of the kind `duplicate` that gives both places

### Requirement: A key is written as modifiers and a name

A key is a string of the modifiers `cmd`, `ctrl`, `opt` and `shift` in any order and one key, joined by `+`. The key is a letter, a digit, a sign of the keyboard, or one of `enter`, `tab`, `space`, `escape`, `backspace`, `delete`, `up`, `down`, `left`, `right`, `home`, `end`, `page-up`, `page-down` and `f1` to `f20`. A digit and a sign are written as the key gives them without Shift, so `cmd+shift+1` is written and not `cmd+!`, and the sign `+` stands after the `+` that joins it, as in `cmd++`. A key other than `f1` to `f20` needs `cmd`, `ctrl` or `opt`. Before the whole may stand `global:`, of which the requirement "A key with `global:` is a key of the quick terminal" tells. Another string is an error of the kind `value` that says which part was not understood.

#### Scenario: The order of the modifiers

- **WHEN** one file binds `shift+cmd+d` and another binds `cmd+shift+d`
- **THEN** the two are the same key, and loading ends with an error of the kind `duplicate`

#### Scenario: Each modifier

- **WHEN** a file binds `cmd+e`, `ctrl+e`, `opt+e` and `cmd+ctrl+opt+shift+e`, each to a command of its own, and the user presses `e` with the modifiers of each in turn
- **THEN** loading accepts the four, and each press runs the command of its own key alone

#### Scenario: A plain letter

- **WHEN** a file holds `(bind-key "a" 'new-tab)` or `(bind-key "shift+enter" 'new-tab)`
- **THEN** loading ends with an error of the kind `value` that says that `cmd`, `ctrl` or `opt` is needed

#### Scenario: Each key that can be named

- **WHEN** a file binds a digit, the sign `[` and each named key, from `enter` to `page-down`, with `cmd`, and `f1` to `f20` without a modifier
- **THEN** loading accepts each, and each runs its command when macOS gives the key to the app

#### Scenario: The sign `+` and a key with Shift

- **WHEN** a file binds `cmd++` and `cmd+shift+1`, and the user has a layout in which one key gives `+` and another `1` without Shift
- **THEN** the first of these keys with Command runs the first command, and the second with Command and Shift the other

#### Scenario: A sign that the key gives with Shift

- **WHEN** a file holds `(bind-key "cmd+!" 'new-tab)`, the user has a layout in which one key gives `1` without Shift and `!` with it, and presses that key with Command and Shift
- **THEN** no tab opens

#### Scenario: A modifier of another program

- **WHEN** a file holds `(bind-key "super+t" 'new-tab)`
- **THEN** loading ends with an error of the kind `value` that names `super` and lists the four modifiers

#### Scenario: Another part that is not understood

- **WHEN** a file holds `(bind-key "cmd+retrun" 'new-tab)`, `(bind-key "cmd+" 'new-tab)` or `(bind-key "everywhere:cmd+t" 'new-tab)`
- **THEN** loading ends with an error of the kind `value` that names `retrun` for the first, says for the second that no key stands after `cmd+`, and names `everywhere:` for the third

#### Scenario: `global:` before the whole and inside it

- **WHEN** a file holds `(bind-key "global:shift+ctrl+enter" 'toggle-quick-terminal)`, and another file `(bind-key "ctrl+global:enter" 'toggle-quick-terminal)`
- **THEN** loading accepts the first, and ends for the second with an error of the kind `value` that names `global:enter`

#### Scenario: A function key without a modifier

- **WHEN** a file holds `(bind-key "f5" 'new-tab)`
- **THEN** `f5` runs `new-tab`

### Requirement: `cmd+q` stays with the app

`bind-key` and `unbind-key` on `cmd+q` are errors of the kind `value`.

#### Scenario: A configuration binds or unbinds `cmd+q`

- **WHEN** a file holds `(bind-key "cmd+q" 'close-tab)` or `(unbind-key "cmd+q")`
- **THEN** loading ends with an error of the kind `value` at the key that says that the app keeps it

### Requirement: A value of the configuration keeps what the user switched

`(define-value 'name first)` declares a value that the app holds outside the Lisp, `(value 'name)` reads it, and `(set-value! 'name new)` changes it from a command. The parts are built again after a change. The values last until the app ends.

#### Scenario: The agent list is hidden by a key

- **WHEN** a command sets the value `list-shown` to `#f`, and the part `:window` leaves the agent list out when it is `#f`
- **THEN** the window shows no agent list after the command

#### Scenario: The app starts again

- **WHEN** a command set `list-shown`, declared with `#t`, to `#f`, and the app is quit and started again
- **THEN** `list-shown` is `#t`

### Requirement: A value of the configuration is read and set under a declared name

An undeclared name in `value` or `set-value!` is an error of the kind `value`. A name that is written as a quoted symbol there is checked while loading, and another one when the call runs.

#### Scenario: A value that was not declared

- **WHEN** a command holds `(set-value! 'list-shwon #f)` or `(value 'list-shwon)`, and only `list-shown` is declared
- **THEN** loading ends with an error at the name that gives `list-shown`

#### Scenario: An undeclared name that is computed

- **WHEN** a command calls `(value (car names))` or `(set-value! (car names) #f)`, and the first of `names` is the symbol `list-shwon`, which is not declared
- **THEN** loading accepts the file, and the command ends with an error of the kind `value` at that call

### Requirement: A value of the configuration is data of a bounded size

A value is a boolean, a number, a string, a symbol, or a list or a table of these, of at most 64 KiB. A configuration declares at most 256. Another value is an error of the kind `value`.

#### Scenario: Each kind of data is kept

- **WHEN** a command gives `set-value!` a boolean, a number, a string, a symbol, and a list and a table that hold these, and reads each back with `value`
- **THEN** each is `equal?` to what was given

#### Scenario: A function is kept

- **WHEN** a command gives `set-value!` a function, or a list or a table that holds one
- **THEN** the command ends with an error of the kind `value`, and the value is as it was

#### Scenario: A value that is too large

- **WHEN** a command gives `set-value!` a string of 65 KiB
- **THEN** the command ends with an error of the kind `value` that gives the limit of 64 KiB

#### Scenario: A list that is too large, and a first value that is

- **WHEN** a command gives `set-value!` a list of 100 strings of 1 KiB, or a file declares a value with `define-value` whose first value is a string of 65 KiB
- **THEN** the command or the loading ends with an error of the kind `value` that gives the limit of 64 KiB

#### Scenario: Too many values

- **WHEN** a configuration declares 257 values
- **THEN** loading ends with an error of the kind `value` that gives the limit of 256

### Requirement: Options set what is not drawn by a part

`(set-options! ...)` takes these properties and those of the requirement "Options set the place of the quick terminal". A property that it does not know, and a value outside the range, is an error at that property.

| Property | Value |
| --- | --- |
| `:new-tab-folder` | a string, an absolute path or one that starts with `~/`, the home folder on the computer of the holder |
| `:new-tab-command` | the start command of a new tab, a list of strings with the program and its arguments, 1,024 arguments at most; more are an error of the kind `value` that gives the limit, for the resume command and for the commands of `open-tab` too |
| `:new-tab-resume-command` | the resume command of a new tab, such a list with `{session}` where the session goes, or `#f` for none |
| `:start-agents` | `:when-shown` or `:at-once`, when the agents of the tabs that are `off` start, as the spec `tabs` says |
| `:start-maximised` | `#t` or `#f`, whether the window fills its screen when the app starts, as the specs `window` and `windows` say |
| `:notifications` | `#t` or `#f`, whether a tab calls for the person outside the window, as the spec `attention` says |
| `:font-families` | a list of strings, the fonts of the terminals in the order in which a letter is looked for |
| `:font-size` | a number from 6 to 72, in points |
| `:window-padding-x` | a number from 0 to 100, the points that stay free at the left and at the right of each terminal, as the spec `window` says |
| `:bright-bold` | `#t` or `#f`, whether bold text in one of the named colours 0 to 7 is drawn in the bright one, as the spec `window` says |
| `:light-colors`, `:dark-colors` | a table with any of `:foreground`, `:bold`, `:background`, `:cursor`, `:cursor-text`, `:selection`, `:selection-text` and `:palette`, a list of 16 colours |
| `:opacity` | a number from 0.2 to 1, of the default background |
| `:cursor-shape` | `:block`, `:bar` or `:underline`, while a program sets none |
| `:cursor-blink`, `:copy-on-select` | `#t` or `#f` |
| `:option-key` | `:alt`, or `:characters` for the characters that macOS gives |
| `:relay` | a string, the host of the relay of the spec `remote`, as the requirement "The option `:relay` takes the name of a host" says, or `#f` for none |

`(claude-command)` and `(claude-resume-command)` give the two commands that hanji ships for Claude Code, whose work is in the spec `tabs`. The default configuration sets `:window-padding-x` to 8, `:notifications` to `#t`, and `:start-maximised`, `:bright-bold` and `:relay` to `#f`.

#### Scenario: The folder and the command of a new tab

- **WHEN** a file holds `(set-options! :new-tab-folder "~/work" :new-tab-command '("claude"))` and a tab is opened without properties
- **THEN** the holder is asked for a tab with the folder `~/work` and the program `claude` without arguments

#### Scenario: The commands for Claude Code by their names

- **WHEN** a file sets `:new-tab-command` to `(claude-command)` and `:new-tab-resume-command` to `(claude-resume-command)`
- **THEN** a new tab has the start command and the resume command that hanji ships for Claude Code

#### Scenario: An option of the quick terminal beside another

- **WHEN** a file holds `(set-options! :font-size 16 :quick-terminal-size 25)`
- **THEN** loading accepts it, and the two options have 16 and 25

#### Scenario: A property that does not exist

- **WHEN** a file holds `(set-options! :font-sise 14)`
- **THEN** loading ends with an error at `:font-sise`

#### Scenario: A value that is not among those of the option

- **WHEN** a file holds `(set-options! :start-agents #t)`
- **THEN** loading ends with an error at that value that names `:when-shown` and `:at-once`

#### Scenario: A command written as one string

- **WHEN** a file holds `(set-options! :new-tab-command "claude --resume")`
- **THEN** loading ends with an error that says that a list of strings is expected and shows `'("claude" "--resume")`

#### Scenario: A command with more arguments than the holder takes

- **WHEN** a file sets `:new-tab-command` or `:new-tab-resume-command` to a program with 1,025 arguments, or a command calls `open-tab` with such a command
- **THEN** it ends with an error of the kind `value` that gives 1,024, no tab is asked for, and a program with 1,024 arguments is taken

#### Scenario: A value that each of the other options refuses

- **WHEN** a file sets `:new-tab-folder` to `"work"`, `:new-tab-resume-command` to `"claude"`, `:notifications` to `:done`, `:font-families` to `"Menlo"`, `:font-size` to 5, `:window-padding-x` to -1 or to `"8"`, `:light-colors` to a table with `:text`, `:dark-colors` to one whose `:palette` holds 15 colours, `:opacity` to 0.1, `:cursor-shape` to `:box`, `:start-maximised`, `:bright-bold`, `:cursor-blink` or `:copy-on-select` to 1, `:option-key` to `:meta`, or `:relay` to `:off` or to `#t`
- **THEN** loading ends with an error at that value that gives what the option takes

#### Scenario: No relay in a Scheme file

- **WHEN** a file sets `:relay` to `#f`
- **THEN** the configuration works, and names no relay

#### Scenario: The ends of the size and of the opacity

- **WHEN** files set `:font-size` to 6, 72 and 73, `:window-padding-x` to 0, 100 and 101, and `:opacity` to 0.2, 1 and 1.1, one in each file
- **THEN** 6, 72, 0, 100, 0.2 and 1 are taken, and loading ends for 73, for 101 and for 1.1 with an error at that value that gives what the option takes

#### Scenario: A table with some of the colours

- **WHEN** a file sets `:dark-colors` to a table with `:foreground` and `:cursor` alone, and macOS is dark
- **THEN** the configuration comes into force, and the text and the cursor of the terminals have these two colours

#### Scenario: The home folder of another computer

- **WHEN** a file sets `:new-tab-folder` to `"~/work"`, the window shows 회사 맥, on which the home folder of the user has another path than on this computer, and a tab is opened without properties
- **THEN** the tab opens in the folder `work` of the home folder on 회사 맥

#### Scenario: An absolute folder and a resume command of the user

- **WHEN** a file holds `(set-options! :new-tab-folder "/usr/share" :new-tab-command '("codex") :new-tab-resume-command '("codex" "resume" "{session}"))` and a tab is opened without properties, and another file sets the resume command to `#f`
- **THEN** the holder is asked for a tab with that folder and these two commands, and with the other file for one without a resume command

#### Scenario: When the agents start

- **WHEN** the app starts with three tabs that are `off`, once with `:start-agents` `:when-shown` and once with `:at-once`
- **THEN** the agent of the shown tab alone starts the first time, and all three the second time

#### Scenario: The look of the terminals

- **WHEN** a file sets `:font-families` to `'("Hack" "Menlo")`, both of which are installed, `:font-size` to 16, `:opacity` to 0.8, and in the colours for the present appearance `:foreground`, `:bold`, `:background`, `:cursor`, `:cursor-text`, `:selection`, `:selection-text` and `:palette`
- **THEN** the terminals are drawn in Hack at 16 points, a letter that Hack lacks and Menlo has is drawn in Menlo, and the default background is drawn at 0.8
- **AND** the text, bold text without a colour of the program, the background, the cursor, the character under a filled block cursor, the selection, selected text and the 16 named colours are those of the table

#### Scenario: The maximised start and the bright bold text are on

- **WHEN** a file sets `:start-maximised` and `:bright-bold` to `#t`, the app starts, and a program writes bold text in each of the named colours 0 to 7
- **THEN** the window fills its screen from the first moment that it is seen, and the text is drawn in the named colours 8 to 15, in the same order

#### Scenario: The maximised start and the bright bold text are off

- **WHEN** the app starts on a screen with room for a window of 1200 by 800 points, once without a configuration of the user and once with a file that sets `:start-maximised` and `:bright-bold` to `#f`, and a program writes bold text in the named colour 1
- **THEN** each time the window opens at 1200 by 800 points, and the text is drawn in the named colour 1

#### Scenario: The cursor, the copy and the Option key

- **WHEN** a file sets `:cursor-shape` to `:bar`, `:cursor-blink` to `#t`, `:copy-on-select` to `#f` and `:option-key` to `:characters`
- **THEN** the cursor of a program that sets none is a bar that blinks, the end of a selection leaves the clipboard as it was, and Option with a letter types the character that macOS gives

#### Scenario: The other values of the cursor, the copy and the Option key

- **WHEN** a file sets `:cursor-shape` to `:block` or `:underline`, `:cursor-blink` to `#f`, `:copy-on-select` to `#t` and `:option-key` to `:alt`
- **THEN** the cursor of a program that sets none has that shape and does not blink, the end of a selection copies it, and Option with a letter is sent as that letter with Alt

#### Scenario: The calling of a tab

- **WHEN** a tab begins to wait while another app is in front, once without a configuration of the user and once with a file that sets `:notifications` to `#f`
- **THEN** the tab calls the first time, as the spec `attention` says, and not the second time

#### Scenario: A program sets the shape of its cursor

- **WHEN** a file sets `:cursor-shape` to `:underline`, and a program sets a bar
- **THEN** the cursor of that program is a bar

### Requirement: A start command of the user alone has no resume command

When the files of the user set `:new-tab-command` and not `:new-tab-resume-command`, there is no resume command.

#### Scenario: Another agent than the default one

- **WHEN** the files of the user set `:new-tab-command` to `'("codex")` and no `:new-tab-resume-command`
- **THEN** a new tab has the start command `codex` and no resume command, and the one of Claude Code is not used

### Requirement: The colours of a terminal follow the appearance of macOS

A terminal has the colours of `:light-colors` in the light appearance and those of `:dark-colors` in the dark one. A table that is left out, and an entry that a table leaves out, keep the colours of the default configuration for that appearance.

#### Scenario: The appearance changes

- **WHEN** a file sets both tables, and macOS changes from light to dark
- **THEN** the terminals change from the colours of `:light-colors` to those of `:dark-colors`

#### Scenario: One table is left out

- **WHEN** a file sets `:dark-colors` alone, and macOS is light
- **THEN** the terminals have the light colours of the default configuration

#### Scenario: A table with one entry

- **WHEN** a file sets `:dark-colors` to a table with `:background` alone, and macOS is dark
- **THEN** the terminals have that background, and the text, the cursor, the selection and the palette of the dark colours of the default configuration

### Requirement: A colour is written as `#rrggbb` or `#rrggbbaa`

A colour of an option or of a node is a string of one of these two forms in hexadecimal digits. Another value is an error at that value, but for the `#f` of the requirement `Three colours of a terminal can be left out`. In `:light-colors` and `:dark-colors` last digits `aa` other than `ff` are an error that names `:opacity`, because the colours of a terminal are opaque and `:opacity` alone lets the desktop through.

#### Scenario: A colour that is no colour

- **WHEN** a file gives `:background` the string `"dark"`
- **THEN** loading ends with an error at that value that gives the two forms of a colour

#### Scenario: `#f` for a colour that the terminals always have

- **WHEN** a file gives `:foreground`, `:cursor` or `:selection` in `:light-colors` the value `#f`
- **THEN** loading ends with an error at that value that gives the two forms of a colour

#### Scenario: A colour of a node that is no colour

- **WHEN** a part gives a row the `:background` `"#33669"` or `"#33669g"`
- **THEN** its building ends with an error at that value that gives the two forms of a colour

#### Scenario: A colour of a terminal that is not opaque

- **WHEN** files give `:background`, one in each file, the string `"#00000080"` in `:dark-colors`, `"#ffffff80"` in `:light-colors` and `"#000000ff"` in `:dark-colors`
- **THEN** loading ends for the first two with an error at that value that names `:opacity`, and the third is taken and gives the background `#000000` while macOS is dark

#### Scenario: Both forms of a colour

- **WHEN** a part gives a row the `:background` `"#336699"` and another row `"#33669980"`
- **THEN** the first is drawn opaque in that colour, and the second lets half of what is behind it through

### Requirement: A font that the computer lacks does not refuse a configuration

A name in `:font-families` that is not installed is no error. The spec `window` says which font takes its place.

#### Scenario: The configuration comes from another computer

- **WHEN** a configuration names a font that this computer does not have
- **THEN** the keys and the parts of the configuration are in force, and `hanji check` ends with 0

### Requirement: Seven parts describe the window

`(define-part name function)` sets the part `:window`, `:tab-bar`, `:agent-list`, `:find-bar`, `:settings`, `:first-start` or `:command-palette`. The function takes the view, and that of the last four a second argument, and returns one node. The part `:window` places the tab bar and the agent list with `(tab-bar)` and `(agent-list)`, and a part of these two that it does not place is not shown and, once the configuration is in force, not built. So a part `:tab-bar` of the user is shown only with a part `:window` of the user that places `(tab-bar)`, because the default window places none. The app itself places the last four, as the requirements `The app places the find bar and the settings`, `The app places the first start` and `The app places the command palette` say. Another name is an error of the kind `value`.

#### Scenario: The user writes the agent list alone

- **WHEN** the files of the user define the part `:agent-list` and no other
- **THEN** the window is that of the default configuration, with the agent list of the user in its place

#### Scenario: The user writes a tab bar that reads the view

- **WHEN** the files of the user define the part `:tab-bar` with a function that returns a text with the `:name` of the first of `:tabs`, their part `:window` places `(tab-bar)`, and the first tab is named `결제`
- **THEN** the tab bar shows `결제`

#### Scenario: The user writes a tab bar and no window

- **WHEN** the files of the user define the part `:tab-bar` and no part `:window`
- **THEN** the configuration comes into force without a notice, and the window shows no tab bar

#### Scenario: A window without a tab bar

- **WHEN** the part `:window` of the user holds no `(tab-bar)`
- **THEN** the window shows no tab bar, and the part `:tab-bar` is not built

#### Scenario: A window without an agent list

- **WHEN** the part `:window` of the user holds no `(agent-list)`, the configuration is in force, and the name of a tab changes
- **THEN** the window shows no agent list, and the part `:agent-list` is not built

#### Scenario: The user writes the find bar and the settings

- **WHEN** the files of the user define the part `:find-bar` with a function that returns the place of the field beside a text with the `:text` of its second argument, and the part `:settings` with one that returns a text with the `:option` of the first table of its second argument as a string, and the user finds `error` and then opens the settings
- **THEN** the find bar shows `error` in that text, and the settings show `:new-tab-folder`

#### Scenario: A part returns something else

- **WHEN** a part returns a string
- **THEN** its building ends with an error of the kind `type` that says that a node was expected

#### Scenario: A part of another name

- **WHEN** a file holds `(define-part :status-bar row-of)`
- **THEN** loading ends with an error of the kind `value` at `:status-bar`

### Requirement: A node is made by a function of its kind

These functions make a node. No other value is a node, so a tree holds no kind that the app does not know.

| Function | Node |
| --- | --- |
| `(row property ... child ...)`, `(column property ... child ...)` | its children beside or below each other |
| `(scroll property ... child ...)` | a column that scrolls when its children are higher than it |
| `(text property ... string)` | one line of text, in which a line end is drawn as a space |
| `(turning-sign property ...)` | a sign that turns, at the pace that the spec `window` gives |
| `(tab-bar property ...)`, `(agent-list property ...)` | the place of the part of that name, in the part `:window` only |
| `(agent-terminal property ...)`, `(drawer property ...)` | the place of the terminals of the shown tab, in the part `:window` only |
| `(terminal-sample property ...)` | the place of a sample of a terminal, which the app draws as the spec `settings` says, in the part `:settings` and in the function of an example only |

The properties come first, each a name and a value:

| Properties | Value | Nodes |
| --- | --- | --- |
| `:width`, `:height` | points from 0 to 10,000, or `(percent n)` with `n` from 0 to 100, of the space inside the padding of the node around it, or `(at-most n)`, that whole space and `n` points at most, with `n` from 0 to 10,000 | all |
| `:grow` | a number from 0 to 100, the share of the space that is left over | all |
| `:background` | a colour | all |
| `:border`, `:border-top`, `:border-bottom`, `:border-left`, `:border-right` | a colour, a line of one point that takes no room | all |
| `:padding` | points from 0 to 1,000 | `row`, `column`, `scroll`, and `terminal-sample`, whose letters it keeps from the edge |
| `:gap` | points from 0 to 1,000 | `row`, `column`, `scroll` |
| `:align` | `:start`, `:center`, `:end` or `:stretch`, across the direction of the children | `row`, `column`, `scroll` |
| `:radius` | points from 0 to 1,000 | `row`, `column`, `terminal-sample` |
| `:focus-border` | a colour, that of the line that the spec `moving-by-keys` draws around the node or around a node in it | `row`, `column`, `scroll` |
| `:on-click`, `:on-double-click`, `:on-secondary-click` | a command with its arguments | `row`, `column`, `text` |
| `:moves-tab` | the `:id` of the tab that is moved when the node is dragged, as the spec `window` says | `row`, `column`, `text` |
| `:hover-background`, `:pressed-background` | a colour, the background under the pointer and the one while the node is pressed, as the spec `window` says | `row`, `column`, `text` |
| `:label` | the text that VoiceOver reads | `row`, `column`, `text`, `turning-sign` |
| `:color` | a colour | `text`, `turning-sign` |
| `:size` | points from 6 to 72 | `text`, `turning-sign` |
| `:weight` | `:regular` or `:bold` | `text` |
| `:font` | `:interface`, the font of macOS, or `:terminal` | `text` |
| `:text-align` | `:start`, `:center` or `:end`, whether the words begin at the left edge of the text, stand in the middle of its width or end at its right edge, as the spec `window` says | `text` |
| `:name-of` | the `:id` of the tab whose name the text shows | `text` |
| `:find-field` | `#t` for the text in whose place the field of the find bar or of the command palette stands, or `#f` | `text` |

A `(percent n)` in a node that has the size of its children in that direction counts as no size, as the spec `window` says, and an `(at-most n)` there as `n` points. A `(terminal-sample)` without a size in the direction of the node around it takes a share of the space that is left over, with a `:grow` of 1, and without `:background` what lies under it is seen where the background of the terminal lets through. A text without `:color` has the `:foreground` of the present appearance, without `:size` 13 points, without `:weight` and `:font` the regular font of macOS, and without `:text-align` its words at the left edge.

#### Scenario: A row of an agent

- **WHEN** a part returns `(row :gap 8 (text :weight :bold "claude"))`
- **THEN** the region shows the word `claude` in bold letters

#### Scenario: The places in the window

- **WHEN** the part `:window` returns `(column (tab-bar :height 30) (row :grow 1 (agent-list :width 200) (column :grow 1 (agent-terminal :grow 1) (drawer :height (percent 40)))))` and the drawer is open
- **THEN** the tab bar lies over the whole width at the top, the agent list below it at the left, 200 points wide, and beside the list the agent terminal of the shown tab with its drawer below it

#### Scenario: Sizes and shares

- **WHEN** a row of 1,000 points holds a node with `:width 200`, one with `:width (percent 30)`, one with `:grow 1` and one with `:grow 3`
- **THEN** they are 200, 300, 125 and 375 points wide

#### Scenario: A column that is higher than its place

- **WHEN** a `scroll` of 100 points of height holds ten texts of 20 points, and the user turns the wheel down over it
- **THEN** the first five texts are shown, and after the wheel later ones

#### Scenario: A text with a line end

- **WHEN** a part returns `(text "a\nb")`
- **THEN** one line is drawn that reads `a b`

#### Scenario: A sign that turns

- **WHEN** a part returns `(turning-sign :size 12 :color "#ff0000")`
- **THEN** a red sign of 12 points turns at the pace that the spec `window` gives

#### Scenario: The background, the edges and the corners of a row

- **WHEN** a part returns three rows with a `:background`, of which the first has `:border`, the second a `:border-top`, `:border-bottom`, `:border-left` and `:border-right` of four colours, and the third `:radius 6`
- **THEN** each is drawn on its background, the first with a line of one point in one colour on all sides, the second with one of its colour on each side, and the third with corners rounded by 6 points

#### Scenario: The background and the edges of the other nodes

- **WHEN** the part `:window` gives a `:background` and a `:border` to a `column` with `:radius 6`, a `scroll`, a `text`, a `turning-sign`, `(tab-bar)`, `(agent-list)`, `(agent-terminal)` and `(drawer)`
- **THEN** each is drawn on its background with a line of one point on all sides, and the column has corners rounded by 6 points

#### Scenario: The children of a column and of a scroll

- **WHEN** a `column` and a `scroll`, each 100 points wide with `:gap 8` and `:align :end`, hold two nodes of 50 by 20 points
- **THEN** in each the second node begins 8 points below the first, and both nodes end at the right edge

#### Scenario: The room around and between the children

- **WHEN** a row has `:padding 10` and `:gap 8` and holds two nodes of 50 points
- **THEN** the first begins 10 points from the left edge of the row, and the second 8 points after the first

#### Scenario: The room around the children of a column and of a scroll

- **WHEN** a `column` and a `scroll`, each 100 points wide with `:padding 10`, hold a row of 20 points of height without a `:width`
- **THEN** in each the row begins 10 points from the left and from the upper edge, and is 80 points wide

#### Scenario: A percentage inside a padding

- **WHEN** a row of 1,000 points has `:padding 100` and holds a node with `:width (percent 50)`
- **THEN** the node is 400 points wide

#### Scenario: A percentage in a row without a width

- **WHEN** a row of 1,000 points holds a row without a `:width` and a `:grow`, whose one child has `:width (percent 50)` and holds a node of 100 points
- **THEN** the child and the row around it are 100 points wide

#### Scenario: A greatest width

- **WHEN** a column with `:padding 10` and `:align :center` holds a row with `:width (at-most 440)`, in a place 960 points wide and in one 300 points wide
- **THEN** the row is 440 points wide with its left edge at 260 in the first, and 280 points wide with its left edge at 10 in the second

#### Scenario: A greatest height, and one in a node that has the size of its children

- **WHEN** a row of 100 points of height holds a column with `:height (at-most 40)` and one with `:height (at-most 400)`, and a row without a `:width` and a `:grow` in a row holds a column with `:width (at-most 50)`
- **THEN** the first two are 40 and 100 points high, and the last is 50 points wide

#### Scenario: A line takes no room

- **WHEN** two rows of 100 points, one with `:border "#ff0000"` and one with `:border-left "#ff0000"`, each hold a node with `:grow 1`
- **THEN** each node begins at the left edge of its row and is 100 points wide

#### Scenario: Children across the direction

- **WHEN** four rows of 40 points of height, with `:align` `:start`, `:center`, `:end` and `:stretch`, each hold a node that would be 20 points high
- **THEN** the node lies at the top, in the middle and at the bottom, and in the fourth row it is 40 points high

#### Scenario: The look of a text

- **WHEN** a part returns `(text :size 20 :color "#ff0000" :font :terminal "a")` and `(text :weight :regular :font :interface "a")`
- **THEN** the first is drawn red at 20 points in the font of the terminals, and the second in the regular font of macOS

#### Scenario: Where the words of a text stand in its width

- **WHEN** a part returns a column 100 points wide with `(text :text-align :center "가")`, `(text :text-align :end "가")`, `(text :text-align :start "가")` and `(text "가")`
- **THEN** each text is 100 points wide, the words of the first stand in the middle of that width, those of the second end at its right edge, and those of the other two begin at its left edge

#### Scenario: A text without properties in the dark appearance

- **WHEN** a part returns `(text "a")`, the `:foreground` is `"#010101"` in `:light-colors` and `"#eeeeee"` in `:dark-colors`, and macOS is dark
- **THEN** the text is drawn in `#eeeeee` at 13 points in the regular font of macOS

#### Scenario: A node that is used

- **WHEN** a row has `:label "검색"`, `:hover-background "#222222"`, `:on-click '(new-tab)` and `:on-double-click '(rename-tab 3)`, and a text in it has `:name-of 3`
- **THEN** VoiceOver reads `검색`, the row has that background while the pointer is over it, a click runs `new-tab` and a second click at once `rename-tab` with 3, and the name of the tab 3 is edited in the place of the text

#### Scenario: The other nodes that are used

- **WHEN** a `column` and a `text` each have `:label "검색"`, `:hover-background "#222222"`, `:on-click '(new-tab)` and `:on-double-click '(rename-tab 3)`, and a `turning-sign` has `:label "작업 중"`
- **THEN** VoiceOver reads `검색` for each of the first two and `작업 중` for the sign, and each of the two has that background while the pointer is over it, runs `new-tab` at a click and `rename-tab` with 3 at a second click at once

#### Scenario: A background while a node is pressed

- **WHEN** a `row`, a `column` and a `text` each have `:hover-background "#222222"`, `:pressed-background "#333333"` and `:on-click '(new-tab)`, and the user presses each and holds the button
- **THEN** each has the background `#222222` under the pointer and `#333333` while it is pressed

#### Scenario: A secondary click and a drag on each node that takes them

- **WHEN** a `row`, a `column` and a `text` each have `:on-secondary-click '(new-tab)` and `:moves-tab 3`
- **THEN** a secondary click on each runs `new-tab`, and a drag of each to another place moves the tab 3

#### Scenario: The text in whose place the field stands

- **WHEN** the part `:find-bar` returns `(row (text :find-field #t "error") (text :find-field #f "2/3"))`, and the find bar is open
- **THEN** the field stands in the place of the first text, and the second shows `2/3`

#### Scenario: A property after a child

- **WHEN** a part calls `(row (text "a") :gap 8)`, `(column (text "a") :gap 8)` or `(scroll (text "a") :gap 8)`
- **THEN** its building ends with an error of the kind `arguments` that says that properties stand before the children

#### Scenario: A property without a value

- **WHEN** a part calls `(row :gap)`
- **THEN** its building ends with an error of the kind `arguments` that says that `:gap` has no value

#### Scenario: A property after the string

- **WHEN** a part returns `(row :gap 8 (text "claude" :weight :bold))`
- **THEN** its building ends with an error of the kind `arguments` that says that properties stand before the string

#### Scenario: A property that the node does not have

- **WHEN** a part calls `(row :colour "#ffffff")`
- **THEN** the error stands at that call, names `:colour`, and lists the properties of `row`

#### Scenario: A value out of the range of a property

- **WHEN** a part calls `(text :size 200 "claude")`
- **THEN** its building ends with an error of the kind `value` at that call that gives the range from 6 to 72

#### Scenario: A property of another kind of node

- **WHEN** a part calls `(scroll :radius 4)`, `(scroll :on-click '(new-tab))`, `(scroll :moves-tab 3)`, `(scroll :hover-background "#ffffff")`, `(scroll :pressed-background "#ffffff")`, `(turning-sign :hover-background "#ffffff")`, `(turning-sign :pressed-background "#ffffff")`, `(row :find-field #t)`, `(row :color "#ffffff")`, `(row :text-align :center)`, `(text :focus-border "#ffffff" "a")`, `(turning-sign :focus-border "#ffffff")` or `(turning-sign :weight :bold)`
- **THEN** the error stands at that call, names the property, and lists the properties of that kind of node

#### Scenario: A value that each of the other properties refuses

- **WHEN** a part gives a node `:width -1`, `:height 10001`, `:width (percent 101)`, `:width (at-most 10001)`, `:width (at-most -1)`, `:grow 101`, `:padding 1001`, `:gap -1`, `:radius 1001`, `:align :left`, `:weight :heavy`, `:font :serif`, `:text-align :middle`, `:moves-tab "결제"` or `:find-field 1`
- **THEN** its building ends with an error of the kind `value` at that call that gives what the property takes

#### Scenario: A value that is no colour

- **WHEN** a part gives a node `"#33669"` as its `:background`, `:hover-background`, `:pressed-background`, `:border`, `:border-top`, `:border-bottom`, `:border-left`, `:border-right`, `:focus-border` or `:color`
- **THEN** its building ends with an error at that value that gives the two forms of a colour

#### Scenario: A value that is no command, no text and no tab

- **WHEN** a part gives a node 3 as its `:on-click`, `:on-double-click`, `:on-secondary-click` or `:label`, or `"결제"` as its `:name-of`
- **THEN** its building ends with an error at that call that gives what the property takes

#### Scenario: A place of the app with the colour of the line

- **WHEN** the part `:window` gives `tab-bar`, `agent-list`, `agent-terminal` or `drawer`, or the part `:settings` gives `terminal-sample`, the `:focus-border` `"#ffffff"`
- **THEN** the error stands at that call and names the property

#### Scenario: The nodes around a place give the line its colour

- **WHEN** a `scroll`, in another case a `column` and in a third a `row` has the `:focus-border` `"#00ff00"`, and the keys of the spec `moving-by-keys` reach a row in it that has none
- **THEN** the line around that row is `#00ff00` in each

#### Scenario: A value that looks like a node

- **WHEN** a part returns `(table :kind :row)` or `'(row "claude")`
- **THEN** its building ends with an error of the kind `type` that says that a node was expected

#### Scenario: A kind of node that does not exist

- **WHEN** a part calls `(button "new")`
- **THEN** loading ends with an error of the kind `unknown-name` at `button`

#### Scenario: A terminal in the tab bar

- **WHEN** the part `:tab-bar` calls `(agent-terminal)`, `(drawer)`, `(tab-bar)` or `(agent-list)`
- **THEN** its building ends with an error of the kind `not-allowed-here`

#### Scenario: The look of a sample

- **WHEN** the part `:settings` returns a column with `(terminal-sample :width 300 :height 80 :radius 6 :padding 12)`
- **THEN** the app draws a sample of 300 by 80 points with corners of 6 there, whose letters stand 12 points from its edge, and no colour stands behind it

#### Scenario: A sample without a height

- **WHEN** the part `:settings` returns a column that has 750 points for its children, and holds a row of 50 points and `(terminal-sample)`
- **THEN** the sample is 700 points high

#### Scenario: A sample in another part than the settings

- **WHEN** the part `:window`, `:tab-bar`, `:agent-list`, `:find-bar`, `:first-start` or `:command-palette` calls `(terminal-sample)`
- **THEN** its building ends with an error of the kind `not-allowed-here` that names the part `:settings`

#### Scenario: A property that a sample does not take

- **WHEN** the part `:settings` calls `(terminal-sample :on-click '(new-tab))` or `(terminal-sample (text "a"))`
- **THEN** its building ends with an error at that call, as for another place

### Requirement: The size of a node does not depend on its text

A text is as high as one line of its `:size`. In a row it is as wide as its `:width`, and without one it takes a share of the space that is left over, with a `:grow` of 1. In a column a text without a `:width` is as wide as the column inside its padding. `:align :stretch` changes the size of neither a text nor a turning sign. What the string holds changes none of this.

#### Scenario: A status gets a word

- **WHEN** the second text of a row with `:width 60` changes from `""` to `"허락 필요"`
- **THEN** the first text of that row and the rows below keep their places and their sizes

#### Scenario: Two sizes of text

- **WHEN** a column holds a text of `:size 12` and one of `:size 24`, and both strings are empty
- **THEN** the first is as high as one line of 12 points, and the second as one line of 24 points

#### Scenario: Two texts without a width

- **WHEN** a row of 300 points holds a node of 100 points and two texts without a `:width`, and the string of the first text changes from `""` to 40 letters
- **THEN** each text is 100 points wide before and after the change

#### Scenario: A text without a width in a column

- **WHEN** a column of 100 points with `:padding 10` holds a text without a `:width`, and its string changes from `""` to 40 letters
- **THEN** the text is 80 points wide before and after the change

#### Scenario: A text and a turning sign in a row that stretches

- **WHEN** a row of 40 points of height with `:align :stretch` holds a text and a turning sign, each with `:size 12`
- **THEN** the text is as high as one line of 12 points, and the sign is 12 points high

### Requirement: Children may be lists and may be absent

A child of `row`, `column` and `scroll` is a node, a list of children, whose elements stand in its place, or `#f`, which stands for nothing. Another child is an error of the kind `type`.

#### Scenario: One row for each tab

- **WHEN** a part returns `(column (map row-of (get view :tabs)))` and there are three tabs
- **THEN** the column has three children

#### Scenario: A child on a condition

- **WHEN** a child is `(and shown (agent-list))` or `(when shown (agent-list))`, and `shown` is `#f`
- **THEN** the node has no child in that place

#### Scenario: A list inside a list

- **WHEN** a part returns `(column (list (text "a") (list (text "b") #f) '()))`
- **THEN** the column has two children, the texts `a` and `b`

#### Scenario: A string as a child

- **WHEN** a part calls `(row "claude")`
- **THEN** the error has the kind `type`, stands at that call and names `(text "claude")`

#### Scenario: Another value as a child

- **WHEN** a part calls `(row 3)`, `(row #t)` or `(row (table :a 1))`
- **THEN** its building ends with an error of the kind `type` at that call

### Requirement: The window always holds the terminals

The tree of the part `:window` holds `(agent-terminal)` once, and `(drawer)` once while the drawer of the shown tab is open and at most once while it is closed. `(tab-bar)` and `(agent-list)` stand in it at most once. Another count is an error of the kind `value`. `(drawer)` stands after `(agent-terminal)` among the children of one `column`, also while the drawer is closed. In another place it is an error of the kind `not-allowed-here`. A closed drawer takes no space. The least size of the agent terminal is in the spec `window`.

#### Scenario: The agent terminal is forgotten

- **WHEN** the part `:window` returns a tree without `(agent-terminal)`
- **THEN** its building ends with an error of the kind `value` that says that `(agent-terminal)` is missing

#### Scenario: The drawer has a place while it is closed

- **WHEN** the tree holds `(drawer :height (percent 40))` and the drawer is closed
- **THEN** the agent terminal takes the whole height

#### Scenario: The drawer opens without a place

- **WHEN** the drawer opens and the tree of the user holds no `(drawer)`
- **THEN** the building ends with an error of the kind `value` that says that `(drawer)` is missing

#### Scenario: The drawer in another place than under the agent terminal

- **WHEN** the part `:window` returns `(row (agent-terminal) (drawer))`, `(column (drawer) (agent-terminal))` or `(column (row (agent-terminal)) (drawer))`, while the drawer is open or closed
- **THEN** its building ends with an error of the kind `not-allowed-here` that names `(drawer)`, and `hanji check` reports it

#### Scenario: A place that stands twice

- **WHEN** the tree of the part `:window` holds `(agent-terminal)`, `(drawer)`, `(tab-bar)` or `(agent-list)` twice
- **THEN** its building ends with an error of the kind `value` that names the place that stands twice

### Requirement: A tree has a limit of size

The tree of a part holds at most 10,000 nodes, and a string in it at most 4 KiB. Passing one is an error of the kind `value` that gives the limit.

#### Scenario: Too many nodes

- **WHEN** a part returns a column that holds one text 10,001 times
- **THEN** its building ends with an error of the kind `value` that gives the limit of 10,000

#### Scenario: A string that is too long

- **WHEN** a part returns a text with a string of 5 KiB, or a row with such a string as its `:label` or among the arguments of its `:on-click`
- **THEN** its building ends with an error of the kind `value` that gives the limit of 4 KiB

### Requirement: A click runs a command

`:on-click` holds a list of the name of a command and its arguments, which are data. A click on the node runs that command as a key does. The innermost node under the pointer that has `:on-click` takes the click. `:on-double-click` holds the same for the second click of a double click, whose first click ran `:on-click`.

#### Scenario: A click on a tab

- **WHEN** a row carries `:on-click (list 'select-tab (get tab :id))` and the user clicks it
- **THEN** the command `select-tab` runs with the `:id` of that tab

#### Scenario: A click on a node inside another

- **WHEN** a text with `:on-click '(close-tab 3)` stands in a row with `:on-click '(select-tab 3)`, and the user clicks the text
- **THEN** `close-tab` runs, and `select-tab` does not

#### Scenario: A double click

- **WHEN** a row has `:on-click '(select-tab 3)` and `:on-double-click '(rename-tab 3)`, and the user clicks it twice
- **THEN** `select-tab` runs once, and `rename-tab` runs once after it

#### Scenario: A function in place of a command

- **WHEN** a part gives `:on-click` a `lambda`, or `(list 'select-tab car)` with a function among the arguments
- **THEN** its building ends with an error of the kind `type` that says that the name of a command with arguments that are data is expected

### Requirement: A part is built when what it reads changed

The parts are built when the view or a value of the configuration changed, and at most once for each frame that the window draws. When a configuration comes into force, the window shows what was built with the present view while the configuration was checked, as the requirement `A configuration works when it loads and draws` says. Its parts are built again only when the view or a value changed meanwhile. Output of a terminal that changes nothing in the view builds nothing.

#### Scenario: An agent prints

- **WHEN** a program prints 100,000 lines and neither the name nor the status of its tab changes
- **THEN** no part is built

#### Scenario: Names change faster than the window draws

- **WHEN** the name of a tab changes 1,000 times between two frames
- **THEN** each part is built at most once, with the last name

#### Scenario: A value or the configuration changes

- **WHEN** a command sets a value of the configuration to another one, and later a saved configuration comes into force, while the view stays the same
- **THEN** the shown parts are built once after the command and once while the saved configuration is checked, and not again after it came into force

#### Scenario: The view or a value changes before a checked configuration comes into force

- **WHEN** a command waits for the holder, a saved configuration was checked meanwhile, and before the command ends the name of a tab changes, or the command sets a value that both configurations declare with the same first value
- **THEN** the shown parts are built once after the configuration came into force, with the new name or the new value

### Requirement: A configuration works when it loads and draws

A configuration works when its files are read, its names are known, its loading ends without an error, and each of its parts, one that the part `:window` does not place now included, builds once with the present view. A part of the default configuration that the user does not replace counts too. A configuration that does not work never comes into force, in whole or in part.

#### Scenario: The third of three files fails

- **WHEN** `init.scm` binds keys, defines a command and a part, declares a value, sets an option and loads three files, and the third holds an error
- **THEN** none of these keys, and neither the command, the part, the value nor the option, is in force

#### Scenario: Each way in which loading fails

- **WHEN** a file of the configuration cannot be read, holds an unknown name, or holds `(car '())` at its top
- **THEN** the configuration does not come into force

#### Scenario: A part that is hidden now fails

- **WHEN** the part `:window` leaves the agent list out because a value of the configuration is `#f`, and the part `:agent-list` fails with the present view
- **THEN** the configuration does not come into force, and the error gives the place in that part

#### Scenario: Only a part fails

- **WHEN** a file loads without an error and its part `:agent-list` reads a name that a tab does not have
- **THEN** the configuration does not come into force, and the error gives the place in the part

#### Scenario: A part of the default configuration fails

- **WHEN** the files of the user set no part and define the command `select-tab`, which a default part gives the `:id` of a tab, with a function without a parameter, and a tab is open
- **THEN** the configuration does not come into force, and the error of the kind `arguments` names that part

#### Scenario: A part that would fail with another view

- **WHEN** the part `:agent-list` of the user reads the `:name` of `(car (get view :tabs))` without a test, and the tab `결제` is open
- **THEN** the configuration comes into force, and the agent list shows `결제`

### Requirement: A failing configuration at the start gives way to one that worked

When the configuration of the user does not work at the start of the app, the app uses the copy that it kept of the last one that worked, and the default configuration when there is no copy or the copy does not work. The app keeps the copy outside `~/.config/hanji/` each time a configuration of the user comes into force.

#### Scenario: A copy is there

- **WHEN** the files were broken while the app was closed, and the app starts
- **THEN** the keys, the parts and the options of the last configuration that worked are in force, and the window shows the failure

#### Scenario: No copy is there

- **WHEN** the first configuration that a user ever wrote is broken, and the app starts
- **THEN** the default configuration is in force, and the window shows the failure

#### Scenario: The copy does not work

- **WHEN** the files are broken, the copy uses a name that a new version of the app no longer has, and the app starts
- **THEN** the default configuration is in force, and the window shows the failure

#### Scenario: Where the copy is

- **WHEN** a configuration of the user comes into force
- **THEN** `~/Library/Application Support/hanji/` holds a copy of its files, and `~/.config/hanji/` holds what it held before

### Requirement: A failing configuration at a reload leaves the one in force

When changed files do not work, the configuration in force stays, and the window shows the failure.

#### Scenario: A parenthesis is lost while the app runs

- **WHEN** the user saves `init.scm` with a `)` missing
- **THEN** each key does what it did before, the window looks as before, and a notice gives the file and the line

#### Scenario: The file is corrected

- **WHEN** the user then saves the file with the `)` in its place
- **THEN** the configuration comes into force, and the notice goes away

### Requirement: A part that fails later gives way to the default part

When a part of the configuration in force fails with a later view or with a later value of the configuration, the part of that name of the default configuration stands in its place until a configuration comes into force again. The other parts, the keys and the commands stay.

#### Scenario: A name that the part cannot take

- **WHEN** the part `:agent-list` of the user fails on the name of a new tab
- **THEN** the same frame shows the default agent list with all tabs, and the tab bar and the keys of the user stay

#### Scenario: A value that the part cannot take

- **WHEN** a command sets the value `list-width` to a string, and the part `:agent-list` of the user fails on it while the view stays the same
- **THEN** the same frame shows the default agent list, and it stays when the value is set again

#### Scenario: The view changes again

- **WHEN** the view changes after the part was replaced
- **THEN** the default part is built, the part of the user is not called, and no second notice appears

#### Scenario: A configuration comes into force after that

- **WHEN** the part of the user was replaced, and a saved file with a corrected part comes into force
- **THEN** the part of the user is built and shown again

### Requirement: The terminal is shown when no part can be built

When the part `:window` of the default configuration fails, the agent terminal fills the window, with the drawer below it at two fifths of the height while the drawer is open. When the part `:tab-bar` or `:agent-list` of the default configuration fails, its place stays empty and the rest of the window is drawn.

#### Scenario: The default part fails

- **WHEN** a test build of the app holds a default part `:window` that fails
- **THEN** the agent terminal is drawn over the whole window and takes the keys

#### Scenario: The default part fails while the drawer is open

- **WHEN** a test build of the app holds a default part `:window` that fails, and the user opens the drawer
- **THEN** the drawer takes the lower two fifths of the height and the agent terminal the rest

#### Scenario: The default agent list or tab bar fails

- **WHEN** a test build of the app holds a default part `:agent-list` or `:tab-bar` that fails
- **THEN** its place is empty, and the other part and the terminals are drawn and take keys and clicks

### Requirement: A command that fails ends alone

An error in a command ends that command and shows a notice. What it did before the error stays: tabs that the holder opened, and values that it set.

#### Scenario: An error after a tab was opened

- **WHEN** a command opens a tab, sets the value `list-shown` to `#f` and then divides by zero
- **THEN** the tab stays open, `list-shown` stays `#f`, a notice appears, and the next key runs its command

### Requirement: A refusal that a command ends with is shown

When the result of a command is a refusal, a notice gives the text that the spec `tabs` or the spec `settings` has for that operation and reason, or else a sentence of this spec with the reason. For `needs-confirmation`, whose question is open, and for `disconnected`, which the window shows by itself, there is no notice. A refusal that is not the result of the command is in the log alone.

#### Scenario: The holder refuses a new tab

- **WHEN** the last form of `new-tab` is `(open-tab)`, and the holder answers `too-many-tabs`
- **THEN** a notice shows the text that the spec `tabs` has for `too-many-tabs`

#### Scenario: The app refuses to keep a value

- **WHEN** the last form of a command is `(save-option :font-size 16)`, and the file cannot be written
- **THEN** a notice shows the text that the spec `settings` has for a value that cannot be kept

#### Scenario: The app cannot read the file of the settings

- **WHEN** the last form of a command is `(save-option :font-size 16)`, and `settings.scm` may not be read or holds a `bind-key` form
- **THEN** a notice shows the text that the spec `settings` has for a `settings.scm` that holds something else

#### Scenario: The app refuses for another computer

- **WHEN** the window shows 회사 맥, the last form of one command is `(used-folders)`, and that of another is `(open-tab-in-configuration)`
- **THEN** a notice shows for the first the text of the spec `tabs` for the folders of another computer, and for the second that of the spec `settings` for the agent

#### Scenario: A reason without a text

- **WHEN** a command ends with a refusal of the reason `drawer-closed`
- **THEN** a notice shows `명령이 거절됐어요` and `drawer-closed`

#### Scenario: The user is asked

- **WHEN** a command ends with a refusal of the reason `needs-confirmation`
- **THEN** the question is open, and no notice appears

#### Scenario: The holder is not reached

- **WHEN** a command ends with a refusal of the reason `disconnected`
- **THEN** no notice appears for that command

#### Scenario: The command handled it

- **WHEN** a command tests the refusal and ends with another value
- **THEN** no notice appears

#### Scenario: A refusal before the end of the command

- **WHEN** a command calls `(open-tab :folder "~/a")` and then `(open-tab :folder "~/b")`, tests neither result, and the holder refuses the first and accepts the second
- **THEN** no notice appears, and the log has a line with the refusal of the first

### Requirement: A failure is shown in one sentence with its place

The app shows a failure as a notice, without the Lisp. The notice gives a sentence in Korean. For a failure that is an error of a kind, the file, the line and the column follow, and then what is wrong there in words for a person. What the error says beyond that, such as the nearest name or the text that was given to `error`, stands in the log.

| Failure | Sentence |
| --- | --- |
| At the start, when the copy is in force | 설정을 적용하지 못했어요. 마지막으로 적용된 설정을 써요 |
| At the start, when the default configuration is in force | 설정을 적용하지 못했어요. 기본 설정을 써요 |
| At a reload | 설정을 적용하지 못했어요. 앞의 설정을 그대로 써요 |
| A part of the user's configuration | 화면의 한 부분을 그리지 못했어요. 그 부분은 기본 모양으로 보여요 |
| A part of the default configuration | 화면의 한 부분을 그리지 못했어요. 그 부분은 비어 있어요 |
| A command | 명령을 끝내지 못했어요 |
| A refused command | 명령이 거절됐어요 |
| More commands than can wait | 앞의 명령이 끝나지 않았어요. 잠시 뒤에 다시 눌러 주세요 |
| A command that waited and is gone after a reload | 설정이 바뀌어서 명령을 실행하지 못했어요 |
| A command that ended because the window changed to another computer | 창이 다른 컴퓨터로 바뀌어서 명령을 멈췄어요: `<command>` |

The words for the kind of an error are these:

| Kind | Words |
| --- | --- |
| `read` | 쓰는 법에 맞지 않아요 |
| `file` | 파일을 읽지 못했어요 |
| `unknown-name` | 모르는 이름이에요 |
| `not-yet-defined` | 아직 정의하지 않은 이름이에요 |
| `duplicate` | 같은 이름을 두 번 정했어요 |
| `arguments` | 값의 개수가 맞지 않아요 |
| `type` | 값의 종류가 맞지 않아요 |
| `value` | 쓸 수 없는 값이에요 |
| `number` | 계산할 수 없는 수예요 |
| `not-allowed-here` | 여기에서는 쓸 수 없어요 |
| `raised` | 설정이 스스로 멈췄어요 |
| `limit-steps` | 계산이 너무 길어요 |
| `limit-depth` | 너무 깊이 겹쳤어요 |
| `limit-memory` | 메모리를 너무 많이 썼어요 |
| `limit-waiting` | 답을 너무 오래 기다렸어요 |
| `internal` | hanji 안에서 문제가 생겼어요 |

#### Scenario: Each kind of an error

- **WHEN** a configuration or a command fails with an error of each kind of the table
- **THEN** the notice ends with the place of the error and the words that stand beside its kind, and holds no word of the first column

#### Scenario: What an error says beyond its kind

- **WHEN** a saved `init.scm` holds `(opne-tab)`, and in another case a command calls `(error "no tab" 3)`
- **THEN** the notices end with `모르는 이름이에요` and `설정이 스스로 멈췄어요`, and the log holds `open-tab` and `no tab`

#### Scenario: A failure without a kind

- **WHEN** a command is refused, or more commands are asked for than can wait
- **THEN** the notice gives its sentence, and names no file and no line

#### Scenario: A reload fails

- **WHEN** a saved `init.scm` has an unknown name on line 12, column 5
- **THEN** the notice is `설정을 적용하지 못했어요. 앞의 설정을 그대로 써요. init.scm:12:5 모르는 이름이에요`, and the letters that the user types go on to the terminal

#### Scenario: Each failure of the table

- **WHEN** each failure of the table happens
- **THEN** the notice starts with the sentence that stands beside it

#### Scenario: The files and the copy do not work

- **WHEN** the files are broken at the start of the app, and the copy does not work either
- **THEN** the notice starts with `설정을 적용하지 못했어요. 기본 설정을 써요`

#### Scenario: The place of each other error

- **WHEN** a configuration fails at the start, a part fails or a command fails, each by an error on line 12, column 5 of `list.scm`
- **THEN** the notice holds `list.scm:12:5` and the words for the kind of the error after its sentence

#### Scenario: No Lisp can draw

- **WHEN** a test build of the app holds a default part `:window` that fails
- **THEN** a notice of the failure is shown, and no evaluation runs for it

### Requirement: The notice of a configuration stays until it is put right or pressed away

The notice of a configuration or of a part stays until a configuration comes into force or the user clicks the notice. The notice of a configuration takes the place of that of an earlier one that failed, which does not come back. The notice of a command leaves by itself, as the spec `window` says.

#### Scenario: The user presses the notice away

- **WHEN** the notice of a failed reload is shown, and the user clicks it
- **THEN** the notice is gone, what lay below it can be read, and the next failure shows a notice again

#### Scenario: Time passes

- **WHEN** a reload failed, a command failed after it, and a minute passes
- **THEN** the notice of the command is gone, and that of the reload is shown

#### Scenario: A part failed

- **WHEN** a part of the user failed, a minute passes, and a configuration then comes into force
- **THEN** the notice of the part is shown for that minute and is gone after it

#### Scenario: One failing configuration after another

- **WHEN** an agent saves `init.scm` ten times with another error each time, and the user then clicks the notice
- **THEN** the notice gave the place of the tenth error, and after the click no notice of the other nine appears

### Requirement: The log tells an agent what the running app did

The app writes one line to `~/Library/Logs/hanji/configuration.log` for each configuration that came into force, each failure, each refusal and each `log-message`, with the time, the place and the whole text of the error in English. A line end inside a text is written as `\n`.

#### Scenario: An agent saved a file that works

- **WHEN** an agent saves `init.scm` and the configuration comes into force
- **THEN** the log has a new line that says so and names the files that were read

#### Scenario: An agent saved a file that fails

- **WHEN** an agent saves `init.scm` with an error
- **THEN** the log has a new line with the file, the line, the column, the kind, what was expected and what was found

#### Scenario: A command writes to the log and is refused

- **WHEN** a command calls `(log-message "before")`, and its `(open-tab)` is then refused with `too-many-tabs`
- **THEN** the log has a line with `before` and a line with `too-many-tabs`, each with its time and its place

#### Scenario: A part and a command fail

- **WHEN** a part fails, and later a command
- **THEN** the log has one new line for each, with its place, its kind and the text of the error in English, while the notices are in Korean

#### Scenario: A text of two lines

- **WHEN** a command calls `(log-message "a\nb")`
- **THEN** the log has one new line, which holds `a\nb`

### Requirement: The log is readable by the user alone

The files of the log can be read by the user who runs the app and by no other user of the computer.

#### Scenario: Another user opens the log

- **WHEN** another user of the computer without the rights of an administrator opens `configuration.log` or `configuration.log.1`
- **THEN** macOS refuses it

### Requirement: The log begins a new file at 1 MiB

At 1 MiB `configuration.log` takes the name `configuration.log.1` in place of the file that had it, and a new one begins. The argument of `log-message` is a string of at most 64 KiB.

#### Scenario: A command writes text without end

- **WHEN** commands call `log-message` until 10 MiB were written
- **THEN** the two files together hold at most 2 MiB and 64 KiB

#### Scenario: The file is full

- **WHEN** `configuration.log` reaches 1 MiB while a `configuration.log.1` is there, and the app writes a further line
- **THEN** `configuration.log.1` holds the lines that `configuration.log` held, the older ones are gone, and `configuration.log` holds the further line alone

#### Scenario: A text that is too long for the log

- **WHEN** a command calls `log-message` with a text of 65 KiB
- **THEN** the command ends with an error of the kind `value` that gives the limit of 64 KiB, and the log holds nothing of the text

### Requirement: The app can be told to use the default configuration

The item of the menu that the spec `window` names for it and the argument `--default-configuration` put the default configuration into force, whatever the files of the user hold. The same item puts the configuration of the user into force again. Until it does or the app ends, a saved file and `reload-configuration` put nothing into force. An app that starts without the argument uses the configuration of the user.

#### Scenario: A configuration that works and cannot be used

- **WHEN** a configuration draws every text in the colour of its background, and the user picks the item of the menu
- **THEN** the default configuration is in force, and the tabs and their programs run on

#### Scenario: The item is picked again

- **WHEN** the default configuration is in force by the item, and the user picks the item again
- **THEN** the configuration of the user is in force

#### Scenario: A file is saved while the default configuration is chosen

- **WHEN** the default configuration is in force by the item or by the argument, and an agent saves `init.scm` with a new key
- **THEN** the default configuration stays in force, and the new key runs its command once the user picked the item

#### Scenario: The app starts again after the item was picked

- **WHEN** the user picked the item, quits the app and starts it without the argument
- **THEN** the configuration of the user is in force

#### Scenario: The app is started with the argument

- **WHEN** the app starts with `--default-configuration` and `init.scm` is broken
- **THEN** the default configuration is in force, and no failure is shown

### Requirement: A saved file is applied while the app runs

When a file of the configuration changed, appeared or went away, one that a `load` did not find included, the app reads the whole configuration again once 200 milliseconds passed without a further change, and at the latest 1 second after the first. A configuration that works is in force within 1 second after it was read, or as soon as a command that then runs has ended.

#### Scenario: One file is saved

- **WHEN** an agent saves `keys.scm` with a new key
- **THEN** within 2 seconds the key runs its command, without a restart of the app

#### Scenario: Several files are saved in a row

- **WHEN** an agent saves three files within 150 milliseconds, of which the first two do not work without the third
- **THEN** the configuration is read once, and no failure is shown

#### Scenario: An editor replaces the file

- **WHEN** an editor writes a new file and renames it to `init.scm`
- **THEN** the change is applied, and so is the next one

#### Scenario: The file is a link into another folder

- **WHEN** `~/.config/hanji/init.scm` is a symbolic link to a file of a repository, and that file is changed there
- **THEN** the change is applied

#### Scenario: A missing file appears

- **WHEN** `init.scm` loads `keys.scm`, which does not exist, and an agent then writes `keys.scm`
- **THEN** the configuration comes into force without a change of `init.scm`

#### Scenario: A loaded file goes away

- **WHEN** an agent deletes `keys.scm`, which `init.scm` loads, while the app runs
- **THEN** the configuration is read again, the one in force stays, and the failure is shown

#### Scenario: The first configuration is written while the app runs

- **WHEN** `~/.config/hanji/` did not exist when the app started, and an agent makes it with an `init.scm` that works
- **THEN** that configuration comes into force without a restart of the app

#### Scenario: From the reading to the use

- **WHEN** the app has read a configuration that works, and no command runs
- **THEN** the configuration is in force within 1 second after that

#### Scenario: The changes do not stop

- **WHEN** a program writes `keys.scm` every 100 milliseconds for 5 seconds
- **THEN** the configuration is read 1 second after the first change, and not only after the last

### Requirement: A reload keeps nothing of the old configuration

A configuration that comes into force takes the place of the whole one before it. A command, a key, a part or an option that the files no longer hold is gone, and the one of the default configuration is back.

#### Scenario: A key is deleted from the file

- **WHEN** a file that bound `cmd+r` is saved without that line
- **THEN** `cmd+r` runs no command

#### Scenario: A key that stood in place of a default one is deleted

- **WHEN** a file that bound `cmd+t`, the default key of `new-tab`, to `review` is saved without that line
- **THEN** `cmd+t` runs `new-tab`

#### Scenario: A command, a part and an option are deleted

- **WHEN** a file that defined the command `review`, the default command `new-tab`, the part `:agent-list` and `:font-size 16` is saved without these four, and a later file binds a key to `review`
- **THEN** `new-tab`, the agent list and the size of the font are those of the default configuration after the first, and loading the later one ends with an error at `review`, which is no command

### Requirement: A reload does not touch the tabs

The tabs, their programs, their drawers, the shown tab, the focus and the place of scrolling are the same after a configuration came into force as before. A new folder and a new command hold for tabs that are opened later.

#### Scenario: A reload while an agent works

- **WHEN** a configuration with another look and another `:new-tab-command` comes into force while an agent prints
- **THEN** the agent has the same process as before and loses no output, and the next new tab runs the new command

#### Scenario: What the window shows

- **WHEN** a configuration with another `:new-tab-folder` comes into force while the second tab is shown with its drawer open, the keys in the drawer and its agent terminal scrolled back by 10 rows
- **THEN** the second tab is still shown so, with its drawer open, the keys in the drawer and the agent terminal 10 rows back, and the next new tab opens in the new folder

### Requirement: A reload keeps a value whose first value is unchanged

A value of the configuration keeps what a command set when the new configuration declares it with the same first value as before. With another first value it starts from that one, and a value that is no longer declared is dropped.

#### Scenario: The user had hidden the list

- **WHEN** a command set `list-shown` to `#f`, and a file is saved in which `(define-value 'list-shown #t)` is unchanged
- **THEN** `list-shown` is still `#f`

#### Scenario: The first value was edited

- **WHEN** a command set `list-width` to 300, and the file is saved with `(define-value 'list-width 200)` in place of 240
- **THEN** `list-width` is 200

#### Scenario: The value is declared no longer and then again

- **WHEN** a command set `list-shown` to `#f`, the file is saved without its `define-value`, and later with `(define-value 'list-shown #t)` again
- **THEN** `list-shown` is `#t`

### Requirement: A command ends in the configuration in which it started

A configuration comes into force between two commands. A command that runs or waits for the holder goes on with the definitions with which it started, and a command that waits for its turn runs in the new configuration.

#### Scenario: A file is saved while a command waits for the holder

- **WHEN** a command that waits for `(open-tab)` names the tab by a function of the old file, and a file with another function of that name is saved
- **THEN** the tab gets the name that the old function gives, and the next run of the command uses the new function

#### Scenario: A file is saved while a command computes

- **WHEN** a file with another function `row-name` is saved while a command computes that calls `row-name` later
- **THEN** the command calls the old function

#### Scenario: The look and the keys while a command waits

- **WHEN** a command waits for the holder, and a file with another agent list and a new key is saved
- **THEN** the old agent list is shown and the new key runs nothing until the command has ended, and the new list and the new key are in force after it

#### Scenario: A waiting command has another function after the reload

- **WHEN** the key of `review` was pressed while another command ran, and a configuration with another function for `review` comes into force before `review` has its turn
- **THEN** the new function runs

#### Scenario: A waiting command is gone after the reload

- **WHEN** a key was pressed whose command waits for its turn, and the new configuration has no such command
- **THEN** that command does not run, and a notice says so

### Requirement: A command ends when the window changes to another computer

When the window changes to the holder of another computer, a command that runs, waits for an answer or waits for its turn ends there. None of its later operations is made, on either computer. What it did before stays, and a notice names the command and says that the window changed computers. A question that `close-tab` opened closes without an answer, and no tab is closed for it.

#### Scenario: A command waits for the holder

- **WHEN** the command `review` waits for the `(open-tab)` in `(name-tab (open-tab) "review")`, and the window changes from this computer to 회사 맥
- **THEN** no tab of either computer gets the name `review`, and a notice shows `창이 다른 컴퓨터로 바뀌어서 명령을 멈췄어요: review`

#### Scenario: A command runs

- **WHEN** a command read the `:id` 3 on this computer and still computes, and the window changes to 회사 맥 before the command calls `(close-tab 3)`
- **THEN** the tab 3 of this computer and the tab 3 of 회사 맥 stay open, and a notice names the command

#### Scenario: A command waits for its turn

- **WHEN** the key of `close-tab` was pressed while another command ran, and the window changes to 회사 맥 before `close-tab` has its turn
- **THEN** no tab is closed, and a notice names `close-tab`

#### Scenario: What the command did before

- **WHEN** a command opened a tab on this computer and waits for the answer to its next request, and the window changes to 회사 맥
- **THEN** the opened tab stays on this computer, and its agent runs on

#### Scenario: A question is open

- **WHEN** `(close-tab 3)` on this computer was refused with `needs-confirmation`, the question is open, and the window changes to 회사 맥
- **THEN** the question is gone, and the tab 3 of this computer and the tab 3 of 회사 맥 stay open

### Requirement: The configuration starts at `init.scm`

The app reads `~/.config/hanji/init.scm` and the files that it loads, then `settings.scm` of that folder, which the spec `settings` describes, as if `init.scm` loaded it on its last line, then the file of lines `hanjirc` of that folder with the look that it names, as the spec `lines` says, and no other file of the folder. Without the folder, or without each of the three files, the default configuration is in force, and no failure is shown.

#### Scenario: A user without a configuration

- **WHEN** the folder does not exist and the app starts
- **THEN** the default configuration is in force, no notice is shown, and the folder is not made

#### Scenario: `init.scm` is deleted while the app runs

- **WHEN** the user deletes `init.scm`, and the folder holds neither a `settings.scm` nor a `hanjirc`
- **THEN** the default configuration comes into force, and no notice is shown

#### Scenario: A file that is not loaded

- **WHEN** the folder holds `old.scm`, which no file loads, with an error in it
- **THEN** the configuration works

#### Scenario: A look that no line names

- **WHEN** `looks/night` holds a line with a fault, and the file of lines names no look
- **THEN** the configuration works, and no line is left out

#### Scenario: The file of lines beside `init.scm`

- **WHEN** `init.scm` binds a key, `hanjirc` holds `set font-size 16` and `look paper`, and `looks/paper` holds `set size-row 54`
- **THEN** the key is in force, the terminals are drawn at 16 points, and the rows of the agent list are 54 points high

#### Scenario: `init.scm` cannot be read

- **WHEN** `init.scm` exists and the user has no permission to read it
- **THEN** it is a failing configuration, and the notice names the file

#### Scenario: `settings.scm` alone

- **WHEN** the folder holds `settings.scm` with `(set-options! :font-size 16)` and no `init.scm`
- **THEN** the terminals are drawn at 16 points, and every other option is that of the default configuration

#### Scenario: `settings.scm` after `init.scm`

- **WHEN** `init.scm` ends with `(define text-size 16)`, and `settings.scm` holds `(set-options! :font-size text-size)`
- **THEN** the terminals are drawn at 16 points, and what `init.scm` sets is in force too

#### Scenario: `init.scm` loads `settings.scm` itself

- **WHEN** `init.scm` holds `(load "settings.scm")`, and `settings.scm` sets the size
- **THEN** the file is evaluated once, and the configuration works

#### Scenario: `settings.scm` holds an error

- **WHEN** `init.scm` works, and `settings.scm` holds `(set-options! :font-sise 16)`
- **THEN** it is a failing configuration, and the notice names `settings.scm` and the line

### Requirement: The files of the user stand on the default configuration

The default configuration is loaded first and by itself. Each of its commands, keys, parts, values and options holds unless the files of the user set it, and what the user sets takes its place. When a command of the user takes the place of a default one and does not take the arguments that a default key or a default part gives it, the error of the kind `arguments` stands at the `define-command` of the user and names that key or part.

#### Scenario: One line of configuration

- **WHEN** `init.scm` holds one `bind-key` and nothing else
- **THEN** that key works, and every default key, part, value and option is as without the file

#### Scenario: A key of the user runs a default command

- **WHEN** `init.scm` holds `(bind-key "cmd+opt+n" 'new-tab)` and no definition of `new-tab`
- **THEN** loading ends without an error, and the key opens a tab

#### Scenario: The user sets one of each kind

- **WHEN** the files of the user bind `cmd+t` to a command of their own, and set the part `:tab-bar`, the option `:font-size` and a value that the default configuration declares
- **THEN** the key, the part, the option and the value are those of the user, and all others those of the default configuration

#### Scenario: The user's command takes other arguments

- **WHEN** the files of the user define `new-tab` with a function of one parameter, and the default key `cmd+t` gives it none
- **THEN** loading ends with an error of the kind `arguments` at that `define-command` that names `cmd+t`

#### Scenario: The user's command has the name of a default one

- **WHEN** the files of the user define `new-tab` once, a command of the default configuration
- **THEN** the default key of `new-tab` runs the command of the user

### Requirement: The functions of the default configuration are not names of the user

A function that the default configuration defines for itself is not a name of the files of the user, and theirs do not change it.

#### Scenario: A name that the default configuration uses inside

- **WHEN** the user defines a function with the name of a function inside the default configuration
- **THEN** loading accepts it, and the default parts are drawn as before

#### Scenario: A file of the user calls such a function

- **WHEN** a file of the user calls a function that the default configuration defines for itself, and defines none of that name
- **THEN** loading ends with an error of the kind `unknown-name` at that name

### Requirement: `load` reads another file of the folder in its place

`(load "path")` at the top of a file reads a file by its path from `~/.config/hanji/` and evaluates it there. The path is written as a string and not computed. All files share their names. A file that was loaded before is not evaluated again. A path that is absolute or holds `..`, a file that is missing, and a file that loads itself through others are errors at the `load`. A `load` in another place than the top of a file is an error of the kind `not-allowed-here`.

#### Scenario: The order of files

- **WHEN** `init.scm` loads `names.scm` and then uses a value of it
- **THEN** the value is there

#### Scenario: A file is missing

- **WHEN** `init.scm` loads `keys.scm`, which does not exist
- **THEN** loading ends with an error of the kind `file` at that `load`, and the configuration does not come into force

#### Scenario: A file in a folder loads another

- **WHEN** `init.scm` holds `(load "look/list.scm")`, and that file holds `(load "look/colors.scm")`
- **THEN** `~/.config/hanji/look/colors.scm` is read

#### Scenario: A `load` inside a function

- **WHEN** a file holds `(define (more) (load "keys.scm"))`
- **THEN** loading ends with an error of the kind `not-allowed-here` at that `load`

#### Scenario: Two files load a third

- **WHEN** `keys.scm` and `look.scm` both load `colors.scm`
- **THEN** `colors.scm` is evaluated once

#### Scenario: Files load each other

- **WHEN** `a.scm` loads `b.scm` and `b.scm` loads `a.scm`
- **THEN** loading ends with an error at the second `load` that lists both files in their order

#### Scenario: A path out of the folder

- **WHEN** a file holds `(load "../other/init.scm")` or `(load "/etc/init.scm")`
- **THEN** loading ends with an error of the kind `value` at the path, and the file is not read

#### Scenario: A path that is computed

- **WHEN** a file holds `(load (string-append "a" ".scm"))`
- **THEN** loading ends with an error of the kind `type`

### Requirement: The default configuration uses the names of this spec alone

The default configuration sets every default key, command, part and option in this Lisp, and uses no name that the files of a user do not have.

#### Scenario: The names in the default configuration

- **WHEN** each name in the text of the default configuration is looked up
- **THEN** it is a name that `hanji names` prints or one that this text defines itself

#### Scenario: The text of the default configuration is empty

- **WHEN** a test build of the app holds an empty text as its default configuration, and the user has none
- **THEN** no default key runs a command, no option is set, and the window shows the terminals alone

### Requirement: The default window has the agent list at the left

The part `:window` of the default configuration places the agent list at the left of the terminals of the shown tab, and no tab bar. The default agent list holds at its top the line `새 탭`, which opens a tab, and beside it the button `▾`, which opens the menu of the folders, then the rows of the tabs, as the spec `tabs` says, and at its foot the line `설정`, which opens the settings, and closes them when they are open, and over that line, while another tab asks for the person and at no other time, the line that counts those tabs, with its key, as the spec `tabs` says, in a place that is kept without it, as the spec `components` says. The lines `새 탭` and `설정` each show the key that does the same. The rows scroll between the two lines, which stay in view. The default tab bar holds one button for each tab, with the name of the tab, in the order of the tabs and without a heading, and after them the button `새 탭`. The button of a tab shows that tab and is marked while the window shows it. It is shown in a window of the user that places `(tab-bar)`.

#### Scenario: The window without a configuration of the user

- **WHEN** the app runs without a configuration of the user, two tabs are open, and the drawer of the shown one is open
- **THEN** the window shows the agent list at the left of the agent terminal and of the drawer, over the whole height of the window, and no tab bar

#### Scenario: The button of the default agent list

- **WHEN** the app runs without a configuration of the user, the tabs `로그인` and `결제` are open, and the user clicks the line `새 탭` of the agent list
- **THEN** the list holds, from the top, `새 탭` with the button `▾`, the rows `로그인` and `결제`, and at its foot `설정` before the click, and a third row after it

#### Scenario: The second button of the default agent list

- **WHEN** the app runs without a configuration of the user, and the user clicks the button `▾`, which stands at the right of `새 탭` at the top of the agent list
- **THEN** the menu of the folders opens, as the spec `tabs` says, and no tab opens

#### Scenario: More rows than the list is high

- **WHEN** the app runs without a configuration of the user, 64 tabs are open, and the user scrolls the rows of the list to the first and then to the last
- **THEN** `새 탭` stands at the top of the list and `설정` at its foot at both ends, and no row is drawn over them

#### Scenario: The line of the settings

- **WHEN** the app runs without a configuration of the user, and the user clicks `설정` at the foot of the agent list, and clicks it again
- **THEN** the settings stand in the place of the terminals and `설정` is the marked line after the first click, and the terminals are shown after the second

#### Scenario: The line over the settings

- **WHEN** the app runs without a configuration of the user with four tabs, of which the first, the third and the fourth show `◆` and the second is shown, and the user clicks the line over `설정`
- **THEN** that line reads `확인할 탭 3개` before the click, and the window shows the third tab after it

#### Scenario: The place of the line over the settings

- **WHEN** the default agent list is built in a place of 240 by 320 points with 64 tabs, of which none asks for the person; and in another run with the 60th `blocked`
- **THEN** the first list holds no line and no word between its rows and the line `설정`, the second holds the line `확인할 탭 1개` there, and each row stands at the same place in both

#### Scenario: The keys of the lines

- **WHEN** the app runs on macOS without a configuration of the user, on Windows, and on macOS with an `init.scm` that binds `cmd+n` to `new-tab`
- **THEN** the line `새 탭` shows `⌘T`, `Ctrl+Shift+T` and `⌘N`, and the line `설정` `⌘,`, `Ctrl+Shift+,` and `⌘,`

#### Scenario: The buttons of the default tab bar

- **WHEN** the part `:window` of the user places `(tab-bar)`, the user sets no part `:tab-bar`, and the tabs `로그인` in `~/a`, `결제` in `~/b` and `정산` in `~/a` are open
- **THEN** the tab bar holds the buttons `로그인`, `결제`, `정산` and `새 탭` in this order, and nothing else

#### Scenario: The buttons of the default tab bar are used

- **WHEN** the part `:window` of the user places `(tab-bar)`, the user sets no part `:tab-bar`, the window shows the tab `로그인`, and the user clicks the button `결제` and then the button `새 탭`
- **THEN** the first click shows the tab `결제`, whose button alone is then marked, and the second opens a tab

### Requirement: `hanji write-default` writes the default configuration as files

`hanji write-default <folder>` writes the default configuration as files into a folder that is empty or missing, and refuses another folder with 1. None of these files is named `settings.scm`.

#### Scenario: The folder holds a file

- **WHEN** `hanji write-default ~/.config/hanji` is called while `init.scm` is there
- **THEN** it writes nothing, says that the folder is not empty and ends with 1

#### Scenario: The names of the written files

- **WHEN** `hanji write-default ~/default` is called, once while that folder is missing and once while it is there and empty
- **THEN** it holds an `init.scm` and no `settings.scm` afterwards each time

#### Scenario: The written files are used as a configuration

- **WHEN** `hanji write-default ~/.config/hanji` wrote the files and the app reads them
- **THEN** the configuration works, and the keys, the commands, the options and the names of the examples are the same as without them, and so is the tree that each of the seven parts builds from one view, `:settings` from one list of the options as well, `:first-start` from one list of folders, and `:command-palette` from the list of its commands, which is the same too

### Requirement: Without a setting of the user a new tab runs Claude Code in the home folder

The default configuration sets `:new-tab-folder` to `"~/"`, the home folder of the user, `:new-tab-command` to `(claude-command)` and `:new-tab-resume-command` to `(claude-resume-command)`.

#### Scenario: A user without a configuration opens a tab

- **WHEN** the user has no configuration and opens a tab
- **THEN** the holder is asked for a tab with the folder `~/` and with the start command and the resume command that hanji ships for Claude Code

### Requirement: The default configuration stays far from the limits

The default configuration loads with at most half of each limit of loading and holds at most 1 MiB of values. Each of its parts builds with at most half of each limit of building for a view of 64 tabs, the most that the spec `tabs` allows.

#### Scenario: 64 tabs

- **WHEN** each default part is built with a view of 64 tabs that hold names of 80 letters and messages of 1 KiB, and among which every status occurs
- **THEN** each takes at most 50,000 steps, 2 MiB and a depth of 5,000 calls, and its tree holds at most 5,000 nodes

#### Scenario: The default configuration is loaded

- **WHEN** the default configuration is loaded
- **THEN** loading takes at most 500,000 steps, 8 MiB and a depth of 5,000 calls, and the values that stay hold at most 1 MiB
- **AND** its text has at most 32 files, 512 KiB in one file, 2 MiB together and a nesting of 128, and declares at most 128 values

### Requirement: `hanji check` tells whether a configuration works

`hanji check [folder]` reads the configuration of `~/.config/hanji/`, or of the folder that is given, with the same rules and limits as the app. It opens no window, asks nothing of a holder or of a running app, runs no command, and writes nothing to the log of the app: the text of a `log-message` goes to the standard error output. It reads the file of lines and its look as the spec `lines` says, and prints the fault of each line that would be left out as it prints an error, up to 100 of them, and then the count of the others. When the Scheme files do not work, it still prints the faults of the lines, and among them no command that does not exist and no `duplicate` with a Scheme file, because those files may hold what the line names. Without an `init.scm`, a `settings.scm` and a file of lines it says that the default configuration is used and ends with 0. In a function that neither loading nor building calls it finds what loading finds without calling it, such as an unknown name, and not a fault that only a call shows, such as a wrong count of arguments. It ends with 0 when the configuration works and no line is left out, with 1 when it does not work or a line is left out, and with 2 when it was called wrongly.

#### Scenario: A configuration that works

- **WHEN** `hanji check` runs on it while neither the app nor the holder runs
- **THEN** it prints the files that it read and ends with 0

#### Scenario: A configuration with an error

- **WHEN** `hanji check` runs on it
- **THEN** it prints a line that starts with `<file>:<line>:<column>: <kind>:`, then the line of the source, what was expected and what was found, and ends with 1

#### Scenario: A folder that does not exist

- **WHEN** `hanji check missing` is called
- **THEN** it says that the folder does not exist and ends with 2

#### Scenario: A folder that is given

- **WHEN** `hanji check ~/other` is called, the configuration in `~/other` works, and that in `~/.config/hanji/` does not
- **THEN** it prints the files of `~/other` that it read and ends with 0

#### Scenario: The rules and the limits of the app

- **WHEN** `hanji check` and the app each read a configuration that passes a limit of loading, one with a part that passes a limit of building, and one that calls `(open-tab)` at the top of a file
- **THEN** the check gives for each the error that the app gives, with the same kind and the same place

#### Scenario: The app and the holder run

- **WHEN** `hanji check` runs on a configuration with commands while the app and the holder run
- **THEN** no window opens, neither the app nor the holder gets a request, and no function of a command is called

#### Scenario: A fault in a function that nothing calls

- **WHEN** a function that nothing calls holds `(first-unknown)`, a name that no file defines, and in another configuration the function of a command holds `(car '())`
- **THEN** the check prints the error at `first-unknown` and ends with 1, and for the other configuration it ends with 0

#### Scenario: A file writes to the log while it is checked

- **WHEN** `hanji check` runs on a file with `(log-message "loaded")` at its top
- **THEN** `loaded` stands in the standard error output, and `configuration.log` is as before

#### Scenario: There is no configuration to check

- **WHEN** `hanji check` is called without a folder, and `~/.config/hanji/` does not exist or holds none of `init.scm`, `settings.scm` and `hanjirc`, or `hanji check ~/other` is called, and `~/other` exists and holds none of them
- **THEN** it says that the default configuration is used and ends with 0

#### Scenario: The folder holds what was chosen in the settings alone

- **WHEN** `hanji check` is called, and `~/.config/hanji/` holds a `settings.scm` that works and no `init.scm`
- **THEN** it prints `settings.scm` as the file that it read and ends with 0

#### Scenario: `hanji check` reads the same files

- **WHEN** `hanji check` runs on a folder whose `init.scm` and `settings.scm` both set `:font-size`
- **THEN** it ends with 1 and prints an error of the kind `duplicate` that gives the place in each

#### Scenario: A line that would be left out

- **WHEN** `hanji check` runs on a folder whose `init.scm` works and whose file of lines has a fault on line 2 and on line 5
- **THEN** it prints a line that starts with `hanjirc:2:` and one that starts with `hanjirc:5:`, each with the column and the kind, then the line of the source, what was expected and what was found, and ends with 1

#### Scenario: A fault in a look

- **WHEN** `hanji check` runs on a folder whose file of lines names the look `paper`, and line 3 of `looks/paper` has a fault
- **THEN** it prints a line that starts with `looks/paper:3:` and ends with 1

#### Scenario: The folder holds a file of lines alone

- **WHEN** `hanji check` is called, and `~/.config/hanji/` holds a `hanjirc` without a fault and no Scheme file
- **THEN** it prints `hanjirc` as the file that it read and ends with 0

#### Scenario: More faults of lines than the check prints

- **WHEN** `hanji check` runs on a folder whose file of lines has a fault on each of 150 lines
- **THEN** it prints the faults of the first 100 and the count 50 of the others, and ends with 1

#### Scenario: The Scheme files and a line both fail

- **WHEN** `hanji check` runs on a folder whose `init.scm` has a `)` missing, and whose file of lines holds `set font-sise 15` on line 2 and `bind cmd+r review` on line 3
- **THEN** it prints the error of `init.scm` and the fault of line 2, prints no fault for line 3, and ends with 1

#### Scenario: A faulty line is checked while the log is read

- **WHEN** `hanji check` runs on a folder whose file of lines has a fault
- **THEN** the fault stands in the standard output, and `configuration.log` is as before

#### Scenario: The check is called with a wrong word

- **WHEN** `hanji check --fast` or `hanji check ~/a ~/b` is called
- **THEN** it names `--fast` or `~/b` as what it does not know, checks nothing and ends with 2

### Requirement: The check draws views that the user may not have yet

`hanji check` builds each part with these views: no tab, one tab, 64 tabs among which each `:condition`, each `:status`, each `:kind`, each value of `:seen`, a tab with and one without a `:message`, and a tab with a `:place` of 80 characters occur, a name of 1 KiB with Korean letters and emoji, an open drawer that has the keys, a window of 480 by 320 points, the dark appearance, open settings, and a lost connection. In the other views the agent terminal has the keys, the appearance is light, the settings are closed, and the `:place` of each tab is `""`. Of each part it reports the first of these views that fails, and the error names that view.

#### Scenario: A part that fails without a tab

- **WHEN** a part calls `(car (get view :tabs))` without a test
- **THEN** the check ends with 1, and the error gives the call and says that the view has no tab

#### Scenario: A part that fails with one of the other views

- **WHEN** a part fails only with one tab, with 64 tabs, with the long name, with the open drawer, in the small window, with the open settings or with the lost connection
- **THEN** the check ends with 1, and the error names that view

#### Scenario: A part that fails with one state or one kind of letter

- **WHEN** a part fails only on one `:condition`, one `:status` or one `:kind`, or only on a name with Korean letters or with emoji
- **THEN** the check ends with 1, and the error names the view with the 64 tabs or the one with the long name

#### Scenario: A part that fails on a message, on what was seen, on the focus or on the appearance

- **WHEN** a part fails only on a tab with a `:message` or only on one without, or only on one value of `:seen`, `:focus` or `:appearance`
- **THEN** the check ends with 1, and the error names the view with the 64 tabs for a `:message` and for a `:seen` that is `#t`, the one with the open drawer for the `:focus` `:drawer`, and the dark one for the `:appearance` `:dark`

#### Scenario: A part that fails on a place text

- **WHEN** a part fails only on a tab whose `:place` is not empty, in another configuration only on one whose `:place` has 80 characters, and in a third only on one whose `:place` is `""`
- **THEN** the check ends with 1 for each, and the error names the view with the 64 tabs for the first two and the one with one tab for the third

#### Scenario: Two parts that fail with several views

- **WHEN** the part `:tab-bar` fails with each view that has a tab, and the part `:agent-list` with every view
- **THEN** the check prints one error for each part, that of `:tab-bar` names the view with one tab, and that of `:agent-list` the view without a tab

### Requirement: The check finds more than one error in one run

After an error of reading the check goes on at the next line that starts with `(` in the first column, and after an unknown name with the next form at the top of the file. It reports up to 100 errors in the order of files and lines, and evaluates nothing when it found one. While a file is missing or cannot be read, it reports no unknown name, because that file may define it. It does not report a name as unknown whose own `define` holds an error of reading.

#### Scenario: Two unknown names

- **WHEN** two functions of a file each hold an unknown name
- **THEN** one run of the check prints both errors

#### Scenario: An error of reading, and errors in two files

- **WHEN** `init.scm` loads `keys.scm` and then holds `[x 1]` on line 5 and an unknown name on line 9, and `keys.scm` holds an unknown name on line 2
- **THEN** one run prints the two errors of `init.scm` in the order of their lines and then the one of `keys.scm`

#### Scenario: More errors than a run reports

- **WHEN** a file holds 150 unknown names
- **THEN** the check prints the first 100 in the order of their lines

#### Scenario: An unknown name before a form that would fail

- **WHEN** a file holds an unknown name and, at its top, `(/ 1 0)`
- **THEN** the check prints the unknown name alone, because it evaluated nothing

#### Scenario: A file that may define the name

- **WHEN** `init.scm` loads `keys.scm` and calls `(row-of 1)`, which `init.scm` does not define, and `keys.scm` does not exist or the user has no permission to read it
- **THEN** the check prints the error of the kind `file` at the `load` alone

#### Scenario: A name whose definition could not be read

- **WHEN** a file holds `(define (row-of tab) [tab])` and on the next line `(define a (row-of 1))`
- **THEN** the check prints the error of the kind `read` at `[tab]` alone

### Requirement: The check gives its result to a program

`hanji check --json` prints one JSON object with `version`, `works`, `files` and `errors`, and each error holds `kind`, `file`, `line`, `column`, `endLine`, `endColumn`, `message`, `expected`, `found` and `calls`. The end codes are the same. The fault of a line that would be left out is one of the `errors`, and `works` is `false` when there is one. Without an `init.scm`, a `settings.scm` and a file of lines `works` is `true` and `files` is empty, and the sentence that the default configuration is used goes to the standard error output.

#### Scenario: An editor marks an error

- **WHEN** `hanji check --json` runs on a file with one unknown name
- **THEN** `works` is `false`, `errors` holds one object whose start and end surround that name, and the command ends with 1

#### Scenario: A program checks a configuration that works

- **WHEN** `hanji check --json` runs on a configuration that works
- **THEN** `works` is `true`, `files` names the files that were read, `errors` is empty, and the command ends with 0

#### Scenario: What the object holds of an error

- **WHEN** `hanji check --json` runs on a configuration whose part adds a string to a number inside a function `row-of`
- **THEN** the object holds a `version`, and its one error holds the `kind` `type`, the `file`, a `message`, that a number was `expected`, which string was `found`, and among its `calls` `row-of` with its place

#### Scenario: A program checks without a configuration

- **WHEN** `hanji check --json` is called without a folder, and `~/.config/hanji/` holds none of `init.scm`, `settings.scm` and `hanjirc`
- **THEN** the standard output holds the JSON object alone, with `works` as `true` and `files` and `errors` empty, the standard error output says that the default configuration is used, and the command ends with 0

#### Scenario: A program checks a file of lines with a fault

- **WHEN** `hanji check --json` runs on a folder whose file of lines holds `set font-sise 15` on line 2 and nothing else that fails
- **THEN** `works` is `false`, `errors` holds one object with the `kind` `unknown-name`, the `file` `hanjirc`, the `line` 2 and a start and an end that surround `font-sise`, and the command ends with 1

#### Scenario: A program calls the check wrongly

- **WHEN** `hanji check --json missing` is called, and the folder does not exist
- **THEN** the standard output is empty, the standard error output says that the folder does not exist, and the command ends with 2

### Requirement: `hanji names` lists what the language offers

`hanji names` prints each form, function and operation with its arguments, what it gives, the evaluations in which it is allowed, one sentence and one example, and `--json` prints the same as JSON. With a name after it, it prints that name alone, and for a name that the language does not have it says so, gives the answer that loading gives for it, and ends with 2. The list comes from the same definitions that the language uses.

#### Scenario: An agent looks a name up

- **WHEN** `hanji names open-tab` runs
- **THEN** it prints the properties of `open-tab`, that it gives an `:id` or a refusal, that a command may call it, and an example

#### Scenario: The whole list

- **WHEN** `hanji names` runs
- **THEN** it prints for the form `guard`, the function `map`, the operation `open-tab` and each other name its arguments, what it gives, the evaluations in which it is allowed, one sentence and one example

#### Scenario: A name that the language does not have

- **WHEN** `hanji names opne-tab` or `hanji names defun` runs
- **THEN** it says that the language does not have the name, names `open-tab` or `define`, and ends with 2

#### Scenario: The language gets another function

- **WHEN** a test build adds one function to the definitions of the language and changes nothing else
- **THEN** `hanji names` lists that function

#### Scenario: A program reads the names

- **WHEN** `hanji names --json` runs
- **THEN** it prints JSON that holds, for each name, what `hanji names` prints for it

#### Scenario: Each example works

- **WHEN** the example of each name is evaluated in the evaluation that its line names, with a holder of the tests that accepts each request
- **THEN** none ends with an error

### Requirement: `hanji format` sets the indentation and the spaces

`hanji format` gives a file the indentation that its parentheses give: two spaces for the body of a form that has a body, the column of the first argument, or one space, for the other calls, and one space for a quoted list and for a list whose first element is no symbol. It keeps the breaks of lines, the comments and the spaces between two forms of one line, folds several empty lines into one, removes spaces at the end of a line and empty lines at the end of a file, and ends the file with one new line.

#### Scenario: A file with a wrong indentation

- **WHEN** a body stands in the first column
- **THEN** the formatter moves it two spaces in from its form, and moves no parenthesis to another line

#### Scenario: The arguments of a call on lines of their own

- **WHEN** the second argument of a call stands on the next line, in one call after a first argument on the line of the name, and in another call after a name that stands alone on its line
- **THEN** the formatter puts it in the column of the first argument in the first call, and one space in from the `(` in the second

#### Scenario: Empty lines and spaces at the end

- **WHEN** a file holds three empty lines in a row and spaces at the end of a line, and ends without a new line, and another file ends with two empty lines
- **THEN** the first has one empty line there and no such spaces after the formatting, and each of the two ends with its last form and one new line

#### Scenario: A quoted list and a list that starts with no symbol

- **WHEN** the `b` of `'(define a b)` and the `3` of `((f 1) 2 3)` each stand on the next line
- **THEN** the formatter puts each one space in from the `(` of its list

#### Scenario: Spaces between two forms of one line

- **WHEN** a line holds `(f  1   2)`
- **THEN** the formatted line holds the two spaces before the `1` and the three before the `2`

#### Scenario: Comments

- **WHEN** a comment stands on a line of its own above a form that is moved in, and another at the end of the line of that form
- **THEN** the first stands above the form in its column, the second at the end of its line, and both have their text

### Requirement: `hanji format` writes the files that it is given

`hanji format [path ...]` writes the files that are given, or all `.scm` files of the configuration when none is given. For a symbolic link it writes the file to which the link points, and the link stays. After a write that failed or was ended, the file holds its old text or the formatted text, whole. `-` reads from the standard input and writes to the standard output, and `--check` writes nothing and ends with 1 when a file would change. A file that is missing, cannot be opened or cannot be written is named in the standard error output, the other files are formatted, and the command ends with 1.

#### Scenario: No file is given

- **WHEN** `hanji format` runs without a path, and `init.scm` and `keys.scm` of the configuration are not formatted
- **THEN** both are written formatted

#### Scenario: A file in a folder and one that nothing loads

- **WHEN** `hanji format` runs without a path, and `look/list.scm`, which `init.scm` loads, and `old.scm`, which no file loads, are not formatted
- **THEN** both are written formatted

#### Scenario: One file is given

- **WHEN** `hanji format keys.scm` runs, and neither `keys.scm` nor `init.scm` beside it is formatted
- **THEN** `keys.scm` is written formatted, and `init.scm` keeps every byte

#### Scenario: A file is a link into another folder

- **WHEN** `init.scm` is a symbolic link to a file of a repository that is not formatted, and `hanji format` runs
- **THEN** the file of the repository is written formatted, and `init.scm` is still the link to it

#### Scenario: Nothing would change

- **WHEN** `hanji format --check` runs on files that are formatted
- **THEN** it ends with 0

#### Scenario: A text from the standard input

- **WHEN** `hanji format -` gets a text that is not formatted
- **THEN** it prints the formatted text and writes no file

#### Scenario: A file is only looked at

- **WHEN** `hanji format --check` runs on a file that is not formatted
- **THEN** it names the file, leaves it as it is and ends with 1

#### Scenario: A file is missing and another cannot be opened

- **WHEN** `hanji format missing.scm closed.scm keys.scm` runs, `missing.scm` does not exist, the user has no permission to read `closed.scm`, and `keys.scm` is not formatted
- **THEN** the standard error output names `missing.scm` and `closed.scm`, `keys.scm` is written formatted, and the command ends with 1

#### Scenario: A file cannot be written

- **WHEN** `hanji format keys.scm` runs, `keys.scm` is not formatted, and the disk has no room left
- **THEN** `keys.scm` keeps every byte, the standard error output names it, and the command ends with 1

#### Scenario: The command is ended while it writes

- **WHEN** `hanji format keys.scm` is ended with SIGKILL while it writes the formatted text of `keys.scm`
- **THEN** `keys.scm` holds its old text or the formatted text, whole

### Requirement: Formatting changes no meaning

The formatted text reads as the same forms as the text before, holds each comment with its text, and is the same after a second formatting.

#### Scenario: Any text that can be read

- **WHEN** a text that the language reads is formatted, read, and formatted again
- **THEN** the forms are equal to those of the first text, the comments are the same in the same order, and the second formatting changes no byte

### Requirement: The formatter leaves a file that it cannot read

A file with an error of reading is left as it is. The formatter prints the error as the check does, goes on with the other files and ends with 1. It adds and removes no parenthesis. With `-` it writes a text that it cannot read to the standard output as it came, and the error to the standard error output.

#### Scenario: A `)` is missing

- **WHEN** `hanji format` runs on two files of which the first lacks a `)`
- **THEN** the first keeps every byte, the second is formatted, and the command ends with 1
- **AND** it prints for the first a line that starts with `<file>:<line>:<column>: read:`, as `hanji check` does

#### Scenario: A text from the standard input cannot be read

- **WHEN** `hanji format -` gets a text that lacks a `)`
- **THEN** the standard output holds the text with every byte as it came, the standard error output holds the error, and the command ends with 1

### Requirement: No other program evaluates a form in the app

The running app takes Lisp from two places alone: the files of the configuration, and the field of the command palette, whose text it evaluates when a person presses Return there, as the spec `expressions` says. A text comes into that field by keys and by pasting alone. A message of the holder, output of a terminal and the name of a tab are text to the Lisp and are never read as code.

#### Scenario: A name that looks like code

- **WHEN** a program sets its title to `(close-tab 1)`
- **THEN** the view holds the name of that tab as a string, and no tab is closed

#### Scenario: Code in the other texts

- **WHEN** a program prints `(close-tab 1)`, an agent reports a status with that message, and the holder names a program `(close-tab 1)` in the refusal `command-missing`
- **THEN** no tab is closed, and `:message` holds the text as a string

#### Scenario: Another program hands a form to the app

- **WHEN** another program starts `hanji` with `(close-tab 1)` as its argument, or writes that text to the socket of the holder
- **THEN** no form is evaluated, and no tab is closed

#### Scenario: A form in the clipboard

- **GIVEN** a clipboard that a program filled with `(close-tab 1)` and a line end
- **WHEN** the user pastes it into a terminal, and in another case into the field of the command palette
- **THEN** no form is evaluated, and no tab is closed

#### Scenario: A form that is dragged onto the field

- **WHEN** the user drags the text `(close-tab 1)` from another program onto the field of the command palette
- **THEN** the field holds what it held

### Requirement: An example is a node with a name that no window shows

`(define-example name :width points :height points function)` declares an example. The name is a string of 1 to 80 characters, none of them a line end or another control character, and does not begin with `-`, so that `hanji draw` takes no name for an option. The width and the height are points from 1 to 10,000, and both have to be there. A wrong name or size is an error of the kind `value` at that argument. The function takes the appearance, `:light` or `:dark`, and returns one node. Another value is an error of the kind `type` that says that a node was expected, when the example is built. The function is no part `:window`, so a call of `(tab-bar)`, `(agent-list)`, `(agent-terminal)` or `(drawer)` in it is an error of the kind `not-allowed-here`, as in a part that is not `:window`. The node is laid out in a rectangle of that width and height as the tree of a part is laid out in its region, so that it fills the rectangle. An example of the user takes the place of one of the default configuration that has its name.

#### Scenario: An example of a row

- **WHEN** a file holds `(define-example "줄" :width 240 :height 30 (lambda (appearance) (row (text "결제"))))`
- **THEN** loading accepts it, and `hanji draw --list` holds the name `줄`

#### Scenario: An example without one of its sizes

- **WHEN** a file declares an example without `:width`, or one without `:height`
- **THEN** loading ends with an error of the kind `value` that names the size that is missing

#### Scenario: A name or a size outside its range

- **WHEN** a file declares an example with the name `""`, with a name of 81 characters, with the name `"줄\n단추"`, with the name `"줄\t단추"`, with the name `"--list"`, with the number 1 as its name, or with 0 or 10,001 as its `:width` or as its `:height`
- **THEN** loading ends with an error of the kind `value` at that argument

#### Scenario: A name and a size at the ends of their ranges

- **WHEN** a file declares an example with a name of 80 characters, `:width 1` and `:height 10000`, and one with a name of one character, `:width 10000` and `:height 1`
- **THEN** loading accepts both

#### Scenario: An example of a node calls a place

- **WHEN** the function of an example returns, one in each example, `(tab-bar)`, `(agent-list)`, `(agent-terminal)` or `(drawer)`, and `hanji check` runs
- **THEN** the check prints an error of the kind `not-allowed-here` for each that names the example

#### Scenario: The example gets the appearance

- **WHEN** the function of an example returns a text with the string `밤` for `:dark` and `낮` for `:light`, and `hanji draw` writes it once for each appearance
- **THEN** the document of the dark appearance holds `밤` and that of the light one `낮`

#### Scenario: An example returns something else

- **WHEN** the function of an example returns a string, or a list of two nodes, and `hanji check` runs
- **THEN** the check prints an error of the kind `type` that says that a node was expected and names the example

#### Scenario: The node fills the rectangle

- **WHEN** an example of 240 by 60 points returns a row without a size, with `:background "#dcdce2"`
- **THEN** the document is filled with that colour over its 240 by 60 CSS pixels

#### Scenario: An example of the user with a name of the default configuration

- **WHEN** the files of the user declare an example with the name of an example of the default configuration
- **THEN** loading ends without an error, and `hanji draw` writes that of the user under the name

### Requirement: The app builds no example

The app loads the forms that declare examples, with their checks, and calls the function of none and builds the window of none. `hanji check` and `hanji draw` build them.

#### Scenario: The running app and an example that fails

- **WHEN** the function of an example of the user ends with an error whenever it is called, the part `:window` fails with the view of a window example of the user, and the app loads the configuration
- **THEN** the configuration comes into force, and no notice is shown

#### Scenario: The running app does not call the function

- **WHEN** the function of an example of the user calls `(log-message "예시")`, and the app loads the configuration and shows the window
- **THEN** the log of the app does not hold `예시`

#### Scenario: The check and the drawing call the function

- **WHEN** the function of the example `줄` calls `(log-message "예시")`, and `hanji check` and then `hanji draw 줄` run
- **THEN** the standard error output of each holds `예시`

#### Scenario: The running app and a form that is wrong

- **WHEN** a file of the user declares an example without a height, and the app loads the configuration
- **THEN** the configuration does not come into force, and the notice gives the error of the kind `value` with its place

### Requirement: An example of the window is the part `:window` with a written view

`(define-window-example name view)` declares an example that is the part `:window` of the configuration in force for the command, with the parts that it places, those of the user where the user sets them, built with the view that the form gives. The name follows the rule of the name of `define-example`. The view is a table with any of the names of the requirement `The view is one table`, each tab of its `:tabs` is a table with any of the names of a tab, and its `:window` is a table with any of `:width`, from 480 to 10,000 points, `:height`, from 320 to 10,000 points, and `:focused`. A name that a table leaves out has this value:

| Name | Value |
| --- | --- |
| `:tabs` | no tab |
| `:selected` | the `:id` of the first tab, or `#f` without a tab |
| `:focus` | `:agent` |
| `:window` | `:width` 1,200, `:height` 800, `:focused` `#t`, each by itself |
| `:appearance` | `:light` |
| `:connection` | `:attached` |
| `:device` | `이 컴퓨터` |
| `:font-size` | the size of the option `:font-size` |
| `:first-file` | `~/.config/hanji/init.scm`, on each system |
| of a tab: `:id` | the place of the tab in the list, counted from 1 |
| of a tab: `:name`, `:folder` | `탭` with that number, and `~/` |
| of a tab: `:place` | `""` |
| of a tab: `:condition` | `:running` |
| of a tab: `:status`, `:kind`, `:message` | `#f` |
| of a tab: `:seen`, `:drawer` | `#f` |

A name that the view does not have, a value outside what the requirement or this one allows for its name, two tabs with one `:id`, and a `:selected` that is the `:id` of no tab are errors of the kind `value` at the form.

#### Scenario: A window with three tabs

- **WHEN** a file holds `(define-window-example "창" (table :tabs (list (table :name "로그인" :place "fix-login") (table :name "결제" :status :blocked :kind :permission) (table :name "정산"))))`, and `hanji draw 창` runs with the default configuration below it
- **THEN** the document shows the agent list with the rows `로그인` with `fix-login` under the name, `결제` with the mark `◆`, and `정산`, the first of them as the shown tab, in a window of 1,200 by 800 points in the light appearance

#### Scenario: The parts of the user are the ones that are built

- **WHEN** the files of the user set the part `:agent-list` to a function that returns the text `내 목록` and declare a window example, and `hanji draw` writes it
- **THEN** the document shows `내 목록` in the place of the agent list

#### Scenario: Each name that the view gives reaches the parts

- **WHEN** the view of an example gives each name of the view, of its `:window` and of a tab a value other than the one of the table, the parts of the user show each value that they get as a text, and `hanji draw` writes the example
- **THEN** the document holds each given value

#### Scenario: Each name that the view leaves out

- **WHEN** the view of an example is `(table :tabs (list (table)))`, the parts of the user show each value that they get as a text, and `hanji draw` writes the example
- **THEN** the document holds each value of the table, with `1` as the `:id` and as `:selected`, and `탭 1` as the name, when it is written on macOS and when it is written on Windows

#### Scenario: A window with one of its sizes

- **WHEN** the view of an example holds `:window (table :width 480)`
- **THEN** the document is 480 by 800 points

#### Scenario: A view with a name that it does not have

- **WHEN** the table of the view holds `:colour :dark`, a tab of it holds `:state :done`, or its `:window` holds `:depth 3`
- **THEN** loading ends with an error of the kind `value` that names it

#### Scenario: A name or a height that the example does not allow

- **WHEN** a file declares, one in each file, a window example with an empty name, with a name of 81 characters, with a name that holds a line end, with a name that begins with `-`, and with a `:height` of 10,001
- **THEN** loading of each file ends with an error of the kind `value` at that argument or at the form

#### Scenario: A value that its name does not allow

- **WHEN** each name of the view, of its `:window` and of a tab is given, one in each file, a value that it does not allow, such as `:appearance :sepia`, `:status :waiting`, a `:width` of 479 or of 10,001, a `:height` of 319, a number as `:name`, `#f` as `:place`, or a string as `:drawer`
- **THEN** loading of each file ends with an error of the kind `value` at the form

#### Scenario: Two tabs of one number, and a shown tab that is not there

- **WHEN** the view holds two tabs with `:id 3`, or `:selected 9` without a tab of that `:id`
- **THEN** loading ends with an error of the kind `value` at the form

#### Scenario: A narrow dark window with an open drawer

- **WHEN** the view of an example holds `:appearance :dark`, `:window (table :width 480 :height 320)`, `:focus :drawer` and one tab with `:drawer #t`
- **THEN** the document is 480 by 320 points, in the dark colours, and holds the region of the drawer below that of the agent terminal

### Requirement: `hanji draw` writes an example as one document

`hanji draw [--appearance light|dark] <name> [folder]` reads the configuration of `~/.config/hanji/`, or of the folder that is given, as `hanji check` does, builds the example of that name, and writes one HTML document to the standard output. Without `--appearance` an example of a node is drawn light, and one of the window in the appearance of its view. With it, both are drawn in the appearance that it gives. The command opens no window, asks nothing of a holder or of a running app, runs no command of the configuration, and writes no file: the text of a `log-message` goes to the standard error output. It ends with 0 when the document was written, with 1 and nothing on the standard output when the configuration does not load, when no example has the name or when the example fails to build, and with 2 when it was called wrongly, which a call without a name is. An error names its place as that of `hanji check` does, and a name that no example has is answered with the nearest name.

#### Scenario: An example is drawn

- **WHEN** `hanji draw 줄 <folder>` runs, and the configuration of that folder declares the example `줄`
- **THEN** the standard output holds one document that begins with `<!DOCTYPE html>`, and the command ends with 0

#### Scenario: No folder is given

- **WHEN** `hanji draw 줄` runs, the configuration of `~/.config/hanji/` declares the example `줄`, and the present folder holds a folder named `줄` with another configuration
- **THEN** the document is that of the example `줄` of `~/.config/hanji/`

#### Scenario: A name without an example

- **WHEN** `hanji draw 줄임` runs, and the configuration declares `줄` and no `줄임`
- **THEN** the standard output is empty, the standard error output says that no example has the name `줄임` and names `줄`, and the command ends with 1

#### Scenario: An example that fails to build

- **WHEN** the function of the example `줄` reads a name that its table does not have, and `hanji draw 줄` runs
- **THEN** the standard output is empty, the error gives the file and the line of the fault, and the command ends with 1

#### Scenario: A configuration that does not load

- **WHEN** `init.scm` of the folder holds an unknown name, and `hanji draw 줄 <folder>` runs
- **THEN** the standard output is empty, the error is the one that `hanji check` prints for the folder, and the command ends with 1

#### Scenario: No appearance is given

- **WHEN** `hanji draw` writes, without `--appearance`, an example of a node whose text is the appearance that its function gets, and an example of the window whose view holds `:appearance :dark`
- **THEN** the first document holds `light`, and the second is drawn in the dark colours

#### Scenario: The appearance is given

- **WHEN** `hanji draw --appearance dark` writes that example of a node, and an example of the window whose view holds `:appearance :light`, and `hanji draw --appearance light` writes an example of the window whose view holds `:appearance :dark`
- **THEN** the first document holds `dark`, the second is drawn in the dark colours, and the third in the light colours

#### Scenario: A wrong call

- **WHEN** `hanji draw` runs without a name, or `hanji draw --appearance sepia 줄`, or `hanji draw --every 줄`, or `hanji draw --appearance dark -줄`, or `hanji draw 줄 folder more`
- **THEN** the command writes how it is called to the standard error output and ends with 2

#### Scenario: Nothing outside is touched

- **WHEN** `hanji draw 창` runs while the app and a holder run, and a node of the example has a command for a click
- **THEN** the holder gets no connection and no request from the app, the command of the node does not run, the app goes on running, and the folder of the configuration, the home folder with the log of the app, and the present folder hold the files that they held, unchanged

#### Scenario: Neither a holder nor an app runs

- **WHEN** `hanji draw 창` runs while no holder and no app run
- **THEN** the document is written, the command ends with 0, and no holder and no app was started

### Requirement: `hanji draw --list` lists the examples

`hanji draw --list [folder]` prints the name of each example of the configuration, one on a line, those of the default configuration first, each group in the order in which the files declare them, and ends with 0. An example of the user that takes the place of a default one stands at the place of the default one. Each line is a name that `hanji draw <name>` takes. When the configuration does not load, which is when a file is not read, a name is not known or the loading ends with an error, the command prints the error that `hanji check` prints, nothing on the standard output, and ends with 1.

#### Scenario: The list of a configuration of the user

- **WHEN** the files of the user declare the examples `내 줄` and then `내 창`, and `hanji draw --list` runs
- **THEN** the output holds the names of the default configuration in their order, then `내 줄` and `내 창`

#### Scenario: The list without a configuration of the user

- **WHEN** the folder holds no `init.scm`, and `hanji draw --list <folder>` runs
- **THEN** the output holds the names of the examples of the default configuration, and the command ends with 0

#### Scenario: An example of the user in the place of a default one

- **WHEN** the files of the user declare an example with the name of the third example of the default configuration, and then the example `내 줄`
- **THEN** the list has that name once, at the third place, and `내 줄` after the names of the default configuration

#### Scenario: Each line is drawn

- **WHEN** `hanji draw` runs once for each line of the output of `hanji draw --list`, with the line as the name
- **THEN** each run writes a document and ends with 0

#### Scenario: The list of a configuration that does not load

- **WHEN** `hanji draw --list <folder>` runs, one at a time, on a folder whose `init.scm` holds an unknown name, on one whose `init.scm` loads a file that is not there, and on one whose `init.scm` calls `(open-tab)` at its top
- **THEN** the standard output is empty, the error is the one that `hanji check` prints for the folder, and the command ends with 1

#### Scenario: The list of a configuration whose example fails to build

- **WHEN** the files of the user load, the function of their example `줄` reads a name that its table does not have, and `hanji draw --list` runs
- **THEN** the output holds `줄` among the names, and the command ends with 0

### Requirement: A document shows what the app would draw

The document shows the tree of the example with the layout that the app gives a tree, one point as one CSS pixel. Each node stands at the place and with the size that the layout gives it, with its background, its borders and its radius. A text has its string, its size, its weight and its colour, in the font of macOS for `:interface` and in the families of the option `:font-families` for `:terminal`, and its words stand in its width where the app draws them. What the app cuts at the edge of a node is cut there, and a text that the app closes with an ellipsis closes with one. A `scroll` shows its children from the first: the document does not move a list to the row of the shown tab, as the app does, and it holds no child that lies wholly past the edge of the `scroll`, so nothing in it scrolls. A node with a `:hover-background` shows it while the pointer of the reader is over it, and one with a `:pressed-background` shows that where the app would: while the reader holds a press that began on it, the pointer is over it, and it is the innermost node there with an `:on-click`. A node with a `:label` carries the label as its accessible name. A turning sign stands still. The body of the document has the width and the height of the example, no margin, and the `:background` of the terminal colours of the appearance, which is what the window shows behind a node without a background.

In an example of the window, the regions of the agent terminal and of the drawer are filled with that `:background` too, whatever `:background` the place has, and hold no text. They have the size that the layout gives them: the document does not round them to whole cells of the terminal font, as the app does. The region of a sample of a terminal is filled with that `:background` in the same way, with the corners of its `:radius`, and holds no text.

#### Scenario: A row at its place

- **WHEN** an example of 240 by 60 points returns a column with `:padding 8` that holds a row of `:height 30` with `:background "#dcdce2"` and `:radius 6`
- **THEN** the document holds a box of 224 by 30 CSS pixels, 8 from the left and 8 from the top, with that background and corners of 6

#### Scenario: A text with its look

- **WHEN** the row holds `(text :size 13 :weight :bold :color "#1d1d1f" "결제")`
- **THEN** the document shows `결제` at 13 CSS pixels, bold, in that colour, in the font of macOS

#### Scenario: A text in the font of the terminal

- **WHEN** a text has `:font :terminal`, and the option `:font-families` is `'("Menlo" "Apple SD Gothic Neo")`
- **THEN** the text of the document names the families Menlo and Apple SD Gothic Neo in this order

#### Scenario: A text that does not fit

- **WHEN** a text of 2,000 letters stands in a row of 240 points
- **THEN** the document cuts the text at the edge of its node and closes it with an ellipsis

#### Scenario: A text that is not centred in a document

- **WHEN** the document of an example with the text `닫기` of 12 points in a place 48 points wide, once without `:text-align` and once with `:start`, is opened in a browser
- **THEN** the words begin at the left edge of the place each time

#### Scenario: A centred text in a document

- **WHEN** the document of an example with the centred text `닫기` of 12 points in a place 48 points wide is opened in a browser
- **THEN** the middle of the words is at most 1 CSS pixel from the middle of the place

#### Scenario: A centred text that does not fit in a document

- **WHEN** the document of an example with the centred text `다시 시작하기` of 12 points in a place 48 points wide is opened in a browser
- **THEN** the words begin at the left edge of the place and close with an ellipsis

#### Scenario: A border of one side

- **WHEN** a node has, one in each example, `:border-top`, `:border-bottom`, `:border-left` or `:border-right` with `"#cfcfd6"`
- **THEN** the document shows a line of one CSS pixel in that colour at that edge of the node and at no other, inside its rectangle

#### Scenario: A border around a node with round corners

- **WHEN** a row of 224 by 30 points has `:border "#cfcfd6"` and `:radius 6`
- **THEN** the document shows a line of one CSS pixel in that colour around the row, inside its rectangle, with corners of 6, and the box of the row is 224 by 30

#### Scenario: The size of the document

- **WHEN** the document of an example of 240 by 60 points is opened in a browser
- **THEN** its body is 240 by 60 CSS pixels with no margin, and nothing of the example stands outside it

#### Scenario: A node without a background in the dark appearance

- **WHEN** an example returns a text in a light colour and no node with a background, the option `:dark-colors` gives the `:background` `#1c1c1e`, and `hanji draw --appearance dark` writes it
- **THEN** the text stands on `#1c1c1e`

#### Scenario: A node without a background in the light appearance

- **WHEN** an example returns a text and no node with a background, the option `:light-colors` gives the `:background` `#fafafa`, and `hanji draw --appearance light` writes it
- **THEN** the text stands on `#fafafa`

#### Scenario: A child that is larger than its node

- **WHEN** an example of 240 by 60 points returns a column that holds a row of `:width 100` and `:height 30`, which holds a row of `:width 300` with a background
- **THEN** the inner row is 300 CSS pixels wide, and the document cuts it at the edge of the outer one, 100 CSS pixels from the left

#### Scenario: The pointer over a row

- **WHEN** a row has `:background "#f3f3f5"` and `:hover-background "#e8e8ec"`, and a reader moves the pointer over it in a browser
- **THEN** the row shows `#e8e8ec` while the pointer is over it and `#f3f3f5` otherwise

#### Scenario: A press on a row

- **WHEN** a row has `:hover-background "#dedee4"`, `:pressed-background "#cfcfd8"` and `:on-click '(new-tab)`, and a reader presses it in a browser, holds the button and releases it
- **THEN** the row shows `#cfcfd8` while the button is held, and `#dedee4` before and after

#### Scenario: A press that leaves its row

- **WHEN** a reader presses the row of the scenario before, and moves off it with the button held
- **THEN** the row has the background that it has without the pointer

#### Scenario: A press on a node in a row

- **WHEN** a row with a `:pressed-background` and an `:on-click` holds a text with both, and a reader presses the text
- **THEN** the text shows its colour for a press, and the row its colour for the pointer

#### Scenario: A press on a node without a command

- **WHEN** a row has a `:hover-background` and a `:pressed-background` and no `:on-click`, and a reader presses it
- **THEN** the row shows its colour for the pointer

#### Scenario: A label

- **WHEN** a row has `:label "결제, 허락 필요"`
- **THEN** the element of the row has that accessible name

#### Scenario: A turning sign

- **WHEN** an example holds a turning sign
- **THEN** the document shows the sign in its colour and size, and nothing of the document moves

#### Scenario: The terminals of a window

- **WHEN** an example of the window with an open drawer is drawn in each appearance, and the options give the `:background` `#ffffff` for the light and `#1c1c1e` for the dark one
- **THEN** the regions of the agent terminal and of the drawer are filled with the background of that appearance, neither holds text, and at 1,200 by 800 points the agent terminal is 1,000 by 462 and the drawer 1,000 by 308 CSS pixels

#### Scenario: A terminal with a background of its own

- **WHEN** an example of the window with an open drawer is drawn whose `(agent-terminal)` and `(drawer)` each have the `:background` `#dcdce2`, and the options give the `:background` `#ffffff`
- **THEN** both regions are filled with `#ffffff`

#### Scenario: A terminal region that no whole cells fill

- **WHEN** an example of the window of 1,201 by 801 points, without a drawer, is drawn with the default configuration
- **THEN** the region of the agent terminal is 961 CSS pixels wide and 801 high, 240 from the left

#### Scenario: A list that is longer than its region

- **WHEN** an example of the window holds 64 tabs, `:selected 64` and a window of 320 points height
- **THEN** the document shows the rows from the first on as far as they fit and cuts the list at the edge of its region, and neither a later row nor the row of the shown tab is in it

#### Scenario: A sample of a terminal in a document

- **WHEN** an example returns `(terminal-sample :height 104 :radius 12 :background "#dcdce2")`, and the options give the `:background` `#ffffff` in the light appearance and `#1a1a1e` in the dark one
- **THEN** the document of each appearance shows a region 104 CSS pixels high with the `:background` of that appearance and corners of 12, and no text in it

### Requirement: A document loads nothing

A document is UTF-8 text, says so in itself, and has its styles in itself. It holds no script, no picture, no font, no frame and no address, so that a page that shows it loads no other file and runs nothing. Its title is the name of the example. Each string that comes from the configuration, which are the texts, the labels, the name of the example and the families of the fonts, stands in it as text or as a value, and never becomes markup or a rule of a style.

#### Scenario: A document is read for what it loads

- **WHEN** the document of each example of the default configuration is read
- **THEN** it holds none of the elements `script`, `img`, `picture`, `svg`, `canvas`, `video`, `audio`, `object`, `embed`, `iframe` and `link`, no attribute and no style that names a file or an address, and no rule that loads a font

#### Scenario: The document says its encoding

- **WHEN** the document of an example with the name `줄` and the text `결제` is read as bytes
- **THEN** the bytes are UTF-8, the document names that encoding before its title, and its title is `줄`

#### Scenario: A string with markup

- **WHEN** a text and a `:label` of an example hold `<script>alert(1)</script>` and `"><img src=x>`, and the name of the example holds `</title>`
- **THEN** the document shows these characters as text and holds them in the accessible name, and holds no `script` and no `img` element

#### Scenario: A family with markup

- **WHEN** the option `:font-families` holds the family `x</style><script>alert(1)</script>` and the family `x;} body {display:none`, and an example with a text in the font of the terminal is written
- **THEN** the document holds no `script` element, its style holds no rule beside those that the command writes, and the text is shown

### Requirement: The check builds each example

`hanji check` builds each example of the configuration in the light and then in the dark appearance, an example of the window too, whatever the appearance of its view. It prints the errors of the examples after those of the parts. Of an example it reports the first appearance in which it fails, with the name of the example, and goes on with the next example. The count of the nodes and the length of a string of an example have the limits of the tree of a part.

#### Scenario: An example that fails in the dark appearance

- **WHEN** the function of the example `줄` reads a colour that the dark look lacks, and `hanji check` runs
- **THEN** the check prints one error that names the example `줄` and the dark appearance, and ends with 1

#### Scenario: An example that fails in both appearances

- **WHEN** the function of the example `줄` fails whatever it gets, and `hanji check` runs
- **THEN** the check prints one error for the example, which names the light appearance

#### Scenario: A window example in the appearance that its view does not give

- **WHEN** the view of the example `창` holds `:appearance :light`, and the part `:window` fails with that view in the dark appearance alone and with no view of the check
- **THEN** the check prints an error that names the example `창` and the dark appearance, and ends with 1

#### Scenario: Two examples that fail

- **WHEN** the examples `줄` and `단추` both fail, and `hanji check` runs
- **THEN** the check prints an error for each

#### Scenario: A part and an example fail

- **WHEN** the part `:agent-list` fails with a view of the check, and the example `줄` fails
- **THEN** the check prints the error of the part and after it the error of the example

#### Scenario: An example of the window with a part that fails

- **WHEN** the part `:window` fails with the view of the example `창` and with no view of the check
- **THEN** the check prints an error that names the example `창`, and ends with 1

#### Scenario: An example over a limit of a tree

- **WHEN** the function of one example returns a tree of 10,001 nodes, and that of another a text whose string is one byte longer than 4 KiB
- **THEN** the check prints for each an error of the kind `value` that gives the limit and names the example

### Requirement: The app places the find bar and the settings

The app shows the part `:find-bar` over the terminal that is searched, as high as its node, while the find bar of the spec `finding` is open, and the part `:settings` in the place of the terminals while the settings of the spec `settings` are open. Apart from the check of a configuration it builds each only while it is shown.

#### Scenario: The user writes a find bar

- **WHEN** the files of the user define the part `:find-bar` alone, and the find bar is opened
- **THEN** that of the user stands over the terminal, as high as its node, and the rest of the window is that of the default configuration

#### Scenario: A window of the user and the settings

- **WHEN** the part `:window` of the user places the agent list at the right, and the user opens the settings
- **THEN** the settings stand where the terminals of that window were

#### Scenario: Neither of the two is open

- **WHEN** the name of a tab changes while neither the find bar nor the settings are open
- **THEN** neither the part `:find-bar` nor the part `:settings` is built

#### Scenario: One of the two is open

- **WHEN** the name of a tab changes while the find bar alone is open, and again while the settings alone are open
- **THEN** the first change builds the part `:find-bar` and not `:settings`, and the second `:settings` and not `:find-bar`

### Requirement: The part `:find-bar` gets a table of the search

The function of the part `:find-bar` takes the view and a table of the search.

| Name in the table of the search | Value |
| --- | --- |
| `:text` | the text of the field, a string |
| `:count` | the number of the matches, or `#f` with an empty field and while it is not known |
| `:place` | the place of the current match, counted from 1 for the newest, or `#f` without one |
| `:more` | `#t` when there are more matches than are counted |

#### Scenario: The table of a search

- **WHEN** the user types `error`, which stands three times in the output, and presses Enter once
- **THEN** the function of `:find-bar` gets a table with `:text` `"error"`, `:count` 3, `:place` 2 and `:more` `#f`

#### Scenario: The table of a search that found nothing, and of one that has not begun

- **WHEN** the user opens the find bar, and then types `zzz`, which the output does not hold
- **THEN** the function of `:find-bar` gets a table with `:text` `""`, `:count` `#f` and `:place` `#f`, and then one with `:text` `"zzz"`, `:count` 0 and `:place` `#f`

#### Scenario: The table of a search whose count is not known yet

- **WHEN** the user types `error`, and the holder has not yet sent the rows of the history
- **THEN** the function of `:find-bar` gets a table with `:text` `"error"`, `:count` `#f` and `:place` `#f`

#### Scenario: The table of a search with more matches than are counted

- **WHEN** the user types `e`, which stands 50,000 times in the output
- **THEN** the function of `:find-bar` gets a table with `:count` 10,000, `:place` 1 and `:more` `#t`

#### Scenario: The view of a find bar

- **WHEN** the part `:find-bar` of the user returns a row that holds, beside the place of the field, a text with the `:name` of the first of `:tabs` of its first argument, the first tab is named `결제`, and the find bar is opened
- **THEN** the find bar shows `결제`

### Requirement: The part `:settings` gets a table for each option

The function of the part `:settings` takes the view and a list with a table for each option that `set-options!` takes, in the order of its table.

| Name in the table of an option | Value |
| --- | --- |
| `:option` | the property of `set-options!` |
| `:value` | the value in force, which for a `:font-size` that can be chosen in the settings is the size that the window draws |
| `:set-in` | `#f` when the option can be chosen in the settings, the path in the folder of the configuration of the file of the user that sets it, or `:default-configuration` while the user told the app to use that one |
| `:refused` | `#t` for `:notifications` while macOS does not allow them, and else `#f` |

#### Scenario: The list of the options

- **WHEN** the user opens the settings, `init.scm` sets `:font-size` to 15 and loads `look/cursor.scm`, which sets `:cursor-shape` to `:bar`, and `settings.scm` sets `:opacity` to 0.9
- **THEN** the function of `:settings` gets a table for each property of `set-options!`, in the order of the table of that form, among them one with `:font-size`, 15 and `"init.scm"`, one with `:cursor-shape`, `:bar` and `"look/cursor.scm"`, and one with `:opacity`, 0.9 and `#f`

#### Scenario: The default configuration is chosen

- **WHEN** the user chose `기본 설정 사용` and opens the settings
- **THEN** each table holds the value of the default configuration and `:default-configuration` as `:set-in`

#### Scenario: macOS does not allow the notifications

- **WHEN** macOS does not allow the notifications, and the settings are open
- **THEN** `:refused` is `#t` in the table of `:notifications` and `#f` in each other

#### Scenario: macOS allows the notifications

- **WHEN** macOS allows the notifications, and the settings are open
- **THEN** `:refused` is `#f` in each table

#### Scenario: A key made the text larger

- **WHEN** the option `:font-size` is 14, and the user presses `cmd+=` twice and opens the settings
- **THEN** the table of `:font-size` holds 16 as its `:value`, and after a click on `+` 17

#### Scenario: The view of the settings

- **WHEN** the part `:settings` of the user returns a text with the `:name` of the first of `:tabs` of its first argument, the first tab is named `결제`, and the settings are opened
- **THEN** the settings show `결제`

### Requirement: The find bar holds the place of its field once

The tree of the part `:find-bar` holds one text with `:find-field #t`, in whose rectangle the app draws the field with the size, the colour and the font of that text. Another count is an error of the kind `value`. The requirement `The command palette holds the place of its field once` says the same of the part `:command-palette`. In another part and in the function of an example such a text shows its string.

#### Scenario: A find bar without the place

- **WHEN** the part `:find-bar` of the user returns a row without such a text, one whose only text has `:find-field #f`, or one with two such texts
- **THEN** its building ends with an error of the kind `value` that names `:find-field`

#### Scenario: The field takes the place of the text

- **WHEN** the find bar is open with `error` in its field
- **THEN** the field with `error` and its cursor stands in the rectangle of that text, and moves no other node

#### Scenario: The look of the field

- **WHEN** the part `:find-bar` of the user holds `(text :find-field #t :size 20 :color "#ff0000" :font :terminal "")`, and the user opens the find bar and types `error`
- **THEN** the field shows `error` at 20 points in red in the font of the terminals

#### Scenario: The place in another part and in an example

- **WHEN** the part `:agent-list` of the user returns `(text :find-field #t "error")`, and the function of an example, which `hanji draw` writes, returns it too
- **THEN** the agent list and the document show `error`

### Requirement: A configuration is checked with the parts over the window as they open

Before a configuration comes into force, the part `:find-bar` is built with an empty field, the part `:settings` with the settings that the configuration gives, the part `:first-start` with the home folder alone, and the part `:command-palette` with an empty field and the commands that the configuration gives.

#### Scenario: A part that fails keeps the configuration out

- **WHEN** a file with a part `:settings`, `:first-start` or `:command-palette` that fails with every argument, or with a part `:find-bar` that fails with an empty field, is saved while none of the four is shown
- **THEN** the configuration does not come into force, and the notice gives the place

#### Scenario: Settings that fail with an option of the same configuration

- **WHEN** 14 is the size in force, and the saved files set `:font-size` to 24 and a part `:settings` that fails with a size over 20 alone
- **THEN** the configuration does not come into force, and the notice gives the place

#### Scenario: A command palette that fails with a command of the same configuration

- **WHEN** the saved files define a command with the title `리뷰 탭 열기`, and a part `:command-palette` that fails with that title alone
- **THEN** the configuration does not come into force, and the notice gives the place

#### Scenario: A command palette that fails with the empty field alone

- **WHEN** the part `:command-palette` of the saved files fails while its `:text` is empty
- **THEN** the configuration does not come into force, and the notice gives the place

#### Scenario: A command palette that would fail with another list

- **WHEN** the part `:command-palette` of the saved files fails with an empty list alone
- **THEN** the configuration comes into force

#### Scenario: A find bar that would fail with another search

- **WHEN** the part `:find-bar` of the saved files fails with a match alone
- **THEN** the configuration comes into force

#### Scenario: A first start that would fail with more folders

- **WHEN** the part `:first-start` of the saved files fails with a list of two folders or more alone
- **THEN** the configuration comes into force

### Requirement: `hanji check` builds the parts over the window with what they may get

`hanji check` builds the part `:find-bar` with each view and an empty field, and with one tab and the text `error` with a count that is not known yet, with no match, with the second of three matches, and with more matches than are counted. It builds the part `:settings` with each view and with every option free, and with one tab and every option set in `init.scm`, every option under `:default-configuration`, and the notifications refused. It builds the part `:first-start` with each view and the home folder alone, and with one tab and three folders used before with the home folder after them. It builds the part `:command-palette` with each view and an empty field with every command of its list, and with one tab and the text `zzz` with an empty list, with one command that is chosen, with 64 commands with titles of 80 characters of which the last is chosen, and with the expression `(+ 1 2)` without an answer, with a value of one line, with a value of 130 lines, with an error and three lines, and with a refusal. The error names the first of these with which the part fails.

#### Scenario: A find bar that fails without a match

- **WHEN** the part `:find-bar` of the user adds 1 to the `:place` without a test, and `hanji check` runs
- **THEN** the check ends with 1, and the error names the empty field

#### Scenario: Settings that fail when a file sets the options

- **WHEN** the part `:settings` of the user fails only when `:set-in` is a string, and `hanji check` runs
- **THEN** the check ends with 1, and the error says that every option is set in `init.scm`

#### Scenario: A part that fails with one of the other arguments

- **WHEN** a part `:find-bar` fails only with the text `error` and a count that is not known yet, only without a match, only with the second of three matches or only with more matches than are counted, or a part `:settings` fails only with every option free, only with every option under `:default-configuration` or only with the notifications refused, or a part `:first-start` fails only with one folder or only with four, or a part `:command-palette` fails only with an empty field, only with the text `zzz`, only with one command that is chosen, only when the last of 64 commands is chosen, only with an expression without an answer, only with a value of one line, only with a value of 130 lines, only with an error or only with a refusal, and `hanji check` runs
- **THEN** the check ends with 1, and the error names that argument

#### Scenario: A find bar or settings that fail with one view

- **WHEN** a part `:find-bar`, and in three other configurations a part `:settings`, a part `:first-start` and a part `:command-palette`, fails with one alone of the views that the requirement `The check draws views that the user may not have yet` names, each of them in turn, and `hanji check` runs
- **THEN** the check ends with 1 each time, and the error names that view

### Requirement: A secondary click names a command as a click does

`:on-secondary-click` holds a list of the name of a command and its arguments, which are data, with the same checks as `:on-click`. The spec `window` says when it runs.

#### Scenario: The command of a secondary click

- **WHEN** a row has `:on-secondary-click '(open-tab-menu 3)` and `:on-click '(select-tab 3)`, and the user makes a secondary click on it
- **THEN** `open-tab-menu` runs with 3, and `select-tab` does not run

#### Scenario: A command that does not exist, or that takes other arguments

- **WHEN** a part gives `:on-secondary-click` the name of no command, a command that takes no argument with one, or a `lambda`
- **THEN** its building ends with the error that `:on-click` gives there

### Requirement: `show-menu` offers commands in a menu of macOS

`(show-menu entries)` opens a menu of macOS and gives `#t` at once. The entries are a list of 1 to 64, each of them `:line`, a line between two items, `(list :title text)`, a title that cannot be chosen, or a list of the text of an item, a string, then the name of a command and its arguments. A choice runs that command as a click does. A menu that is left runs nothing. Another value as an entry is an error of the kind `type`, another count one of the kind `value`, and a command that does not exist or does not take the arguments the error that `:on-click` gives.

#### Scenario: An item is chosen

- **WHEN** a command calls `(show-menu (list (list "이름 바꾸기" 'rename-tab 3) :line (list "탭 닫기" 'close-tab 3)))`, and the user chooses `탭 닫기`
- **THEN** the menu held the two items with a line between them, and `close-tab` runs with 3

#### Scenario: A menu with a title

- **WHEN** a command calls `(show-menu (list (list :title "탭") (list "탭 닫기" 'close-tab 3)))`
- **THEN** the menu holds the title `탭` and under it the item `탭 닫기`

#### Scenario: A title that is not so

- **WHEN** a command calls `show-menu` with the entry `(list :title)`, with `(list :title 3)` and with `(list :title "탭" 'close-tab)`
- **THEN** the command ends with an error of the kind `type` each time, and no menu opens

#### Scenario: The menu is left

- **WHEN** a command opened a menu, and the user presses Escape
- **THEN** no command of the menu runs

#### Scenario: The command does not wait for the user

- **WHEN** a command calls `(show-menu ...)` and then `(log-message "열림")`, and the user leaves the menu open for a minute
- **THEN** the call gives `#t` and the log holds `열림` at once, and the next key that is bound runs its command after the menu closed

#### Scenario: Entries that are not so

- **WHEN** a command calls `show-menu` with the entry `"탭 닫기"`, with the entry `(list "탭 닫기" 'clsoe-tab)`, with the entry `(list "탭 닫기" 'close-tab)`, which lacks the argument, with an empty list, and with 65 entries
- **THEN** the command ends with an error of the kind `type`, with one that names `close-tab`, with one of the kind `arguments`, and with two of the kind `value`, and no menu opens

#### Scenario: The least and the greatest count of entries

- **WHEN** a command calls `show-menu` with 1 entry, and another with 64
- **THEN** each call gives `#t`, and the menus hold 1 and 64 entries

### Requirement: A menu and a panel close when a configuration comes into force

When a configuration comes into force, an open menu of `show-menu` or of `choose-font` and an open panel of `choose-folder` close, and no command runs for them.

#### Scenario: A file is saved under an open menu or panel

- **WHEN** a command opened a menu with `show-menu`, a menu of the fonts or a folder panel, and a configuration that a user saved meanwhile comes into force
- **THEN** the menu or the panel is closed, and neither a command of the old configuration nor one of the new runs for it

### Requirement: `open-find` opens the find bar

`(open-find)` opens the find bar and gives `#t`. While the settings are open, it closes them and opens the find bar over the terminal that had the keyboard before they were opened. Without a tab, also under open settings, it is refused with `no-tab-shown`.

#### Scenario: Another key opens the find bar

- **WHEN** a file binds `cmd+shift+f` to a command that calls `(open-find)`, and the user presses that key
- **THEN** the find bar opens, and the call gives `#t`

#### Scenario: There is no tab

- **WHEN** a command calls `(open-find)` in a window without a tab
- **THEN** the call gives a refusal with the reason `no-tab-shown`

#### Scenario: The settings are open beside a tab

- **WHEN** the drawer of the shown tab had the keyboard before the settings were opened, and a command calls `(open-find)`
- **THEN** the call gives `#t`, the settings are closed, and the find bar is open over the drawer

#### Scenario: The settings are open without a tab

- **WHEN** a command calls `(open-find)` while the settings are open in a window without a tab
- **THEN** the call gives a refusal with the reason `no-tab-shown`, and the settings stay open

### Requirement: `open-settings` and `close-settings` open and close the settings

`(open-settings)` opens the settings, and closes them when they are open. `(close-settings)` closes them. Each gives `#t`.

#### Scenario: Another key opens the settings over an open find bar

- **WHEN** a file binds `cmd+shift+s` to a command that calls `(open-settings)`, and the user presses that key while the find bar is open
- **THEN** the call gives `#t`, and the settings are open in place of the find bar

#### Scenario: The settings are open

- **WHEN** a command calls `(open-settings)` or `(close-settings)` while the settings are open
- **THEN** the call gives `#t`, and the terminals are shown

#### Scenario: The settings are closed already

- **WHEN** a command calls `(close-settings)` while the terminals are shown
- **THEN** the call gives `#t`, and the terminals are still shown

### Requirement: `used-folders` gives the folders used before

`(used-folders)` gives the folders that the spec `tabs` says the app keeps, as a list of strings, the last one first. While the window shows another computer it is refused with `other-computer`.

#### Scenario: The folders used before

- **WHEN** tabs were opened in `~/shop` and then in `~/blog`, and a command calls `(used-folders)`
- **THEN** the call gives `("~/blog" "~/shop")`

#### Scenario: The folders are asked for while the window shows another computer

- **WHEN** the window shows 회사 맥, and a command calls `(used-folders)`
- **THEN** the call gives a refusal with the reason `other-computer`

### Requirement: `choose-folder` lets the user choose a folder in the panel of macOS

`(choose-folder text 'command argument ...)` opens the folder panel with that text and gives `#t` at once. A choice runs the command with the arguments and, after them, the folder as a string, a folder in the home folder as one that starts with `~/` and the home folder itself as `~/`. When nothing is chosen, nothing runs. The name of a command that does not exist is the error that `:on-click` gives. While the window shows another computer it is refused with `other-computer`, and a panel that is open when the window changes to another computer closes, and the command does not run.

#### Scenario: A folder is chosen

- **WHEN** a command calls `(choose-folder "폴더를 골라 주세요" 'open-in "검토")`, and the user chooses `/Users/person/work` in the panel
- **THEN** the call gave `#t` before the choice, the panel showed `폴더를 골라 주세요`, and the command `open-in` runs with `"검토"` and `"~/work"`

#### Scenario: The home folder itself is chosen

- **WHEN** a command calls `(choose-folder "폴더를 골라 주세요" 'open-in)`, and the user chooses `/Users/person` in the panel
- **THEN** the command `open-in` runs with `"~/"`

#### Scenario: A folder outside the home folder is chosen

- **WHEN** a command calls `(choose-folder "폴더를 골라 주세요" 'open-in)`, and the user chooses `/usr/share` in the panel
- **THEN** the command `open-in` runs with `"/usr/share"`

#### Scenario: The panel is cancelled

- **WHEN** a command opened the panel, and the user cancels it
- **THEN** no command runs

#### Scenario: A folder is asked for while the window shows another computer

- **WHEN** the window shows 회사 맥, and a command calls `(choose-folder "폴더를 골라 주세요" 'open-in)`
- **THEN** the call gives a refusal with the reason `other-computer`, and no panel opens

#### Scenario: The window changes to another computer under an open panel

- **WHEN** a command opened the panel on this computer, and the window changes to 회사 맥
- **THEN** the panel is closed, and the command `open-in` does not run

#### Scenario: A folder is asked for with a command that does not exist

- **WHEN** a command calls `(choose-folder "폴더를 골라 주세요" 'opne-in)`, and only `open-in` is a command
- **THEN** the command ends with an error that names `open-in`, and no panel opens

### Requirement: `choose-font` lets the user choose a font of one width in a menu

`(choose-font 'command argument ...)` opens a menu of the installed font families whose letters all have one width and gives `#t` at once. A choice runs the command with the arguments and, after them, the family as a string. When nothing is chosen, nothing runs. The name of a command that does not exist is the error that `:on-click` gives.

#### Scenario: A font is chosen

- **WHEN** a command calls `(choose-font 'use-font "본문")`, and the user chooses `Monaco`
- **THEN** the call gave `#t` before the choice, the menu held `Menlo` and `Monaco` and not `Helvetica`, and the command `use-font` runs with `"본문"` and `"Monaco"`

#### Scenario: A font is asked for with a command that does not exist

- **WHEN** a command calls `(choose-font 'use-fnt)`, and only `use-font` is a command
- **THEN** the command ends with an error that names `use-font`, and no menu opens

#### Scenario: The menu of the fonts is left

- **WHEN** a command opened the menu of the fonts, and the user leaves it
- **THEN** no command runs

### Requirement: `save-option` keeps a value for the settings

`(save-option name value)` writes the value of an option into `settings.scm`, as the spec `settings` says, and gives `#t`. A name or a value that `set-options!` does not take is the error that it gives there. The operation is refused with `set-in-a-file` when another file of the user sets the option, with `default-configuration` while the user told the app to use that one, with `not-saved` when the file or its folder cannot be written, and with `not-read` when the file may not be read or holds something other than one `set-options!` form with written values, such as a call in the place of a value. While a file of the user fails to load, the value is written and the call gives `#t`. The configuration in force stays, as the requirement `A failing configuration at a reload leaves the one in force` says, and the value comes into force when the files load again.

#### Scenario: A value is saved

- **WHEN** a command calls `(save-option :font-size 16)`, and no file of the user sets that option
- **THEN** the call gives `#t`, and `settings.scm` holds `(set-options! :font-size 16)`

#### Scenario: A value that the option does not take

- **WHEN** commands call `(save-option :font-size 5)` and `(save-option :font-sise 16)`
- **THEN** each command ends with the error that `set-options!` gives for it, and `settings.scm` is as before

#### Scenario: Each refusal

- **WHEN** a command calls `(save-option :font-size 16)` while `init.scm` sets that option, while `기본 설정 사용` has its check mark, while the disk has no room for the file, and while the folder cannot be written to
- **THEN** the calls give refusals with the reasons `set-in-a-file`, `default-configuration`, `not-saved` and `not-saved`, and no file changes

#### Scenario: The file of the settings cannot be read

- **WHEN** a command calls `(save-option :font-size 16)` while `settings.scm` may not be read, while it holds a `bind-key` form, and while it holds `(set-options! :opacity (/ 9 10))`
- **THEN** each call gives a refusal with the reason `not-read`, and the file has the bytes that it had

#### Scenario: A value is saved while a file fails to load

- **WHEN** the size 14 is in force, the user saved an `init.scm` with a `)` missing, a command calls `(save-option :font-size 16)`, and the user then puts the `)` in its place
- **THEN** the call gives `#t` and `settings.scm` holds `(set-options! :font-size 16)`, while the terminals are drawn at 14 points, and they are drawn at 16 points after `init.scm` was put right

### Requirement: `edit-configuration` opens `init.scm` in an app

`(edit-configuration)` opens `init.scm` in the app that macOS opens plain text with, and gives `#t`. It makes first what is missing, as the spec `settings` says, and is refused with `not-saved` when that cannot be made.

#### Scenario: A key of the user opens the file

- **WHEN** a file binds a key to a command that calls `(edit-configuration)`, and the user presses it
- **THEN** the call gives `#t`, and the app for plain text is asked to open `~/.config/hanji/init.scm`

#### Scenario: The file is not there yet

- **WHEN** a command calls `(edit-configuration)`, and the folder of the configuration is missing
- **THEN** the folder and what the spec `settings` puts into it are made, and then the app for plain text is asked to open `~/.config/hanji/init.scm`

#### Scenario: The folder for the file cannot be made

- **WHEN** a command calls `(edit-configuration)`, the folder of the configuration is missing, and the user may not write to `~/.config`
- **THEN** the call gives a refusal with the reason `not-saved`, and no app is asked to open a file

### Requirement: `open-tab-in-configuration` opens a tab in the folder of the configuration

`(open-tab-in-configuration)` opens a tab in the folder of the configuration, with the start command and the resume command of the options, and gives its `:id`. It makes first what is missing, as the spec `settings` says, and is refused with `not-saved` when that cannot be made. While the window shows another computer it is refused with `other-computer`.

#### Scenario: A key of the user opens the tab

- **WHEN** a file binds a key to a command that calls `(open-tab-in-configuration)`, and the user presses it
- **THEN** the holder is asked for a tab with the folder `~/.config/hanji`, the start command and the resume command of the options, and the call gives the `:id` of that tab

#### Scenario: The folder is not there yet

- **WHEN** a command calls `(open-tab-in-configuration)`, and the folder of the configuration is missing
- **THEN** the folder and what the spec `settings` puts into it are made, and then the holder is asked for the tab

#### Scenario: The folder for the tab cannot be made

- **WHEN** a command calls `(open-tab-in-configuration)`, the folder of the configuration is missing, and the user may not write to `~/.config`
- **THEN** the call gives a refusal with the reason `not-saved`, and no tab is asked for

#### Scenario: The tab is asked for while the window shows another computer

- **WHEN** the window shows 회사 맥, and a command calls `(open-tab-in-configuration)`
- **THEN** the call gives a refusal with the reason `other-computer`, and no tab is asked for

### Requirement: Three colours of a terminal can be left out

The entries `:bold`, `:cursor-text` and `:selection-text` of `:light-colors` and `:dark-colors` take a colour, or `#f` for none. The default configuration gives none of the three, so a table that leaves one out has none either. What is drawn in each of them, and how it is drawn without one, is in the spec `window`.

#### Scenario: The three colours of one appearance

- **WHEN** a file sets `:dark-colors` to a table with `:bold` `"#ffaa00"`, `:cursor-text` `"#101010"` and `:selection-text` `"#fefefe"` alone
- **THEN** while macOS is dark, bold text without a colour of the program, the character under a filled block cursor and selected text have these colours, and while it is light the terminals are drawn as without the table

#### Scenario: `#f` for each of the three

- **WHEN** a file sets `:light-colors` and `:dark-colors` each to a table whose `:bold`, `:cursor-text` and `:selection-text` are `#f`
- **THEN** the configuration comes into force, and the terminals are drawn as without the two tables, while macOS is light and while it is dark

#### Scenario: One of the three alone

- **WHEN** files set `:dark-colors`, one in each file, to a table with `:bold` alone, with `:cursor-text` alone and with `:selection-text` alone, and macOS is dark
- **THEN** with each file the text that its entry is for has that colour, and the text that the two others are for is drawn as without the table

### Requirement: The option `:relay` takes the name of a host

A string for `:relay` is the name of a host, alone or with `wss://` before it. The name has at most 253 characters and is made of parts with a `.` between two of them. A part has 1 to 63 of the letters `a` to `z` in either case, the digits and `-`, and neither starts nor ends with `-`. The last part is no number, also none of base 16 that starts with `0x`, so an address made of numbers is no name. Two strings that differ in the case of the letters or in `wss://` name the same relay. Any other string is an error of the kind `value` at that string that gives what the option takes: another scheme, a path, a port, an address made of numbers and an empty string among them.

#### Scenario: A host

- **WHEN** files set `:relay` to `"relay.example.org"`, `"relay-2.example.org"` and `"relay"`, one in each file
- **THEN** each configuration works, and the relay is the host of that name

#### Scenario: A host with the scheme that hanji uses

- **WHEN** a file sets `:relay` to `"wss://relay.example.org"`, and another one to `"WSS://Relay.Example.org"`
- **THEN** both configurations work, and in both the relay is the host `relay.example.org`

#### Scenario: Another scheme, a path or a port

- **WHEN** files set `:relay` to `"ws://relay.example.org"`, `"http://relay.example.org"`, `"https://relay.example.org"`, `"relay.example.org/"`, `"relay.example.org/group"`, `"wss://relay.example.org/other"`, `"relay.example.org:443"` and `"relay.example.org:8443"`, one in each file
- **THEN** loading ends each time with an error of the kind `value` at that string that gives what the option takes

#### Scenario: An address made of numbers

- **WHEN** files set `:relay` to `"192.0.2.1"`, `"[2001:db8::1]"` and `"relay.0x7f"`, one in each file
- **THEN** loading ends each time with an error of the kind `value` at that string

#### Scenario: A name whose last part is a number

- **WHEN** files set `:relay` to `"relay.7"`, `"relay.example.42"` and `"7"`, one in each file
- **THEN** loading ends each time with an error of the kind `value` at that string

#### Scenario: A text that is no name

- **WHEN** files set `:relay` to `""`, `"wss://"`, `"relay example"`, `"relay..example.org"`, `"relay.example.org."`, `"-relay.example.org"`, `"relay-.example.org"`, `"my_relay.example.org"` and `"중계.example.org"`, one in each file
- **THEN** loading ends each time with an error of the kind `value` at that string

#### Scenario: The ends of the lengths

- **WHEN** files set `:relay` to a name whose first part has 63 letters, to one whose first part has 64, to a name of 253 characters and to one of 254, one in each file
- **THEN** the first and the third are taken, and loading ends for the other two with an error of the kind `value`

### Requirement: A key with `global:` is a key of the quick terminal

A key with `global:` before it, as in `(bind-key "global:ctrl+opt+enter" 'toggle-quick-terminal)`, is a key that hanji takes from every app on Windows, as the spec `quick-terminal` says. On macOS it works while a window of hanji has the keyboard, and other apps keep it. It is bound to `toggle-quick-terminal` alone, and with another command it is an error of the kind `value` at that command that names `toggle-quick-terminal`. A press of it does what the operation `(toggle-quick-terminal)` does. It runs no function of the configuration, also where the configuration defines a command of that name, and it waits for no command of the main window.

#### Scenario: The key is bound

- **WHEN** a file holds `(bind-key "global:ctrl+opt+enter" 'toggle-quick-terminal)`
- **THEN** loading accepts it, and a press of `ctrl+opt+enter` in the main window shows the quick terminal, and one in the quick terminal hides it

#### Scenario: Another command

- **WHEN** a file holds `(bind-key "global:ctrl+opt+t" 'new-tab)`
- **THEN** loading ends with an error of the kind `value` at `'new-tab` that names `toggle-quick-terminal`

#### Scenario: The configuration defines the command anew

- **WHEN** a file holds `(define-command 'toggle-quick-terminal (lambda () (open-tab)))` and `(bind-key "global:ctrl+opt+enter" 'toggle-quick-terminal)`, and the person presses that key in another app on Windows or in the main window on macOS
- **THEN** the quick terminal is shown, and no tab opens

#### Scenario: A command of the main window waits

- **GIVEN** a command of the main window that waits for the answer to `(open-tab)`, which the holder gives after 10 seconds
- **WHEN** the person presses a key with `global:` in that time
- **THEN** the quick terminal is shown before the holder answers, and the command goes on after the answer

### Requirement: A key with `global:` and the same key without it are one key

The key after `global:` follows the rules of a key without it, and the two are one key: both in the files of the user are an error of the kind `duplicate`, and `cmd+q` stays with the app.

#### Scenario: The rules of a key

- **WHEN** a file holds `(bind-key "global:a" 'toggle-quick-terminal)`, `(bind-key "global:super+t" 'toggle-quick-terminal)`, `(bind-key "everywhere:cmd+t" 'toggle-quick-terminal)` or `(bind-key "global:cmd+q" 'toggle-quick-terminal)`
- **THEN** loading ends with an error of the kind `value` that says for the first that `cmd`, `ctrl` or `opt` is needed, names `super` and `everywhere:` for the second and the third, and says for the fourth that the app keeps it

#### Scenario: A function key without a modifier

- **WHEN** a file holds `(bind-key "global:f5" 'toggle-quick-terminal)`
- **THEN** `f5` is a key of the quick terminal

#### Scenario: One key with `global:` and without it

- **WHEN** the files of the user hold `(bind-key "global:ctrl+opt+t" 'toggle-quick-terminal)` and `(bind-key "ctrl+opt+t" 'new-tab)`
- **THEN** loading ends with an error of the kind `duplicate` that gives both places

#### Scenario: A default key is bound with `global:`

- **WHEN** a file holds `(bind-key "global:cmd+j" 'toggle-quick-terminal)`, and the person presses `cmd+j` in a main window that shows a tab with a closed drawer
- **THEN** the quick terminal is shown, and the drawer stays closed

#### Scenario: A default key is taken away with `global:`

- **WHEN** a file holds `(unbind-key "global:cmd+t")`
- **THEN** loading accepts it, and `cmd+t` runs no command

### Requirement: Options set the place of the quick terminal

`(set-options! ...)` takes these properties for the quick terminal. What each of them does is in the spec `quick-terminal`.

| Property | Value | In the default configuration |
| --- | --- | --- |
| `:quick-terminal-position` | `:top`, `:bottom`, `:left` or `:right`, the edge of the screen | `:top` |
| `:quick-terminal-size` | a number from 10 to 100, the percentage of the free room that the side away from the edge takes | 40 |
| `:quick-terminal-autohide` | `#t` or `#f`, whether it hides when it loses the keyboard | `#t` |

#### Scenario: Each property

- **WHEN** a file holds `(set-options! :quick-terminal-position :bottom :quick-terminal-size 25 :quick-terminal-autohide #f)`
- **THEN** the quick terminal stands at the bottom with 25 percent of the height, and stays shown when it loses the keyboard

#### Scenario: No file sets them

- **WHEN** a person has no configuration
- **THEN** the three have `:top`, 40 and `#t`

#### Scenario: The other values and the ends of the size

- **WHEN** files set, one in each file, `:quick-terminal-position` to `:top`, `:left` and `:right`, `:quick-terminal-size` to 10, 33.5 and 100, and `:quick-terminal-autohide` to `#t`
- **THEN** loading accepts each, and the option has that value

#### Scenario: A value that a property refuses

- **WHEN** a file sets `:quick-terminal-position` to `:center`, `:quick-terminal-size` to 9 or 101, or `:quick-terminal-autohide` to 1
- **THEN** loading ends with an error at that value that gives what the option takes

### Requirement: A command in the quick terminal sees a window without a tab

In a command that a key in the quick terminal runs, each entry of `(view)` tells of the quick terminal, which is a window of this computer without a tab. `:window`, `:font-size` and `:connection` are its own and not those of the main window, `:device` names this computer, and `:focus` is `:agent`, as in a main window without a tab.

#### Scenario: The view of such a command

- **GIVEN** a main window of 1,200 by 800 points that shows two tabs of 회사 맥 at 14 points and has lost the connection to it, and a quick terminal of 1,600 by 400 points that has the keyboard and draws its text at 20 points, while macOS is dark
- **WHEN** a command that a key in the quick terminal runs calls `(view)`
- **THEN** `:tabs` is the empty list, `:selected` is `#f`, `:focus` is `:agent`, `:window` holds 1600, 400 and `#t`, `:appearance` is `:dark`, `:connection` is `:attached`, `:device` is the name of this computer, `:font-size` is 20 and `:first-file` is `"~/.config/hanji/init.scm"`

### Requirement: A command in the quick terminal acts on the quick terminal

In a command that a key in the quick terminal runs, `(copy)`, `(paste)`, `(scroll-by rows)`, `(scroll-to place)`, `(set-font-size! size)` and `(open-find)` act on the terminal of the quick terminal, also without a tab, `(close-window)` hides the quick terminal, and `(toggle-quick-terminal)`, `(reload-configuration)` and `log-message` do what they do in the main window.

#### Scenario: What acts on the terminal

- **WHEN** commands in the quick terminal call `(paste)`, `(scroll-by -5)`, `(scroll-to :end)`, `(set-font-size! 16)`, `(open-find)` and, with a selection, `(copy)`
- **THEN** each gives `#t` and acts on the quick terminal, and the main window stays as it is

#### Scenario: What hides the quick terminal

- **WHEN** a command in the quick terminal calls `(close-window)`, and in another run `(toggle-quick-terminal)`
- **THEN** each gives `#t` and hides the quick terminal, and the main window stays open

#### Scenario: What does the same as in the main window

- **WHEN** a command in the quick terminal calls `(reload-configuration)` and then `(log-message "from the quick terminal")`
- **THEN** the log has a line with that text, and the configuration is read again after the command has ended

#### Scenario: The quick terminal reads the configuration again for both windows

- **WHEN** a command in the quick terminal calls `(reload-configuration)`
- **THEN** the main window and the quick terminal each read the files of the configuration again

### Requirement: An operation that needs the main window is refused in the quick terminal

In a command that a key in the quick terminal runs, each operation on tabs and on the app that the requirement "A command in the quick terminal acts on the quick terminal" does not name is refused with the reason `quick-terminal`, whose text is in the spec `quick-terminal`.

#### Scenario: Each operation that needs the main window

- **GIVEN** a main window with two tabs that shows the second
- **WHEN** commands in the quick terminal call `(open-tab)`, `(close-tab 1)`, `(move-tab 1 2)`, `(name-tab 1 "review")`, `(open-drawer 1)`, `(close-drawer 1)`, `(send-text 1 :agent "ls")`, `(select-tab 1)`, `(focus :drawer)`, `(edit-name 1)`, `(open-settings)`, `(close-settings)`, `(show-menu (list (list "새 탭" 'new-tab)))`, `(used-folders)`, `(choose-folder "폴더를 골라 주세요" 'open-tab-in)`, `(choose-font 'use-font-family)`, `(save-option :font-size 16)`, `(start-in "~/")`, `(edit-configuration)` and `(open-tab-in-configuration)`
- **THEN** each call gives a refusal with the reason `quick-terminal`, the holder gets no request and no input, no menu, no panel and no app opens, no file is written, and the main window stays as it is

### Requirement: A value that a command sets holds in the window of that command

A value of `define-value` that a command sets holds in the window in which the command runs, the main window or the quick terminal, and in no other.

#### Scenario: A value that the quick terminal sets

- **GIVEN** a configuration with `(define-value 'wide #f)`
- **WHEN** a command in the quick terminal calls `(set-value! 'wide #t)`
- **THEN** `(value 'wide)` is `#t` in the quick terminal and `#f` in the main window

#### Scenario: A value that the main window sets

- **GIVEN** a configuration with `(define-value 'wide #f)`
- **WHEN** a command in the main window calls `(set-value! 'wide #t)`
- **THEN** `(value 'wide)` is `#t` in the main window and `#f` in the quick terminal

### Requirement: The app places the first start

The app shows the part `:first-start` in the place of the whole window while the first start of the spec `first-start` stands. Apart from the check of a configuration it builds the part only while it is shown.

#### Scenario: The user writes a first start

- **WHEN** the files of the user define the part `:first-start` with one that returns `(text "어디서 시작할까요?")`, and no folder is chosen
- **THEN** the window shows that text and nothing else

#### Scenario: The first start does not stand

- **WHEN** a folder is chosen, and the name of a tab changes
- **THEN** the part `:first-start` is not built

### Requirement: The part `:first-start` gets the folders that are offered

The function of the part `:first-start` takes the view and a list of the folders that the spec `first-start` offers, as strings, in their order, a folder in the home folder as one that starts with `~/` and the home folder itself as `~/`.

#### Scenario: The list of the folders

- **WHEN** tabs were opened in `~/shop` and then in `/usr/share`, no folder is chosen, and the app starts
- **THEN** the function of `:first-start` gets the view, whose `:tabs` are the two tabs, and `("/usr/share" "~/shop" "~/")`

### Requirement: `start-in` keeps the folder in which Claude starts

`(start-in folder)` keeps the folder for `:new-tab-folder` as `save-option` does, and gives what it gives. When that is a refusal, the first start does not stand again before the app is started again, and, when the holder has no tab, one opens in the folder. A folder that `:new-tab-folder` does not take is the error that `set-options!` gives for it.

#### Scenario: The folder is kept

- **WHEN** a command calls `(start-in "~/shop")` while the first start stands over a holder without a tab
- **THEN** the call gives `#t`, `settings.scm` holds `(set-options! :new-tab-folder "~/shop")`, and one tab opens, in `~/shop`

#### Scenario: The folder cannot be kept

- **WHEN** a command calls `(start-in "~/shop")` while the first start stands and the folder of the configuration cannot be written to, once without a tab and once with one
- **THEN** each call gives a refusal with the reason `not-saved` and the first start goes, and a tab opens in `~/shop` in the first case and none in the second
- **AND** the first start does not come back when the files are read again

#### Scenario: The first start does not stand

- **WHEN** a command calls `(start-in "~/shop")` while the window shows a tab and `settings.scm` sets the folder `~/`
- **THEN** the call gives `#t`, `settings.scm` sets `~/shop`, and no tab opens

#### Scenario: A folder that the option does not take

- **WHEN** a command calls `(start-in 3)`
- **THEN** the command ends with the error that `set-options!` gives for it, and no file changes

### Requirement: `key-of` gives the key that runs a command

`(key-of 'command)` gives the key that the menu bar shows for the command, given without a value, as the spec `window` says of an item of the menu `탭`, as a string in the form of the menus of the system: on macOS the signs of the held keys and the key, on Windows their names joined by `+`. For `open-settings` without a key of the configuration it gives the key of the item `설정…`, as long as that item shows one. When there is no key it gives `""`. The name of a command that does not exist is the error that `:on-click` gives.

#### Scenario: Keys with each held key

- **WHEN** `init.scm` binds `cmd+n`, and in other cases `cmd+shift+n`, `ctrl+n`, `ctrl+opt+n` and `ctrl+space`, to `new-tab`, and a part calls `(key-of 'new-tab)`
- **THEN** it gives `"⌘N"`, `"⇧⌘N"`, `"⌃N"`, `"⌃⌥N"` and `"⌃Space"` on macOS

#### Scenario: The same on Windows

- **WHEN** the part runs on Windows with `cmd+n`, `ctrl+opt+n` and `ctrl+space`
- **THEN** it gives `"Ctrl+Shift+N"`, `"Ctrl+Alt+N"` and `"Ctrl+Space"`

#### Scenario: The key of the settings

- **WHEN** a part calls `(key-of 'open-settings)` without a configuration of the user, with an `init.scm` that binds `cmd+;` to `open-settings`, and with one that binds `cmd+,` to `new-tab`
- **THEN** it gives `"⌘,"`, `"⌘;"` and `""` on macOS

#### Scenario: A command without a key, and a name without a command

- **WHEN** a part calls `(key-of 'choose-tab-folder)`, which no key runs, and another `(key-of 'nwe-tab)`
- **THEN** the first gives `""`, and the building of the second ends with the error that `:on-click` gives for `nwe-tab`

#### Scenario: A key that gives its command a value

- **WHEN** `init.scm` binds `cmd+y` to `open-tab-in` with `~/shop` alone, and a part calls `(key-of 'open-tab-in)`
- **THEN** it gives `""`

#### Scenario: Another key comes into force

- **WHEN** the agent list shows `⌘T` beside `새 탭`, and the user saves an `init.scm` that binds `cmd+n` to `new-tab`
- **THEN** the list shows `⌘N` there, and so does the menu

### Requirement: The settings hold at most one sample

The tree of the part `:settings`, and that of an example, holds `(terminal-sample)` at most once. A second one is an error of the kind `value` that says how many there are. A tree without one is no error, and the app draws no sample then.

#### Scenario: Two samples

- **WHEN** the part `:settings` returns a column with `(terminal-sample)` twice, or the function of an example does
- **THEN** its building ends with an error of the kind `value` that says that `(terminal-sample)` stands 2 times

#### Scenario: Settings without a sample

- **WHEN** a file of the person sets the part `:settings` to a function that returns a text alone, and the settings are opened
- **THEN** the settings show the text, no sample is drawn, and no notice is shown
- **AND** an example that holds no sample is built without an error

### Requirement: The part `:command-palette` gets a table of the commands

The function of the part `:command-palette` takes the view and a table with `:text`, the text of the field with what is being composed in it, a string, `:commands`, a list with one table for each command of the list of the spec `command-palette`, in its order, `:expression`, which is `#t` while the field holds an expression of the spec `expressions` and else `#f`, and `:answer`, which is `#f` while no answer stands under the field. `:commands` is empty while the field holds an expression.

| Name in the table of a command | Value |
| --- | --- |
| `:name` | the name of the command, a symbol |
| `:title` | its title, or its name when it has none, a string |
| `:chosen` | `#t` for the chosen one, `#f` for each other |

| Name in the table of an answer | Value |
| --- | --- |
| `:sentence` | the sentence of an error or of a refusal, a string, or `#f` for a value |
| `:lines` | a list of strings, the lines of the value, or those that stand under the sentence of an error, and an empty list where nothing stands under it |

#### Scenario: The table of an open palette

- **WHEN** the user opens the palette without a configuration, and then types `글자`, whose second syllable is still composed, and presses the arrow down
- **THEN** the function gets a table with `:text` `""` and 19 commands, the first with `:name` `new-tab`, `:title` `"새 탭"` and `:chosen` `#t`, and at the end one with `:text` `"글자"` and two commands, `make-font-smaller` with `:chosen` `#f` and `make-font-larger` with `#t`

#### Scenario: A command without a title, and no command

- **WHEN** a file of the user defines `tidy` without a title, and the user types `tidy`, and then `zzz`
- **THEN** the function gets a list of one table with `:name` `tidy` and `:title` `"tidy"`, and then an empty list, each with `:expression` `#f` and `:answer` `#f`

#### Scenario: An expression and its answers

- **WHEN** the user types `(iota 40)`, presses Return, and then runs `(length 3)`, `(slect-tab 2)` and `(close-tab 99)`
- **THEN** the function gets an empty `:commands` and `:expression` `#t` each time, with `:answer` `#f` before the first Return, then a table with `:sentence` `#f` and `:lines` with two strings, then one with the sentence of the error and three strings, then one with a sentence and one string, and then one with a sentence and an empty `:lines`

### Requirement: The app places the command palette

The app shows the part `:command-palette` at the place that the spec `command-palette` gives while the palette is open. Apart from the check of a configuration it builds the part only while it is shown. A click on a node of the part closes the palette and then runs the command of the node with its values.

#### Scenario: The user writes a palette

- **WHEN** the files of the user define the part `:command-palette` with one that returns a column of 300 points with the place of the field and under it the text `명령`, and the user opens the palette
- **THEN** it stands 300 points wide in the middle of the width of the window, 72 points under its upper edge and as high as that column

#### Scenario: A click with a value

- **WHEN** a node of the part `:command-palette` of the user has `:on-click '(select-tab-at 2)`, and the user clicks it with two tabs
- **THEN** the palette is gone, and the second tab is shown

#### Scenario: The palette is not open

- **WHEN** the name of a tab changes while the palette is not open
- **THEN** the part `:command-palette` is not built

### Requirement: The command palette holds the place of its field once

The tree of the part `:command-palette` holds one text with `:find-field #t`, in whose rectangle the app draws the field with the size, the colour and the font of that text. Another count is an error of the kind `value`.

#### Scenario: A palette without the place

- **WHEN** the part `:command-palette` of the user returns a column without such a text, and in another case one with two
- **THEN** its building ends with an error of the kind `value` that names `:find-field`

#### Scenario: The look of the field of a palette

- **WHEN** the part `:command-palette` of the user holds `(text :find-field #t :size 20 :color "#ff0000" :font :terminal "")`, and the user opens the palette and types `a`
- **THEN** the field shows `a` at 20 points in red in the font of the terminals

### Requirement: An empty field shows the string of its text

While the field of the command palette or of the find bar holds nothing, not even a letter that is being composed, the app draws the string of the text with `:find-field #t` in its place, with the cursor before it.

#### Scenario: The words of an empty field

- **WHEN** the part `:command-palette` of the user, and in another case the part `:find-bar`, gives that text the string `무엇을 할까요?`, and the user opens it, types `a` and deletes it
- **THEN** the place shows those words with the cursor before them, then `a` alone, and then those words again

#### Scenario: A letter that is being composed

- **WHEN** the user opens the palette without a configuration and types `ㅇ` with the Korean input method
- **THEN** the place shows `ㅇ` alone, without `명령 이름이나 (식)`

### Requirement: `open-command-palette` opens the command palette

`(open-command-palette)` opens the command palette and gives `#t`. When the palette is open, or the key, the click or the item of the menu that ran the command has just closed it, the call leaves it closed and gives `#t`. Where the spec `command-palette` says that the palette does not open, the call gives `#f`. In a command that a key in the quick terminal runs it is refused with the reason `quick-terminal`. The command `open-command-palette` of the default configuration calls it and has no title.

#### Scenario: A command of the user opens the palette

- **WHEN** a command calls `(open-command-palette)`, and a later one calls it again
- **THEN** each call gives `#t`, and the palette is open after the first and gone after the second

#### Scenario: The palette does not open

- **WHEN** a command calls `show-menu` with an entry and then `(open-command-palette)`, and in other cases a command calls it while a folder panel, a question, the panel of the computers or the first start stands
- **THEN** the call gives `#f`, what stands there stays, and no palette is open

#### Scenario: The quick terminal

- **WHEN** a command that a key in the quick terminal runs calls `(open-command-palette)`
- **THEN** the call gives a refusal with the reason `quick-terminal`
