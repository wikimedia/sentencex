# Changelog

All notable changes to this project will be documented in this file.

## 1.0.42 - 2026-12-22

- Keep paragraph separators when segmenting text over 10KB (#100)

## 1.0.41 - 2026-12-21
- Recognize the Nº. and N°. number abbreviations in es and pt (#99)

## 1.0.40 - 2026-12-19

- Keep a markdown emphasis closer with the sentence it closes (#97)
- Keep a word-initial apostrophe with the sentence it starts (#96)
- Keep decimals written with native digits in one sentence (#95)

## 1.0.39 - 2026-12-15

- Recognize Indian title and currency abbreviations; fix Tamil vowel signs (#94)
- Keep 』, 〉 and full-width closing brackets with their sentence (#93)

## 1.0.38 - 2026-12-10

- Armenian: don't end a sentence at the exclamation mark (#92)

## 1.0.37 - 2026-12-04

## Added
- Add Turkish: ordinals and abbreviations do not end a sentence (#90)
- Resolve BCP 47 codes with a region or other subtag to the base language (#91)

## 1.0.36 - 2026-11-28

### Bug Fixes
- Trim trailing punctuation when checking month continuation (#86)
- Avoid splitting immediately before ordinal indicators (#87)
- Recognize Polish r. and godz. abbreviations (#88)

## 1.0.35 - 2026-11-13

## Added

- ci: publish musllinux wheels for Alpine (#84)

## 1.0.34 - 2026-11-05

### Bug Fixes
- Recognize title, rank and saint abbreviations in fr, de, es, it, pt (#80)

## 1.0.33 - 2026-10-29

### Bug fixes
- Fix unicode whitespace panic (#79)

## 1.0.32 - 2026-09-28

## Added

- Recognize English abbreviations in Japanese text (#77)

## 1.0.31 - 2026-09-14

## Added

- Recognize French page and Polish professor abbreviations (#75)

## 1.0.30 - 2026-06-17

### Added

- Trailing marker abbreviation types (#68)
- Nodejs TypeScript declarations (#69/#70)
- Exposing `boundary_symbol`/`is_paragraph_break` in `get_sentence_boundaries`

### Changed
- The `boundary_symbol` → `Option<&'a str>` API break (#71)
- The readability/optimisation refactor (#72).


## [1.0.29] - 2026-05-27

### Added
- Improve orphan quote handling, lowercase-continuation rule, and hot-path performance (#67)

## [1.0.28] - 2026-05-22

### Bug fixes
- Fix panics with paragraph break handling

## [1.0.27] - 2026-05-22

### Added
- Add sentence starter words with custom boundary detection (#64)

### Bug fixes
- Fix clippy warnings

## [1.0.26] - 2026-05-18

### Added
- Handle multi-character punctuation runs

## [1.0.25] - 2026-05-11

### Added
- Add targeted list and enumeration support (#62)

### Bug fixes
- Fix clippy warnings

## [1.0.24] - 2026-05-07

### Added
- Add support for multi character quote pairs (#59)

### Bug fixes
- Normalise newline handling so tests run on Windows (#60)

## [1.0.23] - 2026-04-28

### CI
- Ignore temporary assets while publishing to crates.io

## [1.0.22] - 2026-04-27

### Added
- Add Ukrainian Support (#58)

### CI
- Add --allow-dirty to cargo publish in rust workflow

## [1.0.21] - 2026-04-24

### Added
- Add common Latin abbreviations and variations to English (e.g. ie, eg, abbrev.)

### Bug fixes
- Fix malformed test cases for Armenian (hy), Japanese (ja), and Russian (ru) (#57)

### CI
- Add Android wheel builds for Python (PEP 738 support)

## [1.0.20] - 2026-04-10

### Bug fixes
- Skip stale quote-extended boundaries (1435136)

## [1.0.19] - 2026-04-08

### Added
- Add .NET bindings with native library packaging and tests

## [1.0.18] - 2026-04-05

### Bug fixes
- Fix implicit chunk splitting breaking words and sentences when text exceeds 10KB with no paragraph breaks (#45)
- Add support for »...« quotation marks (a429c94)

## [1.0.17] - 2026-03-10

- Add Linux ARM64 build support (#41)

## [1.0.16] - 2026-03-06

### Documentation
- Style the demo page
- Update time taken for Shakespeare benchmark

### Maintenance
- Version bump

## [1.0.15] - 2026-03-06

### Node.js
- Do not run examples for test

### Documentation
- Simplify binding READMEs to be minimal and binding-specific

## [1.0.14] - 2026-03-06

### Performance
- Fix O(n²) regex backtracking in QUOTES_REGEX by replacing `(\n|.)*?` with `(?s:.*?)`
- Fix per-paragraph regex allocation: move sentence-break regex to LazyLock static in default trait impl
- Fix Greek, Armenian, Burmese language modules which had no regex caching
- Improve large-text segmentation and benchmark stability
- Move paragraph-split regex to LazyLock static
- Extract continues_after_boundary helper to avoid per-call regex compilation

### Bug Fixes
- Fix boundary_symbol detection when followed by whitespace (#35)
- Fix get_next_word_approx called with full text instead of paragraphUNK_SIZE in get
- Fix CH_sentence_boundaries (1KB → 10KB)
- Fix boundary edge cases

### Testing
- Add comprehensive multi-byte character boundary tests

### Documentation
- Add badges to README
- Add detailed comments explaining char vs byte offset handling
- Simplify binding READMEs to be minimal and binding-specific

### Dependencies
- Remove unwanted dependencies, upgrade criterion

### Node.js
- Correct exports require mapping to use index.cjs

### CI
- Use macos-15-intel for x86 tests

### Misc
- Fix spelling: Telegu -> Telugu
- Minor formatting improvements
