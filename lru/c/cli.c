#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "cli.h"

char *next_token_owned() {
  char *token = strtok(NULL, " ");
  if (token == NULL) {
    printf("ERROR failed to consume space-separated token\n");
    exit(EXIT_FAILURE);
  }
  return strdup(token);
}

cli_command parse_cli_command(const char *input) {
  cli_command command = {.kind = CLI_UNKNOWN, .arg1 = NULL, .arg2 = NULL};

  char *cmd = strtok((char *)input, " ");
  if (cmd == NULL)
    return command;

  if (strcasecmp(cmd, "CLEAR") == 0) {
    command.kind = CLI_CLEAR;
  } else if (strcasecmp(cmd, "SET") == 0) {
    command.kind = CLI_SET;
    command.arg1 = next_token_owned();
    command.arg2 = next_token_owned();
  } else if (strcasecmp(cmd, "GET") == 0) {
    command.kind = CLI_GET;
    command.arg1 = next_token_owned();
  } else if (strcasecmp(cmd, "PEEK") == 0) {
    command.kind = CLI_PEEK;
    command.arg1 = next_token_owned();
  } else if (strcasecmp(cmd, "SIZE") == 0) {
    command.kind = CLI_SIZE;
  } else if (strcasecmp(cmd, "EXISTS") == 0) {
    command.kind = CLI_EXISTS;
    command.arg1 = next_token_owned();
  } else if (strcasecmp(cmd, "REMOVE") == 0) {
    command.kind = CLI_REMOVE;
    command.arg1 = next_token_owned();
  } else if (strcasecmp(cmd, "DUMP") == 0) {
    command.kind = CLI_DUMP;
  } else if (strcasecmp(cmd, "MRU") == 0) {
    command.kind = CLI_MRU;
  } else if (strcasecmp(cmd, "LRU") == 0) {
    command.kind = CLI_LRU;
  }

  return command;
}

void free_cli_command(cli_command *command) {
  if (command->arg1)
    free((char *)command->arg1);
  if (command->arg2)
    free((char *)command->arg2);
}

options parse_argv(int argc, char **argv) {
  options opts = {.capacity = 10}; // Default capacity

  for (int i = 1; i < argc; i++) {
    char *arg = argv[i];

    if (strcmp(arg, "--capacity") == 0) {
      if (i >= argc - 1) {
        fprintf(stderr, "Error: --capacity requires a value\n");
        exit(EXIT_FAILURE);
      }
      char *value = argv[++i];
      if (!sscanf(value, "%zu", &opts.capacity)) {
        fprintf(stderr, "Error: Invalid value for --capacity\n");
        exit(EXIT_FAILURE);
      }
    }
  }

  return opts;
}
