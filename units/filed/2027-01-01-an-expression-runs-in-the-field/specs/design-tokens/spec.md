## MODIFIED Requirements

### Requirement: A colour of text can be read on each background that it names

For each token of `color-text-`, each background that its entry names and each appearance, the contrast of the colour against the background, as WCAG 2 defines it, is 4.5 to 1 or more, without rounding. The check of the tokens fails on a lower ratio and names the two tokens, the appearance and the ratio.

#### Scenario: Each pair as committed

- **WHEN** the contrast of each of the six colours of text against each background that it names is computed for each appearance
- **THEN** each of the 50 ratios is 4.5 or more

#### Scenario: A ratio that is too low

- **WHEN** the check of the tokens runs with `color-text-quiet` as `#8a8a90` in the light appearance, whose ratio on `color-background-shown` is under 4.5
- **THEN** it fails and names `color-text-quiet`, `color-background-shown`, the light appearance and the ratio

#### Scenario: A ratio is not rounded

- **WHEN** a pair has the ratio 4.496
- **THEN** the check fails on it
