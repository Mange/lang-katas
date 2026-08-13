# LRU cache

A LRU cache is a cache that automatically removes the least recently used items
when it reaches its capacity. Inserting, updating, or reading a value from the
cache be treated as being "used". A cache must have a maximum capacity set or
else there is no point to it.

For memory management, the cache should own all its stored values. A callback
can be set up to be called when a value is removed from the cache, meaning you
can attach additional behaviors to it. Useful if you have additional cleanup to
do, or if you want to adopt the value back again.

## Testing

Testing this involves a very simple text protocol that the binary should be
reading from stdin. Output should happen on stdout. Each command is separated
by a newline and must always respond with exactly one line.

The underlying cache in this case should be set up in string mode, as the
string-based protocol only supports strings.

The text protocol must support the following commands:

- `CLEAR` - Clear the cache. Respond with a number of items removed.
- `SET <key> <value>` - Set a value in the cache. Respond with `OK`.
  Key and value must not have spaces in them.
- `GET <key>` - Get a value from the cache. Respond with `OK <value>`
  if the key exists, or `NOTHING` if it does not.
- `PEEK <key>` - Like `GET`, but does not mark the value as being used.
- `SIZE` - Get the number of items in the cache. Respond with a number.
- `EXISTS <key>` - Check if a key exists in the cache. Respond with `YES`
  or `NO`.
- `REMOVE <key>` - Remove a key from the cache. Respond with `OK` if it was
  removed, or `NOTHING` if it did not exist.
- `DUMP` - Dump the cache. Respond with the following format:

  ```
  <size> <key1> <value1> <key2> <value2> <key...> <value...>
  ```

  The order of the keys and values should be in MRU order, i.e. with the most
  recently used key first and the key that is closest to being removed last. If
  the cache is empty, respond with `0`.

- `MRU` - Get the most recently used key. Respond with `OK <key>` if there is one,
  or `NOTHING` if the cache is empty. Does not count as a use.

- `LRU` - Get the least recently used key. Respond with `OK <key>` if there is one,
  or `NOTHING` if the cache is empty. Does not count as a use.

On receiving unknown commands, exit the process or respond with `ERROR`.

The binary must accept a `--capacity <number>` argument to set up the maximum
capacity of the cache. If not provided, then any default 10+ is acceptable.
