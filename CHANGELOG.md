# Changelog

## [0.2.0](https://github.com/fclairamb/vortex-blood/compare/v0.1.0...v0.2.0) (2027-01-01)


This release covers what 0.1.0 could not do yet: unions, variants, statistics for the whole file, and filters that combine several conditions.

### Features

* read and write union and variant columns. Shredded variants are read too; variants are written as whole values ([#12](https://github.com/fclairamb/vortex-blood/issues/12)) ([db52bda](https://github.com/fclairamb/vortex-blood/commit/db52bda848aeefa84744b53f7ecf322ddd3fd627))
* statistics for the whole file: nulls, NaNs, smallest and largest value of each column, also inside structs. The writer adds them, `File.stats` and `vortex stats FILE` read them. Files get slightly larger ([#12](https://github.com/fclairamb/vortex-blood/issues/12)) ([db52bda](https://github.com/fclairamb/vortex-blood/commit/db52bda848aeefa84744b53f7ecf322ddd3fd627))
* filter with `and`, `or` and `not`, lists of values, null checks and comparisons between two columns, on nested fields too, with `Query.expr`. `Query.filters` does not change ([#12](https://github.com/fclairamb/vortex-blood/issues/12)) ([db52bda](https://github.com/fclairamb/vortex-blood/commit/db52bda848aeefa84744b53f7ecf322ddd3fd627))

### Documentation

* the README shows how to write a file, read it and filter it, with examples that the tests run ([#19](https://github.com/fclairamb/vortex-blood/issues/19)) ([bd73c04](https://github.com/fclairamb/vortex-blood/commit/bd73c041e942ae5fbb158d67702ab4e489d2588e))

### Dependencies

* build with Blood 0.0.30 ([#13](https://github.com/fclairamb/vortex-blood/issues/13), [#18](https://github.com/fclairamb/vortex-blood/issues/18)) ([af09f01](https://github.com/fclairamb/vortex-blood/commit/af09f01d602d4395573aa4646b3c7fb5e436cd7a), [6945ed9](https://github.com/fclairamb/vortex-blood/commit/6945ed987b7efb04689702395548381110aa176d))

## 0.1.0 (2026-12-31)


First release: a reader and a writer for the [Vortex](https://vortex.dev) columnar file format, written in [Blood](https://blood-lang.org). It supports the files of Vortex 0.99.0.

### Features

* read Vortex files: 33 array encodings, 6 layouts and nested types, with scans on several threads and filters that skip zones. Results are compared with those of Go and Rust ([c9047ac](https://github.com/fclairamb/vortex-blood/commit/c9047aca53dd7598d2bc4f5158020cabfa011c9c))
* write Vortex files on several threads, at three levels: `none`, `default` and `compact`. Rust and Go read them ([#2](https://github.com/fclairamb/vortex-blood/issues/2)) ([8f58eb7](https://github.com/fclairamb/vortex-blood/commit/8f58eb7d3767b9bd71486ef80417e6256969f649))
