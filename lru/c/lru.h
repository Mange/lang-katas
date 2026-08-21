#ifndef LRU_H
#define LRU_H 1

#include <stdbool.h>
#include <stddef.h>

typedef struct lru lru_t;

// Create a new LRU cache with the given capacity and destructor function for
// values.
//
// The destructor function will be called on values when they are evicted from
// the cache. It is up to you to either adopt the values, or free them as
// appropriate.
lru_t *lru_create(size_t capacity, void (*destructor)(void *));

// Destroy the LRU cache, including all keys and containing items.
void lru_destroy(lru_t *lru);

// Return the current size of the cache.
size_t lru_size(lru_t *lru);

// Set a key-value pair in the cache.
//
// Key is duplicated if not present in the cache, so you retain ownership of the
// key and may destroy it after calling this function.
//
// Ownership of the value should be handed over to us. On key replacement, the
// old value will be passed to your destructor function.
//
// Returns false if not possible to set the key. This could be because of a
// memory allocation failure, or because the key is NULL.
bool lru_set(lru_t *lru, const char *key, void *value);

// Get a value from the cache by key, or NULL if key is not present.
//
// This counts as a "use" of the key.
void *lru_get(lru_t *lru, const char *key);

// Get a value from the cache by key, or NULL if key is not present.
//
// This does not count as a "use" of the key.
void *lru_peek(lru_t *lru, const char *key);

// Check if a key exist in the cache.
//
// This does not count as a "use" of the key.
bool lru_has(lru_t *lru, const char *key);

// Remove a key from the cache.
bool lru_remove(lru_t *lru, const char *key);

// Clear the cache, returning the number of items removed.
size_t lru_clear(lru_t *lru);

typedef struct {
  const char *key;
  const void *value;
} lru_item_t;

// Get the most recently used item in the cache. `key` will be `NULL` if the
// cache is empty.
lru_item_t lru_get_mru(lru_t *lru);

// Get the least recently used item in the cache. `key` will be `NULL` if the
// cache is empty.
lru_item_t lru_get_lru(lru_t *lru);

typedef struct {
  // Current key.
  const char *key;
  // Current value.
  const void *value;
  // Number of remaining items in the cache.
  size_t remaining;

  // Private fields.
  lru_t *_lru;
  void *_current; // Pointer to the current node in the iteration.
} lru_mru_iterator_t;

// Start to iterate items in the LRU cache in MRU order. You need to call
// `lru_iterate_mru_next` to progress the iteration, even the first time.
lru_mru_iterator_t lru_iterate_mru(lru_t *lru);

// Progress the iteration. Returns false if iteration is finished.
bool lru_iterate_mru_next(lru_mru_iterator_t *iter);

#endif
