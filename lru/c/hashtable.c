#include "hashtable.h"

#include <assert.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

typedef struct {
  hashkey_t hashkey;
  void *key;
  void *value;
} item_t;

struct hashtable {
  size_t size;
  size_t capacity;
  item_t *items;

  void (*value_destructor)(void *, void *);
  void *value_destructor_data;

  void (*key_destructor)(void *, void *);
  void *key_destructor_data;

  hashkey_t (*hash_function)(const void *);
  int (*key_cmp)(const void *, const void *);
};

item_t *_ht_get_item(hashtable_t *ht, const void *key);
size_t _ht_index(hashtable_t *ht, hashkey_t hk);
size_t _ht_index_from_key(hashtable_t *ht, const void *key);
bool _ht_free_item(hashtable_t *ht, item_t *item);
void *_ht_adopt_item_value(hashtable_t *ht, item_t *item);
bool _ht_is_key_collision(hashtable_t *ht, const void *a, const void *b);
bool _ht_grow_to(hashtable_t *ht, size_t new_capacity);

#define FNV_OFFSET 14695981039346656037UL
#define FNV_PRIME 1099511628211UL
// FNV-1a hash algorithm.
hashkey_t hash_string(const char *str) {
  uint64_t hash = FNV_OFFSET;

  for (const char *c = str; *c; c++) {
    hash ^= (uint64_t)(unsigned char)(*c);
    hash *= FNV_PRIME;
  }

  return hash;
}

void string_free(void *str, void *_) { free(str); }

hashtable_t *hashtable_create(hashtable_options options) {
  assert(options.capacity > 0 && "Capacity must be at least zero");

  hashtable_t *ht = malloc(sizeof(hashtable_t));
  if (ht == NULL)
    return NULL;

  item_t *items = calloc(options.capacity, sizeof(item_t));
  if (items == NULL) {
    free(ht);
    return NULL;
  }

  ht->key_cmp = options.key_cmp;
  ht->value_destructor = options.value_destructor;
  ht->value_destructor_data = options.value_destructor_data;
  ht->key_destructor = options.key_destructor;
  ht->key_destructor_data = options.key_destructor_data;
  ht->hash_function = options.hash_function;
  ht->capacity = options.capacity;
  ht->size = 0;
  ht->items = items;

  return ht;
}

// Factory function to create a new hash table with string keys and values.
//
// This hash table should own all values given to it, and such the destructor
// functions are set up to free the strings when values are destructed. Make
// sure to call `strdup` on input strings when setting values.
hashtable_t *hashtable_create_strings(size_t capacity) {
  hashtable_options options = {
      .capacity = capacity,
      .key_cmp = (int (*)(const void *, const void *))strcmp,
      .hash_function = (hashkey_t (*)(const void *))hash_string,
      .key_destructor = string_free,
      .key_destructor_data = NULL,
      .value_destructor = string_free,
      .value_destructor_data = NULL,
  };
  return hashtable_create(options);
}

size_t hashtable_size(hashtable_t *ht) { return ht->size; }

size_t hashtable_capacity(hashtable_t *ht) { return ht->capacity; }

void *hashtable_set_value_destructor_data(hashtable_t *ht, void *new_data) {
  void *old = ht->value_destructor_data;
  ht->value_destructor_data = new_data;
  return old;
}

void *hashtable_set_key_destructor_data(hashtable_t *ht, void *new_data) {
  void *old = ht->key_destructor_data;
  ht->key_destructor_data = new_data;
  return old;
}

const void *hashtable_get(hashtable_t *ht, const void *key) {
  item_t *current = _ht_get_item(ht, key);
  if (current == NULL)
    return NULL;
  return current->value;
}

bool hashtable_set(hashtable_t *ht, void *key, void *value) {
  hashkey_t hashkey = ht->hash_function(key);
  size_t index = _ht_index(ht, hashkey);
  item_t item = ht->items[index];

  // When a key collision occurs, first decide if table should grow or not.
  //
  // Growing should not happen when the hash is full, because by that point the
  // fragmentations of keys will be major. Right now we keep the hash below half
  // full at all times.
  if (_ht_is_key_collision(ht, item.key, key)) {
    if (ht->size + 1 > ht->capacity / 2) {
      if (!_ht_grow_to(ht, ht->capacity * 2)) {
        return false;
      }
      // Recursion is a lot simpler here. We should not get infinite loops as we
      // always add one value at a time, so after doubling in capacity the size
      // cannot be more than half of the capacity anymore.
      return hashtable_set(ht, key, value);
    }

    // Lookahead to the next free slot.
    while (_ht_is_key_collision(ht, item.key, key)) {
      index = (index + 1) % ht->capacity;
      item = ht->items[index];
    }
  }

  if (!_ht_free_item(ht, &item)) {
    ht->size++;
  }
  item.value = value;
  item.key = key;
  item.hashkey = hashkey;
  ht->items[index] = item;
  return true;
}

bool hashtable_remove(hashtable_t *ht, const void *key) {
  item_t *item = _ht_get_item(ht, key);
  if (item == NULL)
    return false;

  if (_ht_free_item(ht, item)) {
    ht->size--;
  }
  return true;
}

void *hashtable_adopt(hashtable_t *ht, const void *key) {
  item_t *item = _ht_get_item(ht, key);
  if (item == NULL)
    return NULL;

  ht->size--;
  return _ht_adopt_item_value(ht, item);
}

size_t hashtable_clear(hashtable_t *ht) {
  size_t size = ht->size;

  for (size_t i = 0; i < ht->capacity; i++) {
    item_t item = ht->items[i];
    _ht_free_item(ht, &item);
  }

  ht->size = 0;
  return size;
}

void hashtable_destroy(hashtable_t *ht) {
  hashtable_clear(ht);
  free(ht->items);
  free(ht);
}

hashtable_iterator_t hashtable_iterate(hashtable_t *ht) {
  hashtable_iterator_t iter = {
      .remaining = ht->size,
      .key = NULL,
      .value = NULL,

      ._ht = ht,
      ._current = 0,
  };
  return iter;
}

bool hashtable_iterate_next(hashtable_iterator_t *iter) {
  hashtable_t *ht = iter->_ht;
  size_t current = iter->_current;

  if (iter->remaining < 1 || current >= ht->capacity)
    return false;

  // Advance to next non-empty slot
  item_t item;
  do {
    item = ht->items[current++];
  } while (item.key == NULL && current < ht->capacity);

  iter->remaining--;
  iter->_current = current;
  iter->key = item.key;
  iter->value = item.value;
  return true;
}

size_t _ht_index(hashtable_t *ht, hashkey_t hk) { return hk % ht->capacity; }
size_t _ht_index_from_key(hashtable_t *ht, const void *key) {
  return _ht_index(ht, ht->hash_function(key));
}

item_t *_ht_get_item(hashtable_t *ht, const void *key) {
  size_t index = _ht_index_from_key(ht, key);
  item_t *current = &ht->items[index];

  // Look ahead until key is found, or an unallocated item is found.
  while (current->key != NULL && ht->key_cmp(current->key, key) != 0) {
    if (index >= ht->capacity - 1)
      return NULL;
    current = &ht->items[++index];
  }

  if (current->key == NULL) {
    return NULL;
  }

  return current;
}

bool _ht_free_item(hashtable_t *ht, item_t *item) {
  if (item->key == NULL)
    return false;

  ht->key_destructor(item->key, ht->key_destructor_data);
  item->key = NULL;

  ht->value_destructor(item->value, ht->value_destructor_data);
  item->value = NULL;

  item->hashkey = 0;

  return true;
}

void *_ht_adopt_item_value(hashtable_t *ht, item_t *item) {
  if (item->key == NULL)
    return NULL;

  ht->key_destructor(item->key, ht->key_destructor_data);
  void *value = item->value;

  item->key = NULL;
  item->value = NULL;
  item->hashkey = 0;

  return value;
}

bool _ht_is_key_collision(hashtable_t *ht, const void *a, const void *b) {
  if (a == NULL || b == NULL)
    return false;
  return ht->key_cmp(a, b) != 0;
}

bool _ht_grow_to(hashtable_t *ht, size_t new_capacity) {
  item_t *old_items = ht->items;
  size_t old_capacity = ht->capacity;

  item_t *new_items = calloc(new_capacity, sizeof(item_t));
  if (new_items == NULL)
    return NULL;

  ht->items = new_items;
  ht->capacity = new_capacity;
  ht->size = 0;

  // All items must be moved over individually as they will all get new indices.
  for (size_t i = 0; i < old_capacity; i++) {
    item_t item = old_items[i];
    if (item.key != NULL) {
      hashtable_set(ht, item.key, item.value);
    }
  }

  free(old_items);
  return true;
}
