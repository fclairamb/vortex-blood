# Works in any shell: blood is found where its installer puts it, and it downloads the version that
# package.blood pins when it is missing.
BLOOD := $(or $(wildcard $(HOME)/.blood/bin/blood),blood)
export PATH := $(HOME)/.blood/bin:$(PATH)
export BLOOD_TOOLCHAIN_AUTO := 1

.PHONY: check lint test release guard asan tsan version build fixtures oracle compat interop random reference bench

# Every blocking gate. CI runs this, run it before every push.
check: version lint test release guard asan tsan

# Fails on the warnings of blood lint, not on its advice.
lint:
	$(BLOOD) check
	$(BLOOD) lint

test:
	$(BLOOD) test

release:
	$(BLOOD) test --release

# With the checks that a release build does not have. The tests that read every fixture are slow with
# them: close to the default limit of 60 s on a shared runner.
guard:
	$(BLOOD) test --guard --timeout=240

asan:
	$(BLOOD) test --asan

# The damaged files are slow with tsan: close to the default limit of 60 s on a shared runner.
tsan:
	$(BLOOD) test --tsan --timeout='vortex.damaged files give an error and never a trap=240'

# .vortex-version, the fixtures and the README name the same release.
version:
	@v="$$(cat .vortex-version)"; \
	test -d "testdata/fixtures/$$v" || { echo "testdata/fixtures/$$v is missing, see docs/upstream-update.md"; exit 1; }; \
	grep -q -F "[$$v](https://github.com/vortex-data/vortex/releases/tag/$$v)" README.md || { echo "README.md does not name release $$v"; exit 1; }; \
	echo "version: ok"

build:
	$(BLOOD) build --release -o build/vortex

# The reference reader. It needs uv and network, like every target below.
ORACLE = uv run --quiet --with vortex-data==$$(cat .vortex-version) --with pyarrow python

# The Rust reference, for what the Python package cannot read: variant and union columns, and the
# statistics of a file. It needs cargo, and takes some minutes the first time.
REFERENCE = tools/reference/target/release/reference
reference:
	cargo build --release --locked --manifest-path tools/reference/Cargo.toml

# Fixtures of a release (default: .vortex-version). The data files go to .cache/.
fixtures:
	scripts/fixtures.sh $(VERSION)

# The expected values of the fixtures of the pinned release, from the reference reader.
oracle: reference
	$(ORACLE) tools/oracle/genfixtures.py testdata/fixtures/$$(cat .vortex-version)/extra
	find testdata/fixtures/$$(cat .vortex-version) -name '*.vortex' ! -name 'union*' ! -name 'variant*' | sort | xargs $(ORACLE) tools/oracle/oracle.py expected
	$(REFERENCE) gen testdata/fixtures/$$(cat .vortex-version)/extra
	$(REFERENCE) expected testdata/fixtures/$$(cat .vortex-version)/extra/union*.vortex testdata/fixtures/$$(cat .vortex-version)/extra/variant*.vortex

# The reference reads the files we write, at the three levels.
interop: build reference
	$(ORACLE) tools/oracle/compare.py write testdata/fixtures

# Reads the fixtures of every published release, and compares with the reference. The first time
# takes a few minutes, then .cache/ is reused.
compat: build
	scripts/fixtures.sh --all
	scripts/oracle-all.sh
	$(ORACLE) tools/oracle/compare.py read .cache/fixtures

# Files of random columns: we read them, and the reference reads what we write from them.
SEED ?= 1
COUNT ?= 20
RANDOM_DIR = .cache/random/$(SEED)-$(COUNT)
random: build reference
	mkdir -p $(RANDOM_DIR)
	$(ORACLE) tools/oracle/random_files.py $(RANDOM_DIR) $(SEED) $$(($(SEED) + $(COUNT)))
	$(ORACLE) tools/oracle/oracle.py expected $(RANDOM_DIR)/*.vortex
	$(ORACLE) tools/oracle/compare.py read $(RANDOM_DIR)
	$(ORACLE) tools/oracle/compare.py write $(RANDOM_DIR)

# Blood, Go and Rust on the same files. VORTEX_GO is a checkout of vortex-go with its data files.
VORTEX_GO ?= ../vortex-go
bench:
	bench/run.sh $(VORTEX_GO)
