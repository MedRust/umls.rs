CARGO_FLAGS := -q

build: build-without-features build-with-reqwest-feature build-with-schemars-feature build-with-all-feature

build-without-features:
	@echo "=> Building without features"
	@cargo build $(CARGO_FLAGS)

build-with-reqwest-feature:
	@echo "=> Building with 'reqwest' feature"
	@cargo build --features reqwest $(CARGO_FLAGS)


build-with-schemars-feature:
	@echo "=> Building with 'schemars' feature"
	@cargo build --features schemars $(CARGO_FLAGS)


build-with-all-feature:
	@echo "=> Building with all feature"
	@cargo build --all-features $(CARGO_FLAGS)

test: test-without-features test-with-reqwest-feature test-with-schemars-feature test-with-all-features

test-without-features:
	@echo "=> Testing without features"
	@cargo test $(CARGO_FLAGS)

test-with-reqwest-feature:
	@echo "=> Testing with 'reqwest' feature"
	@cargo test --features reqwest $(CARGO_FLAGS)

test-with-schemars-feature:
	@echo "=> Testing with 'schemars' feature"
	@cargo test --features schemars $(CARGO_FLAGS)

test-with-all-features:
	@echo "=> Testing with all feature"
	@cargo test --all-features $(CARGO_FLAGS)

