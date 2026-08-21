#include <stdlib.h>
#include <string.h>

#include "lru.h"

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
  size_t size;
  void (*destructor)(void *);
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

lru_t *lru_create(size_t capacity, void (*destructor)(void *)) {
  lru_t *lru = malloc(sizeof(lru_t));
  if (!lru) {
    return NULL;
  }

  lru->capacity = capacity;
  lru->size = 0;
  lru->destructor = destructor;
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

size_t lru_size(lru_t *lru) { return lru->size; }

size_t lru_clear(lru_t *lru) {
  size_t count = 0;
  lru_node_t *current = lru->head;

  while (current) {
    lru_node_t *next = current->next;
    if (lru->destructor) {
      lru->destructor(current->value);
    }
    free(current->key);
    free(current);
    current = next;
    count++;
  }

  lru->head = NULL;
  lru->tail = NULL;
  lru->size = 0;

  return count;
}

bool lru_set(lru_t *lru, const char *key, void *value) {
  if (key == NULL) {
    return false;
  }

  // If key already exist in the cache, reuse the item.
  lru_node_t *node = _lru_get_node(lru, key);

  // If cache is full, reuse the tail node instead.
  if (node == NULL && lru->tail != NULL && lru->size >= lru->capacity) {
    node = lru->tail;
    // Update key of the tail node.
    free(node->key);
    node->key = strdup(key);
  }

  if (node != NULL) {
    _lru_free_node_value(lru, node);
    node->value = value;
  } else {
    // Neither full, nor existing. Allocate a new node.
    node = _lru_create_node(key, value);
    if (node == NULL) {
      return false;
    }
    lru->size++;
  }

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
  lru_node_t *node = _lru_get_node(lru, key);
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
  lru->size--;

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
                             .remaining = lru->size,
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
  lru_node_t *current = lru->head;

  while (current) {
    if (strcmp(current->key, key) == 0) {
      return current;
    }
    current = current->next;
  }

  return NULL;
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
