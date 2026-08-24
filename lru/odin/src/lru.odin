package lru

import builtin "base:builtin"
import runtime "base:runtime"

/*
Yes, Odin has a LRU cache implementation in their stdlib. I know.
I'm doing this to learn Odin.
*/

InternalNode :: struct {
	key:   string,
	value: string,
	prev:  ^InternalNode,
	next:  ^InternalNode,
}

Cache :: struct {
	capacity: uint,
	items:    map[string]^InternalNode,
	head:     ^InternalNode,
	tail:     ^InternalNode,
}

Node :: struct {
	key:   string,
	value: string,
}

MruIterator :: struct {
	using current: Node,
	remaining:     uint,

	// Private fields
	_cache:        ^Cache,
	_node:         ^InternalNode,
}

init :: proc(c: ^Cache, capacity: uint) {
	assert(capacity > 0, "Cannot have capacity 0")
	c.capacity = capacity
}

destroy :: proc(c: ^Cache) {
	clear(c)
	delete(c.items)
}

len :: proc(c: ^Cache) -> uint {
	return builtin.len(c.items)
}

get :: proc(c: ^Cache, key: string) -> (value: string, ok: bool) #optional_ok {
	node: ^InternalNode
	node, ok = c.items[key]

	if !ok {
		return
	}

	_move_to_head(c, node)
	return node.value, true
}

peek :: proc(c: ^Cache, key: string) -> (value: string, ok: bool) #optional_ok {
	node: ^InternalNode
	node, ok = c.items[key]

	if !ok {
		return
	}

	return node.value, true
}

mru :: proc(c: ^Cache) -> (node: Node, ok: bool) #optional_ok {
	if c.head == nil {
		ok = false
		return
	}

	node.key = c.head.key
	node.value = c.head.value
	return node, true
}

lru :: proc(c: ^Cache) -> (node: Node, ok: bool) #optional_ok {
	if c.tail == nil {
		ok = false
		return
	}

	node.key = c.tail.key
	node.value = c.tail.value
	return node, true
}

set :: proc(c: ^Cache, key: string, value: string) -> runtime.Allocator_Error {
	node := c.items[key]

	if node == nil {
		// New key. Allocate new node if we have room, or recycle the LRU.
		if c.capacity > builtin.len(c.items) {
			node = new(InternalNode) or_return
		} else {
			node = _pop_tail(c)
		}
		node.key = key
		c.items[key] = node
	}

	node.value = value
	_move_to_head(c, node)
	return nil
}

remove :: proc(c: ^Cache, key: string) -> bool {
	node := c.items[key] or_return

	if c.head == node {
		c.head = node.next
	}

	if c.tail == node {
		c.tail = node.prev
	}

	if node.prev != nil {
		node.prev.next = node.next
	}

	if node.next != nil {
		node.next.prev = node.prev
	}

	free(node)
	builtin.delete_key(&c.items, key)

	return true
}

clear :: proc(c: ^Cache) -> int {
	size := builtin.len(c.items)
	for _, node in c.items {
		free(node)
	}
	builtin.clear(&c.items)
	c.tail = nil
	c.head = nil
	return size
}

mru_iter :: proc(c: ^Cache) -> (iter: MruIterator) {
	iter.remaining = len(c)
	iter._cache = c
	iter._node = nil
	return
}

iter_next :: proc {
	mru_iter_next,
}

mru_iter_next :: proc(iter: ^MruIterator) -> (node: Node, ok: bool) {
	if iter.remaining < 1 {
		ok = false
		return
	}

	if iter._node == nil {
		iter._node = iter._cache.head
	} else {
		iter._node = iter._node.next
	}

	assert(iter._node != nil, "Got a null node while having remaining items")
	iter.remaining -= 1

	node.value = iter._node.value
	node.key = iter._node.key
	return node, true
}

_move_to_head :: proc(c: ^Cache, node: ^InternalNode) {
	if c.head == node {
		return
	}

	if c.head == nil {
		assert(
			node.next == nil && node.prev == nil,
			"Node should not be connected to an unconnected chain",
		)
		c.head = node
		c.tail = node
		return
	}

	if c.tail == node {
		c.tail = node.prev
	}

	if node.next != nil {
		node.next.prev = node.prev
	}

	if node.prev != nil {
		node.prev.next = node.next
	}

	assert(c.head.prev == nil, "Head should not have a prev link")
	node.prev = nil
	node.next = c.head
	c.head.prev = node
	c.head = node
}

_pop_tail :: proc(c: ^Cache) -> ^InternalNode {
	assert(c.tail != nil, "Cannot pop a null tail")

	node := c.tail
	c.tail = node.prev

	if node.prev != nil {
		node.prev.next = nil
	}

	builtin.delete_key(&c.items, node.key)

	node.prev = nil
	node.next = nil
	node.key = ""
	node.value = ""

	return node
}
