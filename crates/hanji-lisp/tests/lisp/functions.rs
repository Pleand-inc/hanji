use hanji_lisp::{Group, Kind};

use crate::host::{check_values, ending_of, failure_of, kind_of, language, value_of};

const FIRST_NAME_OF_THE_APP: &str = "define-command";

const ROWS: &[(&str, &str)] = &[
    ("(+ 1 2 3)", "6"),
    ("(+)", "0"),
    ("(+ 1 0.5)", "1.5"),
    ("(- 3 4 5)", "-6"),
    ("(- 3)", "-3"),
    ("(* 2 3 4)", "24"),
    ("(*)", "1"),
    ("(/ 6 3)", "2"),
    ("(/ 1 4)", "0.25"),
    ("(/ 2)", "0.5"),
    ("(/ 3 4 5)", "0.15"),
    ("(quotient 7 2)", "3"),
    ("(quotient -7 2)", "-3"),
    ("(quotient 7.0 2)", "3.0"),
    ("(remainder 13 -4)", "1"),
    ("(remainder -13 4)", "-1"),
    ("(modulo -13 4)", "3"),
    ("(modulo 13 -4)", "-3"),
    ("(modulo 13 4)", "1"),
    ("(modulo -12 4)", "0"),
    ("(modulo 13.0 4)", "1.0"),
    ("(abs -7)", "7"),
    ("(abs -7.5)", "7.5"),
    ("(min 3 1 2)", "1"),
    ("(min 3 1.0)", "1.0"),
    ("(min 1 3.0)", "1.0"),
    ("(max 3 4)", "4"),
    ("(max 3.9 4)", "4.0"),
    ("(max 1 2.5 2)", "2.5"),
    ("(floor -4.3)", "-5.0"),
    ("(floor 3)", "3"),
    ("(ceiling -4.3)", "-4.0"),
    ("(ceiling 3.5)", "4.0"),
    ("(round -4.3)", "-4.0"),
    ("(round 3.5)", "4.0"),
    ("(round 2.5)", "2.0"),
    ("(truncate -4.3)", "-4.0"),
    ("(truncate 3.7)", "3.0"),
    ("(= 1 1.0 1)", "#t"),
    ("(= 1 1 2)", "#f"),
    ("(= 9007199254740992.0 9007199254740993)", "#f"),
    ("(< 9007199254740992.0 9007199254740993)", "#t"),
    ("(> 9007199254740993 9007199254740992.0)", "#t"),
    ("(< 1 2 3)", "#t"),
    ("(< 1 3 2)", "#f"),
    ("(< 1 1)", "#f"),
    ("(> 3 2 1)", "#t"),
    ("(> 1 1)", "#f"),
    ("(<= 1 1 2)", "#t"),
    ("(<= 2 1)", "#f"),
    ("(>= 2 2 1)", "#t"),
    ("(>= 1 2)", "#f"),
    ("(zero? 0.0)", "#t"),
    ("(zero? 1)", "#f"),
    ("(positive? 0.5)", "#t"),
    ("(positive? 0)", "#f"),
    ("(negative? -1)", "#t"),
    ("(negative? 0)", "#f"),
    ("(even? 0)", "#t"),
    ("(even? -3)", "#f"),
    ("(even? 4.0)", "#t"),
    ("(odd? 3)", "#t"),
    ("(odd? 4)", "#f"),
    ("(number? 1.5)", "#t"),
    ("(number? \"1\")", "#f"),
    ("(integer? 3.0)", "#t"),
    ("(integer? 3.5)", "#f"),
    ("(integer? 'a)", "#f"),
    ("(number->string 100)", "\"100\""),
    ("(number->string 0.5)", "\"0.5\""),
    ("(string->number \"100\")", "100"),
    ("(string->number \"1e2\")", "100.0"),
    ("(string->number \"one\")", "#f"),
    ("(not 3)", "#f"),
    ("(not #f)", "#t"),
    ("(boolean? #f)", "#t"),
    ("(boolean? '())", "#f"),
    ("(eq? 'a 'a)", "#t"),
    ("(eq? (list 'a) (list 'a))", "#f"),
    ("(let ((x '(a))) (eq? x x))", "#t"),
    ("(eq? '() '())", "#t"),
    ("(eqv? 2 2)", "#t"),
    ("(eqv? 2 2.0)", "#f"),
    ("(eqv? 0.0 -0.0)", "#f"),
    ("(eqv? 100000000 100000000)", "#t"),
    ("(equal? '(a (b) c) '(a (b) c))", "#t"),
    ("(equal? \"abc\" \"abc\")", "#t"),
    ("(equal? \"abc\" \"abd\")", "#f"),
    ("(equal? 2 2.0)", "#f"),
    ("(equal? '(1 2) '(1 2 3))", "#f"),
    ("(equal? (table :a 1 :b 2) (table :b 2 :a 1))", "#t"),
    ("(equal? (table :a 1) (table :a 2))", "#f"),
    ("(equal? (table :a 1) (table :b 1))", "#f"),
    ("(equal? (table :a 1) (table :a 1 :b 2))", "#f"),
    ("(cons 'a '(b c))", "(a b c)"),
    ("(cdr (cons 'a 3))", "3"),
    ("(car '(a b c))", "a"),
    ("(car '((a) b))", "(a)"),
    ("(cdr '((a) b c d))", "(b c d)"),
    ("(cdr '(1))", "()"),
    ("(cadr '(1 2 3))", "2"),
    ("(cadr '(1 (2)))", "(2)"),
    ("(cddr '(1 2 3))", "(3)"),
    ("(cddr '(1 2))", "()"),
    ("(caddr '(1 2 3))", "3"),
    ("(caddr '(1 2 (3) 4))", "(3)"),
    ("(list 'a (+ 3 4) 'c)", "(a 7 c)"),
    ("(list)", "()"),
    ("(append '(x) '(y))", "(x y)"),
    ("(append '(a (b)) '((c)) '(d))", "(a (b) (c) d)"),
    ("(append)", "()"),
    ("(append '() 'a)", "a"),
    ("(reverse '(a b c))", "(c b a)"),
    ("(reverse '(a (b c) d))", "(d (b c) a)"),
    ("(length '(a (b) (c d e)))", "3"),
    ("(length '())", "0"),
    ("(list-ref '(a b c d) 2)", "c"),
    ("(list-ref '(a) 0)", "a"),
    ("(list-tail '(a b c) 1)", "(b c)"),
    ("(list-tail '(a) 1)", "()"),
    ("(memq 'c '(a b c d e))", "(c d e)"),
    ("(memq (list 'a) '(b (a) c))", "#f"),
    ("(member (list 'a) '(b (a) c))", "((a) c)"),
    ("(member 2.0 '(1 2))", "#f"),
    ("(assq 'b '((a 1) (b 2)))", "(b 2)"),
    ("(assq (list 'a) '(((a)) ((b))))", "#f"),
    ("(assoc (list 'a) '(((a)) ((b))))", "((a))"),
    ("(assoc \"d\" '((\"a\" 1)))", "#f"),
    ("(null? '())", "#t"),
    ("(null? '(1))", "#f"),
    ("(pair? '(a b c))", "#t"),
    ("(pair? '())", "#f"),
    ("(list? '(a b c))", "#t"),
    ("(list? '(a . b))", "#f"),
    ("(list? 1)", "#f"),
    ("(map cadr '((a b) (d e) (g h)))", "(b e h)"),
    ("(map + '(1 2 3) '(10 20))", "(11 22)"),
    ("(map (lambda (n) (* n n)) '(1 2 3))", "(1 4 9)"),
    ("(for-each abs '(1 2))", "#f"),
    ("(for-each + '(1) '(2))", "#f"),
    ("(filter even? '(1 2 3 4))", "(2 4)"),
    ("(filter even? '(1 3))", "()"),
    ("(fold cons '() '(1 2))", "(2 1)"),
    ("(fold - 0 '(1 2 3))", "2"),
    ("(fold-right cons '() '(1 2))", "(1 2)"),
    ("(fold-right - 0 '(1 2 3))", "2"),
    ("(fold-right list 0 '(1 2))", "(1 (2 0))"),
    ("(find even? '(1 2 4))", "2"),
    ("(find even? '(1 3))", "#f"),
    ("(any even? '(1 3))", "#f"),
    ("(any (lambda (n) (and (even? n) (* n 10))) '(1 2 4))", "20"),
    ("(every even? '())", "#t"),
    ("(every even? '(2 3))", "#f"),
    ("(every (lambda (n) (* n 10)) '(1 2))", "20"),
    ("(iota 3)", "(0 1 2)"),
    ("(iota 3 1)", "(1 2 3)"),
    ("(iota 3 1 2)", "(1 3 5)"),
    ("(iota 0)", "()"),
    ("(sort '(2 3 1) <)", "(1 2 3)"),
    ("(sort '(5 4 3 2 1 0 7 6) >)", "(7 6 5 4 3 2 1 0)"),
    ("(sort '(\"b\" \"a\") string<?)", "(\"a\" \"b\")"),
    ("(sort '() <)", "()"),
    ("(sort '(1) <)", "(1)"),
    ("(string? \"a\")", "#t"),
    ("(string? 'a)", "#f"),
    ("(string-length \"abc\")", "3"),
    ("(string-length \"\")", "0"),
    ("(substring \"abcde\" 1 3)", "\"bc\""),
    ("(substring \"abc\" 0 3)", "\"abc\""),
    ("(substring \"abc\" 3 3)", "\"\""),
    ("(string-append \"a\" \"bc\" \"\")", "\"abc\""),
    ("(string-append)", "\"\""),
    ("(string=? \"a\" \"a\" \"a\")", "#t"),
    ("(string=? \"a\" \"b\")", "#f"),
    ("(string<? \"a\" \"b\" \"c\")", "#t"),
    ("(string<? \"a\" \"a\")", "#f"),
    ("(string-upcase \"aBc1\")", "\"ABC1\""),
    ("(string-upcase \"ß\")", "\"SS\""),
    ("(string-downcase \"aBC1\")", "\"abc1\""),
    ("(string-downcase \"\")", "\"\""),
    ("(string-contains \"a tab\" \"tab\")", "2"),
    ("(string-contains \"한 tab\" \"tab\")", "2"),
    ("(string-contains \"a\" \"b\")", "#f"),
    ("(string-prefix? \"a\" \"ab\")", "#t"),
    ("(string-prefix? \"b\" \"ab\")", "#f"),
    ("(string-suffix? \"b\" \"ab\")", "#t"),
    ("(string-suffix? \"a\" \"ab\")", "#f"),
    ("(string-join '(\"a\" \"b\") \"-\")", "\"a-b\""),
    ("(string-join '() \"-\")", "\"\""),
    ("(string-split \"a--b\" \"-\")", "(\"a\" \"\" \"b\")"),
    ("(string-split \"\" \"-\")", "(\"\")"),
    ("(string-split \"a, b\" \", \")", "(\"a\" \"b\")"),
    ("(string-trim \" a b \")", "\"a b\""),
    ("(string-trim \"\\t\\na\\n\")", "\"a\""),
    ("(symbol? 'a)", "#t"),
    ("(symbol? \"a\")", "#f"),
    ("(symbol->string 'flying-fish)", "\"flying-fish\""),
    ("(symbol->string ':a)", "\":a\""),
    ("(table)", "(table)"),
    ("(table :a 1 :b '(2))", "(table :a 1 :b (2))"),
    ("(table? (table))", "#t"),
    ("(table? '())", "#f"),
    ("(get (table :a 1) :a)", "1"),
    ("(get (table :a 1) :b 0)", "0"),
    ("(get (table :a #f) :a 0)", "#f"),
    ("(put (table) :a 1)", "(table :a 1)"),
    ("(put (table :a 1 :b 2) :a 3)", "(table :a 3 :b 2)"),
    ("(has? (table :a #f) :a)", "#t"),
    ("(has? (table :a #f) :b)", "#f"),
    ("(keys (put (put (table :b 1) :a 2) :b 3))", "(:b :a)"),
    ("(keys (table))", "()"),
    ("(procedure? car)", "#t"),
    ("(procedure? (lambda () 1))", "#t"),
    ("(procedure? open-tab)", "#t"),
    ("(procedure? 'car)", "#f"),
    ("(apply + (list 3 4))", "7"),
    ("(apply + 1 2 '(3))", "6"),
    ("(apply list '())", "()"),
    ("(guard (e (#t (error-kind e))) (error \"a\"))", "raised"),
    ("(guard (e (#t (error-object? e))) (error \"a\" 1))", "#t"),
    ("(guard (e (#t (list e))) (raise 'a))", "(a)"),
    ("(guard (e (#t (error-object? e))) (raise 'a))", "#f"),
    (
        "(guard (e (#t (error-object-message e))) (error \"no tab\" 3))",
        "\"no tab\"",
    ),
    (
        "(guard (e (#t (string? (error-object-message e)))) (car '()))",
        "#t",
    ),
    (
        "(guard (e (#t (error-object-irritants e))) (error \"no tab\" 3 \"a\"))",
        "(3 \"a\")",
    ),
    (
        "(guard (e (#t (error-object-irritants e))) (car '()))",
        "()",
    ),
    ("(guard (e (#t (error-kind e))) (car '()))", "type"),
    ("(refused? #f)", "#f"),
    ("(refused? '())", "#f"),
    ("(refused? 'no-such-tab)", "#f"),
];

#[test]
fn each_function_gives_the_result_that_stands_beside_the_expression() {
    check_values(ROWS);
}

#[test]
fn the_expressions_hold_at_least_two_calls_of_each_function_of_the_language() {
    let language = language();
    let functions = language
        .names()
        .iter()
        .skip_while(|described| described.name != "+")
        .take_while(|described| described.name != FIRST_NAME_OF_THE_APP)
        .filter(|described| described.name != "refusal-reason");
    let mut counted = 0;
    for described in functions {
        let ways = [
            format!("({} ", described.name),
            format!("({})", described.name),
        ];
        let calls = ROWS
            .iter()
            .filter(|(expression, _)| ways.iter().any(|way| expression.contains(way)))
            .count();

        assert!(calls >= 2, "{} has {calls} expressions", described.name);
        assert_eq!(described.allowed, Group::Everywhere, "{}", described.name);
        counted += 1;
    }

    assert_eq!(counted, 93);
}

#[test]
fn a_function_of_scheme_that_is_not_offered_is_an_unknown_name() {
    let failure = failure_of("(string-copy \"a\")");

    assert_eq!(failure.kind, Kind::UnknownName);
    assert_eq!(failure.place.column, 2);
}

#[test]
fn no_function_changes_the_list_or_the_table_that_it_is_given() {
    check_values(&[
        (
            "(let ((names '(\"b\" \"a\"))) (list (sort names string<?) (reverse names) (append names names) names))",
            "((\"a\" \"b\") (\"a\" \"b\") (\"b\" \"a\" \"b\" \"a\") (\"b\" \"a\"))",
        ),
        (
            "(let ((t (table :a 1))) (list (get (put t :a 2) :a) (get t :a)))",
            "(2 1)",
        ),
    ]);
}

#[test]
fn elements_that_the_order_does_not_tell_apart_keep_their_order() {
    check_values(&[
        (
            "(map cadr (sort '((working A) (blocked B) (idle C) (blocked D) (idle E)) (lambda (a b) (and (eq? (car a) 'blocked) (not (eq? (car b) 'blocked))))))",
            "(B D A C E)",
        ),
        (
            "(map cadr (sort '((blocked A) (idle B) (blocked C)) (lambda (a b) (and (eq? (car a) 'blocked) (not (eq? (car b) 'blocked))))))",
            "(A C B)",
        ),
    ]);
}

#[test]
fn a_string_is_counted_and_cut_in_unicode_scalar_values() {
    check_values(&[
        ("(string-length \"한지\")", "2"),
        ("(substring \"한지\" 0 1)", "\"한\""),
        ("(string-length \"\\x1F600;\")", "1"),
        ("(string-length \"e\\x301;\")", "2"),
    ]);
}

#[test]
fn an_argument_out_of_range_is_an_error_of_the_kind_value() {
    let rows = [
        "(list-ref '(1 2) 5)",
        "(list-ref '(1 2) 2)",
        "(list-ref '(1 2) -1)",
        "(list-tail '(1 2) 3)",
        "(list-tail '(1 2) -1)",
        "(substring \"ab\" 1 9)",
        "(substring \"ab\" 3 3)",
        "(substring \"ab\" 2 1)",
        "(substring \"ab\" -1 1)",
        "(string-split \"ab\" \"\")",
        "(iota -1)",
    ];
    for body in rows {
        assert_eq!(kind_of(body), Kind::Value, "{body}");
    }
}

#[test]
fn an_argument_of_another_kind_is_an_error_that_names_it() {
    let failure = ending_of("(string-append \"a\" 1)").failure();

    assert_eq!(failure.kind, Kind::Type);
    assert!(failure.message.contains("the second argument"), "{failure}");
    assert_eq!(failure.expected, "a string");
    assert_eq!(failure.found, "the integer 1");
}

#[test]
fn each_function_refuses_a_value_of_another_kind() {
    let rows = [
        "(+ 1 \"2\")",
        "(- \"2\")",
        "(- 1 \"2\")",
        "(* 'a)",
        "(/ 'a 1)",
        "(/ 'a)",
        "(quotient 7.5 2)",
        "(remainder 7 2.5)",
        "(modulo 'a 2)",
        "(abs 'a)",
        "(min 1 'a)",
        "(max 'a)",
        "(floor 'a)",
        "(= 1 'a)",
        "(< 'a 1)",
        "(zero? 'a)",
        "(even? 1.5)",
        "(odd? 'a)",
        "(number->string 'a)",
        "(string->number 1)",
        "(car '())",
        "(cdr 1)",
        "(cadr '(1))",
        "(caddr '(1 2))",
        "(append '(1 . 2) '(3))",
        "(append 1 '(3))",
        "(reverse 1)",
        "(length '(1 . 2))",
        "(list-ref 1 0)",
        "(list-ref '(1) 'a)",
        "(list-tail '(1) 1.0)",
        "(memq 'a 1)",
        "(member 'a '(b . c))",
        "(assq 'a '(a))",
        "(assoc 'a 1)",
        "(map 1 '(1))",
        "(map abs 1)",
        "(map abs '(1 . 2))",
        "(fold + 0 1)",
        "(fold-right + 0 1)",
        "(filter abs 1)",
        "(iota 'a)",
        "(iota 1 'a)",
        "(iota 1 0 'a)",
        "(iota 1.0)",
        "(sort 1 <)",
        "(sort '(1 2) 1)",
        "(string-length 1)",
        "(substring 1 0 0)",
        "(substring \"a\" 'a 1)",
        "(substring \"a\" 0 1.0)",
        "(string=? \"a\" 1)",
        "(string<? 1 \"a\")",
        "(string-upcase 1)",
        "(string-downcase 1)",
        "(string-contains \"a\" 1)",
        "(string-contains 1 \"a\")",
        "(string-prefix? 1 \"a\")",
        "(string-suffix? \"a\" 1)",
        "(string-join '(1) \"a\")",
        "(string-join '(\"a\") 1)",
        "(string-split 1 \"a\")",
        "(string-split \"a\" 1)",
        "(string-trim 1)",
        "(symbol->string \"a\")",
        "(table \"a\" 1)",
        "(table 'a 1)",
        "(get 1 :a)",
        "(get (table) 'a)",
        "(put (table) 3 \"x\")",
        "(put 1 :a 1)",
        "(has? 1 :a)",
        "(has? (table) 1)",
        "(keys '())",
        "(apply 1 '())",
        "(apply + 1)",
        "(error 'a)",
        "(error-object-message 1)",
        "(error-object-irritants 1)",
        "(error-kind 1)",
        "(refusal-reason 'no-such-tab)",
        "(1 2)",
        "(\"a\")",
    ];
    for body in rows {
        assert_eq!(kind_of(body), Kind::Type, "{body}");
    }
}

#[test]
fn the_case_of_a_text_of_any_script_changes_as_unicode_says() {
    for text in [
        "Tab 12, aBc",
        "Straße ŉ ﬁn ǰ",
        "İstanbul ışık Iğdır",
        "Σίσυφος ΐ ᾳ Ὀδυσσεύς",
        "Привет МИР",
        "Հայերեն և",
        "ქართული ᲥᲐᲠᲗᲣᲚᲘ",
        "ᏣᎳᎩ ꮳꮃꭹ",
        "𐐀𐐨 ǅ Ⅷ ⓐ",
        "한지 漢字 かな 🙂",
        "",
    ] {
        assert_eq!(
            value_of(&format!("(string-upcase \"{text}\")")),
            format!("\"{}\"", text.to_uppercase())
        );
        assert_eq!(
            value_of(&format!("(string-downcase \"{text}\")")),
            format!("\"{}\"", text.to_lowercase())
        );
    }
}

#[test]
fn a_capital_sigma_becomes_the_same_small_letter_at_the_end_of_a_word_too() {
    assert_eq!(value_of("(string-downcase \"ΟΔΟΣ ΣΑΣ\")"), "\"οδοσ σασ\"");
}

#[test]
fn a_name_of_a_table_is_a_symbol_with_a_colon() {
    for body in [
        "(put (table) 3 \"x\")",
        "(table \"a\" 1)",
        "(table 'a 1)",
        "(get (table :a 1) 'a)",
        "(has? (table :a 1) 'a)",
    ] {
        let failure = ending_of(body).failure();

        assert_eq!(failure.kind, Kind::Type, "{body}");
        assert!(
            failure.expected.contains("a symbol with a colon"),
            "{failure}"
        );
    }
}

#[test]
fn a_name_that_stands_twice_in_a_table_is_an_error_that_names_it() {
    let failure = ending_of("(table :a 1 :a 2)").failure();

    assert_eq!(failure.kind, Kind::Value);
    assert!(failure.found.contains(":a"), "{failure}");
}

#[test]
fn a_name_that_a_table_lacks_is_answered_with_its_names() {
    let failure = ending_of("(let ((tab (table :id 1 :name \"a\"))) (get tab :nmae))").failure();

    assert_eq!(failure.kind, Kind::Value);
    assert_eq!(failure.expected, "one of :id, :name");
    assert_eq!(failure.found, ":nmae");
}

#[test]
fn a_function_of_the_language_that_calls_one_of_the_file_goes_on_after_it() {
    assert_eq!(
        value_of("(let ((n 10)) (list (map (lambda (x) (+ x n)) '(1 2)) n))"),
        "((11 12) 10)"
    );
}
