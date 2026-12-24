# The cases

The tests of `hanji-trust` and those of the relay read both files.

- `members.txt` holds groups of statements with the members that follow from them.
- `wycheproof.txt` holds signatures of P-256 with SHA-256 from [Wycheproof](https://github.com/C2SP/wycheproof), which is under the Apache License 2.0. A line is a key, a text and a signature in hexadecimal digits, and `yes` when the signature holds.

`wycheproof.txt` was made from the 386 cases in `src/test_vectors/data/wycheproof.blb` of the crate `p256` 0.14.0. There a signature is written in DER, and here as the 64 bytes that hanji reads. The 168 cases whose signature is no strict DER, or holds a negative number or one longer than 32 bytes, have no such form and are left out. None of them holds.
