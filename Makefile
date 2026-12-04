#-------------------------------- VARIABLES ----------------------------------#

SERVER			=	tap-server
CLIENT			=	tap-client
CLIENT_GUI		=	tap-gui

HOST			?=	127.0.0.1
PORT			?=	4242
WORLD			?=	world/world.yaml

SERVER_ARGS			=	--host $(HOST) --port $(PORT) --world $(WORLD)

#-------------------------------- RULES --------------------------------------#

.PHONY: all install run-server run-client run-client-gui lint clean check_cargo help

all: install

install: check_cargo
	cargo build --workspace

run-server: check_cargo
	cargo run --bin $(SERVER) -- $(SERVER_ARGS)

run-client: check_cargo
	cargo run --bin $(CLIENT)

run-client-gui: check_cargo
	cargo run --bin $(CLIENT_GUI)

lint: check_cargo
	cargo fmt --all -- --check
	cargo clippy --workspace --all-targets -- -D warnings

clean: check_cargo
	cargo clean

check_cargo:
	@command -v cargo >/dev/null 2>&1 || { \
		echo "Error: cargo is not installed."; \
		echo "Install it via: curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"; \
		exit 1; \
	}

help:
	@echo "Available rules:"
	@echo "  install		- Install dependencies and compile"
	@echo "  install        - Install dependencies and compile"
	@echo "  run-server     - Run the server (HOST=... PORT=... WORLD=... to overwrite)"
	@echo "  run-client     - Run the CLI client (address chosen inside the client)"
	@echo "  run-client-gui - Run the GUI client"
	@echo "  lint           - Run rustfmt check and clippy"
	@echo "  clean          - Remove build artifacts"
	@echo "  check_cargo    - test if cargo is installed and display a message if not (used in every rules that uses cargo)"
	@echo "  help           - Display this help"
