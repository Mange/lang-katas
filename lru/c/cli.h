#ifndef _CLI_H
#define _CLI_H 1

#include <stddef.h>

typedef enum {
  CLI_CLEAR,
  CLI_SET,
  CLI_GET,
  CLI_PEEK,
  CLI_SIZE,
  CLI_EXISTS,
  CLI_REMOVE,
  CLI_DUMP,
  CLI_MRU,
  CLI_LRU,
  CLI_UNKNOWN,
} cli_command_kind;

typedef struct {
  cli_command_kind kind;
  const char *arg1;
  const char *arg2;
} cli_command;

typedef struct {
  size_t capacity;
} options;

cli_command parse_cli_command(const char *input);
void free_cli_command(cli_command *command);
options parse_argv(int argc, char **argv);

#endif
