# Examples follow the tokens of their size

## Why

An example of a component is declared with a width and a height, and the component fills them. The examples of the rows are declared with 46, the number that the token `size-row` holds too, and those of the agent list with 240, the number of `size-list`. When one of the two tokens is changed, the window changes and these examples do not: a row that is higher in `창/탭 여럿` stays 46 points high in `목록의 줄/오류`. Who changes a token and looks at the examples sees the old size there.

## What Changes

- The 11 examples of `목록의 줄` and the 6 of `설정의 줄` take their height from `size-row`.
- The 3 examples of `에이전트 목록` take their width from `size-list`.

With the tokens as committed each example has the size that it had. The app does not change: it builds no example.

## What speaks against it

- The size of these examples is no longer read in `examples.scm` alone. The table of the spec `components` still gives it.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `components`: one requirement is added.
