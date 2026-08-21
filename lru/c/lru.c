#include <stdlib.h>
#include <string.h>

#include "hashtable.h"
#include "lru.h"

#define UNUSED(x) (void)(x)

typedef struct lru_node {
  char *key;
  void *value;
  struct lru_node *prev;
  struct lru_node *next;
} lru_node_t;

// Our first implementation will only use a doubly linked list, which means that
// this cache will have O(n) lookups. Terrible as a cache, but it allows us to
// do a working implementation first, then worry about implementing a hash table
// later.

struct lru {
  size_t capacity;
  void (*destructor)(void *);

  // hashtable of key -> lru_node
  hashtable_t *ht;

  lru_node_t *head;
  lru_node_t *tail;
};

lru_node_t *_lru_create_node(const char *key, void *value);
lru_node_t *_lru_get_node(lru_t *cache, const char *key);
lru_node_t *_lru_remove_tail(lru_t *cache);
void _lru_disconnect_node(lru_node_t *node);
void _lru_move_to_head(lru_t *cache, lru_node_t *node);
void _lru_free_node_value(lru_t *cache, lru_node_t *node);
void _lru_free_node(lru_t *cache, lru_node_t *node);

void _free_ht_key(void *key, void *data);
void _free_ht_value(void *value, void *data);

lru_t *lru_create(size_t capacity, void (*destructor)(void *)) {
  lru_t *lru = malloc(sizeof(lru_t));
  if (!lru) {
    return NULL;
  }

  // The hash table will be the owner of all the nodes and data, but we have
  // references between the nodes inside of the nodes themselves, and to the
  // head and tail nodes in the lru struct.
  //
  // For this reason, we need custom cleanup functions that makes sure to
  // maintain the references properly.
  hashtable_options ht_options = {
      // Hashtable will try to use capacity*2 to reduce hash collisions.
      // TODO: This knowledge should not be needed on the outside… Can the
      // interface be improved for this?
      .capacity = capacity * 2,
      .hash_function = (hashkey_t (*)(const void *))hash_string,
      .key_cmp = (int (*)(const void *, const void *))strcmp,

      .value_destructor_data = NULL,
      .key_destructor_data = NULL,
      .value_destructor = _free_ht_value,
      .key_destructor = _free_ht_key};
  hashtable_t *ht = hashtable_create(ht_options);
  if (!ht) {
    free(lru);
    return NULL;
  }

  hashtable_set_value_destructor_data(ht, lru);
  lru->capacity = capacity;
  lru->destructor = destructor;
  lru->ht = ht;
  lru->head = NULL;
  lru->tail = NULL;

  return lru;
}

void lru_destroy(lru_t *lru) {
  if (!lru) {
    return;
  }
  lru_clear(lru);
  free(lru);
}

size_t lru_size(lru_t *lru) { return hashtable_size(lru->ht); }

size_t lru_clear(lru_t *lru) {
  lru->head = NULL;
  lru->tail = NULL;
  return hashtable_clear(lru->ht);
}

bool lru_set(lru_t *lru, const char *key, void *value) {
  if (key == NULL) {
    return false;
  }

  // If key already exist in the cache, reuse the item.
  // Note: If node is present, then node->key will be invalidated as the
  // adoption frees the key.
  lru_node_t *node = (lru_node_t *)hashtable_adopt(lru->ht, key);

  // Not found and full. Reuse the allocated tail node.
  if (node == NULL && lru->tail != NULL &&
      hashtable_size(lru->ht) >= lru->capacity) {

    // Note: Invalidates node->key as it will be freed.
    node = hashtable_adopt(lru->ht, lru->tail->key);
  }

  if (node != NULL) {
    node->key = strdup(key);
    node->value = value;
  } else {
    // Neither full, nor existing. Allocate a new node.
    node = _lru_create_node(key, value);
    if (node == NULL) {
      return false;
    }
  }

  hashtable_set(lru->ht, node->key, node);
  _lru_move_to_head(lru, node);
  return true;
}

void *lru_get(lru_t *lru, const char *key) {
  lru_node_t *node = _lru_get_node(lru, key);
  if (node == NULL) {
    return NULL;
  }

  _lru_move_to_head(lru, node);
  return node->value;
}

void *lru_peek(lru_t *lru, const char *key) {
  lru_node_t *node = _lru_get_node(lru, key);
  if (node == NULL) {
    return NULL;
  }
  return node->value;
}

bool lru_has(lru_t *lru, const char *key) {
  lru_node_t *node = _lru_get_node(lru, key);
  return node != NULL;
}

bool lru_remove(lru_t *lru, const char *key) {
  lru_node_t *node = hashtable_adopt(lru->ht, key);
  if (node == NULL) {
    return false;
  }

  if (lru->head == node) {
    lru->head = node->next;
  }

  if (lru->tail == node) {
    lru->tail = node->prev;
  }

  _lru_disconnect_node(node);
  _lru_free_node(lru, node);
  return true;
}

lru_item_t lru_get_mru(lru_t *lru) {
  lru_item_t item = {.key = NULL, .value = NULL};
  if (lru->head) {
    item.key = lru->head->key;
    item.value = lru->head->value;
  }
  return item;
}

lru_item_t lru_get_lru(lru_t *lru) {
  lru_item_t item = {.key = NULL, .value = NULL};
  if (lru->tail) {
    item.key = lru->tail->key;
    item.value = lru->tail->value;
  }
  return item;
}

lru_mru_iterator_t lru_iterate_mru(lru_t *lru) {
  lru_mru_iterator_t iter = {.key = NULL,
                             .value = NULL,
                             .remaining = lru_size(lru),
                             ._lru = lru,
                             ._current = NULL};
  return iter;
}

bool lru_iterate_mru_next(lru_mru_iterator_t *iter) {
  if (iter->remaining == 0) {
    return false;
  }

  lru_node_t *current = (lru_node_t *)iter->_current;
  if (current == NULL) {
    current = iter->_lru->head;
  } else {
    current = current->next;
  }

  iter->_current = current;
  iter->remaining--;
  iter->key = current->key;
  iter->value = current->value;
  return true;
}

lru_node_t *_lru_create_node(const char *key, void *value) {
  lru_node_t *node = malloc(sizeof(lru_node_t));
  if (!node) {
    return NULL;
  }

  node->key = strdup(key);
  node->value = value;
  node->prev = NULL;
  node->next = NULL;

  return node;
}

lru_node_t *_lru_get_node(lru_t *lru, const char *key) {
  return (lru_node_t *)hashtable_get(lru->ht, key);
}

void _lru_disconnect_node(lru_node_t *node) {
  if (node->prev) {
    node->prev->next = node->next;
  }

  if (node->next) {
    node->next->prev = node->prev;
  }

  node->prev = NULL;
  node->next = NULL;
}

void _lru_move_to_head(lru_t *lru, lru_node_t *node) {
  if (lru->head == node)
    return;

  if (lru->head == NULL) {
    lru->head = node;
    lru->tail = node;
    return;
  }

  if (lru->tail == node) {
    lru->tail = node->prev;
  }

  if (node->prev) {
    node->prev->next = node->next;
  }

  if (node->next) {
    node->next->prev = node->prev;
  }

  lru->head->prev = node;
  node->next = lru->head;
  lru->head = node;
  if (node->next == NULL) {
    lru->tail = node;
  }
}

void _free_ht_key(void *value, void *data) {
  // Don't actually free the keys. The keys are owned by the value, so only free
  // when the value is cleaned up.
  UNUSED(value);
  UNUSED(data);
}

void _free_ht_value(void *value, void *data) {
  lru_t *cache = data;
  lru_node_t *node = (lru_node_t *)value;
  _lru_free_node(cache, node);
}

void _lru_free_node_value(lru_t *cache, lru_node_t *node) {
  if (cache->destructor) {
    cache->destructor(node->value);
  }
}

void _lru_free_node(lru_t *cache, lru_node_t *node) {
  _lru_free_node_value(cache, node);
  free(node->key);
  free(node);
}
