# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.5.0](https://github.com/jcape/iso3166/compare/iso3166-macros-v0.4.3...iso3166-macros-v0.5.0) - 2026-11-30

### Added

- implement country-level parent().
- [**breaking**] add `ipregistry`-backed subdivisions data
- build countries from ipregistry data
- add iso3166-2 subdivisions
- add an `ip2location_csv` macro arg.
- add an internal subdivisions soa.

### Fixed

- remove unused compact code from the macros

### Other

- [**breaking**] move `category()` method to trait
- [**breaking**] move `parent()` method to trait
- break up the internal lukes macro mod
- install and run taplo on ci and pre-commit

## [0.4.3](https://github.com/jcape/iso3166/compare/iso3166-macros-v0.4.2...iso3166-macros-v0.4.3) - 2026-10-04

### Other

- *(dev)* add taplo configuration

## [0.4.2](https://github.com/jcape/iso3166/compare/iso3166-macros-v0.4.1...iso3166-macros-v0.4.2) - 2026-09-13

### Fixed

- *(ci)* fix stronger clippy warnings.
- *(coverage)* fix the coverage build warnings

### Other

- *(ci)* use stronger clippy warnings.
- *(deps)* upgrade syn to 3

## [0.4.1](https://github.com/jcape/iso3166/compare/iso3166-macros-v0.4.0...iso3166-macros-v0.4.1) - 2026-01-15

### Other

- update badges, show msrv

## [0.4.0](https://github.com/jcape/iso3166/compare/iso3166-macros-v0.3.1...iso3166-macros-v0.4.0) - 2026-01-11

### Added

- [**breaking**] mark enums as non_exhaustive
- add is_user_assigned() methods

### Other

- use flat-square badges

## [0.3.1](https://github.com/jcape/iso3166/compare/iso3166-macros-v0.3.0...iso3166-macros-v0.3.1) - 2026-01-03

### Other

- fixup categories

## [0.3.0](https://github.com/jcape/iso3166/compare/iso3166-macros-v0.2.0...iso3166-macros-v0.3.0) - 2025-12-31

### Fixed

- rename syrianarabrepublic to syria

### Other

- bring back unit tests
- fix unused var warning
- [**breaking**] rewrite to support user-assigned codes

## [0.2.0](https://github.com/jcape/iso3166/compare/iso3166-macros-v0.1.1...iso3166-macros-v0.2.0) - 2025-12-27

### Added

- [**breaking**] make numeric enum serde used the numeric code
- add alpha2 and alpha3 types

### Other

- improve examples and static readme.
- fixup badges
- bump badges on release
- unit tests for numeric enum and serde
- move trait impls to static from macro

## [0.1.1](https://github.com/jcape/iso3166/compare/iso3166-macros-v0.1.0...iso3166-macros-v0.1.1) - 2025-12-21

### Added

- serde feature

### Fixed

- resolve clippy issues
