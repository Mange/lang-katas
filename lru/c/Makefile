.PHONY: all clean

BIN_NAME = bin/lru
HEADERS = lru.h cli.h
SOURCES = main.c lru.c cli.c

all: $(BIN_NAME)

clean:
	rm -f "$(BIN_NAME)"

$(BIN_NAME): $(SOURCES) $(HEADERS)
	mkdir -p "$$(dirname "$(BIN_NAME)")"
	clang -Wall -Wextra -Werror -g -o "$(BIN_NAME)" $(SOURCES)
