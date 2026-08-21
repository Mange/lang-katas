#ifndef _HASHTABLE_H
#define _HASHTABLE_H 1

#include <stdbool.h>
#include <stddef.h>

typedef struct hashtable hashtable_t;
typedef size_t hashkey_t;

typedef void (*hashkey_destructor_func)(void *, void *);

// Return a hash for the given string.
hashkey_t hash_string(const char *str);

typedef struct {
  size_t capacity;
  hashkey_destructor_func value_destructor;
  void *value_destructor_data;
  hashkey_destructor_func key_destructor;
  void *key_destructor_data;
  hashkey_t (*hash_function)(const void *);
  int (*key_cmp)(const void *, const void *);
} hashtable_options;

hashtable_t *hashtable_create(hashtable_options options);
hashtable_t *hashtable_create_strings(size_t capacity);
void hashtable_destroy(hashtable_t *ht);

size_t hashtable_size(hashtable_t *ht);
size_t hashtable_capacity(hashtable_t *ht);

// Replace the value_destructor_data and returns the old value.
void *hashtable_set_value_destructor_data(hashtable_t *ht, void *new_data);

// Replace the key_destructor_data and returns the old value.
void *hashtable_set_key_destructor_data(hashtable_t *ht, void *new_data);

const void *hashtable_get(hashtable_t *ht, const void *key);
bool hashtable_set(hashtable_t *ht, void *key, void *value);

// Removes the value under a specific key in the hash table. Returns true if the
// key was present, false if not.
//
// Will run destructors on the key and value.
bool hashtable_remove(hashtable_t *ht, const void *key);

// Removes a value from the hashmap without cleaning it up. Instead, the
// ownership of the value is passed back to the caller.
//
// The key is cleaned up.
//
// If the key was not occupied, the returned pointer will be NULL.
void *hashtable_adopt(hashtable_t *ht, const void *key);

size_t hashtable_clear(hashtable_t *ht);

typedef struct {
  size_t remaining;
  const void *key;
  const void *value;

  // Private fields for internal use only.
  hashtable_t *_ht;
  size_t _current;
} hashtable_iterator_t;

hashtable_iterator_t hashtable_iterate(hashtable_t *ht);
bool hashtable_iterate_next(hashtable_iterator_t *iter);

#endif
