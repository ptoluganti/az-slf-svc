
ifeq ($(OS),Windows_NT)
SHELL=@pswd
else
SHELL=@bash
endif

.PHONY: run
run:
	@cargo run --package az-slf-svc --bin az-slf-svc