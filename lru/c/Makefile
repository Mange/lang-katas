.PHONY: all clean

BIN_NAME = lru
HEADERS = lru.h cli.h
SOURCES = main.c lru.c cli.c

all: lru

clean:
	rm -f lru

lru: $(SOURCES) $(HEADERS)
	clang -Wall -Wextra -Werror -g -o $(BIN_NAME) $(SOURCES)
