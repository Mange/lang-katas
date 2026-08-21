#include <stdbool.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "cli.h"
#include "lru.h"

void print_single_value(const char *value) {
  if (value == NULL) {
    printf("NOTHING\n");
  } else {
    printf("OK %s\n", (char *)value);
  }
}

bool require_arg(const char *arg, const char *name) {
  if (arg == NULL) {
    printf("ERROR %s must be specified\n", name);
    return false;
  }
  return true;
}

void command_clear(lru_t *lru) {
  size_t num = lru_clear(lru);
  printf("%zu\n", num);
}

void command_set(lru_t *lru, const char *key, const char *value) {
  if (!require_arg(key, "key") || !require_arg(value, "value"))
    return;

  char *value_copy = strdup(value);
  if (value_copy == NULL) {
    printf("ERROR Failed to allocate memory for value\n");
    return;
  }

  bool success = lru_set(lru, key, value_copy);
  if (!success) {
    printf("ERROR Failed to set key-value pair\n");
    free(value_copy);
  }

  printf("OK\n");
}

void command_get(lru_t *lru, const char *key) {
  if (!require_arg(key, "key"))
    return;
  char *value = lru_get(lru, key);
  print_single_value(value);
}

void command_peek(lru_t *lru, const char *key) {
  if (!require_arg(key, "key"))
    return;
  char *value = lru_peek(lru, key);
  print_single_value(value);
}

void command_size(lru_t *lru) {
  size_t size = lru_size(lru);
  printf("%zu\n", size);
}

void command_exists(lru_t *lru, const char *key) {
  if (!require_arg(key, "key"))
    return;
  bool exists = lru_has(lru, key);
  if (exists) {
    printf("YES\n");
  } else {
    printf("NO\n");
  }
}

void command_remove(lru_t *lru, const char *key) {
  if (!require_arg(key, "key"))
    return;
  bool removed = lru_remove(lru, key);
  if (removed) {
    printf("OK\n");
  } else {
    printf("NOTHING\n");
  }
}

void command_dump(lru_t *lru) {
  lru_mru_iterator_t iter = lru_iterate_mru(lru);
  printf("%zu", iter.remaining);

  while (lru_iterate_mru_next(&iter)) {
    printf(" %s %s", iter.key, (char *)iter.value);
  }

  printf("\n");
}

void command_mru(lru_t *cache) {
  lru_item_t mru = lru_get_mru(cache);
  print_single_value(mru.key);
}

void command_lru(lru_t *cache) {
  lru_item_t lru = lru_get_lru(cache);
  print_single_value(lru.key);
}

void dispatch_command(lru_t *lru, cli_command command) {
  switch (command.kind) {
  case CLI_CLEAR:
    command_clear(lru);
    break;
  case CLI_SET:
    command_set(lru, command.arg1, strdup(command.arg2));
    break;
  case CLI_GET:
    command_get(lru, command.arg1);
    break;
  case CLI_PEEK:
    command_peek(lru, command.arg1);
    break;
  case CLI_SIZE:
    command_size(lru);
    break;
  case CLI_EXISTS:
    command_exists(lru, command.arg1);
    break;
  case CLI_REMOVE:
    command_remove(lru, command.arg1);
    break;
  case CLI_DUMP:
    command_dump(lru);
    break;
  case CLI_MRU:
    command_mru(lru);
    break;
  case CLI_LRU:
    command_lru(lru);
    break;
  case CLI_UNKNOWN:
    printf("ERROR Unknown command\n");
    break;
  }
}

int main(int argc, char **argv) {
  setvbuf(stdout, NULL, _IOLBF, 0); // stdout should be line buffered

  options opts = parse_argv(argc, argv);
  lru_t *cache = lru_create(opts.capacity, free);

  char *line = NULL;
  size_t len = 0;
  ssize_t read;

  while ((read = getline(&line, &len, stdin)) != -1) {
    if (read > 0 && line[read - 1] == '\n') {
      line[read - 1] = '\0';
    }
    cli_command command = parse_cli_command(line);
    dispatch_command(cache, command);
    fflush(stdout);
    free_cli_command(&command);
  }

  lru_destroy(cache);
  return 0;
}
