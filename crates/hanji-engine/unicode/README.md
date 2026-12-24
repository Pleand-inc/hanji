# The files of Unicode

`18.0.0/` holds six files of the Unicode Character Database, unchanged, from `https://www.unicode.org/Public/18.0.0/ucd/`. Their licence is `LICENSE`, and it covers the tables made from them, `../src/unicode/tables.rs`, too.

`make-tables.ts` makes the tables from five of the files. The sixth, `GraphemeBreakTest.txt`, is read by the tests.

```sh
node crates/hanji-engine/unicode/make-tables.ts
```
