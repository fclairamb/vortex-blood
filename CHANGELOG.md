# Changelog

## [0.2.0](https://github.com/fclairamb/vortex-blood/compare/v0.1.0...v0.2.0) (2027-01-01)


### Features

* unions, variants, file statistics and filter expressions ([#12](https://github.com/fclairamb/vortex-blood/issues/12)) ([db52bda](https://github.com/fclairamb/vortex-blood/commit/db52bda848aeefa84744b53f7ecf322ddd3fd627))

## 0.1.0 (2026-12-31)


First release: a reader and a writer for the [Vortex](https://vortex.dev) columnar file format, written in [Blood](https://blood-lang.org). It supports the files of Vortex 0.99.0.

### Features

* read Vortex files: 33 array encodings, 6 layouts and nested types, with scans on several threads and filters that skip zones. Results are compared with those of Go and Rust ([c9047ac](https://github.com/fclairamb/vortex-blood/commit/c9047aca53dd7598d2bc4f5158020cabfa011c9c))
* write Vortex files on several threads, at three levels: `none`, `default` and `compact`. Rust and Go read them ([#2](https://github.com/fclairamb/vortex-blood/issues/2)) ([8f58eb7](https://github.com/fclairamb/vortex-blood/commit/8f58eb7d3767b9bd71486ef80417e6256969f649))
