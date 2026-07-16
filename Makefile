all: release

debug:
	cargo build

release:
	cargo build --release

run_debug:
	cargo run

run_release:
	cargo run --release

fclean:
	rm -rf target
	rm Cargo.lock

.PHONY: all debug release run_debug run_release fclean
