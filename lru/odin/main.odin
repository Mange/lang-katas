package main

import "base:runtime"
import "core:bufio"
import "core:fmt"
import "core:os"
import "core:strconv"
import "core:strings"

import lru "./src"

Options :: struct {
	capacity: uint,
}

main :: proc() {
	cache: lru.Cache
	options, ok := parse_options()
	if !ok {
		fmt.println("Error: Failed to parse options")
		os.exit(1)
	}

	lru.init(&cache, options.capacity)
	defer lru.destroy(&cache)

	start_repl(&cache)
}

parse_options :: proc() -> (options: Options, ok: bool) {
	options.capacity = 10

	for i := 1; i < len(os.args); i += 1 {
		arg := os.args[i]
		switch arg {
		case "--capacity":
			{
				i += 1
				if i >= len(os.args) {
					fmt.println("--capacity requires an argument")
					return
				}
				options.capacity = strconv.parse_uint(os.args[i]) or_return
			}
		case:
			fmt.printfln("Unsupported argument: \"%s\"", arg)
		}
	}

	ok = true
	return
}

start_repl :: proc(cache: ^lru.Cache) {
	reader: bufio.Reader
	bufio.reader_init(&reader, os.to_stream(os.stdin))
	defer bufio.reader_destroy(&reader)

	for {
		line, read_err := bufio.reader_read_string(&reader, '\n')
		if read_err != nil {
			break
		}
		defer delete(line)
		line = strings.trim_right(line, "\r\n")
		cmd, parse_err := parse_command(line)
		switch err in parse_err {
		case nil:
			dispatch_command(cmd, cache)
		case Maybe(string):
			fmt.printfln("ERROR %s", err)
			continue
		case runtime.Allocator_Error:
			fmt.println("ERROR memory allocation error")
			break
		}
	}
}

Command :: struct {
	kind: CommandKind,
	args: []string,
}

CommandKind :: enum {
	Unknown,
	Get,
	Peek,
	Set,
	Remove,
	Clear,
	Mru,
	Lru,
	Exists,
	Dump,
	Size,
}

parse_command :: proc(line: string) -> (cmd: Command, err: union {
		runtime.Allocator_Error,
		Maybe(string),
	}) {
	words := strings.split(line, " ") or_return
	pull_args :: proc(
		words: []string,
		n: int,
		message: string,
	) -> (
		args: []string,
		err: Maybe(string),
	) {
		if len(words) != n + 1 {
			err = message
			return
		}

		if n > 0 {
			args = make([]string, n)
			for i := 0; i < n; i += 1 {
				args[i] = strings.clone(words[1 + i])
			}
		}

		return
	}

	switch words[0] {
	case "GET":
		cmd.kind = .Get
		cmd.args = pull_args(words, 1, "GET requires a key") or_return
	case "PEEK":
		cmd.kind = .Peek
		cmd.args = pull_args(words, 1, "PEEK requires a key") or_return
	case "REMOVE":
		cmd.kind = .Remove
		cmd.args = pull_args(words, 1, "REMOVE requires a key") or_return
	case "EXISTS":
		cmd.kind = .Exists
		cmd.args = pull_args(words, 1, "EXISTS requires a key") or_return
	case "SET":
		cmd.kind = .Set
		cmd.args = pull_args(words, 2, "SET requires a key and a value") or_return
	case "CLEAR":
		cmd.kind = .Clear
		cmd.args = pull_args(words, 0, "CLEAR takes no arguments") or_return
	case "MRU":
		cmd.kind = .Mru
		cmd.args = pull_args(words, 0, "MRU takes no arguments") or_return
	case "LRU":
		cmd.kind = .Lru
		cmd.args = pull_args(words, 0, "LRU takes no arguments") or_return
	case "DUMP":
		cmd.kind = .Dump
		cmd.args = pull_args(words, 0, "DUMP takes no arguments") or_return
	case "SIZE":
		cmd.kind = .Size
		cmd.args = pull_args(words, 0, "SIZE takes no arguments") or_return
	case:
		cmd.kind = .Unknown
		err = "Unknown command"
	}

	return
}

_print_single_value :: proc(value: string, ok: bool) {
	if ok {
		fmt.printfln("OK %s", value)
	} else {
		fmt.println("NOTHING")
	}
}

dispatch_command :: proc(command: Command, cache: ^lru.Cache) {
	switch command.kind {
	case .Unknown:
		panic("Got a dispatch for an unknown command. This should not happen!")
	case .Get:
		value, ok := lru.get(cache, command.args[0])
		_print_single_value(value, ok)
	case .Peek:
		value, ok := lru.peek(cache, command.args[0])
		_print_single_value(value, ok)
	case .Exists:
		_, ok := lru.peek(cache, command.args[0])
		fmt.println(ok ? "YES" : "NO")
	case .Mru:
		node, ok := lru.mru(cache)
		_print_single_value(node.key, ok)
	case .Lru:
		node, ok := lru.lru(cache)
		_print_single_value(node.key, ok)
	case .Set:
		lru.set(cache, command.args[0], command.args[1])
		fmt.println("OK")
	case .Remove:
		removed := lru.remove(cache, command.args[0])
		fmt.println(removed ? "OK" : "NOTHING")
	case .Clear:
		num := lru.clear(cache)
		fmt.printfln("%i", num)
	case .Size:
		num := lru.len(cache)
		fmt.printfln("%i", num)
	case .Dump:
		fmt.print(lru.len(cache))
		iter := lru.mru_iter(cache)
		for node in lru.iter_next(&iter) {
			fmt.printf(" %s %s", node.key, node.value)
		}
		fmt.println()
	}
}
